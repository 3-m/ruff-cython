use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast as ast;
use ruff_python_semantic::{Binding, BindingKind, Scope};
use ruff_source_file::SourceRow;
use ruff_text_size::Ranged;

use crate::CythonSupport;
use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_pytest_style::helpers::is_pytest_fixture;

/// ## What it does
/// Checks for names in a function that shadow a name defined at module level.
///
/// ## Why is this bad?
/// When a parameter, local variable, or local import reuses the name of a
/// module-level import, function, class, or variable, the module-level name is
/// unavailable inside the function. Readers can easily mistake one for the
/// other, and a later edit that expects the module-level name will silently use
/// the local one instead.
///
/// Names that only a nested function or class reuses are not reported, nor are
/// names declared `global`, names matching [`lint.dummy-variable-rgx`],
/// `__future__` imports, and module-level names that exist only for type
/// checkers, such as imports in an `if TYPE_CHECKING:` block.
///
/// Names of pytest fixtures are not reported: a parameter named after a fixture
/// is how pytest injects it, and pytest does not allow calling a fixture
/// directly, so a local name can't hide one.
///
/// ## Example
/// ```python
/// import os
///
///
/// def join(os, path):
///     return os + path
/// ```
///
/// Use instead:
/// ```python
/// import os
///
///
/// def join(prefix, path):
///     return prefix + path
/// ```
///
/// ## Options
/// - `lint.dummy-variable-rgx`
#[derive(ViolationMetadata)]
#[violation_metadata(
    preview_since = "NEXT_RUFF_VERSION",
    category = Category::Pedantic,
    cython = CythonSupport::Supported
)]
pub(crate) struct RedefinedOuterName {
    name: String,
    row: SourceRow,
}

impl Violation for RedefinedOuterName {
    #[derive_message_formats]
    fn message(&self) -> String {
        let RedefinedOuterName { name, row } = self;
        format!("Redefining name `{name}` from outer scope ({row})")
    }
}

/// PLW0621
pub(crate) fn redefined_outer_name(checker: &Checker, scope: &Scope) {
    let semantic = checker.semantic();
    let global_scope = semantic.global_scope();

    for (name, _) in scope.bindings() {
        // Report each name once, at its first binding in the function.
        let Some(first_id) = scope.get_all(name).last() else {
            continue;
        };
        // A name declared `global` or `nonlocal` refers to the outer binding rather than
        // shadowing it.
        if scope.get_all(name).any(|id| {
            let binding = semantic.binding(id);
            binding.is_global()
                || binding.is_nonlocal()
                || matches!(
                    binding.kind,
                    BindingKind::Global(_) | BindingKind::Nonlocal(..)
                )
        }) {
            continue;
        }
        let binding = semantic.binding(first_id);
        if !is_local_definition(binding) || checker.settings().dummy_variable_rgx.is_match(name) {
            continue;
        }

        let Some(outer_id) = global_scope.get_all(name).last() else {
            continue;
        };
        let outer = semantic.binding(outer_id);
        // A name bound only for type checkers, as in an `if TYPE_CHECKING:` block, does not
        // exist at runtime, so a function commonly imports it again locally.
        if !is_outer_definition(outer) || outer.context.is_typing() {
            continue;
        }

        // pytest injects a fixture through a parameter of the same name and forbids calling it
        // directly, so a local name can't hide a fixture that the function meant to use.
        if is_pytest_fixture_definition(checker, outer) {
            continue;
        }

        checker.report_diagnostic(
            RedefinedOuterName {
                name: name.to_string(),
                row: checker.compute_source_row(outer.start()),
            },
            binding.range(),
        );
    }
}

/// Returns `true` if `binding` defines a name in the function's own namespace.
fn is_local_definition(binding: &Binding) -> bool {
    matches!(
        binding.kind,
        BindingKind::Argument
            | BindingKind::Annotation
            | BindingKind::Assignment
            | BindingKind::NamedExprAssignment
            | BindingKind::LoopVar
            | BindingKind::WithItemVar
            | BindingKind::BoundException
            | BindingKind::FunctionDefinition(_)
            | BindingKind::ClassDefinition(_)
            | BindingKind::Import(_)
            | BindingKind::FromImport(_)
            | BindingKind::SubmoduleImport(_)
            | BindingKind::CDeclaration
            | BindingKind::CFunctionDefinition(_)
            | BindingKind::CClassDefinition(_)
    )
}

/// Returns `true` if `binding` is a module-level name that a function can shadow.
fn is_outer_definition(binding: &Binding) -> bool {
    !matches!(
        binding.kind,
        BindingKind::FutureImport
            | BindingKind::Builtin
            | BindingKind::Export(_)
            | BindingKind::Deletion
            | BindingKind::UnboundException(_)
            | BindingKind::Global(_)
            | BindingKind::Nonlocal(..)
            | BindingKind::DunderClassCell
    )
}

/// Returns `true` if `binding` is a function decorated as a pytest fixture.
fn is_pytest_fixture_definition(checker: &Checker, binding: &Binding) -> bool {
    let Some(ast::Stmt::FunctionDef(function)) = binding.statement(checker.semantic()) else {
        return false;
    };
    function
        .decorator_list
        .iter()
        .any(|decorator| is_pytest_fixture(decorator, checker))
}
