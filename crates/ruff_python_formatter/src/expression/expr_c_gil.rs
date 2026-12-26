use ruff_formatter::write;
use ruff_python_ast::{AnyNodeRef, CGilState, ExprCGil};

use crate::expression::parentheses::{
    NeedsParentheses, OptionalParentheses, Parentheses, parenthesized,
};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCGil;

impl FormatNodeRule<ExprCGil> for FormatExprCGil {
    fn fmt_fields(&self, item: &ExprCGil, f: &mut PyFormatter) -> FormatResult<()> {
        let ExprCGil {
            range: _,
            node_index: _,
            state,
            condition,
        } = item;

        token(match state {
            CGilState::Gil => "gil",
            CGilState::NoGil => "nogil",
        })
        .fmt(f)?;

        if let Some(condition) = condition {
            let comments = f.context().comments().clone();
            write!(
                f,
                [parenthesized(
                    "(",
                    &condition.format().with_options(Parentheses::Never),
                    ")"
                )
                .with_dangling_comments(comments.dangling(item))]
            )?;
        }

        Ok(())
    }
}

impl NeedsParentheses for ExprCGil {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        _context: &PyFormatContext,
    ) -> OptionalParentheses {
        OptionalParentheses::BestFit
    }
}
