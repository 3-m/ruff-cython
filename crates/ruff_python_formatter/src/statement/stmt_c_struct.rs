use ruff_formatter::write;
use ruff_python_ast::{CStructKind, CStructPayload, StmtCStruct};
use ruff_text_size::Ranged;

use crate::cython::{format_c_visibility, format_definition_keyword};
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause};
use crate::statement::stmt_class_def::FormatDecorators;
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCStruct;

impl FormatNodeRule<StmtCStruct> for FormatStmtCStruct {
    fn fmt_fields(&self, item: &StmtCStruct, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCStruct {
            range: _,
            node_index: _,
            payload,
            body,
        } = item;
        let CStructPayload {
            decorator_list,
            name,
            cname,
            kind,
            packed,
            visibility,
            api,
            is_ctypedef,
            has_body,
        } = &**payload;

        // Cython ignores decorators on these definitions, but they are kept as written.
        write!(
            f,
            [FormatDecorators {
                decorators: decorator_list,
                leading_definition_comments: &[],
            }]
        )?;

        let comments = f.context().comments().clone();
        let dangling_comments = comments.dangling(item);

        let header = format_with(|f| {
            format_definition_keyword(is_ctypedef.then_some("ctypedef"), item.start(), f)?;
            format_c_visibility(*visibility, *api, f)?;

            if *packed {
                write!(f, [token("packed"), space()])?;
            }

            write!(
                f,
                [
                    token(match kind {
                        CStructKind::Struct => "struct",
                        CStructKind::Union => "union",
                    }),
                    space(),
                    name.format(),
                ]
            )?;

            if let Some(cname) = cname {
                write!(f, [space(), cname.format()])?;
            }

            Ok(())
        });

        if !*has_body {
            return header.fmt(f);
        }

        // A C name is a string and may contain a colon, as in `cdef struct S "a:b":`, so the
        // search for the header's own colon starts after it.
        let header_end = cname
            .as_ref()
            .map_or_else(|| name.end(), |cname| cname.end());

        clause(
            ClauseHeader::Cython(CythonClause::new(item, body, header_end)),
            &header,
            dangling_comments,
            body,
            SuiteKind::other(true),
        )
        .fmt(f)
    }
}
