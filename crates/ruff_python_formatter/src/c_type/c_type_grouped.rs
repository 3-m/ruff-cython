use ruff_python_ast::CTypeGrouped;
use ruff_text_size::Ranged;

use crate::cython::format_c_type_and_declarator;
use crate::expression::parentheses::parenthesized;
use crate::prelude::*;
use crate::verbatim::verbatim_text;

#[derive(Default)]
pub struct FormatCTypeGrouped;

impl FormatNodeRule<CTypeGrouped> for FormatCTypeGrouped {
    fn fmt_fields(&self, item: &CTypeGrouped, f: &mut PyFormatter) -> FormatResult<()> {
        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);
        if !dangling.is_empty()
            && dangling
                .iter()
                .all(|comment| item.start() <= comment.start() && comment.end() <= item.end())
        {
            comments.mark_verbatim_node_comments_formatted(item.into());
            return verbatim_text(item.range()).fmt(f);
        }

        let CTypeGrouped {
            range: _,
            node_index: _,
            base_type,
            declarator,
        } = item;

        // The parentheses are formatted as a group so that a comment written inside them, which
        // forces a line break, still produces indented output rather than running the comment into
        // the type that follows it.
        parenthesized(
            "(",
            &format_with(|f| format_c_type_and_declarator(base_type.as_deref(), declarator, f)),
            ")",
        )
        .fmt(f)
    }
}
