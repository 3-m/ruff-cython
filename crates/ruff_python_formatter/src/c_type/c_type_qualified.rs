use ruff_formatter::write;
use ruff_python_ast::CTypeQualified;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCTypeQualified;

impl FormatNodeRule<CTypeQualified> for FormatCTypeQualified {
    fn fmt_fields(&self, item: &CTypeQualified, f: &mut PyFormatter) -> FormatResult<()> {
        let CTypeQualified {
            range: _,
            node_index: _,
            base_type,
            is_const,
            is_volatile,
        } = item;

        if *is_const {
            write!(f, [token("const"), space()])?;
        }
        if *is_volatile {
            write!(f, [token("volatile"), space()])?;
        }

        base_type.format().fmt(f)
    }
}
