use ruff_diagnostics::Applicability;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{self as ast};
use ruff_text_size::{Ranged, TextRange};

use crate::CythonSupport;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{AlwaysFixableViolation, Edit, Fix};

/// ## What it does
/// Checks for class definitions that include unnecessary parentheses after
/// the class name.
///
/// ## Why is this bad?
/// If a class definition doesn't have any bases, the parentheses are
/// unnecessary.
///
/// ## Example
/// ```python
/// class Foo():
///     ...
/// ```
///
/// Use instead:
/// ```python
/// class Foo:
///     ...
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe if it would delete any comments
/// within the parentheses range.
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.273",
    category = Category::Formatting,
    cython = CythonSupport::Supported
)]
pub(crate) struct UnnecessaryClassParentheses;

impl AlwaysFixableViolation for UnnecessaryClassParentheses {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Unnecessary parentheses after class definition".to_string()
    }

    fn fix_title(&self) -> String {
        "Remove parentheses".to_string()
    }
}

/// UP039
pub(crate) fn unnecessary_class_parentheses(checker: &Checker, class_def: &ast::StmtClassDef) {
    let Some(arguments) = class_def.arguments.as_deref() else {
        return;
    };

    if !arguments.args.is_empty() || !arguments.keywords.is_empty() {
        return;
    }

    let mut diagnostic = checker.report_diagnostic(UnnecessaryClassParentheses, arguments.range());

    let applicability = if checker.comment_ranges().intersects(arguments.range()) {
        Applicability::Unsafe
    } else {
        Applicability::Safe
    };

    diagnostic.set_fix(Fix::applicable_edit(
        Edit::deletion(arguments.start(), arguments.end()),
        applicability,
    ));
}

/// UP039, for the parentheses of a `cdef class`.
pub(crate) fn unnecessary_c_class_parentheses(checker: &Checker, class_def: &ast::StmtCClassDef) {
    if !class_def.payload.bases.is_empty() {
        return;
    }

    let Some(range) = c_class_parentheses(checker, class_def) else {
        return;
    };

    let mut diagnostic = checker.report_diagnostic(UnnecessaryClassParentheses, range);

    let applicability = if checker.comment_ranges().intersects(range) {
        Applicability::Unsafe
    } else {
        Applicability::Safe
    };

    diagnostic.set_fix(Fix::applicable_edit(
        Edit::range_deletion(range),
        applicability,
    ));
}

/// Returns the range of the parentheses that follow the name of a `cdef class`, if it has any.
///
/// The syntax tree stores the bases but not the parentheses around them, so `cdef class A():`
/// and `cdef class A:` look alike and the parentheses have to be found among the tokens.
pub(super) fn c_class_parentheses(
    checker: &Checker,
    class_def: &ast::StmtCClassDef,
) -> Option<TextRange> {
    let payload = &class_def.payload;
    let name = payload.as_name.as_ref().unwrap_or(&payload.name);

    let mut tokens = checker
        .tokens()
        .after(name.end())
        .iter()
        .filter(|token| !token.kind().is_trivia());

    let open = tokens
        .next()
        .filter(|token| token.kind() == TokenKind::Lpar)?;

    let mut depth = 1u32;
    for token in tokens {
        match token.kind() {
            TokenKind::Lpar => depth += 1,
            TokenKind::Rpar => {
                depth -= 1;
                if depth == 0 {
                    return Some(TextRange::new(open.start(), token.end()));
                }
            }
            _ => {}
        }
    }
    None
}
