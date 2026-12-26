use ruff_formatter::write;
use ruff_python_ast::StmtCFused;
use ruff_python_trivia::lines_before;
use ruff_text_size::{Ranged, TextRange};

use crate::comments::{leading_comments, trailing_comments};
use crate::cython::{PassComments, body_trailing_comments, format_definition_keyword};
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause_header};

#[derive(Default)]
pub struct FormatStmtCFused;

impl FormatNodeRule<StmtCFused> for FormatStmtCFused {
    fn fmt_fields(&self, item: &StmtCFused, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCFused {
            range: _,
            node_index: _,
            name,
            types,
            is_ctypedef,
        } = item;

        let comments = f.context().comments().clone();
        let node_dangling_comments = comments.dangling(item);
        let source = f.context().source();
        let pass = PassComments::new(
            node_dangling_comments,
            types
                .is_empty()
                .then(|| TextRange::new(name.end(), item.end())),
            source,
        );

        let header = format_with(|f| {
            format_definition_keyword(is_ctypedef.then_some("ctypedef"), item.start(), f)?;
            write!(f, [token("fused"), space(), name.format()])
        });

        let body = format_with(|f: &mut PyFormatter| {
            // `cdef fused empty: pass` records no alternative at all, so the `pass` that keeps
            // the suite legal has to be printed from nothing.
            if types.is_empty() {
                leading_comments(pass.leading).fmt(f)?;
                // These comments trail the synthesized `pass` like the trailing comments of a
                // Python `pass` statement. Formatting them as dangling comments would also print
                // the empty lines after them, which the enclosing suite prints again.
                return write!(
                    f,
                    [
                        token("pass"),
                        trailing_comments(pass.trailing),
                        trailing_comments(body_trailing_comments(
                            comments.trailing(item),
                            pass.pass_start
                        )),
                    ]
                );
            }

            for (index, fused_type) in types.iter().enumerate() {
                if index > 0 {
                    if lines_before(fused_type.start(), source) > 1 {
                        empty_line().fmt(f)?;
                    } else {
                        hard_line_break().fmt(f)?;
                    }
                }

                fused_type.format().fmt(f)?;
            }

            Ok(())
        });

        write!(
            f,
            [
                clause_header(
                    ClauseHeader::Cython(CythonClause::without_statements(item, name.end())),
                    pass.header,
                    &header,
                ),
                block_indent(&body),
            ]
        )
    }
}
