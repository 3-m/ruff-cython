use ruff_python_ast::CDeclaratorOperator;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorOperator;

impl FormatNodeRule<CDeclaratorOperator> for FormatCDeclaratorOperator {
    fn fmt_fields(&self, item: &CDeclaratorOperator, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorOperator {
            range: _,
            node_index: _,
            op,
        } = item;

        text(op).fmt(f)
    }
}
