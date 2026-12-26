use ruff_formatter::{format_args, write};
use ruff_python_ast::StmtCWithTemplate;
use ruff_text_size::Ranged;

use crate::expression::parentheses::parenthesized;
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause};
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCWithTemplate;

impl FormatNodeRule<StmtCWithTemplate> for FormatStmtCWithTemplate {
    fn fmt_fields(&self, item: &StmtCWithTemplate, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCWithTemplate {
            range: _,
            node_index: _,
            templates,
            body,
        } = item;

        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);
        let first_template_start = templates.first().map_or_else(|| item.end(), Ranged::start);
        let split = dangling.partition_point(|comment| comment.start() < first_template_start);
        let (bracket_comments, colon_comments) = dangling.split_at(split);

        let parameters = format_with(|f| {
            f.join_with(format_args![token(","), space()])
                .entries(templates.iter().map(AsFormat::format))
                .finish()
        });
        let header = format_with(|f| {
            write!(
                f,
                [
                    token("with"),
                    space(),
                    token("template"),
                    parenthesized("[", &parameters, "]").with_dangling_comments(bracket_comments)
                ]
            )
        });
        let header_end = templates.last().map_or_else(|| item.start(), Ranged::end);

        clause(
            ClauseHeader::Cython(CythonClause::new(item, body, header_end)),
            &header,
            colon_comments,
            body,
            SuiteKind::other(true),
        )
        .fmt(f)
    }
}
