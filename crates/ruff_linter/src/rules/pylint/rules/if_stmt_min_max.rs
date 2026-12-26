use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::comparable::ComparableExpr;
use ruff_python_ast::helpers::any_over_expr;
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::{self as ast, CmpOp, Expr, Stmt};
use ruff_python_semantic::analyze::cython::{
    binding_has_declared_c_type, name_has_declared_c_type,
};
use ruff_python_semantic::{ScopeKind, SemanticModel};
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::snippet::SourceCodeSnippet;
use crate::{Applicability, CythonSupport, Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for `if` statements that can be replaced with `min()` or `max()`
/// calls.
///
/// ## Why is this bad?
/// An `if` statement that selects the lesser or greater of two sub-expressions
/// can be replaced with a `min()` or `max()` call respectively. Where possible,
/// prefer `min()` and `max()`, as they're more concise and readable than the
/// equivalent `if` statements.
///
/// ## Example
/// ```python
/// if score > highest_score:
///     highest_score = score
/// ```
///
/// Use instead:
/// ```python
/// highest_score = max(highest_score, score)
/// ```
///
/// ## Fix safety
/// This fix is marked unsafe if it would delete any comments within the replacement range.
///
/// In Cython, no fix is offered when either operand has a declared C type. Cython comparisons
/// involving C numeric values or pointers do not necessarily have the same semantics as Python's
/// `min()` and `max()` builtins.
///
/// An example to illustrate where comments are preserved and where they are not:
///
/// ```py
/// a, b = 0, 10
///
/// if a >= b: # deleted comment
///     # deleted comment
///     a = b # preserved comment
/// ```
///
/// ## References
/// - [Python documentation: `max`](https://docs.python.org/3/library/functions.html#max)
/// - [Python documentation: `min`](https://docs.python.org/3/library/functions.html#min)
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "0.6.0",
    category = Category::Complexity,
    cython = CythonSupport::Supported
)]
pub(crate) struct IfStmtMinMax {
    min_max: MinMax,
    replacement: SourceCodeSnippet,
}

impl Violation for IfStmtMinMax {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        let Self {
            min_max,
            replacement,
        } = self;
        if let Some(replacement) = replacement.full_display() {
            format!("Replace `if` statement with `{replacement}`")
        } else {
            format!("Replace `if` statement with `{min_max}` call")
        }
    }

    fn fix_title(&self) -> Option<String> {
        let Self {
            min_max,
            replacement,
        } = self;
        if let Some(replacement) = replacement.full_display() {
            Some(format!("Replace with `{replacement}`"))
        } else {
            Some(format!("Replace with `{min_max}` call"))
        }
    }
}

/// PLR1730, PLR1731
pub(crate) fn if_stmt_min_max(checker: &Checker, stmt_if: &ast::StmtIf) {
    let ast::StmtIf {
        test,
        body,
        elif_else_clauses,
        range: _,
        node_index: _,
    } = stmt_if;

    if !elif_else_clauses.is_empty() {
        return;
    }

    let [
        body @ Stmt::Assign(ast::StmtAssign {
            targets: body_targets,
            value: body_value,
            ..
        }),
    ] = body.as_slice()
    else {
        return;
    };
    let [body_target] = body_targets.as_slice() else {
        return;
    };

    let Some(compare) = test.as_compare_expr() else {
        return;
    };

    // Ignore, e.g., `foo < bar < baz`.
    let Some((left, op, right)) = compare.as_single() else {
        return;
    };

    // extract helpful info from expression of the form
    // `if cmp_left op cmp_right: target = assignment_value`
    let cmp_left = ComparableExpr::from(left);
    let cmp_right = ComparableExpr::from(right);
    let target = ComparableExpr::from(body_target);
    let assignment_value = ComparableExpr::from(body_value);

    // Ex): if a < b: a = b
    let (min_max, flip_args) = if cmp_left == target && cmp_right == assignment_value {
        match op {
            CmpOp::Lt => (MinMax::Max, false),
            CmpOp::LtE => (MinMax::Max, true),
            CmpOp::Gt => (MinMax::Min, false),
            CmpOp::GtE => (MinMax::Min, true),
            _ => return,
        }
    }
    // Ex): `if a < b: b = a`
    else if cmp_left == assignment_value && cmp_right == target {
        match op {
            CmpOp::Lt => (MinMax::Min, true),
            CmpOp::LtE => (MinMax::Min, false),
            CmpOp::Gt => (MinMax::Max, true),
            CmpOp::GtE => (MinMax::Max, false),
            _ => return,
        }
    } else {
        return;
    };

    let (arg1, arg2) = if flip_args {
        (right, left)
    } else {
        (left, right)
    };

    let replacement = format!(
        "{} = {min_max}({}, {})",
        checker.locator().slice(
            parenthesized_range(body_target.into(), body.into(), checker.tokens())
                .unwrap_or(body_target.range())
        ),
        checker.locator().slice(arg1),
        checker.locator().slice(arg2),
    );

    let mut diagnostic = checker.report_diagnostic(
        IfStmtMinMax {
            min_max,
            replacement: SourceCodeSnippet::from_str(replacement.as_str()),
        },
        stmt_if.range(),
    );

    let range_replacement = stmt_if.range();
    let applicability = if checker.comment_ranges().intersects(range_replacement) {
        Applicability::Unsafe
    } else {
        Applicability::Safe
    };

    if checker.semantic().has_builtin_binding(min_max.as_str())
        && (!checker.source_type.is_cython()
            || ![left, right]
                .into_iter()
                .any(|operand| has_declared_c_type(operand, checker.semantic())))
    {
        diagnostic.set_fix(Fix::applicable_edit(
            Edit::range_replacement(replacement, range_replacement),
            applicability,
        ));
    }
}

fn has_declared_c_type(expr: &Expr, semantic: &SemanticModel) -> bool {
    any_over_expr(expr, |expr| expression_is_declared_c_type(expr, semantic))
}

fn expression_is_declared_c_type(expr: &Expr, semantic: &SemanticModel) -> bool {
    match expr {
        Expr::Name(name) => name_has_declared_c_type(semantic, &name.id),
        Expr::Attribute(ast::ExprAttribute { value, attr, .. }) => {
            let Expr::Name(receiver) = value.as_ref() else {
                return false;
            };
            let scope = semantic.current_scope();
            let receiver_name = match scope.kind {
                ScopeKind::Function(function) => function
                    .parameters
                    .first_positional()
                    .map(|parameter| parameter.name.as_str()),
                ScopeKind::CFunction(function) => function
                    .payload
                    .declarator
                    .parameters()
                    .and_then(|parameters| parameters.first())
                    .and_then(ast::CParameter::name)
                    .map(AsRef::as_ref),
                _ => None,
            };
            if receiver_name != Some(receiver.id.as_str()) {
                return false;
            }
            let Some(class_scope) = semantic.first_non_type_parent_scope(scope) else {
                return false;
            };
            if !matches!(class_scope.kind, ScopeKind::CClass(_)) {
                return false;
            }
            class_scope.get(attr.as_str()).is_some_and(|binding_id| {
                binding_has_declared_c_type(semantic.binding(binding_id), semantic)
            })
        }
        _ => false,
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum MinMax {
    Min,
    Max,
}

impl MinMax {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Min => "min",
            Self::Max => "max",
        }
    }
}

impl std::fmt::Display for MinMax {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(fmt, "{}", self.as_str())
    }
}
