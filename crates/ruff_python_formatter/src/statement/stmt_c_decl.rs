use ruff_formatter::write;
use ruff_python_ast::{CDefKind, StmtCDecl};

use crate::cython::{format_c_type_and_declarators, format_c_visibility};
use crate::prelude::*;
use crate::statement::stmt_class_def::FormatDecorators;

#[derive(Default)]
pub struct FormatStmtCDecl;

impl FormatNodeRule<StmtCDecl> for FormatStmtCDecl {
    fn fmt_fields(&self, item: &StmtCDecl, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCDecl {
            range: _,
            node_index: _,
            payload,
        } = item;

        write!(
            f,
            [FormatDecorators {
                decorators: &payload.decorator_list,
                leading_definition_comments: &[],
            }]
        )?;

        // Inside a `cdef:` block the keyword is supplied by the block header, so the declaration
        // itself writes nothing: `cdef:` followed by an indented `int x`.
        match payload.kind {
            CDefKind::Implicit => {}
            kind => write!(f, [token(kind.as_str()), space()])?,
        }

        format_c_visibility(payload.visibility, payload.api, f)?;

        for _ in 0..payload.inline_count {
            write!(f, [token("inline"), space()])?;
        }

        format_c_type_and_declarators(payload.base_type.as_deref(), &payload.declarators, f)
    }
}
