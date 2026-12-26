//! Data model, state management, and configuration resolution.

use std::borrow::Cow;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use lsp_types::{ClientCapabilities, FileEvent, NotebookDocumentCellChanges, Uri};
use ruff_linter::cython_companion::{CompanionSource, CythonIncluderMap, DISK_COMPANION_SOURCE};
use ruff_python_ast::SourceType;
use settings::ClientSettings;

use crate::edit::{DocumentKey, DocumentVersion, NotebookDocument};
use crate::format::FormatBackend;
use crate::session::request_queue::RequestQueue;
use crate::session::settings::GlobalClientSettings;
use crate::workspace::Workspaces;
use crate::{PositionEncoding, TextDocument, WorkspaceTrust};

pub(crate) use self::capabilities::ResolvedClientCapabilities;
pub(crate) use self::index::DocumentQuery;
pub(crate) use self::options::ClientOptions;
pub(crate) use self::options::{AllOptions, WorkspaceOptionsMap};
pub(crate) use client::Client;

mod capabilities;
mod client;
mod cython;
mod index;
mod options;
mod request_queue;
mod settings;

/// The global state for the LSP
pub(crate) struct Session {
    /// Used to retrieve information about open documents and settings.
    index: index::Index,
    /// The global position encoding, negotiated during LSP initialization.
    position_encoding: PositionEncoding,
    /// Global settings provided by the client.
    global_settings: GlobalClientSettings,

    /// Set at startup so client settings cannot enable external formatting in an untrusted workspace.
    workspace_trust: WorkspaceTrust,

    /// Tracks what LSP features the client supports and doesn't support.
    resolved_client_capabilities: Arc<ResolvedClientCapabilities>,

    /// Tracks the pending requests between client and server.
    request_queue: RequestQueue,

    /// Has the client requested the server to shutdown.
    shutdown_requested: bool,
    /// Dependency edges from the last document or filesystem notification.
    cython_dependencies: cython::CythonDependencies,
}

/// An immutable snapshot of `Session` that references
/// a specific document.
pub(crate) struct DocumentSnapshot {
    resolved_client_capabilities: Arc<ResolvedClientCapabilities>,
    client_settings: Arc<settings::ClientSettings>,
    document_ref: index::DocumentQuery,
    position_encoding: PositionEncoding,
    workspace_trust: WorkspaceTrust,
    cython_companion_context: Option<Arc<CythonCompanionContext>>,
}

pub(crate) struct CythonCompanionContext {
    open_text_documents: Vec<(PathBuf, Arc<TextDocument>, SourceType)>,
    /// Non-lint requests also take snapshots, but do not need include discovery.
    includers: OnceLock<CythonIncluderMap>,
}

impl CythonCompanionContext {
    fn new(open_text_documents: Vec<(PathBuf, Arc<TextDocument>, SourceType)>) -> Self {
        Self {
            open_text_documents,
            includers: OnceLock::new(),
        }
    }

    fn includers(&self) -> &CythonIncluderMap {
        self.includers.get_or_init(|| {
            CythonIncluderMap::from_sources(self.open_text_documents.iter().filter_map(
                |(document_path, document, source_type)| {
                    let SourceType::Python(source_type) = source_type else {
                        return None;
                    };
                    Some((
                        document_path.clone(),
                        document.contents().to_string(),
                        *source_type,
                    ))
                },
            ))
        })
    }
}

impl Session {
    pub(crate) fn new(
        client_capabilities: &ClientCapabilities,
        position_encoding: PositionEncoding,
        global: GlobalClientSettings,
        workspaces: &Workspaces,
        client: &Client,
        workspace_trust: WorkspaceTrust,
    ) -> crate::Result<Self> {
        Ok(Self {
            position_encoding,
            index: index::Index::new(workspaces, &global, client)?,
            global_settings: global,
            workspace_trust,
            resolved_client_capabilities: Arc::new(ResolvedClientCapabilities::new(
                client_capabilities,
            )),
            request_queue: RequestQueue::new(),
            shutdown_requested: false,
            cython_dependencies: cython::CythonDependencies::default(),
        })
    }

    pub(crate) fn request_queue(&self) -> &RequestQueue {
        &self.request_queue
    }

    pub(crate) fn request_queue_mut(&mut self) -> &mut RequestQueue {
        &mut self.request_queue
    }

    pub(crate) fn is_shutdown_requested(&self) -> bool {
        self.shutdown_requested
    }

    pub(crate) fn set_shutdown_requested(&mut self, requested: bool) {
        self.shutdown_requested = requested;
    }

    pub(crate) fn key_from_uri(&self, uri: Uri) -> DocumentKey {
        self.index.key_from_uri(uri)
    }

    /// Creates a document snapshot with the URI referencing the document to snapshot.
    pub(crate) fn take_snapshot(&self, uri: Uri) -> Option<DocumentSnapshot> {
        self.take_snapshot_with_context(uri, None)
    }

    pub(crate) fn cython_companion_context(&self) -> Arc<CythonCompanionContext> {
        let open_text_documents = self
            .index
            .text_documents()
            .filter_map(|(uri, document)| {
                let query = self
                    .index
                    .make_document_ref(self.key_from_uri(uri.clone()), &self.global_settings)?;
                Some((
                    companion_path_key(&uri.to_file_path().ok()?),
                    Arc::clone(document),
                    query.source_type_for_lint(),
                ))
            })
            .collect();
        Arc::new(CythonCompanionContext::new(open_text_documents))
    }

    pub(crate) fn take_snapshot_with_cython_context(
        &self,
        uri: Uri,
        context: Arc<CythonCompanionContext>,
    ) -> Option<DocumentSnapshot> {
        self.take_snapshot_with_context(uri, Some(context))
    }

    pub(crate) fn is_cython_document(&self, uri: &Uri) -> bool {
        let key = self.key_from_uri(uri.clone());
        self.index
            .make_document_ref(key, &self.global_settings)
            .is_some_and(|document| {
                matches!(
                    document.source_type_for_lint(),
                    SourceType::Python(source_type) if source_type.is_cython()
                )
            })
    }

    fn take_snapshot_with_context(
        &self,
        uri: Uri,
        context: Option<Arc<CythonCompanionContext>>,
    ) -> Option<DocumentSnapshot> {
        let key = self.key_from_uri(uri);
        let document_ref = self
            .index
            .make_document_ref(key.clone(), &self.global_settings)?;
        let cython_companion_context = if matches!(
            document_ref.source_type_for_lint(),
            SourceType::Python(source_type) if source_type.is_cython()
        ) {
            Some(context.unwrap_or_else(|| self.cython_companion_context()))
        } else {
            None
        };
        Some(DocumentSnapshot {
            resolved_client_capabilities: self.resolved_client_capabilities.clone(),
            client_settings: self
                .index
                .client_settings(&key)
                .unwrap_or_else(|| self.global_settings.to_settings_arc()),
            document_ref,
            position_encoding: self.position_encoding,
            workspace_trust: self.workspace_trust,
            cython_companion_context,
        })
    }

    /// Iterates over the LSP URIs for all open text documents. These URIs are valid file paths.
    pub(super) fn text_document_uris(&self) -> impl Iterator<Item = &Uri> + '_ {
        self.index.text_document_uris()
    }

    /// Iterates over the LSP URIs for all open notebook documents. These URIs are valid file paths.
    pub(super) fn notebook_document_uris(&self) -> impl Iterator<Item = &Uri> + '_ {
        self.index.notebook_document_uris()
    }

    /// Updates a text document at the associated `key`.
    ///
    /// The document key must point to a text document, or this will throw an error.
    pub(crate) fn update_text_document(
        &mut self,
        key: &DocumentKey,
        content_changes: Vec<lsp_types::TextDocumentContentChangeEvent>,
        new_version: DocumentVersion,
    ) -> crate::Result<()> {
        let encoding = self.encoding();

        self.index
            .update_text_document(key, content_changes, new_version, encoding)
    }

    /// Updates a notebook document at the associated `key` with potentially new
    /// cell, metadata, and version values.
    ///
    /// The document key must point to a notebook document or cell, or this will
    /// throw an error.
    pub(crate) fn update_notebook_document(
        &mut self,
        key: &DocumentKey,
        cells: Option<NotebookDocumentCellChanges>,
        metadata: Option<serde_json::Map<String, serde_json::Value>>,
        version: DocumentVersion,
    ) -> crate::Result<()> {
        let encoding = self.encoding();
        self.index
            .update_notebook_document(key, cells, metadata, version, encoding)
    }

    /// Registers a notebook document at the provided `uri`.
    /// If a document is already open here, it will be overwritten.
    pub(crate) fn open_notebook_document(&mut self, uri: Uri, document: NotebookDocument) {
        self.index.open_notebook_document(uri, document);
    }

    /// Registers a text document at the provided `uri`.
    /// If a document is already open here, it will be overwritten.
    pub(crate) fn open_text_document(&mut self, uri: Uri, document: TextDocument) {
        self.index.open_text_document(uri, document);
    }

    /// De-registers a document, specified by its key.
    /// Calling this multiple times for the same document is a logic error.
    pub(crate) fn close_document(&mut self, key: &DocumentKey) -> crate::Result<()> {
        self.index.close_document(key)?;
        Ok(())
    }

    /// Reloads the settings index based on the provided changes.
    pub(crate) fn reload_settings(&mut self, changes: &[FileEvent], client: &Client) {
        self.index.reload_settings(changes, client);
    }

    /// Open a workspace folder at the given `uri`.
    pub(crate) fn open_workspace_folder(&mut self, uri: Uri, client: &Client) -> crate::Result<()> {
        self.index
            .open_workspace_folder(uri, &self.global_settings, client)
    }

    /// Close a workspace folder at the given `uri`.
    pub(crate) fn close_workspace_folder(&mut self, uri: &Uri) -> crate::Result<()> {
        self.index.close_workspace_folder(uri)?;
        Ok(())
    }

    pub(crate) fn resolved_client_capabilities(&self) -> &ResolvedClientCapabilities {
        &self.resolved_client_capabilities
    }

    pub(crate) fn encoding(&self) -> PositionEncoding {
        self.position_encoding
    }

    /// Returns an iterator over the paths to the configuration files in the index.
    pub(crate) fn config_file_paths(&self) -> impl Iterator<Item = &Path> {
        self.index.config_file_paths()
    }

    /// Returns the resolved global client settings.
    pub(crate) fn global_client_settings(&self) -> &ClientSettings {
        self.global_settings.to_settings()
    }

    /// Returns the number of open documents in the session.
    pub(crate) fn open_documents_len(&self) -> usize {
        self.index.open_documents_len()
    }

    /// Returns an iterator over the workspace root folders in the session.
    pub(crate) fn workspace_root_folders(&self) -> impl Iterator<Item = &Path> {
        self.index.workspace_root_folders()
    }
}

impl CompanionSource for DocumentSnapshot {
    fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
        let path = companion_path_key(path);
        if let Some((_, document, _)) = self.cython_companion_context.as_ref().and_then(|context| {
            context
                .open_text_documents
                .iter()
                .find(|(document_path, _, _)| document_path == &path)
        }) {
            Ok(Cow::Borrowed(document.contents()))
        } else {
            DISK_COMPANION_SOURCE.read(&path)
        }
    }

    fn includer_names(&self, path: &Path) -> Vec<ruff_python_ast::name::Name> {
        self.cython_companion_context
            .as_ref()
            .map_or_else(Vec::new, |context| context.includers().includer_names(path))
    }

    fn includer_unresolved(&self, path: &Path) -> bool {
        self.cython_companion_context
            .as_ref()
            .is_some_and(|context| context.includers().includer_unresolved(path))
    }

    fn includer_wildcard_imports(&self, path: &Path) -> bool {
        self.cython_companion_context
            .as_ref()
            .is_some_and(|context| context.includers().includer_wildcard_imports(path))
    }

    fn includer_dependencies(&self, path: &Path) -> Vec<PathBuf> {
        self.cython_companion_context
            .as_ref()
            .map_or_else(Vec::new, |context| {
                context.includers().includer_dependencies(path)
            })
    }
}

fn companion_path_key(path: &Path) -> PathBuf {
    path.canonicalize()
        .unwrap_or_else(|_| companion_candidate_key(path))
}

fn companion_candidate_key(path: &Path) -> PathBuf {
    if let Some(file_name) = path.file_name()
        && let Some(parent) = path.parent().and_then(|parent| parent.canonicalize().ok())
    {
        parent.join(file_name)
    } else {
        path.to_path_buf()
    }
}

impl DocumentSnapshot {
    pub(crate) fn format_backend(&self) -> FormatBackend {
        let backend = self.client_settings.editor_settings().format_backend();
        match self.workspace_trust {
            WorkspaceTrust::Trusted => backend,
            WorkspaceTrust::Untrusted => {
                if backend == FormatBackend::Uv {
                    tracing::info!(
                        "Using the internal formatter because the workspace is untrusted; the uv backend is disabled"
                    );
                }
                FormatBackend::Internal
            }
        }
    }

    pub(crate) fn resolved_client_capabilities(&self) -> &ResolvedClientCapabilities {
        &self.resolved_client_capabilities
    }

    pub(crate) fn client_settings(&self) -> &settings::ClientSettings {
        &self.client_settings
    }

    pub(crate) fn query(&self) -> &index::DocumentQuery {
        &self.document_ref
    }

    pub(crate) fn cython_companion_context(&self) -> Option<&Arc<CythonCompanionContext>> {
        self.cython_companion_context.as_ref()
    }

    pub(crate) fn encoding(&self) -> PositionEncoding {
        self.position_encoding
    }

    /// Returns `true` if this snapshot represents a notebook cell.
    pub(crate) const fn is_notebook_cell(&self) -> bool {
        matches!(
            &self.document_ref,
            index::DocumentQuery::Notebook {
                cell_uri: Some(_),
                ..
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use anyhow::{Context, Result};
    use lsp_types::Uri;
    use ruff_linter::cython_companion::CompanionSource;
    use serde_json::json;
    use test_case::test_case;

    use super::index::Index;
    use super::options::GlobalOptions;
    use super::{Client, Session};
    use crate::format::FormatBackend;
    use crate::session::request_queue::RequestQueue;
    use crate::{PositionEncoding, TextDocument, WorkspaceTrust};

    #[test_case(WorkspaceTrust::Untrusted, FormatBackend::Internal)]
    #[test_case(WorkspaceTrust::Trusted, FormatBackend::Uv)]
    fn format_backend(workspace_trust: WorkspaceTrust, expected: FormatBackend) -> Result<()> {
        let (main_loop_sender, _) = crossbeam::channel::unbounded();
        let (client_sender, _) = crossbeam::channel::unbounded();
        let client = Client::new(main_loop_sender, client_sender);
        let options: GlobalOptions = serde_json::from_value(json!({
            "format": {"backend": "uv"},
        }))?;
        let mut session = Session {
            index: Index::default(),
            position_encoding: PositionEncoding::default(),
            global_settings: options.into_settings(client, None),
            workspace_trust,
            resolved_client_capabilities: Arc::default(),
            request_queue: RequestQueue::new(),
            shutdown_requested: false,
            cython_dependencies: super::cython::CythonDependencies::default(),
        };
        let uri: Uri = "untitled:test.py".parse()?;
        session.open_text_document(uri.clone(), TextDocument::new(String::new(), 1));
        let snapshot = session
            .take_snapshot(uri)
            .context("missing document snapshot")?;

        assert_eq!(snapshot.format_backend(), expected);

        Ok(())
    }

    #[test_case("parent.pyx")]
    #[test_case("parent.custom")]
    fn diagnostic_batch_snapshots_share_cython_companion_context(parent_name: &str) -> Result<()> {
        let (main_loop_sender, _) = crossbeam::channel::unbounded();
        let (client_sender, _) = crossbeam::channel::unbounded();
        let client = Client::new(main_loop_sender, client_sender);
        let options: GlobalOptions = serde_json::from_value(json!({
            "configuration": {"extension": {"custom": "cython"}},
            "lint": {"preview": true},
        }))?;
        let mut session = Session {
            index: Index::default(),
            position_encoding: PositionEncoding::default(),
            global_settings: options.into_settings(client.clone(), None),
            workspace_trust: WorkspaceTrust::Trusted,
            resolved_client_capabilities: Arc::default(),
            request_queue: RequestQueue::new(),
            shutdown_requested: false,
            cython_dependencies: super::cython::CythonDependencies::default(),
        };
        let parent_uri: Uri = format!("file:///workspace/{parent_name}").parse()?;
        let child_uri: Uri = "file:///workspace/child.pxi".parse()?;
        session.open_text_document(
            parent_uri.clone(),
            TextDocument::new("include \"child.pxi\"\n".to_string(), 1),
        );
        session.open_text_document(
            child_uri.clone(),
            TextDocument::new("cdef int captured\n".to_string(), 1),
        );

        let non_lint_snapshot = session
            .take_snapshot(parent_uri.clone())
            .context("missing non-lint snapshot")?;
        assert!(
            non_lint_snapshot
                .cython_companion_context
                .as_ref()
                .context("non-lint snapshot should have a Cython context")?
                .includers
                .get()
                .is_none()
        );
        let context = session.cython_companion_context();
        let parent = session
            .take_snapshot_with_cython_context(parent_uri.clone(), Arc::clone(&context))
            .context("missing parent snapshot")?;
        let child = session
            .take_snapshot_with_cython_context(child_uri.clone(), Arc::clone(&context))
            .context("missing child snapshot")?;
        let parent_context = parent
            .cython_companion_context
            .as_ref()
            .context("parent should have a Cython context")?;
        let child_context = child
            .cython_companion_context
            .as_ref()
            .context("child should have a Cython context")?;

        assert!(Arc::ptr_eq(parent_context, child_context));
        assert!(parent_context.includers.get().is_none());
        // Reading a dirty buffer does not need to discover include relationships.
        assert!(
            child
                .read(Path::new("/workspace/child.pxi"))?
                .contains("captured")
        );
        assert!(parent_context.includers.get().is_none());
        assert!(
            child
                .includer_names(Path::new("/workspace/child.pxi"))
                .iter()
                .any(|name| name == "captured")
        );
        let initialized = parent_context
            .includers
            .get()
            .context("lint builds the map")?;
        parent.includer_dependencies(Path::new("/workspace/child.pxi"));
        assert!(std::ptr::eq(
            initialized,
            child_context.includers.get().context("shared map")?
        ));
        assert!(
            parent_context
                .includers()
                .includer_names(Path::new("/workspace/child.pxi"))
                .iter()
                .any(|name| name == "captured")
        );
        let (updated_context, _) = session.update_cython_dependencies(
            &client,
            std::slice::from_ref(&parent_uri),
            parent.cython_companion_context().cloned(),
        )?;
        assert!(Arc::ptr_eq(parent_context, &updated_context));
        session.close_document(&session.key_from_uri(child_uri.clone()))?;
        let (closed_context, _) =
            session.update_cython_dependencies(&client, std::slice::from_ref(&child_uri), None)?;
        let closed_names = closed_context
            .includers()
            .includer_names(Path::new("/workspace/child.pxi"));
        assert!(!closed_names.iter().any(|name| name == "captured"));

        session.open_text_document(
            child_uri.clone(),
            TextDocument::new("cdef int refreshed\n".to_string(), 2),
        );
        let (refreshed_context, _) =
            session.update_cython_dependencies(&client, std::slice::from_ref(&child_uri), None)?;
        let refreshed_names = refreshed_context
            .includers()
            .includer_names(Path::new("/workspace/child.pxi"));
        assert!(!Arc::ptr_eq(parent_context, &refreshed_context));
        assert!(refreshed_names.iter().any(|name| name == "refreshed"));
        assert!(!refreshed_names.iter().any(|name| name == "captured"));
        assert!(
            parent_context
                .includers()
                .includer_names(Path::new("/workspace/child.pxi"))
                .iter()
                .any(|name| name == "captured")
        );
        Ok(())
    }

    #[test_case(false)]
    #[test_case(true)]
    fn cython_dependencies_require_lint_preview(preview: bool) -> Result<()> {
        let (main_loop_sender, _) = crossbeam::channel::unbounded();
        let (client_sender, _) = crossbeam::channel::unbounded();
        let client = Client::new(main_loop_sender, client_sender);
        let options: GlobalOptions = serde_json::from_value(json!({
            "lint": {"preview": preview},
        }))?;
        let mut session = Session {
            index: Index::default(),
            position_encoding: PositionEncoding::default(),
            global_settings: options.into_settings(client.clone(), None),
            workspace_trust: WorkspaceTrust::Trusted,
            resolved_client_capabilities: Arc::default(),
            request_queue: RequestQueue::new(),
            shutdown_requested: false,
            cython_dependencies: super::cython::CythonDependencies::default(),
        };
        let parent_uri: Uri = "file:///workspace/parent.pyx".parse()?;
        let child_uri: Uri = "file:///workspace/child.pxi".parse()?;
        session.open_text_document(
            parent_uri.clone(),
            TextDocument::new("include \"child.pxi\"\n".to_string(), 1),
        );
        session.open_text_document(
            child_uri.clone(),
            TextDocument::new("cdef int captured\n".to_string(), 1),
        );

        session.update_cython_dependencies(&client, std::slice::from_ref(&parent_uri), None)?;

        assert_eq!(session.is_cython_document(&parent_uri), preview);
        assert_eq!(session.is_cython_dependency(&child_uri), preview);
        Ok(())
    }
}
