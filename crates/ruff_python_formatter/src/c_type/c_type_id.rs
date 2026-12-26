use ruff_python_ast::CTypeId;

use crate::cython::format_c_type_and_declarator;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatCTypeId;

impl FormatNodeRule<CTypeId> for FormatCTypeId {
    fn fmt_fields(&self, item: &CTypeId, f: &mut PyFormatter) -> FormatResult<()> {
        let CTypeId {
            range: _,
            node_index: _,
            base_type,
            declarator,
        } = item;

        format_c_type_and_declarator(base_type.as_deref(), declarator, f)
    }
}
