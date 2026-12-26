use ruff_db::files::{File, FilePath, system_path_to_file};
use ruff_db::system::{SystemPath, SystemPathBuf};
use ty_module_resolver::{
    ImportingFile, ModuleName, ModuleResolveMode, ResolverEnvironment, resolve_module,
    resolve_module_confident, resolve_real_module, resolve_real_module_confident, search_paths,
};

use crate::ModuleDb;
use crate::collector::CollectedImport;

/// Collect all imports for a given Python file.
pub(crate) struct Resolver<'a> {
    db: &'a ModuleDb,
    file: Option<File>,
    environment: ResolverEnvironment<'a>,
}

impl<'a> Resolver<'a> {
    /// Initialize a [`Resolver`] with a given [`ModuleDb`].
    pub(crate) fn new(
        db: &'a ModuleDb,
        path: &SystemPath,
        environment: ResolverEnvironment<'a>,
    ) -> Self {
        // If we know the importing file we can potentially resolve more imports
        let file = system_path_to_file(db, path).ok();
        Self {
            db,
            file,
            environment,
        }
    }

    /// Resolve the [`CollectedImport`] into a [`FilePath`].
    pub(crate) fn resolve(&self, import: CollectedImport) -> impl Iterator<Item = &'a FilePath> {
        match import {
            CollectedImport::Import(import) => {
                // Attempt to resolve the module (e.g., given `import foo`, look for `foo`).
                let file = self.resolve_module(&import);

                // If the file is a stub, look for the corresponding source file.
                let source_file = file
                    .is_some_and(|file| file.extension() == Some("pyi"))
                    .then(|| self.resolve_real_module(&import))
                    .flatten();

                std::iter::once(file)
                    .chain(std::iter::once(source_file))
                    .flatten()
            }
            CollectedImport::ImportFrom(import) => {
                // Attempt to resolve the member (e.g., given `from foo import bar`, look for `foo.bar`).
                if let Some(file) = self.resolve_module(&import) {
                    // If the file is a stub, look for the corresponding source file.
                    let source_file = (file.extension() == Some("pyi"))
                        .then(|| self.resolve_real_module(&import))
                        .flatten();

                    return std::iter::once(Some(file))
                        .chain(std::iter::once(source_file))
                        .flatten();
                }

                // Attempt to resolve the module (e.g., given `from foo import bar`, look for `foo`).
                let parent = import.parent();
                let file = parent
                    .as_ref()
                    .and_then(|parent| self.resolve_module(parent));

                // If the file is a stub, look for the corresponding source file.
                let source_file = file
                    .is_some_and(|file| file.extension() == Some("pyi"))
                    .then(|| {
                        parent
                            .as_ref()
                            .and_then(|parent| self.resolve_real_module(parent))
                    })
                    .flatten();

                std::iter::once(file)
                    .chain(std::iter::once(source_file))
                    .flatten()
            }
            CollectedImport::CImport(import) => std::iter::once(self.resolve_pxd(&import))
                .chain(std::iter::once(None))
                .flatten(),
            CollectedImport::CImportFrom(import) => {
                // Given `from foo cimport bar`, `bar` is either the module `foo.bar` or a
                // declaration in `foo.pxd`.
                let file = self
                    .resolve_pxd(&import)
                    .or_else(|| import.parent().and_then(|parent| self.resolve_pxd(&parent)));
                std::iter::once(file).chain(std::iter::once(None)).flatten()
            }
            CollectedImport::StringImport(import, min_dots) => {
                // Try the full name first, then progressively shorter prefixes.
                // This handles cases like `"a.b.c.MyClass"` where `MyClass` is an
                // attribute of module `a.b.c`, not a submodule.
                let count = import.components().count();
                let (resolved, source_file) = import
                    .ancestors()
                    .take(count.saturating_sub(min_dots))
                    .find_map(|name| {
                        let file = self.resolve_module(&name)?;
                        // If the file is a stub, look for the corresponding source file.
                        if file.extension() == Some("pyi") {
                            Some((Some(file), self.resolve_real_module(&name)))
                        } else {
                            Some((Some(file), None))
                        }
                    })
                    .unwrap_or_default();

                std::iter::once(resolved)
                    .chain(std::iter::once(source_file))
                    .flatten()
            }
        }
    }

    /// Resolves a module name to the `.pxd` file that a Cython `cimport` of it reads.
    ///
    /// Like Cython, this looks for `foo/bar.pxd` or `foo/bar/__init__.pxd` in each search path.
    /// Cython also searches its own bundled declarations (such as `libc` and `cpython`), which
    /// are not part of the analyzed project and so are not reported.
    fn resolve_pxd(&self, module_name: &ModuleName) -> Option<&'a FilePath> {
        let relative: SystemPathBuf = module_name.components().collect();
        search_paths(self.db, self.environment, ModuleResolveMode::Runtime)
            .filter_map(|search_path| search_path.as_system_path())
            .flat_map(|root| {
                [
                    root.join(&relative).with_extension("pxd"),
                    root.join(&relative).join("__init__.pxd"),
                ]
            })
            .find_map(|candidate| system_path_to_file(self.db, candidate).ok())
            .map(|file| file.path(self.db))
    }

    /// Resolves a module name to a module.
    fn resolve_module(&self, module_name: &ModuleName) -> Option<&'a FilePath> {
        let module = if let Some(file) = self.file {
            resolve_module(
                self.db,
                ImportingFile::File(file, self.environment),
                module_name,
            )?
        } else {
            resolve_module_confident(self.db, self.environment, module_name)?
        };
        Some(module.file(self.db)?.path(self.db))
    }

    /// Resolves a module name to a module (stubs not allowed).
    fn resolve_real_module(&self, module_name: &ModuleName) -> Option<&'a FilePath> {
        let module = if let Some(file) = self.file {
            resolve_real_module(
                self.db,
                ImportingFile::File(file, self.environment),
                module_name,
            )?
        } else {
            resolve_real_module_confident(self.db, self.environment, module_name)?
        };
        Some(module.file(self.db)?.path(self.db))
    }
}
