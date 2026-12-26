use ruff_formatter::write;
use ruff_python_ast::CTypeNested;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCTypeNested;

impl FormatNodeRule<CTypeNested> for FormatCTypeNested {
    fn fmt_fields(&self, item: &CTypeNested, f: &mut PyFormatter) -> FormatResult<()> {
        let CTypeNested {
            range: _,
            node_index: _,
            base_type,
            name,
        } = item;

        write!(f, [base_type.format(), token("."), name.format()])
    }
}
