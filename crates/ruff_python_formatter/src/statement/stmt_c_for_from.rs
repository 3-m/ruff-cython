use ruff_formatter::write;
use ruff_python_ast::{CForFromPayload, Stmt, StmtCForFrom};
use ruff_text_size::Ranged;

use crate::expression::parentheses::Parentheses;
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, ElseClause, clause};
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCForFrom;

impl FormatNodeRule<StmtCForFrom> for FormatStmtCForFrom {
    fn fmt_fields(&self, item: &StmtCForFrom, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCForFrom {
            range: _,
            node_index: _,
            payload,
            body,
            orelse,
        } = item;
        let CForFromPayload {
            target,
            bound1,
            relation1,
            bound2,
            relation2,
            step,
            has_from,
        } = &**payload;

        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);
        let body_start = body.first().map_or(bound2.end(), Stmt::start);
        let split = dangling.partition_point(|comment| comment.end() < body_start);
        let (header_comments, else_comments) = dangling.split_at(split);

        let header = format_with(|f| {
            write!(f, [token("for"), space()])?;
            if *has_from {
                write!(f, [target.format(), space(), token("from"), space(),])?;
            }
            write!(
                f,
                [
                    bound1.format(),
                    space(),
                    token(relation1.as_str()),
                    space(),
                    // Cython reads this name with `p_ident`, so it has to stay a bare identifier
                    // even when the target before `from` is written as `(i)`.
                    target.format().with_options(Parentheses::Never),
                    space(),
                    token(relation2.as_str()),
                    space(),
                    bound2.format(),
                ]
            )?;
            if let Some(step) = step {
                write!(f, [space(), token("by"), space(), step.format()])?;
            }
            Ok(())
        });

        let header_end = step.as_ref().map_or_else(|| bound2.end(), Ranged::end);
        clause(
            ClauseHeader::Cython(CythonClause::new(item, body, header_end)),
            &header,
            header_comments,
            body,
            SuiteKind::other(orelse.is_empty()),
        )
        .fmt(f)?;

        if orelse.is_empty() {
            debug_assert!(else_comments.is_empty());
        } else {
            let trailing_start =
                else_comments.partition_point(|comment| comment.line_position().is_own_line());
            let (leading, trailing) = else_comments.split_at(trailing_start);

            clause(
                ClauseHeader::OrElse(ElseClause::CForFrom(item)),
                &token("else"),
                trailing,
                orelse,
                SuiteKind::other(true),
            )
            .with_leading_comments(leading, body.last())
            .fmt(f)?;
        }

        Ok(())
    }
}
