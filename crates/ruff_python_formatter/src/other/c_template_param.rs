use ruff_formatter::write;
use ruff_python_ast::CTemplateParam;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCTemplateParam;

impl FormatNodeRule<CTemplateParam> for FormatCTemplateParam {
    fn fmt_fields(&self, item: &CTemplateParam, f: &mut PyFormatter) -> FormatResult<()> {
        let CTemplateParam {
            range: _,
            node_index: _,
            name,
            required,
        } = item;

        name.format().fmt(f)?;

        if !*required {
            write!(f, [token("="), token("*")])?;
        }

        Ok(())
    }
}
