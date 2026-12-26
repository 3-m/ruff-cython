use ruff_formatter::write;
use ruff_python_ast::{AnyNodeRef, ExprCNew};

use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCNew;

impl FormatNodeRule<ExprCNew> for FormatExprCNew {
    fn fmt_fields(&self, item: &ExprCNew, f: &mut PyFormatter) -> FormatResult<()> {
        let ExprCNew {
            range: _,
            node_index: _,
            base_type,
            arguments,
        } = item;

        write!(
            f,
            [
                token("new"),
                space(),
                base_type.format(),
                arguments.format()
            ]
        )
    }
}

impl NeedsParentheses for ExprCNew {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        context: &PyFormatContext,
    ) -> OptionalParentheses {
        if context.comments().has_dangling(self) {
            OptionalParentheses::Always
        } else {
            OptionalParentheses::BestFit
        }
    }
}
