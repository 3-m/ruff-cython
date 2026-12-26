use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, Expr, Stmt};
use ruff_text_size::Ranged;

use crate::CythonSupport;
use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_bugbear::helpers::at_last_top_level_expression_in_cell;

/// ## What it does
/// Checks for string literals used as statements outside of docstring positions.
///
/// ## Why is this bad?
/// A string literal on its own line has no effect unless it is a docstring: the
/// first statement of a module, class, or function, or an attribute docstring
/// directly after an assignment at module or class level. Elsewhere, such a string
/// is often a comment written as a string, or a docstring that ended up in the
/// wrong place, and is easy to mistake for documentation that tools will pick up.
///
/// Use a comment instead, or move the string to a docstring position.
///
/// ## Example
/// ```python
/// def function():
///     value = compute()
///     "Explain the next step."
///     return value
/// ```
///
/// Use instead:
/// ```python
/// def function():
///     value = compute()
///     # Explain the next step.
///     return value
/// ```
///
/// ## References
/// - [PEP 257 – Docstring Conventions](https://peps.python.org/pep-0257/)
/// - [PEP 258 – Additional Docstrings](https://peps.python.org/pep-0258/#attribute-docstrings)
#[derive(ViolationMetadata)]
#[violation_metadata(
    preview_since = "NEXT_RUFF_VERSION",
    category = Category::Suspicious,
    cython = CythonSupport::Supported
)]
pub(crate) struct PointlessStringStatement;

impl Violation for PointlessStringStatement {
    #[derive_message_formats]
    fn message(&self) -> String {
        "String statement has no effect".to_string()
    }
}

/// PLW0105
pub(crate) fn pointless_string_statement(checker: &Checker, stmt: &ast::StmtExpr) {
    let Expr::StringLiteral(string) = stmt.value.as_ref() else {
        return;
    };

    if checker.in_docstring_position(string.range()) || is_cython_block_docstring(checker, stmt) {
        return;
    }

    // The last expression in a notebook cell is displayed rather than discarded.
    if checker.source_type.is_ipynb()
        && at_last_top_level_expression_in_cell(
            checker.semantic(),
            checker.locator(),
            checker.cell_offsets(),
        )
    {
        return;
    }

    checker.report_diagnostic(PointlessStringStatement, stmt.range());
}

/// Returns `true` if the statement is the docstring of a Cython legacy `property` block or of a
/// `cppclass`, as in:
/// ```cython
/// cdef class C:
///     property x:
///         "The docstring of `x`."
///         def __get__(self): ...
/// ```
fn is_cython_block_docstring(checker: &Checker, stmt: &ast::StmtExpr) -> bool {
    let body = match checker.semantic().current_statement_parent() {
        Some(Stmt::CProperty(property)) => &property.body,
        Some(Stmt::CppClass(cpp_class)) => &cpp_class.body,
        _ => return false,
    };
    body.first()
        .is_some_and(|first| first.range() == stmt.range())
}
