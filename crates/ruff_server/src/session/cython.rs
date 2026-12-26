use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lsp_types::{
    DidChangeWatchedFilesRegistrationOptions, FileSystemWatcher, GlobPattern, Registration,
    RegistrationParams, RegistrationRequest, Unregistration, UnregistrationParams,
    UnregistrationRequest, Uri,
};
use ruff_linter::cython_companion::{companion_candidate_key, companion_path_key};
use ruff_python_ast::SourceType;

use super::{Client, CythonCompanionContext, Session};

#[derive(Default)]
pub(super) struct CythonDependencies {
    documents: BTreeMap<Uri, BTreeSet<PathBuf>>,
}

impl CythonDependencies {
    fn paths(&self) -> BTreeSet<&PathBuf> {
        self.documents.values().flatten().collect()
    }

    fn affected(&self, paths: &BTreeSet<PathBuf>) -> BTreeSet<Uri> {
        self.documents
            .iter()
            .filter(|(_, dependencies)| !dependencies.is_disjoint(paths))
            .map(|(uri, _)| uri.clone())
            .collect()
    }
}

impl Session {
    /// Also accepts known dependencies that have no Cython extension.
    pub(crate) fn is_cython_dependency(&self, uri: &Uri) -> bool {
        if self.cython_dependencies.documents.is_empty() {
            return false;
        }
        self.cython_dependencies.documents.contains_key(uri)
            || uri.to_file_path().is_ok_and(|path| {
                let paths = dependency_keys(&path);
                self.cython_dependencies
                    .documents
                    .values()
                    .any(|dependencies| paths.iter().any(|path| dependencies.contains(path)))
            })
    }

    /// Replace notification-owned dependency state, retaining old edges for this invalidation.
    ///
    /// Only open Cython roots discover reverse context. Snapshot reads never change this state.
    /// Reuse a context captured for this notification when the changed document was already linted.
    pub(crate) fn update_cython_dependencies(
        &mut self,
        client: &Client,
        changed_uris: &[Uri],
        context: Option<Arc<CythonCompanionContext>>,
    ) -> crate::Result<(Arc<CythonCompanionContext>, BTreeSet<Uri>)> {
        let context = context.unwrap_or_else(|| self.cython_companion_context());
        let mut dependencies = CythonDependencies::default();
        let roots: BTreeSet<_> = context
            .open_text_documents
            .iter()
            .filter(|(_, _, source_type)| {
                matches!(source_type, SourceType::Python(source_type) if source_type.is_cython())
            })
            .map(|(path, _, _)| path)
            .collect();
        for uri in self.text_document_uris() {
            let Ok(path) = uri.to_file_path() else {
                continue;
            };
            let path = companion_path_key(&path);
            if !roots.contains(&path) {
                continue;
            }
            let includers = context.includers();
            let paths = includers
                .forward_dependencies(&path)
                .iter()
                .cloned()
                .chain(includers.includer_dependencies(&path))
                .flat_map(|dependency| dependency_keys(&dependency))
                .filter(|dependency| dependency != &path)
                .collect();
            dependencies.documents.insert(uri.clone(), paths);
        }

        let changed_paths = changed_uris
            .iter()
            .filter_map(|uri| uri.to_file_path().ok())
            .flat_map(|path| dependency_keys(&path))
            .collect();
        let mut affected = self.cython_dependencies.affected(&changed_paths);
        affected.extend(dependencies.affected(&changed_paths));
        // Include context and source classification can change without editing the document.
        for uri in self.text_document_uris() {
            if self.cython_dependencies.documents.get(uri) != dependencies.documents.get(uri) {
                affected.insert(uri.clone());
            }
        }

        if self.resolved_client_capabilities().dynamic_watched_files {
            self.update_cython_watches(client, &dependencies)?;
        }
        self.cython_dependencies = dependencies;
        Ok((context, affected))
    }

    /// Reconciles desired watches. `Client::send_request` logs client rejections, but
    /// acknowledgements do not update the dependency graph or trigger registration retries.
    fn update_cython_watches(
        &self,
        client: &Client,
        dependencies: &CythonDependencies,
    ) -> crate::Result<()> {
        let previous = self.cython_dependencies.paths();
        let current = dependencies.paths();
        let registrations = current
            .difference(&previous)
            .map(|path| {
                Ok(Registration {
                    id: watcher_id(path),
                    method: "workspace/didChangeWatchedFiles".to_string(),
                    register_options: Some(serde_json::to_value(
                        DidChangeWatchedFilesRegistrationOptions {
                            watchers: vec![FileSystemWatcher {
                                glob_pattern: GlobPattern::Pattern(dependency_glob(path)),
                                kind: None,
                            }],
                        },
                    )?),
                })
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()?;
        if !registrations.is_empty() {
            client.send_request::<RegistrationRequest>(
                self,
                RegistrationParams { registrations },
                |_, ()| (),
            )?;
        }
        let unregisterations = previous
            .difference(&current)
            .map(|path| Unregistration {
                id: watcher_id(path),
                method: "workspace/didChangeWatchedFiles".to_string(),
            })
            .collect::<Vec<_>>();
        if !unregisterations.is_empty() {
            client.send_request::<UnregistrationRequest>(
                self,
                UnregistrationParams { unregisterations },
                |_, ()| (),
            )?;
        }
        Ok(())
    }
}

fn dependency_keys(path: &Path) -> [PathBuf; 2] {
    // Keep the candidate as well as its target: deleting a symlink must invalidate its users.
    [companion_candidate_key(path), companion_path_key(path)]
}

fn watcher_path(path: &Path) -> Cow<'_, str> {
    let path = dunce::simplified(path).to_string_lossy();
    // `dunce` can strip a drive prefix by borrowing a suffix, but UNC needs two leading slashes.
    if cfg!(windows)
        && let Some(share) = path.strip_prefix(r"\\?\UNC\")
    {
        return Cow::Owned(format!(r"\\{share}"));
    }
    path
}

fn watcher_id(path: &Path) -> String {
    format!("ruff-cython-{}", watcher_path(path))
}

fn dependency_glob(path: &Path) -> String {
    let mut pattern = String::new();
    for character in watcher_path(path).chars() {
        match character {
            '*' | '?' | '[' | ']' | '{' | '}' => {
                pattern.push('[');
                pattern.push(character);
                pattern.push(']');
            }
            '\\' if cfg!(windows) => pattern.push('/'),
            '\\' => pattern.push_str(r"\\"),
            _ => pattern.push(character),
        }
    }
    pattern
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::dependency_glob;
    #[cfg(windows)]
    use super::watcher_id;

    #[test]
    #[cfg(unix)]
    fn dependency_glob_escapes_literal_backslashes() {
        assert_eq!(
            dependency_glob(Path::new(r"/project/back\slash[1].pxi")),
            r"/project/back\\slash[[]1[]].pxi",
        );
    }

    #[test]
    #[cfg(windows)]
    fn dependency_watches_simplify_verbatim_windows_paths() {
        for (verbatim, simplified, glob) in [
            (
                r"\\?\C:\project\part[1].pxi",
                r"C:\project\part[1].pxi",
                "C:/project/part[[]1[]].pxi",
            ),
            (
                r"\\?\UNC\server\share\part[1].pxi",
                r"\\server\share\part[1].pxi",
                "//server/share/part[[]1[]].pxi",
            ),
        ] {
            assert_eq!(dependency_glob(Path::new(verbatim)), glob);
            assert_eq!(
                watcher_id(Path::new(verbatim)),
                watcher_id(Path::new(simplified)),
            );
        }
    }
}
