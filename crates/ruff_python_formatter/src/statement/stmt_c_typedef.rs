use ruff_formatter::write;
use ruff_python_ast::StmtCTypedef;

use crate::cython::{format_c_type_and_declarators, format_c_visibility};
use crate::prelude::*;
use crate::statement::stmt_class_def::FormatDecorators;

#[derive(Default)]
pub struct FormatStmtCTypedef;

impl FormatNodeRule<StmtCTypedef> for FormatStmtCTypedef {
    fn fmt_fields(&self, item: &StmtCTypedef, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCTypedef {
            decorator_list,
            range: _,
            node_index: _,
            base_type,
            declarators,
            visibility,
            api,
        } = item;

        // Cython ignores decorators on these definitions, but they are kept as written.
        write!(
            f,
            [FormatDecorators {
                decorators: decorator_list,
                leading_definition_comments: &[],
            }]
        )?;

        write!(f, [token("ctypedef"), space()])?;

        format_c_visibility(*visibility, *api, f)?;

        format_c_type_and_declarators(Some(base_type.as_ref()), declarators, f)
    }
}
