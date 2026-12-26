use ruff_formatter::{format_args, write};
use ruff_python_ast::{CEnumPayload, CEnumScope, StmtCEnum};
use ruff_python_trivia::{SimpleTokenKind, SimpleTokenizer, lines_before};
use ruff_text_size::{Ranged, TextRange};

use crate::comments::{leading_comments, trailing_comments};
use crate::cython::{format_c_visibility, format_definition_keyword};
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause_header};
use crate::statement::stmt_class_def::FormatDecorators;

#[derive(Default)]
pub struct FormatStmtCEnum;

impl FormatNodeRule<StmtCEnum> for FormatStmtCEnum {
    fn fmt_fields(&self, item: &StmtCEnum, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCEnum {
            range: _,
            node_index: _,
            payload,
        } = item;
        let CEnumPayload {
            decorator_list,
            name,
            cname,
            underlying_type,
            items,
            doc,
            scoped_kind,
            create_wrapper,
            single_line,
            visibility,
            api,
            is_ctypedef,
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
        let node_dangling_comments = comments.dangling(item);

        let header = format_with(|f| {
            let expected_keyword = if *is_ctypedef {
                Some("ctypedef")
            } else if *create_wrapper {
                Some("cpdef")
            } else {
                None
            };
            format_definition_keyword(expected_keyword, item.start(), f)?;
            format_c_visibility(*visibility, *api, f)?;

            token("enum").fmt(f)?;

            match scoped_kind {
                CEnumScope::Unscoped => {}
                CEnumScope::Class => write!(f, [space(), token("class")])?,
                CEnumScope::Struct => write!(f, [space(), token("struct")])?,
            }

            // An anonymous enum exists only to introduce its constants, as in
            // `cdef enum: SEEK_SET`.
            if let Some(name) = name {
                write!(f, [space(), name.format()])?;
            }

            if let Some(cname) = cname {
                write!(f, [space(), cname.format()])?;
            }

            if let Some(underlying_type) = underlying_type {
                write!(f, [token("("), underlying_type.format(), token(")")])?;
            }

            Ok(())
        });

        // The C name is a string and may contain a colon, so the search for the header's own
        // colon starts after everything that could hide one.
        let header_end = underlying_type
            .as_ref()
            .map(Ranged::end)
            .or_else(|| cname.as_ref().map(|cname| cname.end()))
            .or_else(|| name.as_ref().map(Ranged::end))
            .unwrap_or_else(|| item.start());

        let source = f.context().source();
        let pass_start = (items.is_empty() && doc.is_none()).then(|| {
            SimpleTokenizer::new(source, TextRange::new(header_end, item.end()))
                .skip_trivia()
                .find(|token| token.kind() == SimpleTokenKind::Pass)
                .map_or(header_end, |token| token.range().start())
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
        // The tree has no node for a lone `pass` or docstring body, so an end-of-line comment after
        // it trails the enum itself and has to be printed inside the body.
        let body_start = pass_start.or_else(|| {
            doc.as_ref()
                .filter(|_| items.is_empty())
                .map(|doc| doc.start())
        });
        let body_trailing_comments = body_start.map_or(&[][..], |body_start| {
            let trailing = comments.trailing(item);
            let trailing_end = trailing.partition_point(|comment| {
                comment.start() > body_start && comment.line_position().is_end_of_line()
            });
            &trailing[..trailing_end]
        });

        let header = clause_header(
            ClauseHeader::Cython(CythonClause::without_statements(item, header_end)),
            header_comments,
            &header,
        );

        if *single_line {
            // Cython accepts an empty one-line enum only as `cdef enum X: pass`, so the `pass`
            // has to be printed back even though the tree records no item for it.
            if items.is_empty() && body_comments.is_empty() {
                return write!(
                    f,
                    [
                        header,
                        space(),
                        token("pass"),
                        trailing_comments(trailing_pass_comments),
                        trailing_comments(body_trailing_comments),
                    ]
                );
            }

            if !items.is_empty() {
                return write!(
                    f,
                    [
                        header,
                        space(),
                        format_with(|f| f
                            .join_with(format_args![token(","), space()])
                            .entries(items.iter().map(AsFormat::format))
                            .finish()),
                    ]
                );
            }
        }

        let body = format_with(|f: &mut PyFormatter| {
            // A docstring is accepted here because `cpdef enum` passes it on to the Python enum
            // it generates. It is an ordinary string, not the opaque C payload of an `extern`
            // block, so it is printed by the usual string rule.
            let mut separate_from_previous = false;

            if !body_comments.is_empty() {
                leading_comments(body_comments).fmt(f)?;
            }

            if let Some(doc) = doc {
                write!(f, [doc.format(), trailing_comments(body_trailing_comments)])?;
                separate_from_previous = true;
            } else if items.is_empty() {
                // These comments trail the synthesized `pass` like the trailing comments of a
                // Python `pass` statement. Formatting them as dangling comments would also print
                // the empty lines after them, which the enclosing suite prints again.
                return write!(
                    f,
                    [
                        token("pass"),
                        trailing_comments(trailing_pass_comments),
                        trailing_comments(body_trailing_comments),
                    ]
                );
            }

            for enum_item in items {
                if separate_from_previous {
                    if lines_before(enum_item.start(), source) > 1 {
                        empty_line().fmt(f)?;
                    } else {
                        hard_line_break().fmt(f)?;
                    }
                }
                separate_from_previous = true;

                enum_item.format().fmt(f)?;
            }

            Ok(())
        });

        write!(f, [header, block_indent(&body)])
    }
}
