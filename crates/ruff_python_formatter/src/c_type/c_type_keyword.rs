use ruff_formatter::write;
use ruff_python_ast::CTypeKeyword;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCTypeKeyword;

impl FormatNodeRule<CTypeKeyword> for FormatCTypeKeyword {
    fn fmt_fields(&self, item: &CTypeKeyword, f: &mut PyFormatter) -> FormatResult<()> {
        let CTypeKeyword {
            range: _,
            node_index: _,
            name,
            value,
        } = item;

        write!(f, [name.format(), token("="), value.format()])
    }
}
