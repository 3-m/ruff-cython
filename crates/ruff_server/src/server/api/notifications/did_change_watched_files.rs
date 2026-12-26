use crate::server::Result;
use crate::server::api::LSPResult;
use crate::server::api::diagnostics::{
    publish_diagnostics_for_document, refresh_cython_dependents,
};
use crate::session::{Client, Session};
use lsp_types::{self as types, DidChangeWatchedFilesNotification};

pub(crate) struct DidChangeWatchedFiles;

impl super::NotificationHandler for DidChangeWatchedFiles {
    type NotificationType = DidChangeWatchedFilesNotification;
}

impl super::SyncNotificationHandler for DidChangeWatchedFiles {
    fn run(
        session: &mut Session,
        client: &Client,
        params: types::DidChangeWatchedFilesParams,
    ) -> Result<()> {
        let (configuration, dependencies): (Vec<_>, Vec<_>) =
            params.changes.into_iter().partition(|change| {
                change.uri.to_file_path().is_ok_and(|path| {
                    matches!(
                        path.file_name().and_then(|name| name.to_str()),
                        Some(".ruff.toml" | "ruff.toml" | "pyproject.toml")
                    )
                })
            });
        if configuration.is_empty() {
            let changed: Vec<_> = dependencies
                .into_iter()
                .filter(|change| session.is_cython_dependency(&change.uri))
                .map(|change| change.uri)
                .collect();
            if !changed.is_empty() {
                let (context, affected) = session
                    .update_cython_dependencies(client, &changed, None)
                    .with_failure_code(lsp_server::ErrorCode::InternalError)?;
                refresh_cython_dependents(session, client, &context, affected)?;
            }
            return Ok(());
        }
        session.reload_settings(&configuration, client);
        session
            .update_cython_dependencies(client, &[], None)
            .with_failure_code(lsp_server::ErrorCode::InternalError)?;

        if session.resolved_client_capabilities().workspace_refresh {
            client
                .send_request::<types::DiagnosticRefreshRequest>(session, (), |_, ()| ())
                .with_failure_code(lsp_server::ErrorCode::InternalError)?;
        } else {
            // publish diagnostics for text documents
            for uri in session.text_document_uris() {
                let snapshot = session
                    .take_snapshot(uri.clone())
                    .expect("snapshot should be available");
                publish_diagnostics_for_document(&snapshot, client)?;
            }
        }

        // always publish diagnostics for notebook files (since they don't use pull diagnostics)
        for uri in session.notebook_document_uris() {
            let snapshot = session
                .take_snapshot(uri.clone())
                .expect("snapshot should be available");
            publish_diagnostics_for_document(&snapshot, client)?;
        }

        Ok(())
    }
}
