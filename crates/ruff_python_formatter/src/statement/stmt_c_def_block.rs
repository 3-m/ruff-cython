use ruff_formatter::write;
use ruff_python_ast::{CVisibility, StmtCDefBlock};
use ruff_text_size::Ranged;

use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause};
use crate::statement::stmt_class_def::FormatDecorators;
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCDefBlock;

impl FormatNodeRule<StmtCDefBlock> for FormatStmtCDefBlock {
    fn fmt_fields(&self, item: &StmtCDefBlock, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCDefBlock {
            decorator_list,
            range: _,
            node_index: _,
            visibility,
            api,
            nogil,
            body,
        } = item;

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
            token("cdef").fmt(f)?;

            match visibility {
                CVisibility::Private => {}
                visibility => write!(f, [space(), token(visibility.as_str())])?,
            }

            if *api {
                write!(f, [space(), token("api")])?;
            }

            if *nogil {
                write!(f, [space(), token("nogil")])?;
            }

            Ok(())
        });

        // The header is made only of keywords, none of which can contain a `:`.
        clause(
            ClauseHeader::Cython(CythonClause::new(item, body, item.start())),
            &header,
            dangling_comments,
            body,
            SuiteKind::other(true),
        )
        .fmt(f)
    }
}
