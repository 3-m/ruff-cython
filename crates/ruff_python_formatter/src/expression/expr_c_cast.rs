use ruff_formatter::write;
use ruff_python_ast::{AnyNodeRef, ExprCCast};

use crate::comments::trailing_comments;
use crate::cython::format_c_type_and_declarator;
use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCCast;

impl FormatNodeRule<ExprCCast> for FormatExprCCast {
    fn fmt_fields(&self, item: &ExprCCast, f: &mut PyFormatter) -> FormatResult<()> {
        let ExprCCast {
            range: _,
            node_index: _,
            base_type,
            declarator,
            value,
            typecheck,
        } = item;

        write!(f, [token("<")])?;
        format_c_type_and_declarator(Some(base_type.as_ref()), declarator, f)?;
        if *typecheck {
            token("?").fmt(f)?;
        }
        token(">").fmt(f)?;

        let comments = f.context().comments().clone();
        trailing_comments(comments.dangling(item)).fmt(f)?;
        value.format().fmt(f)
    }
}

impl NeedsParentheses for ExprCCast {
    fn needs_parentheses(
        &self,
        parent: AnyNodeRef,
        context: &PyFormatContext,
    ) -> OptionalParentheses {
        if parent.is_expr_await() || context.comments().has_dangling(self) {
            OptionalParentheses::Always
        } else {
            self.value.needs_parentheses(self.into(), context)
        }
    }
}
