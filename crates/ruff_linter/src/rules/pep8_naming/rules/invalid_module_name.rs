use std::ffi::OsStr;
use std::path::Path;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::PySourceType;
use ruff_python_stdlib::identifiers::{is_migration_name, is_module_name};
use ruff_python_stdlib::path::is_module_file;
use ruff_text_size::TextRange;

use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::package::PackageRoot;
use crate::rules::pep8_naming::settings::IgnoreNames;
use crate::{CythonSupport, Violation};

/// ## What it does
/// Checks for module names that do not follow the `snake_case` naming
/// convention or are otherwise invalid.
///
/// ## Why is this bad?
/// [PEP 8] recommends the use of the `snake_case` naming convention for
/// module names:
///
/// > Modules should have short, all-lowercase names. Underscores can be used in the
/// > module name if it improves readability. Python packages should also have short,
/// > all-lowercase names, although the use of underscores is discouraged.
/// >
/// > When an extension module written in C or C++ has an accompanying Python module that
/// > provides a higher level (e.g. more object-oriented) interface, the C/C++ module has
/// > a leading underscore (e.g. `_socket`).
///
/// Further, in order for Python modules to be importable, they must be valid
/// identifiers. As such, they cannot start with a digit, or collide with hard
/// keywords, like `import` or `class`.
///
/// ## Example
/// - Instead of `example-module-name` or `example module name`, use `example_module_name`.
/// - Instead of `ExampleModule`, use `example_module`.
///
/// ## Options
///
/// - `lint.pep8-naming.ignore-names`
///
/// [PEP 8]: https://peps.python.org/pep-0008/#package-and-module-names
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.248", category = Category::Style, cython = CythonSupport::Supported)]
pub(crate) struct InvalidModuleName {
    name: String,
}

impl Violation for InvalidModuleName {
    #[derive_message_formats]
    fn message(&self) -> String {
        let InvalidModuleName { name } = self;
        format!("Invalid module name: '{name}'")
    }
}

/// N999
pub(crate) fn invalid_module_name(
    path: &Path,
    package: Option<PackageRoot<'_>>,
    ignore_names: &IgnoreNames,
    context: &LintContext,
) {
    // A Cython implementation file (`.pyx`) and definition file (`.pxd`) name a module that Python
    // and Cython code import and `cimport`, respectively.
    if !PySourceType::try_from_path(path).is_some_and(|source_type| {
        source_type.is_py_file_or_stub()
            || matches!(
                source_type,
                PySourceType::Cython | PySourceType::CythonDefinition
            )
    }) {
        return;
    }

    let module_name = if let Some(package) = package {
        if is_module_file(path) || is_cython_init_file(path) {
            package.path().file_name().unwrap().to_string_lossy()
        } else {
            path.file_stem().unwrap().to_string_lossy()
        }
    } else if let Some(directory) = cython_only_package_path(path) {
        // Package discovery only recognizes `__init__.py`, so a package that only Cython
        // initializes has no `package`.
        let name = if is_cython_init_file(path) {
            directory.file_name()
        } else {
            path.file_stem()
        };
        let Some(name) = name else {
            return;
        };
        name.to_string_lossy()
    } else {
        return;
    };

    // As a special case, we allow files in `versions` and `migrations` directories to start
    // with a digit (e.g., `0001_initial.py`), to support common conventions used by Django
    // and other frameworks.
    let is_valid_module_name = if is_migration_file(path) {
        is_migration_name(&module_name)
    } else {
        is_module_name(&module_name)
    };

    if !is_valid_module_name {
        // Ignore any explicitly-allowed names.
        if ignore_names.matches(&module_name) {
            return;
        }
        context.report_diagnostic(
            InvalidModuleName {
                name: module_name.to_string(),
            },
            TextRange::default(),
        );
    }
}

/// Returns the directory of the package that contains the Cython file `path`, if `path` is a
/// `.pyx` or `.pxd` file whose directory has an `__init__.pyx` or `__init__.pxd`.
fn cython_only_package_path(path: &Path) -> Option<&Path> {
    if !matches!(
        PySourceType::try_from_path(path),
        Some(PySourceType::Cython | PySourceType::CythonDefinition)
    ) {
        return None;
    }
    let directory = path.parent()?;
    ["__init__.pyx", "__init__.pxd"]
        .iter()
        .any(|initializer| directory.join(initializer).is_file())
        .then_some(directory)
}

/// Returns `true` if `path` is the `__init__.pyx` or `__init__.pxd` of a package.
fn is_cython_init_file(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|file_name| file_name == "__init__.pyx" || file_name == "__init__.pxd")
}

/// Return `true` if a [`Path`] refers to a migration file.
fn is_migration_file(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .and_then(OsStr::to_str)
        .is_some_and(|parent| matches!(parent, "versions" | "migrations"))
}
