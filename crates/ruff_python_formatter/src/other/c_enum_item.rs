use ruff_formatter::write;
use ruff_python_ast::CEnumItem;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCEnumItem;

impl FormatNodeRule<CEnumItem> for FormatCEnumItem {
    fn fmt_fields(&self, item: &CEnumItem, f: &mut PyFormatter) -> FormatResult<()> {
        let CEnumItem {
            range: _,
            node_index: _,
            name,
            cname,
            value,
        } = item;

        name.format().fmt(f)?;

        if let Some(cname) = cname {
            write!(f, [space(), cname.format()])?;
        }

        if let Some(value) = value {
            write!(f, [space(), token("="), space(), value.format()])?;
        }

        Ok(())
    }
}
