use ruff_formatter::write;
use ruff_python_ast::StmtCFused;
use ruff_python_trivia::{SimpleTokenKind, SimpleTokenizer, lines_before};
use ruff_text_size::{Ranged, TextRange};

use crate::comments::{leading_comments, trailing_comments};
use crate::cython::format_definition_keyword;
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
        let pass_start = types.is_empty().then(|| {
            SimpleTokenizer::new(source, TextRange::new(name.end(), item.end()))
                .skip_trivia()
                .find(|token| token.kind() == SimpleTokenKind::Pass)
                .map_or(name.end(), |token| token.range().start())
        });
        let (header_comments, body_comments, trailing_pass_comments) =
            if let Some(pass_start) = pass_start {
                let header_end = node_dangling_comments.partition_point(|comment| {
                    comment.line_position().is_end_of_line() && comment.start() < pass_start
                });
                let body_end = node_dangling_comments[header_end..]
                    .partition_point(|comment| comment.start() < pass_start)
                    + header_end;
                (
                    &node_dangling_comments[..header_end],
                    &node_dangling_comments[header_end..body_end],
                    &node_dangling_comments[body_end..],
                )
            } else {
                (node_dangling_comments, &[][..], &[][..])
            };
        let pass_trailing_comments = pass_start.map_or(&[][..], |pass_start| {
            let trailing = comments.trailing(item);
            let trailing_end = trailing.partition_point(|comment| {
                comment.start() > pass_start && comment.line_position().is_end_of_line()
            });
            &trailing[..trailing_end]
        });

        let header = format_with(|f| {
            format_definition_keyword(is_ctypedef.then_some("ctypedef"), item.start(), f)?;
            write!(f, [token("fused"), space(), name.format()])
        });

        let body = format_with(|f: &mut PyFormatter| {
            // `cdef fused empty: pass` records no alternative at all, so the `pass` that keeps
            // the suite legal has to be printed from nothing.
            if types.is_empty() {
                leading_comments(body_comments).fmt(f)?;
                // These comments trail the synthesized `pass` like the trailing comments of a
                // Python `pass` statement. Formatting them as dangling comments would also print
                // the empty lines after them, which the enclosing suite prints again.
                return write!(
                    f,
                    [
                        token("pass"),
                        trailing_comments(trailing_pass_comments),
                        trailing_comments(pass_trailing_comments),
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
                    header_comments,
                    &header,
                ),
                block_indent(&body),
            ]
        )
    }
}
