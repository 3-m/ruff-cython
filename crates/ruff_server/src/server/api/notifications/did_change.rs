use crate::server::Result;
use crate::server::api::LSPResult;
use crate::server::api::diagnostics::{
    publish_diagnostics_for_document, refresh_cython_diagnostics,
};
use crate::session::{Client, Session};
use lsp_server::ErrorCode;
use lsp_types::{self as types, DidChangeTextDocumentNotification, TextDocumentIdentifier};

pub(crate) struct DidChange;

impl super::NotificationHandler for DidChange {
    type NotificationType = DidChangeTextDocumentNotification;
}

impl super::SyncNotificationHandler for DidChange {
    fn run(
        session: &mut Session,
        client: &Client,
        types::DidChangeTextDocumentParams {
            text_document:
                types::VersionedTextDocumentIdentifier {
                    text_document_identifier: TextDocumentIdentifier { uri },
                    version: new_version,
                },
            content_changes,
        }: types::DidChangeTextDocumentParams,
    ) -> Result<()> {
        let key = session.key_from_uri(uri.clone());

        session
            .update_text_document(&key, content_changes, new_version)
            .with_failure_code(ErrorCode::InternalError)?;

        // Publish diagnostics if the client doesn't support pull diagnostics
        let context = if !session.resolved_client_capabilities().pull_diagnostics {
            let snapshot = session.take_snapshot(key.into_uri()).unwrap();
            publish_diagnostics_for_document(&snapshot, client)?;
            snapshot.cython_companion_context().cloned()
        } else {
            None
        };
        refresh_cython_diagnostics(session, client, &uri, context)?;

        Ok(())
    }
}
