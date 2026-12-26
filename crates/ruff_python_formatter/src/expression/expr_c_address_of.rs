use ruff_python_ast::{AnyNodeRef, Expr, ExprCAddressOf};

use crate::comments::trailing_comments;
use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCAddressOf;

impl FormatNodeRule<ExprCAddressOf> for FormatExprCAddressOf {
    fn fmt_fields(&self, item: &ExprCAddressOf, f: &mut PyFormatter) -> FormatResult<()> {
        let ExprCAddressOf {
            range: _,
            node_index: _,
            operand,
        } = item;

        token("&").fmt(f)?;
        if matches!(operand.as_ref(), Expr::CAddressOf(_)) {
            space().fmt(f)?;
        }
        let comments = f.context().comments().clone();
        trailing_comments(comments.dangling(item)).fmt(f)?;
        operand.format().fmt(f)
    }
}

impl NeedsParentheses for ExprCAddressOf {
    fn needs_parentheses(
        &self,
        parent: AnyNodeRef,
        context: &PyFormatContext,
    ) -> OptionalParentheses {
        if parent.is_expr_await() || context.comments().has_dangling(self) {
            OptionalParentheses::Always
        } else {
            self.operand.needs_parentheses(self.into(), context)
        }
    }
}
