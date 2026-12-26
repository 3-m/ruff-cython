use crate::server::Result;
use crate::server::api::diagnostics::refresh_cython_diagnostics;
use crate::session::{Client, Session};
use lsp_types::{self as types, DidSaveTextDocumentNotification};

pub(crate) struct DidSave;

impl super::NotificationHandler for DidSave {
    type NotificationType = DidSaveTextDocumentNotification;
}

impl super::SyncNotificationHandler for DidSave {
    fn run(
        session: &mut Session,
        client: &Client,
        types::DidSaveTextDocumentParams {
            text_document: types::TextDocumentIdentifier { uri },
            ..
        }: types::DidSaveTextDocumentParams,
    ) -> Result<()> {
        refresh_cython_diagnostics(session, client, &uri, None)?;
        Ok(())
    }
}
