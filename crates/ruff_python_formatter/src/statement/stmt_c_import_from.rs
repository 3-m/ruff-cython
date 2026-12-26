use ruff_python_ast::StmtCImportFrom;

use crate::prelude::*;
use crate::statement::stmt_import_from::format_import_from;

#[derive(Default)]
pub struct FormatStmtCImportFrom;

impl FormatNodeRule<StmtCImportFrom> for FormatStmtCImportFrom {
    fn fmt_fields(&self, item: &StmtCImportFrom, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCImportFrom {
            range: _,
            node_index: _,
            module,
            names,
            level,
        } = item;

        format_import_from(item.into(), *level, module.as_ref(), names, "cimport", f)
    }
}
