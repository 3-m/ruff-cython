use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::contains_effect;
use ruff_python_ast::{self as ast, Expr, Stmt};
use ruff_python_semantic::{BindingKind, SemanticModel};
use ruff_text_size::Ranged;

use crate::CythonSupport;
use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;

use crate::rules::flake8_bugbear::helpers::at_last_top_level_expression_in_cell;

/// ## What it does
/// Checks for useless expressions.
///
/// ## Why is this bad?
/// Useless expressions have no effect on the program, and are often included
/// by mistake. Assign a useless expression to a variable, or remove it
/// entirely.
///
/// ## Example
/// ```python
/// 1 + 1
/// ```
///
/// Use instead:
/// ```python
/// foo = 1 + 1
/// ```
///
/// ## Notebook behavior
/// For Jupyter Notebooks, this rule is not applied to the last top-level expression in a cell.
/// This is because it's common to have a notebook cell that ends with an expression,
/// which will result in the `repr` of the evaluated expression being printed as the cell's output.
///
/// ## Known problems
/// This rule ignores expression types that are commonly used for their side
/// effects, such as function calls.
///
/// However, if a seemingly useless expression (like an attribute access) is
/// needed to trigger a side effect, consider assigning it to an anonymous
/// variable, to indicate that the return value is intentionally ignored.
///
/// For example, given:
/// ```python
/// with errors.ExceptionRaisedContext():
///     obj.attribute
/// ```
///
/// Use instead:
/// ```python
/// with errors.ExceptionRaisedContext():
///     _ = obj.attribute
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.100",
    category = Category::Suspicious,
    cython = CythonSupport::Supported
)]
pub(crate) struct UselessExpression {
    kind: Kind,
}

impl Violation for UselessExpression {
    #[derive_message_formats]
    fn message(&self) -> String {
        match self.kind {
            Kind::Expression => {
                "Found useless expression. Either assign it to a variable or remove it.".to_string()
            }
            Kind::Attribute => {
                "Found useless attribute access. Either assign it to a variable or remove it."
                    .to_string()
            }
        }
    }
}

/// B018
pub(crate) fn useless_expression(checker: &Checker, value: &Expr) {
    // Ignore comparisons, as they're handled by `useless_comparison`.
    if value.is_compare_expr() {
        return;
    }

    // Cython calls a no-argument C function when it is named without parentheses, which C API
    // import macros rely on:
    // ```cython
    // cdef extern from "datetime.h":
    //     void PandasDateTime_IMPORT()
    //
    // PandasDateTime_IMPORT
    // ```
    if let Expr::Name(name) = value
        && checker.source_type.is_cython()
        && may_name_c_function(checker.semantic(), name)
    {
        return;
    }

    // Ignore strings, to avoid false positives with docstrings.
    if matches!(
        value,
        Expr::FString(_) | Expr::StringLiteral(_) | Expr::EllipsisLiteral(_)
    ) {
        return;
    }

    if checker.source_type.is_ipynb()
        && at_last_top_level_expression_in_cell(
            checker.semantic(),
            checker.locator(),
            checker.cell_offsets(),
        )
    {
        return;
    }

    // Ignore statements that have side effects.
    if contains_effect(value, |id| checker.semantic().has_builtin_binding(id)) {
        // Flag attributes as useless expressions, even if they're attached to calls or other
        // expressions.
        if value.is_attribute_expr() {
            checker.report_diagnostic(
                UselessExpression {
                    kind: Kind::Attribute,
                },
                value.range(),
            );
        }
        return;
    }

    checker.report_diagnostic(
        UselessExpression {
            kind: Kind::Expression,
        },
        value.range(),
    );
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Kind {
    Expression,
    Attribute,
}

/// Returns `true` if `name` may refer to a C function, so that naming it calls the function.
///
/// The declarations behind a `cimport` and behind a name from the companion `.pxd` are not
/// visible here, so such a name is assumed to be a function.
fn may_name_c_function(semantic: &SemanticModel, name: &ast::ExprName) -> bool {
    let Some(binding_id) = semantic.resolve_name(name) else {
        return semantic.is_cython_companion_name(&name.id);
    };
    let binding = semantic.binding(binding_id);
    if binding.is_cimport() {
        return true;
    }
    match binding.kind {
        BindingKind::Builtin => semantic.is_cython_companion_name(&name.id),
        BindingKind::CDeclaration => {
            let Some(Stmt::CDecl(declaration)) = binding.statement(semantic) else {
                return false;
            };
            declaration.payload.declarators.iter().any(|declarator| {
                declarator
                    .name()
                    .is_some_and(|declared| declared.range() == binding.range())
                    && declarator.parameters().is_some()
            })
        }
        _ => false,
    }
}
