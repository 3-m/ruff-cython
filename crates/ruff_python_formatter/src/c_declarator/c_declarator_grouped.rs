use ruff_python_ast::CDeclaratorGrouped;

use crate::expression::parentheses::parenthesized;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorGrouped;

impl FormatNodeRule<CDeclaratorGrouped> for FormatCDeclaratorGrouped {
    fn fmt_fields(&self, item: &CDeclaratorGrouped, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorGrouped {
            range: _,
            node_index: _,
            inner,
        } = item;

        // The parentheses change the type, as in `int (*f)()` against `int *f()`, so they are
        // always kept.
        parenthesized("(", &inner.format(), ")").fmt(f)
    }
}
