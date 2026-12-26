use ruff_python_ast::{AnyNodeRef, ExprCCharLiteral};

use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCCharLiteral;

impl FormatNodeRule<ExprCCharLiteral> for FormatExprCCharLiteral {
    fn fmt_fields(&self, item: &ExprCCharLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        source_text_slice(item.range).fmt(f)
    }
}

impl NeedsParentheses for ExprCCharLiteral {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        _context: &PyFormatContext,
    ) -> OptionalParentheses {
        OptionalParentheses::BestFit
    }
}
