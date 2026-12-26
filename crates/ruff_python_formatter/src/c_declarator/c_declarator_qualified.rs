use ruff_formatter::write;
use ruff_python_ast::CDeclaratorQualified;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorQualified;

impl FormatNodeRule<CDeclaratorQualified> for FormatCDeclaratorQualified {
    fn fmt_fields(&self, item: &CDeclaratorQualified, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorQualified {
            range: _,
            node_index: _,
            base,
            is_const,
            is_restrict,
        } = item;

        if *is_const {
            write!(f, [token("const"), space()])?;
        }
        if *is_restrict {
            write!(f, [token("restrict"), space()])?;
        }

        base.format().fmt(f)
    }
}
