use ruff_formatter::{format_args, write};
use ruff_python_ast::{AnyNodeRef, ElifElseClause, StmtCompileTimeIf};
use ruff_text_size::Ranged;

use crate::expression::maybe_parenthesize_expression;
use crate::expression::parentheses::Parenthesize;
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause};
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCompileTimeIf;

impl FormatNodeRule<StmtCompileTimeIf> for FormatStmtCompileTimeIf {
    fn fmt_fields(&self, item: &StmtCompileTimeIf, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCompileTimeIf {
            range: _,
            node_index: _,
            test,
            body,
            elif_else_clauses,
        } = item;

        let comments = f.context().comments().clone();
        write!(
            f,
            [clause(
                ClauseHeader::Cython(CythonClause::new(item, body, test.end())),
                &format_args![
                    token("IF"),
                    space(),
                    maybe_parenthesize_expression(test, item, Parenthesize::IfBreaks),
                ],
                comments.dangling(item),
                body,
                SuiteKind::other(elif_else_clauses.is_empty()),
            )]
        )?;

        let mut last_node = body.last().map(AnyNodeRef::from);
        for (index, branch) in elif_else_clauses.iter().enumerate() {
            format_compile_time_branch(
                branch,
                f,
                last_node,
                SuiteKind::other(index + 1 == elif_else_clauses.len()),
            )?;
            last_node = branch.body.last().map(AnyNodeRef::from);
        }

        Ok(())
    }
}

fn format_compile_time_branch(
    item: &ElifElseClause,
    f: &mut PyFormatter,
    last_node: Option<AnyNodeRef>,
    suite_kind: SuiteKind,
) -> FormatResult<()> {
    let comments = f.context().comments().clone();
    let header_end = item.test.as_ref().map_or_else(|| item.start(), Ranged::end);
    let header = format_with(|f| {
        if let Some(test) = &item.test {
            write!(
                f,
                [
                    token("ELIF"),
                    space(),
                    maybe_parenthesize_expression(test, item, Parenthesize::IfBreaks)
                ]
            )
        } else {
            token("ELSE").fmt(f)
        }
    });

    clause(
        ClauseHeader::Cython(CythonClause::new(item, &item.body, header_end)),
        &header,
        comments.dangling(item),
        &item.body,
        suite_kind,
    )
    .with_leading_comments(comments.leading(item), last_node)
    .fmt(f)
}
