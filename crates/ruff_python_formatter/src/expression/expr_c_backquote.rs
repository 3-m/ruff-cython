use ruff_formatter::write;
use ruff_python_ast::{AnyNodeRef, ExprCBackquote};

use crate::expression::maybe_parenthesize_expression;
use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses, Parenthesize};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCBackquote;

impl FormatNodeRule<ExprCBackquote> for FormatExprCBackquote {
    fn fmt_fields(&self, item: &ExprCBackquote, f: &mut PyFormatter) -> FormatResult<()> {
        write!(
            f,
            [
                token("`"),
                maybe_parenthesize_expression(&item.operand, item, Parenthesize::Optional),
                token("`")
            ]
        )
    }
}

impl NeedsParentheses for ExprCBackquote {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        _context: &PyFormatContext,
    ) -> OptionalParentheses {
        OptionalParentheses::BestFit
    }
}
