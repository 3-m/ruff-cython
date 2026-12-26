use ruff_formatter::{format_args, write};
use ruff_python_ast::{CppClassPayload, StmtCppClass};
use ruff_text_size::{Ranged, TextSize};

use crate::cython::format_definition_keyword;
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause};
use crate::statement::stmt_class_def::FormatDecorators;
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCppClass;

impl FormatNodeRule<StmtCppClass> for FormatStmtCppClass {
    fn fmt_fields(&self, item: &StmtCppClass, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCppClass {
            range: _,
            node_index: _,
            payload,
            body,
        } = item;
        let CppClassPayload {
            decorator_list,
            name,
            cname,
            templates,
            bases,
            nogil,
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
            // Nothing in the tree records whether the `cdef` was written, because a `cppclass`
            // has neither a visibility nor an `is_ctypedef` flag, so the source decides.
            format_definition_keyword(None, item.start(), f)?;

            write!(f, [token("cppclass"), space(), name.format()])?;

            if let Some(cname) = cname {
                write!(f, [space(), cname.format()])?;
            }

            // Template brackets belong to the name and never take a magic trailing comma: the
            // grammar reads a comma as introducing another parameter name, so one added here
            // would change what the declaration means.
            if let Some(templates) = templates {
                write!(
                    f,
                    [
                        token("["),
                        format_with(|f| f
                            .join_with(format_args![token(","), space()])
                            .entries(templates.iter().map(AsFormat::format))
                            .finish()),
                        token("]"),
                    ]
                )?;
            }

            if !bases.is_empty() {
                write!(
                    f,
                    [
                        token("("),
                        format_with(|f| f
                            .join_with(format_args![token(","), space()])
                            .entries(bases.iter().map(AsFormat::format))
                            .finish()),
                        token(")"),
                    ]
                )?;
            }

            if *nogil {
                write!(f, [space(), token("nogil")])?;
            }

            Ok(())
        });

        if !*has_body {
            return header.fmt(f);
        }

        // A base such as `map[string, pair[int, int]]` contains no colon, but a C name is a
        // string that may, so the colon search starts after everything written before it.
        let header_end = bases
            .last()
            .map(Ranged::end)
            .or_else(|| {
                templates
                    .as_ref()
                    .and_then(|templates| templates.last())
                    .map(Ranged::end)
            })
            .or_else(|| cname.as_ref().map(|cname| cname.end()))
            .unwrap_or_else(|| name.end());
        let header_end = TextSize::max(header_end, name.end());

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
