use ruff_python_ast::{AnyNodeRef, ExprCNull};

use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCNull;

impl FormatNodeRule<ExprCNull> for FormatExprCNull {
    fn fmt_fields(&self, _item: &ExprCNull, f: &mut PyFormatter) -> FormatResult<()> {
        token("NULL").fmt(f)
    }
}

impl NeedsParentheses for ExprCNull {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        _context: &PyFormatContext,
    ) -> OptionalParentheses {
        OptionalParentheses::BestFit
    }
}
