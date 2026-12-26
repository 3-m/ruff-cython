use ruff_formatter::{format_args, write};
use ruff_python_ast::StmtCImport;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatStmtCImport;

impl FormatNodeRule<StmtCImport> for FormatStmtCImport {
    fn fmt_fields(&self, item: &StmtCImport, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCImport {
            range: _,
            node_index: _,
            names,
        } = item;

        write!(f, [token("cimport"), space()])?;

        f.join_with(format_args![token(","), space()])
            .entries(names.iter().map(AsFormat::format))
            .finish()
    }
}
