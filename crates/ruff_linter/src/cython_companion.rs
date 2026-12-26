//! The names a Cython source gets from files other than itself: the companion `.pxd` of a `.pyx`,
//! whose declarations Cython merges into the module, and every file it `include`s. The
//! [`SemanticModel`](ruff_python_semantic::SemanticModel) treats them as external names:
//! resolvable, but neither bindings of this file nor known Python builtins.
//!
//! # Why names and not bindings
//!
//! Injecting real bindings would mean giving them ranges that point into a different file. Every
//! diagnostic that reports a binding's range, and every fix that edits it, would then be wrong.
//! Names carry no range, so there is nothing to get wrong.
//!
//! The cost is that this is an over-approximation in two directions. A name declared inside an
//! included file is treated as visible for the whole of the including file rather than only after
//! the `include`, and a name declared in the companion `.pxd` is visible in every scope of the
//! `.pyx` rather than only where Cython's scope chain reaches the module scope. Both directions
//! can only hide a diagnostic, never invent one.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::panic::RefUnwindSafe;
use std::path::{Path, PathBuf};

use ruff_python_ast::name::Name;
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, CDeclarator, CEnumScope, CType, Expr, PySourceType, Stmt};
use ruff_python_parser::{ParseOptions, parse_unchecked};
use ruff_python_semantic::CythonCompanions;
use ruff_python_stdlib::builtins::is_cython_builtin;

/// The most companion files one source may pull in.
///
/// A set of already-visited paths is what actually guarantees termination, including for a `.pxi`
/// that includes itself. This bound exists only so that a source tree which fans out into
/// thousands of small `.pxi` files cannot turn a lint run into an unbounded amount of file I/O.
/// Reaching it is treated as a failure to resolve, so no name is reported undefined because of it.
const MAX_COMPANION_FILES: usize = 64;

/// Reads the current text for a Cython companion path.
///
/// Callers that manage open documents can return their in-memory text and fall back to
/// [`DiskCompanionSource`] for unopened files.
pub trait CompanionSource: RefUnwindSafe + Sync {
    fn read(&self, path: &Path) -> io::Result<Cow<'_, str>>;

    fn includer_names(&self, _path: &Path) -> Vec<Name> {
        Vec::new()
    }

    fn includer_unresolved(&self, _path: &Path) -> bool {
        false
    }

    fn includer_wildcard_imports(&self, _path: &Path) -> bool {
        false
    }

    /// Files whose contents determine the reverse include context, including the includers.
    ///
    /// A nonempty result also identifies `path` as an included source, regardless of extension.
    fn includer_dependencies(&self, _path: &Path) -> Vec<PathBuf> {
        Vec::new()
    }

    /// The result of [`dependencies`] for the root `path`, if it is already known.
    ///
    /// `None` means that the caller has to resolve the dependencies itself.
    fn resolved_dependencies(&self, _path: &Path) -> Option<Vec<PathBuf>> {
        None
    }
}

/// Reads every companion from the filesystem.
#[derive(Debug, Default)]
pub struct DiskCompanionSource;

impl CompanionSource for DiskCompanionSource {
    fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
        std::fs::read_to_string(path).map(Cow::Owned)
    }
}

/// The companion source used by command-line and other filesystem-based callers.
pub static DISK_COMPANION_SOURCE: DiskCompanionSource = DiskCompanionSource;

/// Forward dependencies and reverse include context discovered from one lint invocation.
#[derive(Debug, Default)]
pub struct CythonIncluderMap {
    names: BTreeMap<PathBuf, Vec<Name>>,
    unresolved: BTreeSet<PathBuf>,
    wildcard_imports: BTreeSet<PathBuf>,
    dependencies: BTreeMap<PathBuf, Vec<PathBuf>>,
    forward_dependencies: BTreeMap<PathBuf, Vec<PathBuf>>,
    resolved_dependencies: BTreeMap<PathBuf, Vec<PathBuf>>,
}

impl CythonIncluderMap {
    pub fn from_paths(paths: &[PathBuf]) -> Self {
        Self::from_path_source_types(paths.iter().filter_map(|path| {
            cython_source_type(path).map(|source_type| (path.clone(), source_type))
        }))
    }

    pub fn from_path_source_types(
        paths: impl IntoIterator<Item = (PathBuf, PySourceType)>,
    ) -> Self {
        let entries = paths
            .into_iter()
            .filter(|(_, source_type)| source_type.is_cython())
            .filter_map(|(path, source_type)| {
                std::fs::read_to_string(&path)
                    .ok()
                    .map(|source| (path, source, source_type))
            })
            .collect::<Vec<_>>();
        Self::from_source_entries(entries)
    }

    pub fn from_sources(
        sources: impl IntoIterator<Item = (PathBuf, String, PySourceType)>,
    ) -> Self {
        Self::from_source_entries(sources)
    }

    fn from_source_entries(
        entries: impl IntoIterator<Item = (PathBuf, String, PySourceType)>,
    ) -> Self {
        let sources = entries
            .into_iter()
            .map(|(path, source, source_type)| (visit_key(&path), (path, source, source_type)))
            .collect::<BTreeMap<_, _>>();
        let source_reader = MapCompanionSource { sources: &sources };
        let mut names = BTreeMap::<PathBuf, Vec<Name>>::new();
        let mut unresolved = BTreeSet::new();
        let mut wildcard_imports = BTreeSet::new();
        let mut dependencies = BTreeMap::<PathBuf, Vec<PathBuf>>::new();
        let mut forward_dependencies = BTreeMap::new();
        let mut resolved_dependencies = BTreeMap::new();
        for (key, (orig_path, source, source_type)) in &sources {
            // Non-Cython buffers can still be read through an include, but aren't includer roots.
            if !source_type.is_cython() {
                continue;
            }
            // `resolved` preserves the caller's root path spelling for `resolved_dependencies`,
            // while `forward_dependencies` and `dependencies` rebase relative paths onto `key`.
            let rebase = |file: &Path| {
                let rebased = if orig_path != key
                    && let Some(parent) = orig_path.parent()
                    && let Ok(stripped) = file.strip_prefix(parent)
                {
                    key.parent()
                        .map_or_else(|| PathBuf::from(stripped), |parent| parent.join(stripped))
                } else {
                    file.to_path_buf()
                };
                visit_key(&rebased)
            };
            let has_companion_pxd =
                matches!(source_type, PySourceType::Cython | PySourceType::CythonPure);
            let companion_pxd = has_companion_pxd.then(|| orig_path.with_extension("pxd"));
            if !source.contains("include")
                && companion_pxd.as_ref().is_none_or(|companion| {
                    !source_reader
                        .read(companion)
                        .is_ok_and(|contents| contents.contains("include"))
                })
            {
                let files = companion_pxd.into_iter().collect::<Vec<_>>();
                let forward_files = if orig_path == key {
                    files.clone()
                } else {
                    files.iter().map(|file| rebase(file)).collect()
                };
                resolved_dependencies.insert(orig_path.clone(), files);
                forward_dependencies.insert(key.clone(), forward_files);
                continue;
            }
            let parsed = parse_unchecked(
                source,
                ParseOptions::from(*source_type)
                    .with_target_version(ruff_python_ast::PythonVersion::default()),
            );
            let Some(module) = parsed.syntax().as_module() else {
                continue;
            };
            let resolved = resolve(
                orig_path,
                *source_type,
                &module.body,
                ruff_python_ast::PythonVersion::default(),
                &source_reader,
            );
            let mut files = resolved.files;
            files.sort_unstable();
            files.dedup();
            let forward_files = if orig_path == key {
                files.clone()
            } else {
                let mut forward_files = files.iter().map(|file| rebase(file)).collect::<Vec<_>>();
                forward_files.sort_unstable();
                forward_files.dedup();
                forward_files
            };
            if !resolved.include_files.is_empty() {
                let mut context_names = resolved.names;
                let context_unresolved = resolved.unresolved;
                let context_wildcard_imports = resolved.wildcard_imports
                    | collect_declared_names(&module.body, &mut context_names);
                context_names.sort_unstable();
                context_names.dedup();
                for child in &resolved.include_files {
                    let child = rebase(child);
                    names
                        .entry(child.clone())
                        .or_default()
                        .extend(context_names.iter().cloned());
                    if context_unresolved {
                        unresolved.insert(child.clone());
                    }
                    if context_wildcard_imports {
                        wildcard_imports.insert(child.clone());
                    }
                    dependencies.entry(child).or_default().extend(
                        forward_files
                            .iter()
                            .cloned()
                            .chain(std::iter::once(key.clone())),
                    );
                }
            }
            resolved_dependencies.insert(orig_path.clone(), files);
            forward_dependencies.insert(key.clone(), forward_files);
        }
        for values in names.values_mut() {
            values.sort_unstable();
            values.dedup();
        }
        for values in dependencies.values_mut() {
            values.sort_unstable();
            values.dedup();
        }
        Self {
            names,
            unresolved,
            wildcard_imports,
            dependencies,
            forward_dependencies,
            resolved_dependencies,
        }
    }

    pub fn includer_names(&self, path: &Path) -> Vec<Name> {
        self.names
            .get(&visit_key(path))
            .cloned()
            .unwrap_or_default()
    }

    pub fn includer_dependencies(&self, path: &Path) -> Vec<PathBuf> {
        self.dependencies
            .get(&visit_key(path))
            .cloned()
            .unwrap_or_default()
    }

    /// Companion and transitive include paths read for this root, using the supplied sources.
    ///
    /// Includes missing candidates so creating a companion can invalidate the root. Unlike
    /// [`Self::includer_dependencies`], this does not merge contexts from other includers.
    pub fn forward_dependencies(&self, path: &Path) -> &[PathBuf] {
        self.forward_dependencies
            .get(&visit_key(path))
            .map_or(&[], Vec::as_slice)
    }

    /// The [`dependencies`] of the root `path`, if this map resolved it under that spelling.
    ///
    /// Each root is resolved under the path it was supplied with, because an `include` is resolved
    /// against the including file's directory and a symlinked directory can have different
    /// companions from its target. The file set does not depend on the target version: the parser
    /// reports syntax that the version doesn't support without changing the tree.
    ///
    /// Returns `None` for a path that was not a readable Cython root when this map was built.
    pub fn resolved_dependencies(&self, path: &Path) -> Option<&[PathBuf]> {
        self.resolved_dependencies.get(path).map(Vec::as_slice)
    }

    pub fn includer_unresolved(&self, path: &Path) -> bool {
        self.unresolved.contains(&visit_key(path))
    }

    pub fn includer_wildcard_imports(&self, path: &Path) -> bool {
        self.wildcard_imports.contains(&visit_key(path))
    }
}

struct MapCompanionSource<'a> {
    sources: &'a BTreeMap<PathBuf, (PathBuf, String, PySourceType)>,
}

impl CompanionSource for MapCompanionSource<'_> {
    fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
        self.sources
            .get(&visit_key(path))
            .map(|(_, source, _)| Cow::Borrowed(source.as_str()))
            .map(Ok)
            .unwrap_or_else(|| DISK_COMPANION_SOURCE.read(path))
    }
}

pub struct ContextualCompanionSource<'a> {
    source: &'a dyn CompanionSource,
    includers: &'a CythonIncluderMap,
}

impl<'a> ContextualCompanionSource<'a> {
    pub fn new(source: &'a dyn CompanionSource, includers: &'a CythonIncluderMap) -> Self {
        Self { source, includers }
    }
}

impl CompanionSource for ContextualCompanionSource<'_> {
    fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
        self.source.read(path)
    }

    fn includer_names(&self, path: &Path) -> Vec<Name> {
        self.includers.includer_names(path)
    }

    fn includer_unresolved(&self, path: &Path) -> bool {
        self.includers.includer_unresolved(path)
    }

    fn includer_wildcard_imports(&self, path: &Path) -> bool {
        self.includers.includer_wildcard_imports(path)
    }

    fn includer_dependencies(&self, path: &Path) -> Vec<PathBuf> {
        self.includers.includer_dependencies(path)
    }

    fn resolved_dependencies(&self, path: &Path) -> Option<Vec<PathBuf>> {
        self.includers
            .resolved_dependencies(path)
            .map(<[_]>::to_vec)
    }
}

fn cython_source_type(path: &Path) -> Option<PySourceType> {
    PySourceType::try_from_extension(
        path.extension()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or_default(),
    )
    .filter(|source_type| source_type.is_cython())
}

/// The names a Cython source gets from its companion `.pxd` and its `include`d files.
#[derive(Debug, Default)]
pub(crate) struct CythonCompanionNames {
    names: Vec<Name>,
    references: Vec<Name>,
    is_included: bool,
    vtable_override_classes: Vec<Name>,
    include_files: Vec<PathBuf>,
    wildcard_imports: bool,
    /// Set when a companion file Cython would read cannot be read or parsed.
    ///
    /// Any unresolved reference might be one of those names, so undefined-name reporting has to be
    /// switched off for the file that uses them.
    unresolved: bool,
    /// Every file the names were looked for in, including ones that do not exist, since creating
    /// one of them would change the result.
    files: Vec<PathBuf>,
}

impl CythonCompanionNames {
    /// Borrow this as the view the semantic model consumes.
    pub(crate) fn as_companions(&self) -> CythonCompanions<'_> {
        CythonCompanions {
            names: &self.names,
            references: &self.references,
            is_included: self.is_included,
            vtable_override_classes: &self.vtable_override_classes,
            wildcard_imports: self.wildcard_imports,
            unresolved: self.unresolved,
        }
    }
}

/// Collect the names `path` gets from files other than itself.
///
/// `suite` is the already-parsed body of `path`; it is where the `include` statements to follow
/// come from. For a non-Cython source this returns immediately, without a single filesystem
/// operation.
pub(crate) fn resolve(
    path: &Path,
    source_type: PySourceType,
    suite: &[Stmt],
    target_version: ruff_python_ast::PythonVersion,
    source: &dyn CompanionSource,
) -> CythonCompanionNames {
    let mut resolved = CythonCompanionNames::default();
    if !source_type.is_cython() {
        return resolved;
    }
    resolved.names.extend(source.includer_names(path));
    resolved.is_included = !source.includer_dependencies(path).is_empty();
    resolved.unresolved |= source.includer_unresolved(path);
    resolved.wildcard_imports |= source.includer_wildcard_imports(path);

    let mut queue = Vec::new();
    let mut visited = Vec::new();
    visited.push(visit_key(path));

    // Cython's `Context.find_module` is called for the module's own name with `need_pxd=0`, so a
    // missing companion is not an error and is in fact the common case; see `parse_stage_factory`
    // in `Cython/Compiler/Pipeline.py`. Only a `.pyx` or a pure Python mode `.py` has one: a `.pxd`
    // *is* the companion, and a `.pxi` is pasted into whatever includes it.
    if matches!(source_type, PySourceType::Cython | PySourceType::CythonPure) {
        let companion = path.with_extension("pxd");
        queue.push((companion.clone(), CompanionKind::Declarations));
        resolved.files.push(companion);
    }

    collect_includes(path, suite, &mut queue, &mut resolved);

    let mut declaration_references = Vec::new();
    let mut declaration_cimports = Vec::new();
    while let Some((companion, kind)) = queue.pop() {
        let key = visit_key(&companion);
        if visited.contains(&key) {
            continue;
        }
        if visited.len() >= MAX_COMPANION_FILES {
            resolved.unresolved = true;
            break;
        }
        visited.push(key);

        let contents = match source.read(&companion) {
            Ok(contents) => contents,
            Err(error) => {
                if kind != CompanionKind::Declarations || error.kind() != io::ErrorKind::NotFound {
                    resolved.unresolved = true;
                }
                continue;
            }
        };
        let source_type = PySourceType::try_from_extension(
            companion
                .extension()
                .and_then(std::ffi::OsStr::to_str)
                .unwrap_or_default(),
        )
        .unwrap_or(PySourceType::CythonDefinition);
        let options = ParseOptions::from(source_type).with_target_version(target_version);
        let Some(parsed) = parse_unchecked(&contents, options).try_into_module() else {
            resolved.unresolved = true;
            continue;
        };
        if !parsed.errors().is_empty() {
            // The names recovered from the partial tree are still worth keeping, but the ones in
            // the part that failed to parse are lost, so the file as a whole is unresolved.
            resolved.unresolved = true;
        }

        resolved.wildcard_imports |= collect_declared_names(parsed.suite(), &mut resolved.names);
        if companion
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pxd"))
        {
            collect_vtable_override_classes(parsed.suite(), &mut resolved.vtable_override_classes);
        }
        if kind.is_declarations() {
            collect_cimported_names(parsed.suite(), &mut declaration_cimports);
            collect_references(parsed.suite(), kind, &mut declaration_references);
        } else {
            collect_references(parsed.suite(), kind, &mut resolved.references);
        }
        let first_include = queue.len();
        collect_includes(&companion, parsed.suite(), &mut queue, &mut resolved);
        if kind.is_declarations() {
            // A file the `.pxd` includes is pasted into the `.pxd`, not into the `.pyx`.
            for (_, include_kind) in &mut queue[first_include..] {
                *include_kind = CompanionKind::DeclarationsInclude;
            }
        }
    }

    // A name the `.pxd` (or a file it includes) `cimport`s resolves to that `cimport`, not to a
    // binding of the `.pyx`.
    resolved.references.extend(
        declaration_references
            .into_iter()
            .filter(|name| !declaration_cimports.contains(name)),
    );

    resolved.names.sort_unstable();
    resolved.names.dedup();
    resolved.names.shrink_to_fit();
    resolved.references.sort_unstable();
    resolved.references.dedup();
    resolved.references.shrink_to_fit();
    resolved.vtable_override_classes.sort_unstable();
    resolved.vtable_override_classes.dedup();
    resolved.vtable_override_classes.shrink_to_fit();
    resolved.include_files.sort_unstable();
    resolved.include_files.dedup();
    resolved.include_files.shrink_to_fit();
    resolved
}

/// Returns every file other than `path` whose contents can change the lint result for `path`: the
/// companion `.pxd` of a `.pyx`, whether or not it exists, and every file it `include`s,
/// transitively. Empty for a non-Cython source.
pub fn dependencies(
    path: &Path,
    source_type: PySourceType,
    source: &str,
    target_version: ruff_python_ast::PythonVersion,
) -> Vec<PathBuf> {
    if !source_type.is_cython() {
        return Vec::new();
    }
    let has_companion_pxd = matches!(source_type, PySourceType::Cython | PySourceType::CythonPure);
    let companion_pxd = has_companion_pxd.then(|| path.with_extension("pxd"));
    if !source.contains("include")
        && companion_pxd.as_ref().is_none_or(|companion| {
            !DISK_COMPANION_SOURCE
                .read(companion)
                .is_ok_and(|contents| contents.contains("include"))
        })
    {
        return companion_pxd.into_iter().collect();
    }

    let options = ParseOptions::from(source_type).with_target_version(target_version);
    let parsed = parse_unchecked(source, options);
    let Some(module) = parsed.syntax().as_module() else {
        return Vec::new();
    };

    let mut files = resolve(
        path,
        source_type,
        &module.body,
        target_version,
        &DISK_COMPANION_SOURCE,
    )
    .files;
    files.sort_unstable();
    files.dedup();
    files
}

/// The identity of a file, for deciding whether it has already been read.
///
/// Canonicalizing collapses `./x.pxi` and `x.pxi`, and resolves the symlink loop that would
/// otherwise let two files include each other under endlessly different spellings. An open,
/// unsaved companion may not exist on disk yet, so its path is used directly if canonicalization
/// fails.
fn visit_key(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| {
        if let Some(file_name) = path.file_name()
            && let Some(parent) = path.parent().and_then(|parent| parent.canonicalize().ok())
        {
            parent.join(file_name)
        } else {
            path.to_path_buf()
        }
    })
}

/// Queue every file `include`d by `suite`, resolving each against the directory of `source`.
///
/// `search_include_directories` in `Cython/Compiler/Main.py` puts
/// `os.path.dirname(source_file_path)` in front of the include directories when `include=True`,
/// and disables the package-directory search, so an `include` is a plain path relative to the
/// including file. Ruff has no equivalent of Cython's `-I`, so the including file's directory
/// is the only place to look.
///
/// Unlike a missing companion `.pxd`, a missing include is an error in Cython
/// (`Context.find_include_file` reports `'%s' not found`), so it marks the resolution unresolved.
fn collect_includes(
    source: &Path,
    suite: &[Stmt],
    queue: &mut Vec<(PathBuf, CompanionKind)>,
    resolved: &mut CythonCompanionNames,
) {
    let mut collector = IncludeCollector {
        directory: source.parent(),
        queue,
        resolved,
    };
    collector.visit_body(suite);
}

/// The way Cython reads a file other than the source itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CompanionKind {
    /// The companion `.pxd` of a `.pyx`, whose declarations Cython merges into the module.
    ///
    /// Cython looks it up with `need_pxd=0`, so a missing one is not an error.
    Declarations,
    /// A file named by an `include` statement, which Cython pastes into the including file.
    ///
    /// `Context.find_include_file` reports a missing one as an error.
    Include,
    /// A file included by the companion `.pxd`, directly or through other includes.
    ///
    /// It is required like any other include, but its text ends up in the `.pxd` rather than in
    /// the source being linted.
    DeclarationsInclude,
}

impl CompanionKind {
    /// Whether the file's text is part of the companion `.pxd` of the source being linted.
    fn is_declarations(self) -> bool {
        matches!(
            self,
            CompanionKind::Declarations | CompanionKind::DeclarationsInclude
        )
    }
}

struct ReferenceCollector<'a> {
    references: &'a mut Vec<Name>,
    /// Whether the text belongs to the companion `.pxd` rather than to the source being linted.
    declarations: bool,
    /// The names bound by each enclosing function, lambda or comprehension, innermost last.
    ///
    /// Only tracked for declarations: a load of one of these names reads the local, not a
    /// module binding of the `.pyx`.
    local_scopes: Vec<Vec<Name>>,
}

impl ReferenceCollector<'_> {
    fn is_local(&self, name: &str) -> bool {
        self.local_scopes
            .iter()
            .any(|scope| scope.iter().any(|local| local == name))
    }

    fn visit_function_body(&mut self, mut locals: Vec<Name>, body: &[Stmt]) {
        collect_declared_names(body, &mut locals);
        let mut globals = Vec::new();
        collect_global_names(body, &mut globals);
        locals.retain(|local| !globals.contains(local));
        self.local_scopes.push(locals);
        self.visit_body(body);
        self.local_scopes.pop();
    }

    fn visit_comprehension_scope(
        &mut self,
        generators: &[ast::Comprehension],
        elt: &Expr,
        key: Option<&Expr>,
    ) {
        let Some((first, rest)) = generators.split_first() else {
            return;
        };
        // In `[x for x in x]`, the iterable reads the enclosing scope's `x`.
        self.visit_expr(&first.iter);
        let mut locals = Vec::new();
        for generator in generators {
            push_target_names(&generator.target, &mut locals);
        }
        self.local_scopes.push(locals);
        self.visit_expr(&first.target);
        for condition in &first.ifs {
            self.visit_expr(condition);
        }
        for generator in rest {
            self.visit_comprehension(generator);
        }
        if let Some(key) = key {
            self.visit_expr(key);
        }
        self.visit_expr(elt);
        self.local_scopes.pop();
    }
}

impl Visitor<'_> for ReferenceCollector<'_> {
    fn visit_stmt(&mut self, stmt: &Stmt) {
        // An augmented assignment reads its target even though its context is Store.
        if let Stmt::AugAssign(assign) = stmt
            && let Expr::Name(name) = assign.target.as_ref()
            && !self.is_local(&name.id)
        {
            self.references.push(name.id.clone());
        }
        if !self.declarations {
            visitor::walk_stmt(self, stmt);
            return;
        }
        match stmt {
            Stmt::FunctionDef(function) => {
                for decorator in &function.decorator_list {
                    self.visit_decorator(decorator);
                }
                if let Some(type_params) = &function.type_params {
                    self.visit_type_params(type_params);
                }
                self.visit_parameters(&function.parameters);
                if let Some(returns) = &function.returns {
                    self.visit_annotation(returns);
                }
                let parameters = function
                    .parameters
                    .iter()
                    .map(|parameter| Name::new(parameter.name().as_str()))
                    .collect();
                self.visit_function_body(parameters, &function.body);
            }
            Stmt::CFunctionDef(function) => {
                for decorator in &function.payload.decorator_list {
                    self.visit_decorator(decorator);
                }
                if let Some(return_type) = &function.payload.return_type {
                    self.visit_c_type(return_type);
                }
                self.visit_c_declarator(&function.payload.declarator);
                let parameters = function
                    .payload
                    .declarator
                    .parameters()
                    .unwrap_or_default()
                    .iter()
                    .filter_map(ast::CParameter::name)
                    .map(|name| Name::new(name.as_str()))
                    .collect();
                self.visit_function_body(parameters, &function.body);
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Name(name)
                if matches!(name.ctx, ast::ExprContext::Load | ast::ExprContext::Del) =>
            {
                if !self.is_local(name.id.as_str()) {
                    self.references.push(name.id.clone());
                }
            }
            Expr::Lambda(lambda) if self.declarations => {
                let mut locals = Vec::new();
                if let Some(parameters) = &lambda.parameters {
                    self.visit_parameters(parameters);
                    locals.extend(
                        parameters
                            .iter()
                            .map(|parameter| Name::new(parameter.name().as_str())),
                    );
                }
                self.local_scopes.push(locals);
                self.visit_expr(&lambda.body);
                self.local_scopes.pop();
                return;
            }
            Expr::ListComp(ast::ExprListComp {
                generators, elt, ..
            })
            | Expr::SetComp(ast::ExprSetComp {
                generators, elt, ..
            })
            | Expr::Generator(ast::ExprGenerator {
                generators, elt, ..
            }) if self.declarations => {
                self.visit_comprehension_scope(generators, elt, None);
                return;
            }
            Expr::DictComp(ast::ExprDictComp {
                generators,
                key,
                value,
                ..
            }) if self.declarations => {
                self.visit_comprehension_scope(generators, value, key.as_deref());
                return;
            }
            _ => {}
        }
        visitor::walk_expr(self, expr);
    }

    fn visit_c_type(&mut self, c_type: &CType) {
        if !self.declarations
            && let CType::Name(type_name) = c_type
            && let Some(name) = type_name.path.first().or(type_name.name.as_ref())
            && !is_cython_builtin(name.as_str())
        {
            self.references.push(Name::new(name.as_str()));
        }
        visitor::walk_c_type(self, c_type);
    }
}

/// Collect the names `suite` reads that may be bindings of the source that uses the companion.
///
/// Any companion that was read contributes, whether or not Cython requires it to exist: inline
/// function bodies in a companion `.pxd` are compiled into the `.pyx` module and look up its
/// globals at run time, so they can be the only use of an import in the `.pyx`.
///
/// For text that belongs to the companion `.pxd`, including the files it includes, C type names
/// are skipped. Cython analyses the `.pxd` before the `.pyx`, so a type there resolves to the
/// `.pxd`'s own `cimport`s and declarations and never to a binding of the `.pyx`. Counting them
/// would hide a genuinely unused `import numpy as np` in a `.pyx` whose `.pxd` declares
/// `cdef np.ndarray values`. Loads of parameters and other function locals are skipped for the
/// same reason; the caller removes names the `.pxd` `cimport`s. A file included by the source
/// being linted is pasted into that source, so a type it names can refer to anything that
/// source declares.
fn collect_references(suite: &[Stmt], kind: CompanionKind, references: &mut Vec<Name>) {
    let mut collector = ReferenceCollector {
        references,
        declarations: kind.is_declarations(),
        local_scopes: Vec::new(),
    };
    collector.visit_body(suite);
}

/// Collect the names that `global` statements in a function body declare, without descending
/// into nested scopes.
fn collect_global_names(body: &[Stmt], names: &mut Vec<Name>) {
    struct GlobalCollector<'a> {
        names: &'a mut Vec<Name>,
    }

    impl Visitor<'_> for GlobalCollector<'_> {
        fn visit_stmt(&mut self, stmt: &Stmt) {
            match stmt {
                Stmt::Global(ast::StmtGlobal { names, .. }) => {
                    self.names
                        .extend(names.iter().map(|name| Name::new(name.as_str())));
                }
                Stmt::FunctionDef(_)
                | Stmt::CFunctionDef(_)
                | Stmt::ClassDef(_)
                | Stmt::CClassDef(_) => {}
                _ => visitor::walk_stmt(self, stmt),
            }
        }

        fn visit_expr(&mut self, _: &Expr) {}
    }

    GlobalCollector { names }.visit_body(body);
}

/// Collect every name that a `cimport` anywhere in `suite` binds.
fn collect_cimported_names(suite: &[Stmt], names: &mut Vec<Name>) {
    struct CImportCollector<'a> {
        names: &'a mut Vec<Name>,
    }

    impl Visitor<'_> for CImportCollector<'_> {
        fn visit_stmt(&mut self, stmt: &Stmt) {
            if matches!(stmt, Stmt::CImport(_) | Stmt::CImportFrom(_)) {
                collect_declared_names_in_scope(std::slice::from_ref(stmt), self.names);
            }
            visitor::walk_stmt(self, stmt);
        }
    }

    CImportCollector { names }.visit_body(suite);
}

struct VtableClassCollector<'a> {
    classes: &'a mut Vec<Name>,
}

impl Visitor<'_> for VtableClassCollector<'_> {
    fn visit_stmt(&mut self, stmt: &Stmt) {
        if let Stmt::CClassDef(class_def) = stmt
            && !class_def.payload.bases.is_empty()
        {
            let name = class_def
                .payload
                .as_name
                .as_ref()
                .unwrap_or(&class_def.payload.name);
            self.classes.push(Name::new(name.as_str()));
        }
        visitor::walk_stmt(self, stmt);
    }
}

fn collect_vtable_override_classes(suite: &[Stmt], classes: &mut Vec<Name>) {
    let mut collector = VtableClassCollector { classes };
    collector.visit_body(suite);
}

struct IncludeCollector<'a> {
    directory: Option<&'a Path>,
    queue: &'a mut Vec<(PathBuf, CompanionKind)>,
    resolved: &'a mut CythonCompanionNames,
}

impl Visitor<'_> for IncludeCollector<'_> {
    fn visit_stmt(&mut self, stmt: &Stmt) {
        // An `include` is a statement like any other, so it can sit inside an `IF` block, a
        // function body or a `cdef class` body. Walking the whole tree finds all of them.
        if let Stmt::CInclude(ast::StmtCInclude { path, .. }) = stmt {
            match self.directory {
                Some(directory) => {
                    let included = directory.join(path.to_str().as_ref());
                    self.resolved.include_files.push(included.clone());
                    self.resolved.files.push(included.clone());
                    self.queue.push((included, CompanionKind::Include));
                }
                None => self.resolved.unresolved = true,
            }
        }
        visitor::walk_stmt(self, stmt);
    }
}

/// Add every name `suite` declares at its own level to `names` and report wildcard imports.
///
/// "Its own level" means the module scope of a companion file. Bodies that Cython gives their own
/// scope (functions, classes, `cdef class`, `struct`, `cppclass` and scoped enums) are skipped,
/// because their contents are reached through the enclosing name. Bodies without a scope (`cdef:`
/// blocks, `cdef extern from` blocks, unscoped `cdef enum`s and Python compound statements) are
/// descended into, because their contents land in the enclosing scope. The table at the top of
/// [`crate::checkers::ast::cython`] lists which is which.
fn collect_declared_names(suite: &[Stmt], names: &mut Vec<Name>) -> bool {
    let wildcard_imports = collect_scope_bindings(suite, names);
    collect_declared_names_in_scope(suite, names);
    wildcard_imports
}

struct ScopeBindingCollector<'a> {
    names: &'a mut Vec<Name>,
    wildcard_imports: bool,
}

impl Visitor<'_> for ScopeBindingCollector<'_> {
    fn visit_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Named(named) => {
                push_target_names(&named.target, self.names);
            }
            Expr::Lambda(lambda) => {
                if let Some(parameters) = &lambda.parameters {
                    self.visit_parameters(parameters);
                }
                return;
            }
            _ => {}
        }
        visitor::walk_expr(self, expr);
    }

    fn visit_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::ImportFrom(ast::StmtImportFrom { names, .. })
                if names.iter().any(|alias| alias.name.as_str() == "*") =>
            {
                self.wildcard_imports = true;
                visitor::walk_stmt(self, stmt);
            }
            Stmt::CImportFrom(ast::StmtCImportFrom { names, .. })
                if names.iter().any(|alias| alias.name.as_str() == "*") =>
            {
                self.wildcard_imports = true;
                visitor::walk_stmt(self, stmt);
            }
            Stmt::FunctionDef(function) => {
                for decorator in &function.decorator_list {
                    self.visit_decorator(decorator);
                }
                self.visit_parameters(&function.parameters);
                if let Some(returns) = &function.returns {
                    self.visit_annotation(returns);
                }
            }
            Stmt::ClassDef(class) => {
                for decorator in &class.decorator_list {
                    self.visit_decorator(decorator);
                }
                if let Some(arguments) = &class.arguments {
                    self.visit_arguments(arguments);
                }
            }
            Stmt::CFunctionDef(function) => {
                for decorator in &function.payload.decorator_list {
                    self.visit_decorator(decorator);
                }
                if let Some(return_type) = &function.payload.return_type {
                    self.visit_c_type(return_type);
                }
                self.visit_c_declarator(&function.payload.declarator);
            }
            Stmt::CClassDef(class) => {
                for decorator in &class.payload.decorator_list {
                    self.visit_decorator(decorator);
                }
                for base in &class.payload.bases {
                    if let Some(base_type) = &base.base_type {
                        self.visit_c_type(base_type);
                    }
                    self.visit_c_declarator(&base.declarator);
                }
            }
            Stmt::CStruct(_) | Stmt::CppClass(_) | Stmt::CProperty(_) => {}
            _ => visitor::walk_stmt(self, stmt),
        }
    }
}

fn collect_scope_bindings(suite: &[Stmt], names: &mut Vec<Name>) -> bool {
    let mut collector = ScopeBindingCollector {
        names,
        wildcard_imports: false,
    };
    collector.visit_body(suite);
    collector.wildcard_imports
}

fn collect_declared_names_in_scope(suite: &[Stmt], names: &mut Vec<Name>) {
    for stmt in suite {
        match stmt {
            // Cython declarations.
            Stmt::CImport(ast::StmtCImport { names: aliases, .. }) => {
                for alias in aliases {
                    match &alias.asname {
                        Some(asname) => names.push(Name::new(asname.as_str())),
                        None => {
                            if let Some(module) = alias.name.split('.').next() {
                                names.push(Name::new(module));
                            }
                        }
                    }
                }
            }
            Stmt::CImportFrom(ast::StmtCImportFrom { names: aliases, .. }) => {
                for alias in aliases {
                    if alias.name.as_str() == "*" {
                        // A star cimport brings in names this file cannot enumerate.
                        continue;
                    }
                    let name = alias.asname.as_ref().unwrap_or(&alias.name);
                    names.push(Name::new(name.as_str()));
                }
            }
            Stmt::CDecl(ast::StmtCDecl { payload, .. }) => {
                for declarator in &payload.declarators {
                    push_declarator_name(declarator, names);
                }
            }
            Stmt::CFunctionDef(ast::StmtCFunctionDef { payload, .. }) => {
                push_declarator_name(&payload.declarator, names);
            }
            Stmt::CTypedef(ast::StmtCTypedef { declarators, .. }) => {
                for declarator in declarators {
                    push_declarator_name(declarator, names);
                }
            }
            Stmt::CStruct(ast::StmtCStruct { payload, .. }) => {
                names.push(Name::new(payload.name.as_str()));
            }
            Stmt::CEnum(ast::StmtCEnum { payload, .. }) => {
                if let Some(name) = &payload.name {
                    names.push(Name::new(name.as_str()));
                }
                if payload.scoped_kind == CEnumScope::Unscoped {
                    for item in &payload.items {
                        names.push(Name::new(item.name.as_str()));
                    }
                }
            }
            Stmt::CFused(ast::StmtCFused { name, .. }) => {
                names.push(Name::new(name.as_str()));
            }
            Stmt::CppClass(ast::StmtCppClass { payload, .. }) => {
                names.push(Name::new(payload.name.as_str()));
            }
            Stmt::CClassDef(ast::StmtCClassDef { payload, .. }) => {
                let name = payload.as_name.as_ref().unwrap_or(&payload.name);
                names.push(Name::new(name.as_str()));
            }
            Stmt::CProperty(ast::StmtCProperty { name, .. }) => {
                names.push(Name::new(name.as_str()));
            }
            Stmt::CompileTimeDef(ast::StmtCompileTimeDef { name, .. }) => {
                names.push(Name::new(name.as_str()));
            }
            Stmt::CForFrom(ast::StmtCForFrom {
                payload,
                body,
                orelse,
                ..
            }) => {
                push_target_names(&payload.target, names);
                collect_declared_names_in_scope(body, names);
                collect_declared_names_in_scope(orelse, names);
            }
            Stmt::CWithTemplate(ast::StmtCWithTemplate {
                templates, body, ..
            }) => {
                for template in templates {
                    names.push(Name::new(template.as_str()));
                }
                collect_declared_names_in_scope(body, names);
            }
            Stmt::CDefBlock(ast::StmtCDefBlock { body, .. })
            | Stmt::CExtern(ast::StmtCExtern { body, .. }) => {
                collect_declared_names_in_scope(body, names);
            }
            Stmt::CompileTimeIf(ast::StmtCompileTimeIf {
                body,
                elif_else_clauses,
                ..
            }) => {
                // Which branch Cython keeps depends on `DEF` values this crate does not evaluate,
                // so every branch contributes. Over-approximating here can only hide a
                // diagnostic.
                collect_declared_names_in_scope(body, names);
                for clause in elif_else_clauses {
                    collect_declared_names_in_scope(&clause.body, names);
                }
            }

            // Python statements that bind a name.
            Stmt::Import(ast::StmtImport { names: aliases, .. }) => {
                for alias in aliases {
                    match &alias.asname {
                        Some(asname) => names.push(Name::new(asname.as_str())),
                        None => {
                            if let Some(module) = alias.name.split('.').next() {
                                names.push(Name::new(module));
                            }
                        }
                    }
                }
            }
            Stmt::ImportFrom(ast::StmtImportFrom { names: aliases, .. }) => {
                for alias in aliases {
                    if alias.name.as_str() == "*" {
                        continue;
                    }
                    let name = alias.asname.as_ref().unwrap_or(&alias.name);
                    names.push(Name::new(name.as_str()));
                }
            }
            Stmt::FunctionDef(ast::StmtFunctionDef { name, .. })
            | Stmt::ClassDef(ast::StmtClassDef { name, .. }) => {
                names.push(Name::new(name.as_str()));
            }
            Stmt::TypeAlias(ast::StmtTypeAlias { name, .. }) => {
                push_target_names(name, names);
            }
            Stmt::Assign(ast::StmtAssign { targets, .. }) => {
                for target in targets {
                    push_target_names(target, names);
                }
            }
            Stmt::AnnAssign(ast::StmtAnnAssign { target, .. })
            | Stmt::AugAssign(ast::StmtAugAssign { target, .. }) => {
                push_target_names(target, names);
            }
            Stmt::For(ast::StmtFor {
                target,
                body,
                orelse,
                ..
            }) => {
                push_target_names(target, names);
                collect_declared_names_in_scope(body, names);
                collect_declared_names_in_scope(orelse, names);
            }
            Stmt::While(ast::StmtWhile { body, orelse, .. }) => {
                collect_declared_names_in_scope(body, names);
                collect_declared_names_in_scope(orelse, names);
            }
            Stmt::If(ast::StmtIf {
                body,
                elif_else_clauses,
                ..
            }) => {
                collect_declared_names_in_scope(body, names);
                for clause in elif_else_clauses {
                    collect_declared_names_in_scope(&clause.body, names);
                }
            }
            Stmt::With(ast::StmtWith { items, body, .. }) => {
                for item in items {
                    if let Some(optional_vars) = &item.optional_vars {
                        push_target_names(optional_vars, names);
                    }
                }
                collect_declared_names_in_scope(body, names);
            }
            Stmt::Try(ast::StmtTry {
                body,
                handlers,
                orelse,
                finalbody,
                ..
            }) => {
                collect_declared_names_in_scope(body, names);
                for handler in handlers {
                    if let Some(name) = &handler.name {
                        names.push(Name::new(name.as_str()));
                    }
                    collect_declared_names_in_scope(&handler.body, names);
                }
                collect_declared_names_in_scope(orelse, names);
                collect_declared_names_in_scope(finalbody, names);
            }
            Stmt::Match(ast::StmtMatch { cases, .. }) => {
                for case in cases {
                    collect_declared_names_in_scope(&case.body, names);
                }
            }

            Stmt::Return(_)
            | Stmt::Delete(_)
            | Stmt::Raise(_)
            | Stmt::Assert(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Expr(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_)
            | Stmt::CInclude(_)
            | Stmt::COpaque(_) => {}
        }
    }
}

fn push_declarator_name(declarator: &CDeclarator, names: &mut Vec<Name>) {
    if let Some(name) = declarator.name() {
        names.push(Name::new(name.as_str()));
    }
}

/// Add the names an assignment target binds.
///
/// Attribute and subscript targets bind nothing; a starred or nested target binds whatever it
/// contains.
fn push_target_names(target: &Expr, names: &mut Vec<Name>) {
    match target {
        Expr::Name(name) => names.push(name.id.clone()),
        Expr::Tuple(ast::ExprTuple { elts, .. }) | Expr::List(ast::ExprList { elts, .. }) => {
            for elt in elts {
                push_target_names(elt, names);
            }
        }
        Expr::Starred(ast::ExprStarred { value, .. }) => push_target_names(value, names),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::io;
    use std::path::{Path, PathBuf};

    use ruff_python_ast::{ModModule, PySourceType, PythonVersion};
    use ruff_python_parser::{ParseOptions, Parsed, parse_unchecked};
    use ruff_python_semantic::{CythonCompanions, Module, ModuleKind, ModuleSource, SemanticModel};

    use crate::linter::{ParseSource, lint_only};
    use crate::registry::Rule;
    use crate::settings::{LinterSettings, flags};
    use crate::source_kind::SourceKind;

    use super::{
        CompanionSource, ContextualCompanionSource, CythonCompanionNames, CythonIncluderMap,
        DISK_COMPANION_SOURCE, dependencies, resolve, visit_key,
    };

    struct OpenDocumentSource;

    impl CompanionSource for OpenDocumentSource {
        fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
            if path == fixture("lonely.pxd") {
                Ok(Cow::Borrowed("cdef int counter\n"))
            } else {
                std::fs::read_to_string(path).map(Cow::Owned)
            }
        }
    }

    fn fixture(name: &str) -> PathBuf {
        Path::new("resources/test/fixtures/cython/companion").join(name)
    }

    fn resolve_fixture(name: &str) -> CythonCompanionNames {
        let path = fixture(name);
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
        let source_type = PySourceType::try_from_extension(
            path.extension()
                .and_then(std::ffi::OsStr::to_str)
                .unwrap_or_default(),
        )
        .expect("fixture should have a Cython extension");
        let parsed: Parsed<ModModule> = parse_unchecked(&source, ParseOptions::from(source_type))
            .try_into_module()
            .expect("fixture should parse as a module");
        resolve(
            &path,
            source_type,
            parsed.suite(),
            PythonVersion::default(),
            &DISK_COMPANION_SOURCE,
        )
    }

    fn names(resolved: &CythonCompanionNames) -> Vec<&str> {
        resolved
            .names
            .iter()
            .map(ruff_python_ast::name::Name::as_str)
            .collect()
    }

    fn references(resolved: &CythonCompanionNames) -> Vec<&str> {
        resolved
            .references
            .iter()
            .map(ruff_python_ast::name::Name::as_str)
            .collect()
    }

    #[test]
    fn a_python_source_reads_nothing() {
        // The guarantee that a pure-Python lint run gains no filesystem access rests on this.
        let resolved = resolve(
            Path::new("whatever.py"),
            PySourceType::Python,
            &[],
            PythonVersion::default(),
            &DISK_COMPANION_SOURCE,
        );
        assert!(resolved.names.is_empty());
        assert!(!resolved.unresolved);
    }

    #[test]
    fn the_companion_pxd_contributes_every_kind_of_declaration() {
        let resolved = resolve_fixture("declared.pyx");
        assert_eq!(
            names(&resolved),
            [
                "Flavour", "SOUR", "SWEET", "counter", "printf", "scale", "ulong_t"
            ]
        );
        assert!(!resolved.unresolved);
    }

    #[test]
    fn a_pure_python_mode_source_reads_its_companion_pxd() {
        let resolved = resolve(
            &fixture("declared.py"),
            PySourceType::CythonPure,
            &[],
            PythonVersion::default(),
            &DISK_COMPANION_SOURCE,
        );
        assert_eq!(
            names(&resolved),
            [
                "Flavour", "SOUR", "SWEET", "counter", "printf", "scale", "ulong_t"
            ]
        );
        assert!(!resolved.unresolved);
    }

    #[test]
    fn a_pxd_is_not_its_own_companion() {
        // Only a `.pyx` or a pure Python mode `.py` has a companion; a `.pxd` is one.
        let resolved = resolve_fixture("declared.pxd");
        assert!(names(&resolved).is_empty());
        assert!(!resolved.unresolved);
    }

    #[test]
    fn an_absent_companion_is_not_a_failure() {
        let resolved = resolve_fixture("lonely.pyx");
        assert!(names(&resolved).is_empty());
        assert!(!resolved.unresolved);
    }

    #[test]
    fn companion_text_can_come_from_an_open_document() {
        let path = fixture("lonely.pyx");
        let source = std::fs::read_to_string(&path).expect("fixture should be readable");
        let parsed: Parsed<ModModule> =
            parse_unchecked(&source, ParseOptions::from(PySourceType::Cython))
                .try_into_module()
                .expect("fixture should parse as a module");
        let resolved = resolve(
            &path,
            PySourceType::Cython,
            parsed.suite(),
            PythonVersion::default(),
            &OpenDocumentSource,
        );

        assert_eq!(names(&resolved), ["counter"]);
        assert!(!resolved.unresolved);
    }

    #[test]
    fn open_companion_text_changes_undefined_name_diagnostics() {
        let path = fixture("lonely.pyx");
        let source = std::fs::read_to_string(&path).expect("fixture should be readable");
        let source_kind = SourceKind::Python {
            code: source,
            source_type: PySourceType::Cython,
        };
        let settings = LinterSettings::for_rules([Rule::UndefinedName]);

        let disk_result = lint_only(
            &path,
            None,
            &settings,
            flags::Noqa::Enabled,
            &source_kind,
            PySourceType::Cython,
            ParseSource::None,
            &DISK_COMPANION_SOURCE,
        );
        assert_eq!(disk_result.diagnostics.len(), 1);
        assert_eq!(
            disk_result.diagnostics[0]
                .secondary_code_or_id()
                .to_string(),
            "F821"
        );
        let open_result = lint_only(
            &path,
            None,
            &settings,
            flags::Noqa::Enabled,
            &source_kind,
            PySourceType::Cython,
            ParseSource::None,
            &OpenDocumentSource,
        );
        assert!(open_result.diagnostics.is_empty());
    }

    #[test]
    fn companion_names_do_not_authorize_builtin_rewrites() {
        struct Declarations(&'static str, &'static str);
        impl CompanionSource for Declarations {
            fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
                if path.file_name().is_some_and(|name| name == self.0) {
                    Ok(Cow::Borrowed(self.1))
                } else {
                    Err(io::Error::from(io::ErrorKind::NotFound))
                }
            }
        }

        for (setup, file, declarations, expression, expected) in [
            (
                "include \"helpers.pxi\"\n",
                "helpers.pxi",
                "def type(value):\n    return 'custom'\n",
                "type(1)",
                0,
            ),
            ("", "module.pxd", "cdef object type\n", "type(1)", 0),
            ("", "module.pxd", "from external cimport *\n", "type(1)", 0),
            ("include \"missing.pxi\"\n", "", "", "type(1)", 0),
            (
                "def type(value):\n    return 'local'\n",
                "",
                "",
                "type(1)",
                0,
            ),
            ("", "", "", "type(1)", 1),
            (
                "include \"helpers.pxi\"\n",
                "helpers.pxi",
                "def type(value):\n    return 'custom'\n",
                "builtins.type(1)",
                1,
            ),
        ] {
            // Importing builtins also exercises the qualified-name lookup path.
            for import in ["", "import builtins\n"] {
                if expression.starts_with("builtins.") && import.is_empty() {
                    continue;
                }
                let result = lint_only(
                    Path::new("module.pyx"),
                    None,
                    &LinterSettings::for_rule(Rule::TypeOfPrimitive),
                    flags::Noqa::Enabled,
                    &SourceKind::Python {
                        code: format!("{setup}{import}result = {expression}\n"),
                        source_type: PySourceType::Cython,
                    },
                    PySourceType::Cython,
                    ParseSource::None,
                    &Declarations(file, declarations),
                );
                assert!(!result.has_invalid_syntax());
                assert_eq!(
                    result.diagnostics.len(),
                    expected,
                    "{setup:?} {import:?} {declarations:?} {expression}"
                );
            }
        }
    }

    #[test]
    fn unenumerable_companions_withhold_fresh_name_fixes() {
        struct Declarations(&'static str, &'static str);
        impl CompanionSource for Declarations {
            fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
                if path.file_name().is_some_and(|name| name == self.0) {
                    Ok(Cow::Borrowed(self.1))
                } else {
                    Err(io::Error::from(io::ErrorKind::NotFound))
                }
            }
        }

        // An unreadable include or a wildcard `cimport` may declare any name, so the EM101 fix
        // cannot prove that a new `msg` variable is unused and must not be offered.
        for (setup, file, declarations, fixable) in [
            ("", "", "", true),
            ("include \"missing.pxi\"\n", "", "", false),
            ("", "module.pxd", "from external cimport *\n", false),
        ] {
            let result = lint_only(
                Path::new("module.pyx"),
                None,
                &LinterSettings::for_rule(Rule::StringLiteralInException),
                flags::Noqa::Enabled,
                &SourceKind::Python {
                    code: format!("{setup}def f():\n    raise ValueError(\"message\")\n"),
                    source_type: PySourceType::Cython,
                },
                PySourceType::Cython,
                ParseSource::None,
                &Declarations(file, declarations),
            );
            assert!(!result.has_invalid_syntax());
            let [diagnostic] = result.diagnostics.as_slice() else {
                panic!("expected one diagnostic for {setup:?} {declarations:?}");
            };
            assert_eq!(
                diagnostic.fix().is_some(),
                fixable,
                "{setup:?} {declarations:?}"
            );
        }
    }

    #[test]
    fn companion_names_have_no_builtin_identity_or_local_binding() {
        let path = Path::new("module.pyx");
        let parsed = parse_unchecked("type\n", ParseOptions::from(PySourceType::Cython));
        let module = parsed.syntax().as_module().expect("source should parse");
        let expression = &module.body[0].as_expr_stmt().expect("expression").value;
        let declared = [ruff_python_ast::name::Name::new("type")];
        for companions in [
            CythonCompanions {
                names: &declared,
                ..CythonCompanions::default()
            },
            CythonCompanions {
                unresolved: true,
                ..CythonCompanions::default()
            },
            CythonCompanions {
                wildcard_imports: true,
                ..CythonCompanions::default()
            },
        ] {
            let mut semantic = SemanticModel::new(
                &[],
                &[],
                PythonVersion::default(),
                PySourceType::Cython,
                path,
                Module {
                    kind: ModuleKind::Module,
                    name: Some("module"),
                    source: ModuleSource::File(path),
                    python_ast: &module.body,
                },
            );
            semantic.set_cython_companions(companions);
            assert!(semantic.lookup_symbol("type").is_bound());
            assert!(!semantic.has_builtin_binding("type"));
            assert!(!semantic.is_available("type"));
            assert!(semantic.resolve_builtin_symbol(expression).is_none());
            assert!(semantic.resolve_qualified_name(expression).is_none());
            assert!(semantic.lookup_binding("type").is_none());
            semantic.resolve_load(expression.as_name_expr().expect("name"));
            assert!(
                semantic
                    .resolve_name(expression.as_name_expr().expect("name"))
                    .is_none()
            );
            assert!(semantic.unresolved_references().next().is_none());
            assert!(semantic.bindings.is_empty());
        }
    }

    #[test]
    fn an_import_used_by_an_include_is_not_redefined_while_unused() {
        struct IncludedUse;
        impl CompanionSource for IncludedUse {
            fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
                if path.file_name().is_some_and(|name| name == "use.pxi") {
                    Ok(Cow::Borrowed("print(math.pi)\n"))
                } else {
                    Err(io::Error::from(io::ErrorKind::NotFound))
                }
            }
        }
        let result = lint_only(
            Path::new("module.pyx"),
            None,
            &LinterSettings::for_rule(Rule::RedefinedWhileUnused),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: "import math\ninclude \"use.pxi\"\nimport math\n".to_string(),
                source_type: PySourceType::Cython,
            },
            PySourceType::Cython,
            ParseSource::None,
            &IncludedUse,
        );
        assert!(!result.has_invalid_syntax());
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    }

    struct KnownIncluder;

    impl CompanionSource for KnownIncluder {
        fn read(&self, _: &Path) -> io::Result<Cow<'_, str>> {
            Err(io::Error::from(io::ErrorKind::NotFound))
        }

        fn includer_dependencies(&self, _: &Path) -> Vec<PathBuf> {
            vec![PathBuf::from("main.pyx")]
        }
    }

    #[test_case::test_case(Rule::UnusedVariable, "unused = 1", "F841")]
    #[test_case::test_case(Rule::UnusedAnnotation, "unused: int", "F842")]
    #[test_case::test_case(
        Rule::UnusedUnpackedVariable,
        "unused, used = values\nreturn used",
        "RUF059"
    )]
    #[test_case::test_case(Rule::UnusedImport, "import math", "F401")]
    #[test_case::test_case(
        Rule::RedefinedWhileUnused,
        "import math\nimport math\nreturn math.pi",
        "F811"
    )]
    #[test_case::test_case(Rule::UnusedPrivateTypeVar, "_T = typing.TypeVar('_T')", "PYI018")]
    #[test_case::test_case(
        Rule::UnusedPrivateProtocol,
        "class _Protocol(typing.Protocol):\n    pass",
        "PYI046"
    )]
    #[test_case::test_case(
        Rule::UnusedPrivateTypeAlias,
        "_Alias: typing.TypeAlias = int",
        "PYI047"
    )]
    #[test_case::test_case(
        Rule::UnusedPrivateTypedDict,
        "class _Dict(typing.TypedDict):\n    value: int",
        "PYI049"
    )]
    fn included_functions_retain_unused_binding_diagnostics(rule: Rule, body: &str, code: &str) {
        for (extension, source_type) in [
            ("pyx", PySourceType::Cython),
            ("pxi", PySourceType::CythonInclude),
        ] {
            for function in ["def", "cdef object", "cpdef object"] {
                let result = lint_only(
                    &PathBuf::from(format!("fragment.{extension}")),
                    None,
                    &LinterSettings::for_rule(rule),
                    flags::Noqa::Enabled,
                    &SourceKind::Python {
                        code: format!(
                            "import typing\n{function} f(values):\n    {}\n",
                            body.replace('\n', "\n    ")
                        ),
                        source_type,
                    },
                    source_type,
                    ParseSource::None,
                    &KnownIncluder,
                );
                assert!(!result.has_invalid_syntax());
                assert_eq!(
                    result
                        .diagnostics
                        .iter()
                        .map(|diagnostic| diagnostic.secondary_code_or_id().to_string())
                        .collect::<Vec<_>>(),
                    [code],
                    "{extension} {function} {body}"
                );
            }
        }
    }

    #[test_case::test_case(Rule::UnusedImport, "import math")]
    #[test_case::test_case(Rule::RedefinedWhileUnused, "import math\nimport math")]
    #[test_case::test_case(Rule::UnusedPrivateTypeVar, "_T = typing.TypeVar('_T')")]
    #[test_case::test_case(
        Rule::UnusedPrivateProtocol,
        "class _Protocol(typing.Protocol):\n    pass"
    )]
    #[test_case::test_case(Rule::UnusedPrivateTypeAlias, "_Alias: typing.TypeAlias = int")]
    #[test_case::test_case(
        Rule::UnusedPrivateTypedDict,
        "class _Dict(typing.TypedDict):\n    value: int"
    )]
    fn included_module_bindings_may_be_used_by_the_includer(rule: Rule, body: &str) {
        // Reverse context does not enumerate uses, so even a genuinely unused module binding
        // is conservatively preserved when the file has a known includer.
        let result = lint_only(
            Path::new("fragment.pyx"),
            None,
            &LinterSettings::for_rule(rule),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: format!("import typing\n{body}\n"),
                source_type: PySourceType::Cython,
            },
            PySourceType::Cython,
            ParseSource::None,
            &KnownIncluder,
        );
        assert!(!result.has_invalid_syntax());
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    }

    #[test]
    fn included_import_alias_fixes_are_limited_to_function_locals() {
        for (source, fix_available) in [
            ("import numpy\n", false),
            ("def f():\n    import numpy\n", true),
        ] {
            let result = lint_only(
                Path::new("fragment.pyx"),
                None,
                &LinterSettings::for_rule(Rule::UnconventionalImportAlias),
                flags::Noqa::Enabled,
                &SourceKind::Python {
                    code: source.to_string(),
                    source_type: PySourceType::Cython,
                },
                PySourceType::Cython,
                ParseSource::None,
                &KnownIncluder,
            );
            assert!(!result.has_invalid_syntax());
            assert_eq!(result.diagnostics.len(), 1, "{:?}", result.diagnostics);
            assert_eq!(
                result.diagnostics[0].fix().is_some(),
                fix_available,
                "{source}"
            );
        }
    }

    #[test]
    fn wildcard_import_uncertainty_preserves_f405_and_f811() {
        let source = "from libc.math cimport *\ndef shadow():\n    pass\ndef shadow():\n    pass\n";
        let result = lint_only(
            Path::new("wildcard_redefinitions.pyx"),
            None,
            &LinterSettings::for_rules([
                Rule::PossiblyUndefinedNameWithStarImport,
                Rule::RedefinedWhileUnused,
            ]),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: source.to_string(),
                source_type: PySourceType::Cython,
            },
            PySourceType::Cython,
            ParseSource::None,
            &DISK_COMPANION_SOURCE,
        );
        let codes = result
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.secondary_code_or_id().to_string())
            .collect::<Vec<_>>();
        assert!(codes.iter().any(|code| code == "F811"));

        let star_source = "from os import *\nprint(path)\n";
        let star_result = lint_only(
            Path::new("ordinary_star.pyx"),
            None,
            &LinterSettings::for_rules([Rule::PossiblyUndefinedNameWithStarImport]),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: star_source.to_string(),
                source_type: PySourceType::Cython,
            },
            PySourceType::Cython,
            ParseSource::None,
            &DISK_COMPANION_SOURCE,
        );
        assert!(
            star_result
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.secondary_code_or_id() == "F405")
        );
    }

    #[test]
    fn an_unreadable_companion_suppresses_f405() {
        struct Unreadable;
        impl CompanionSource for Unreadable {
            fn read(&self, _: &Path) -> io::Result<Cow<'_, str>> {
                Err(io::Error::from(io::ErrorKind::PermissionDenied))
            }
        }
        let result = lint_only(
            Path::new("unreadable.pyx"),
            None,
            &LinterSettings::for_rule(Rule::PossiblyUndefinedNameWithStarImport),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: "from os import *\nprint(counter)\n".to_string(),
                source_type: PySourceType::Cython,
            },
            PySourceType::Cython,
            ParseSource::None,
            &Unreadable,
        );
        assert!(!result.has_invalid_syntax());
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn uncertain_c_return_annotations_do_not_suggest_none() {
        struct Declarations(&'static str, &'static str);
        impl CompanionSource for Declarations {
            fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
                if path.file_name().is_some_and(|name| name == "missing.pxi") {
                    Err(io::Error::from(io::ErrorKind::PermissionDenied))
                } else if path.file_name().is_some_and(|name| name == self.0) {
                    Ok(Cow::Borrowed(self.1))
                } else {
                    Err(io::Error::from(io::ErrorKind::NotFound))
                }
            }
        }
        for (setup, file, declarations) in [
            ("", "annotated.pxd", "ctypedef int Count\n"),
            (
                "include \"types.pxi\"\n",
                "types.pxi",
                "ctypedef int Count\n",
            ),
            ("", "annotated.pxd", "from external cimport *\n"),
            ("from external cimport *\n", "annotated.pxd", ""),
            ("", "annotated.pxd", "include \"missing.pxi\"\n"),
        ] {
            let source = Declarations(file, declarations);
            let may_shadow_object = setup.contains("from external cimport *")
                || matches!(
                    declarations,
                    "from external cimport *\n" | "include \"missing.pxi\"\n"
                );
            for decorator in ["@cython.cfunc\n", "@cython.ccall\n", ""] {
                // An unresolved wildcard import can shadow bare `object`, unlike `cython.object`.
                for (annotation, expected) in [
                    ("Count", decorator.is_empty()),
                    ("object", decorator.is_empty() || !may_shadow_object),
                    ("cython.object", true),
                    ("Count | None", true),
                    ("Optional[Count]", true),
                    ("Union[Count, None]", true),
                ] {
                    let result = lint_only(
                        Path::new("annotated.pyx"),
                        None,
                        &LinterSettings::for_rule(Rule::ImplicitReturn),
                        flags::Noqa::Enabled,
                        &SourceKind::Python {
                            code: format!(
                                "{setup}import cython\nfrom typing import Optional, Union\n\
                                 {decorator}def f(flag) -> {annotation}:\n    if flag:\n        return 1\n"
                            ),
                            source_type: PySourceType::Cython,
                        },
                        PySourceType::Cython,
                        ParseSource::None,
                        &source,
                    );
                    assert!(!result.has_invalid_syntax());
                    assert_eq!(
                        !result.diagnostics.is_empty(),
                        expected,
                        "{setup:?} {declarations:?} {decorator:?} {annotation}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_include_contributes_its_declarations() {
        let resolved = resolve_fixture("with_include.pyx");
        assert_eq!(names(&resolved), ["CHUNK", "doubled"]);
        assert_eq!(references(&resolved), ["n"]);
        assert!(!resolved.unresolved);
    }

    #[test]
    fn an_import_used_by_an_include_is_not_unused() {
        let path = fixture("include_import.pyx");
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
        let source_kind = SourceKind::Python {
            code: source,
            source_type: PySourceType::Cython,
        };
        let settings = LinterSettings::for_rules([Rule::UnusedImport]);
        let result = lint_only(
            &path,
            None,
            &settings,
            flags::Noqa::Enabled,
            &source_kind,
            PySourceType::Cython,
            ParseSource::None,
            &DISK_COMPANION_SOURCE,
        );
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn imports_used_by_companion_pxd_bodies_are_not_unused() {
        struct Companion(&'static str, &'static str);
        impl CompanionSource for Companion {
            fn read(&self, path: &Path) -> io::Result<Cow<'_, str>> {
                match path.file_name().and_then(std::ffi::OsStr::to_str) {
                    Some("module.pxd") => Ok(Cow::Borrowed(self.0)),
                    Some("types.pxi") => Ok(Cow::Borrowed(self.1)),
                    _ => Err(io::Error::from(io::ErrorKind::NotFound)),
                }
            }
        }

        for (companion, included, expected) in [
            // An inline function in the companion `.pxd` is compiled into the `.pyx` module, so
            // it looks up `dependency` in the module globals that the import assigns.
            (
                "cdef object dependency\n\n\
                 cdef inline double calculate(double value):\n    \
                 return dependency.sqrt(value)\n",
                "",
                0,
            ),
            // The same holds for a function in a file that the `.pxd` includes.
            (
                "cdef object dependency\ninclude \"types.pxi\"\n",
                "cdef inline double calculate(double value):\n    \
                 return dependency.sqrt(value)\n",
                0,
            ),
            (
                "cdef inline object calculate(double value):\n    \
                 global dependency\n    \
                 dependency = value\n    \
                 return dependency\n",
                "",
                0,
            ),
            (
                "cdef object dependency\n\n\
                 cdef inline double calculate(double value):\n    \
                 return value\n",
                "",
                1,
            ),
            // A C type in the `.pxd` resolves to its own `cimport` at compile time and never
            // reads the Python module that the `.pyx` imports under the same name.
            (
                "cimport dependency\n\n\
                 cdef dependency.Value calculate(dependency.Value value)\n",
                "",
                1,
            ),
            // A file the `.pxd` includes is pasted into the `.pxd`, so the same applies there.
            (
                "include \"types.pxi\"\n",
                "cdef dependency.Value calculate(dependency.Value value)\n",
                1,
            ),
            // Parameters and other locals of an inline function shadow the module binding.
            (
                "cdef inline double calculate(double dependency):\n    \
                 return dependency\n",
                "",
                1,
            ),
            (
                "cdef inline object calculate(double value):\n    \
                 dependency = value\n    \
                 return [dependency for dependency in (dependency,)]\n",
                "",
                1,
            ),
            (
                "cdef object dependency\n\
                 cdef inline object calculate():\n    \
                 return [dependency for dependency in dependency]\n",
                "",
                0,
            ),
            (
                "cdef inline object calculate(double value):\n    \
                 return lambda dependency: dependency\n",
                "",
                1,
            ),
            // A name the `.pxd` cimports refers to that cimport.
            (
                "cimport dependency\n\n\
                 cdef inline double calculate(double value):\n    \
                 return dependency.sqrt(value)\n",
                "",
                1,
            ),
        ] {
            let result = lint_only(
                Path::new("module.pyx"),
                None,
                &LinterSettings::for_rule(Rule::UnusedImport),
                flags::Noqa::Enabled,
                &SourceKind::Python {
                    code: "import math as dependency\n\ndef result():\n    return calculate(4)\n"
                        .to_string(),
                    source_type: PySourceType::Cython,
                },
                PySourceType::Cython,
                ParseSource::None,
                &Companion(companion, included),
            );
            assert!(!result.has_invalid_syntax());
            assert_eq!(
                result.diagnostics.len(),
                expected,
                "{companion:?} {included:?}"
            );
            assert!(
                result
                    .diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.fix().is_some()),
                "{companion:?} {included:?}"
            );
        }
    }

    #[test]
    fn a_discovered_includer_supplies_names_to_a_standalone_fragment() {
        let parent = fixture("include_import.pyx");
        let child = fixture("include_import.pxi");
        let map = CythonIncluderMap::from_paths(&[parent.clone(), child.clone()]);
        assert!(
            map.names
                .get(&visit_key(&child))
                .is_some_and(|names| names.iter().any(|name| name == "tau"))
        );
        let dependencies = map.includer_dependencies(&child);
        assert!(dependencies.contains(&visit_key(&parent)));
        assert!(dependencies.contains(&visit_key(&parent.with_extension("pxd"))));
    }

    #[test]
    fn a_transitive_includer_propagates_names_and_dependencies() {
        let parent = PathBuf::from("cython-chain/a.pyx");
        let middle = PathBuf::from("cython-chain/b.pxi");
        let child = PathBuf::from("cython-chain/c.pyx");
        let map = CythonIncluderMap::from_sources([
            (
                parent.clone(),
                "cdef int from_a\ninclude \"b.pxi\"\n".to_string(),
                PySourceType::Cython,
            ),
            (
                middle,
                "cdef int from_b\ninclude \"c.pyx\"\n".to_string(),
                PySourceType::CythonInclude,
            ),
            (
                child.clone(),
                "cdef int from_c\n".to_string(),
                PySourceType::Cython,
            ),
        ]);

        let names = map.includer_names(&child);
        assert!(names.iter().any(|name| name == "from_a"));
        assert!(names.iter().any(|name| name == "from_b"));

        let dependencies = map.includer_dependencies(&child);
        assert!(dependencies.contains(&visit_key(&parent)));
        assert!(dependencies.contains(&visit_key(&parent.with_extension("pxd"))));

        let map_without_edge = CythonIncluderMap::from_sources([(
            parent,
            "cdef int from_a\n".to_string(),
            PySourceType::Cython,
        )]);
        assert!(map_without_edge.includer_names(&child).is_empty());
        assert!(map_without_edge.includer_dependencies(&child).is_empty());
    }

    #[test]
    fn forward_dependencies_follow_dirty_transitive_sources_per_root() {
        let parent = PathBuf::from("cython-forward/parent.custom");
        let middle = PathBuf::from("cython-forward/middle.pxi");
        let other = PathBuf::from("cython-forward/other.pyx");
        let sources = |middle_source: &str| {
            CythonIncluderMap::from_sources([
                (
                    parent.clone(),
                    "include \"middle.pxi\"\n".to_string(),
                    PySourceType::Cython,
                ),
                (
                    middle.clone(),
                    middle_source.to_string(),
                    PySourceType::CythonInclude,
                ),
                (
                    other.clone(),
                    "include \"middle.pxi\"\ninclude \"other.pxi\"\n".to_string(),
                    PySourceType::Cython,
                ),
            ])
        };
        let map = sources("include \"missing.pxi\"\n");
        assert_eq!(
            map.forward_dependencies(&parent),
            [
                PathBuf::from("cython-forward/middle.pxi"),
                PathBuf::from("cython-forward/missing.pxi"),
                PathBuf::from("cython-forward/parent.pxd"),
            ]
        );
        assert_eq!(
            map.forward_dependencies(&middle),
            [PathBuf::from("cython-forward/missing.pxi")]
        );
        assert!(
            map.forward_dependencies(&other)
                .contains(&PathBuf::from("cython-forward/other.pxi"))
        );
        assert_eq!(
            sources("").forward_dependencies(&parent),
            [
                PathBuf::from("cython-forward/middle.pxi"),
                PathBuf::from("cython-forward/parent.pxd"),
            ]
        );
    }

    #[test]
    fn forward_dependencies_keep_missing_companion_candidates() -> anyhow::Result<()> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().canonicalize()?;
        let path = directory.path().join("module.pyx");
        let companion = root.join("module.pxd");
        let resolve = || {
            CythonIncluderMap::from_sources([(path.clone(), String::new(), PySourceType::Cython)])
        };
        assert_eq!(
            resolve().forward_dependencies(&path),
            std::slice::from_ref(&companion)
        );
        std::fs::write(&companion, "include \"missing.pxi\"\n")?;
        assert_eq!(
            resolve().forward_dependencies(&path),
            [root.join("missing.pxi"), companion.clone()]
        );
        std::fs::remove_file(&companion)?;
        assert_eq!(resolve().forward_dependencies(&path), [companion]);
        Ok(())
    }

    #[test]
    fn resolved_dependencies_match_dependencies_for_canonical_roots() -> anyhow::Result<()> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().canonicalize()?;
        let source = "include \"outer.pxi\"\n";
        let path = root.join("module.pyx");
        std::fs::write(&path, source)?;
        std::fs::write(root.join("module.pxd"), "cdef int declared\n")?;
        std::fs::write(root.join("outer.pxi"), "include \"inner.pxi\"\n")?;
        let map = CythonIncluderMap::from_paths(std::slice::from_ref(&path));

        let expected = dependencies(&path, PySourceType::Cython, source, PythonVersion::PY37);
        assert_eq!(
            expected,
            [
                root.join("inner.pxi"),
                root.join("module.pxd"),
                root.join("outer.pxi"),
            ]
        );
        assert_eq!(map.resolved_dependencies(&path), Some(expected.as_slice()));

        // A file that was not a root has nothing to reuse.
        assert_eq!(map.resolved_dependencies(&root.join("outer.pxi")), None);

        // Through a symlinked directory, the companion and includes are looked up next to the
        // symlink, not next to the canonical root, so the canonical result doesn't apply.
        #[cfg(unix)]
        {
            let link = root.join("link");
            std::os::unix::fs::symlink(&root, &link)?;
            assert_eq!(map.resolved_dependencies(&link.join("module.pyx")), None);
        }
        Ok(())
    }

    #[test]
    fn resolved_dependencies_match_dependencies_for_relative_roots() -> anyhow::Result<()> {
        let path = fixture("with_include.pyx");
        assert!(path.is_relative());
        let source = std::fs::read_to_string(&path)?;
        let map = CythonIncluderMap::from_paths(std::slice::from_ref(&path));

        let expected = dependencies(&path, PySourceType::Cython, &source, PythonVersion::PY37);
        assert_eq!(
            expected,
            [fixture("helpers.pxi"), fixture("with_include.pxd")]
        );
        assert_eq!(map.resolved_dependencies(&path), Some(expected.as_slice()));
        assert_eq!(map.resolved_dependencies(&fixture("helpers.pxi")), None);
        assert_eq!(map.resolved_dependencies(&path.canonicalize()?), None);
        Ok(())
    }

    #[test]
    fn forward_dependencies_read_non_cython_overlays_without_discovering_roots() {
        let parent = PathBuf::from("cython-overlay/parent.pyx");
        let fragment = PathBuf::from("cython-overlay/fragment.inc");
        let map = CythonIncluderMap::from_sources([
            (
                parent.clone(),
                "include \"fragment.inc\"\n".to_string(),
                PySourceType::Cython,
            ),
            (
                fragment.clone(),
                "include \"leaf.pxi\"\n".to_string(),
                PySourceType::Python,
            ),
        ]);
        assert_eq!(
            map.forward_dependencies(&parent),
            [
                fragment.clone(),
                PathBuf::from("cython-overlay/leaf.pxi"),
                PathBuf::from("cython-overlay/parent.pxd"),
            ]
        );
        assert!(map.forward_dependencies(&fragment).is_empty());
        assert!(map.includer_dependencies(&parent).is_empty());
    }

    #[test]
    fn an_included_assignment_expression_binds_at_module_scope_only() {
        let parent = PathBuf::from("cython-walrus/parent.pyx");
        let child = PathBuf::from("cython-walrus/child.pxi");
        let map = CythonIncluderMap::from_sources([
            (
                parent,
                "include \"child.pxi\"\n".to_string(),
                PySourceType::Cython,
            ),
            (
                child.clone(),
                "(captured := 1)\ndef function():\n    (local := 2)\n".to_string(),
                PySourceType::CythonInclude,
            ),
        ]);

        let names = map.includer_names(&child);
        assert!(names.iter().any(|name| name == "captured"));
        assert!(!names.iter().any(|name| name == "local"));
    }

    #[test]
    fn walrus_bindings_follow_the_enclosing_scope() {
        let parent = PathBuf::from("cython-walrus/parent.pyx");
        let child = PathBuf::from("cython-walrus/scope.pxi");
        let map = CythonIncluderMap::from_sources([
            (
                parent,
                "include \"scope.pxi\"\n".to_string(),
                PySourceType::Cython,
            ),
            (
                child.clone(),
                "def function(argument=(default_value := 1)):\n    (function_local := 2)\n\
                 class Nested:\n    (nested_local := 3)\n\
                 callback = lambda: (lambda_local := 4)\n\
                 default_callback = lambda argument=(lambda_default := 6): (other_lambda_local := 7)\n\
                 [item for item in values if (comprehension_value := item)]\n\
                 class Container:\n    (class_local := 5)\n"
                    .to_string(),
                PySourceType::CythonInclude,
            ),
        ]);

        let names = map.includer_names(&child);
        assert!(names.iter().any(|name| name == "default_value"));
        assert!(names.iter().any(|name| name == "lambda_default"));
        assert!(names.iter().any(|name| name == "comprehension_value"));
        assert!(!names.iter().any(|name| name == "function_local"));
        assert!(!names.iter().any(|name| name == "nested_local"));
        assert!(!names.iter().any(|name| name == "lambda_local"));
        assert!(!names.iter().any(|name| name == "other_lambda_local"));
        assert!(!names.iter().any(|name| name == "class_local"));
    }

    #[test]
    fn a_wildcard_cimport_uncertainty_reaches_its_includes_only() {
        let source = "from libc.math cimport *\nsin(1)\nunknown_name\n";
        let path = Path::new("wildcard.pyx");
        let parsed = parse_unchecked(source, ParseOptions::from(PySourceType::Cython));
        let module = parsed.syntax().as_module().expect("source should parse");
        let resolved = resolve(
            path,
            PySourceType::Cython,
            &module.body,
            PythonVersion::default(),
            &DISK_COMPANION_SOURCE,
        );
        // Imports in this source are tracked by its semantic scopes, not as companions.
        assert!(!resolved.wildcard_imports);
        assert!(!resolved.unresolved);
        let wildcard_result = lint_only(
            path,
            None,
            &LinterSettings::for_rules([Rule::UndefinedName]),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: source.to_string(),
                source_type: PySourceType::Cython,
            },
            PySourceType::Cython,
            ParseSource::None,
            &DISK_COMPANION_SOURCE,
        );
        assert!(wildcard_result.diagnostics.is_empty());

        let parent = PathBuf::from("cython-wildcard/parent.pyx");
        let child = PathBuf::from("cython-wildcard/child.pxi");
        let map = CythonIncluderMap::from_sources([
            (
                parent,
                "from libc.math cimport *\ninclude \"child.pxi\"\n".to_string(),
                PySourceType::Cython,
            ),
            (
                child.clone(),
                "sin(1)\nunknown_name\n".to_string(),
                PySourceType::CythonInclude,
            ),
        ]);
        assert!(!map.includer_unresolved(&child));
        assert!(map.includer_wildcard_imports(&child));
        let contextual = ContextualCompanionSource::new(&DISK_COMPANION_SOURCE, &map);
        let child_source = "sin(1)\nunknown_name\n";
        let parsed = parse_unchecked(
            child_source,
            ParseOptions::from(PySourceType::CythonInclude),
        );
        let child_module = parsed.syntax().as_module().expect("source should parse");
        let resolved_child = resolve(
            &child,
            PySourceType::CythonInclude,
            &child_module.body,
            PythonVersion::default(),
            &contextual,
        );
        assert!(resolved_child.wildcard_imports);
        assert!(!resolved_child.unresolved);

        let annotated_child = "import cython\n@cython.cfunc\ndef f(flag) -> Count:\n    if flag:\n        return 1\ncdef void prototype(Count)\n";
        let result = lint_only(
            &child,
            None,
            &LinterSettings::for_rules([Rule::ImplicitReturn, Rule::NonLowercaseParameterName]),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: annotated_child.to_string(),
                source_type: PySourceType::CythonInclude,
            },
            PySourceType::CythonInclude,
            ParseSource::None,
            &contextual,
        );
        assert!(!result.has_invalid_syntax());
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);

        let unrelated = "unknown_name\n".to_string();
        let result = lint_only(
            Path::new("unrelated.pyx"),
            None,
            &LinterSettings::for_rules([Rule::UndefinedName]),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: unrelated,
                source_type: PySourceType::Cython,
            },
            PySourceType::Cython,
            ParseSource::None,
            &DISK_COMPANION_SOURCE,
        );
        assert_eq!(result.diagnostics.len(), 1);
        assert_eq!(
            result.diagnostics[0].secondary_code_or_id().to_string(),
            "F821"
        );
    }

    #[test]
    fn an_unresolved_includer_suppresses_c_type_rewrites_in_its_include() {
        let parent = PathBuf::from("cython-unresolved/parent.pyx");
        let child = PathBuf::from("cython-unresolved/child.pxi");
        let child_source = "import cython\n@cython.cfunc\ndef f(flag) -> Count:\n    if flag:\n        return 1\ncdef void prototype(Count)\n";
        let map = CythonIncluderMap::from_sources([
            (
                parent,
                "include \"missing.pxi\"\ninclude \"child.pxi\"\n".to_string(),
                PySourceType::Cython,
            ),
            (
                child.clone(),
                child_source.to_string(),
                PySourceType::CythonInclude,
            ),
        ]);
        assert!(map.includer_unresolved(&child));
        assert!(!map.includer_wildcard_imports(&child));
        let contextual = ContextualCompanionSource::new(&DISK_COMPANION_SOURCE, &map);
        let result = lint_only(
            &child,
            None,
            &LinterSettings::for_rules([Rule::ImplicitReturn, Rule::NonLowercaseParameterName]),
            flags::Noqa::Enabled,
            &SourceKind::Python {
                code: child_source.to_string(),
                source_type: PySourceType::CythonInclude,
            },
            PySourceType::CythonInclude,
            ParseSource::None,
            &contextual,
        );
        assert!(!result.has_invalid_syntax());
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    }

    #[test]
    fn a_companion_base_marks_the_extension_class_as_a_vtable_candidate() {
        let resolved = resolve_fixture("inherited.pyx");
        assert_eq!(
            resolved
                .vtable_override_classes
                .iter()
                .map(ruff_python_ast::name::Name::as_str)
                .collect::<Vec<_>>(),
            ["Derived"]
        );
    }

    #[test]
    fn a_missing_include_is_a_failure() {
        let resolved = resolve_fixture("missing_include.pyx");
        assert!(resolved.unresolved);
    }

    #[test]
    fn a_self_including_file_is_read_once() {
        let resolved = resolve_fixture("cyclic.pyx");
        assert_eq!(names(&resolved), ["recursive"]);
        assert!(!resolved.unresolved);
    }

    #[test]
    fn an_unparsable_companion_keeps_what_parsed_and_reports_failure() {
        let resolved = resolve_fixture("unparsable.pyx");
        assert!(resolved.names.iter().any(|name| name == "good"));
        assert!(resolved.unresolved);
    }
}
