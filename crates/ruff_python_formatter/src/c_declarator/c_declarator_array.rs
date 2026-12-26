use ruff_formatter::write;
use ruff_python_ast::CDeclaratorArray;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorArray;

impl FormatNodeRule<CDeclaratorArray> for FormatCDeclaratorArray {
    fn fmt_fields(&self, item: &CDeclaratorArray, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorArray {
            range: _,
            node_index: _,
            base,
            dimension,
        } = item;

        write!(f, [base.format(), token("[")])?;

        if let Some(dimension) = dimension {
            dimension.format().fmt(f)?;
        }

        token("]").fmt(f)
    }
}
