use ruff_formatter::write;
use ruff_python_ast::{AnyNodeRef, CSizeofOperand, ExprCSizeof};

use crate::expression::parentheses::{
    NeedsParentheses, OptionalParentheses, Parentheses, parenthesized,
};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCSizeof;

impl FormatNodeRule<ExprCSizeof> for FormatExprCSizeof {
    fn fmt_fields(&self, item: &ExprCSizeof, f: &mut PyFormatter) -> FormatResult<()> {
        let ExprCSizeof {
            range: _,
            node_index: _,
            operand,
        } = item;

        let operand = format_with(|f| match &**operand {
            CSizeofOperand::Type(type_id) => type_id.format().fmt(f),
            CSizeofOperand::Value(value) => value.format().with_options(Parentheses::Never).fmt(f),
        });
        let comments = f.context().comments().clone();

        write!(
            f,
            [
                token("sizeof"),
                parenthesized("(", &operand, ")").with_dangling_comments(comments.dangling(item))
            ]
        )
    }
}

impl NeedsParentheses for ExprCSizeof {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        _context: &PyFormatContext,
    ) -> OptionalParentheses {
        OptionalParentheses::BestFit
    }
}
