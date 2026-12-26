use std::collections::BTreeSet;
use std::sync::Arc;

use lsp_types::Uri;

use super::LSPResult;
use crate::{
    lint::DiagnosticsMap,
    session::{Client, CythonCompanionContext, DocumentQuery, DocumentSnapshot, Session},
};

pub(super) fn generate_diagnostics(snapshot: &DocumentSnapshot) -> DiagnosticsMap {
    if snapshot.client_settings().lint() {
        crate::lint::check(
            snapshot,
            snapshot.encoding(),
            snapshot.client_settings().show_syntax_errors(),
            snapshot
                .resolved_client_capabilities()
                .diagnostic_related_information,
        )
    } else {
        DiagnosticsMap::default()
    }
}

pub(super) fn publish_diagnostics_for_document(
    snapshot: &DocumentSnapshot,
    client: &Client,
) -> crate::server::Result<()> {
    #[expect(
        clippy::iter_over_hash_type,
        reason = "diagnostic notifications for distinct document URIs are independent"
    )]
    for (uri, diagnostics) in generate_diagnostics(snapshot) {
        client
            .send_notification::<lsp_types::PublishDiagnosticsNotification>(
                lsp_types::PublishDiagnosticsParams {
                    uri,
                    diagnostics,
                    version: Some(snapshot.query().version()),
                },
            )
            .with_failure_code(lsp_server::ErrorCode::InternalError)?;
    }

    Ok(())
}

pub(super) fn clear_diagnostics_for_document(
    query: &DocumentQuery,
    client: &Client,
) -> crate::server::Result<()> {
    client
        .send_notification::<lsp_types::PublishDiagnosticsNotification>(
            lsp_types::PublishDiagnosticsParams {
                uri: query.make_key().into_uri(),
                diagnostics: vec![],
                version: Some(query.version()),
            },
        )
        .with_failure_code(lsp_server::ErrorCode::InternalError)?;

    Ok(())
}

/// Refresh dependent documents after an open document changes.
pub(super) fn refresh_cython_diagnostics(
    session: &mut Session,
    client: &Client,
    changed_uri: &lsp_types::Uri,
    context: Option<Arc<CythonCompanionContext>>,
) -> crate::server::Result<()> {
    if !session.is_cython_document(changed_uri) && !session.is_cython_dependency(changed_uri) {
        return Ok(());
    }
    let (context, mut uris) = session
        .update_cython_dependencies(client, std::slice::from_ref(changed_uri), context)
        .with_failure_code(lsp_server::ErrorCode::InternalError)?;
    uris.remove(changed_uri);
    refresh_cython_dependents(session, client, &context, uris)
}

pub(super) fn refresh_cython_dependents(
    session: &Session,
    client: &Client,
    context: &Arc<CythonCompanionContext>,
    uris: BTreeSet<Uri>,
) -> crate::server::Result<()> {
    if uris.is_empty() {
        return Ok(());
    }

    if session.resolved_client_capabilities().workspace_refresh {
        client
            .send_request::<lsp_types::DiagnosticRefreshRequest>(session, (), |_, ()| ())
            .with_failure_code(lsp_server::ErrorCode::InternalError)?;
        return Ok(());
    }

    for uri in uris {
        let Some(snapshot) = session.take_snapshot_with_cython_context(uri, Arc::clone(context))
        else {
            continue;
        };
        publish_diagnostics_for_document(&snapshot, client)?;
    }

    Ok(())
}
