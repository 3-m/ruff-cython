use ruff_formatter::write;
use ruff_python_ast::StmtCompileTimeDef;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatStmtCompileTimeDef;

impl FormatNodeRule<StmtCompileTimeDef> for FormatStmtCompileTimeDef {
    fn fmt_fields(&self, item: &StmtCompileTimeDef, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCompileTimeDef {
            range: _,
            node_index: _,
            name,
            value,
        } = item;

        write!(
            f,
            [
                token("DEF"),
                space(),
                name.format(),
                space(),
                token("="),
                space(),
                value.format()
            ]
        )
    }
}
