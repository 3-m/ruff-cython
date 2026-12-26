use ruff_formatter::write;
use ruff_python_ast::{CExternPayload, CPathLiteral, StmtCExtern};
use ruff_text_size::Ranged;

use crate::comments::{leading_comments, trailing_comments};
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause, clause_header};
use crate::statement::suite::SuiteKind;
use crate::verbatim::verbatim_text;

#[derive(Default)]
pub struct FormatStmtCExtern;

impl FormatNodeRule<StmtCExtern> for FormatStmtCExtern {
    fn fmt_fields(&self, item: &StmtCExtern, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCExtern {
            range: _,
            node_index: _,
            payload,
            body,
        } = item;
        let CExternPayload {
            include_file,
            namespace,
            verbatim,
            nogil,
            is_legacy_import,
        } = &**payload;

        let comments = f.context().comments().clone();
        let dangling_comments = comments.dangling(item);

        let header = format_with(|f| {
            write!(
                f,
                [
                    token("cdef"),
                    space(),
                    token(if *is_legacy_import {
                        "import"
                    } else {
                        "extern"
                    }),
                    space(),
                    token("from"),
                    space(),
                ]
            )?;

            // `cdef extern from *:` declares names that live in no header at all, most often ones
            // the verbatim C block in the body has just defined.
            match include_file {
                // A byte string such as `b"stdio.h"` is kept as written.
                Some(include_file) => match &**include_file {
                    CPathLiteral::String(string) => string.format().fmt(f)?,
                    CPathLiteral::Bytes(bytes) => bytes.format().fmt(f)?,
                },
                None => token("*").fmt(f)?,
            }

            if let Some(namespace) = namespace {
                write!(
                    f,
                    [space(), token("namespace"), space(), namespace.format()]
                )?;
            }

            if *nogil {
                write!(f, [space(), token("nogil")])?;
            }

            Ok(())
        });

        // A header name is a string and may contain a colon of its own, as in
        // `cdef extern from "c:/vendor/api.h":`, so the search for the header's own colon starts
        // after the last string in the header rather than at the start of the statement.
        let header_end = namespace
            .as_ref()
            .map(|namespace| namespace.end())
            .or_else(|| include_file.as_ref().map(|include_file| include_file.end()))
            .unwrap_or_else(|| item.start());
        let header_clause = CythonClause::new(item, body, header_end);

        let Some(verbatim) = verbatim.as_deref() else {
            return clause(
                ClauseHeader::Cython(header_clause),
                &header,
                dangling_comments,
                body,
                SuiteKind::other(true),
            )
            .fmt(f);
        };

        // The leading string of an `extern` block is C source that Cython copies into the file it
        // generates, so it is reproduced byte for byte rather than formatted as a string. It is
        // not part of `body`, which is why the suite cannot be printed by `clause` here.
        //
        // ```cython
        // cdef extern from *:
        //     """
        //     #define READ(p) ((p)->value)
        //     """
        //     int READ(void *p)
        // ```
        let suite = format_with(|f| {
            write!(
                f,
                [
                    leading_comments(comments.leading(verbatim)),
                    verbatim_text(verbatim),
                    trailing_comments(comments.trailing(verbatim)),
                ]
            )?;

            if !body.is_empty() {
                write!(
                    f,
                    [
                        hard_line_break(),
                        body.format().with_options(SuiteKind::other(true)),
                    ]
                )?;
            }

            Ok(())
        });

        write!(
            f,
            [
                clause_header(
                    ClauseHeader::Cython(header_clause),
                    dangling_comments,
                    &header,
                ),
                block_indent(&suite),
            ]
        )
    }
}
