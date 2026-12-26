use ruff_formatter::format_args;
use ruff_python_ast::CTypeTuple;
use ruff_text_size::Ranged;

use crate::prelude::*;
use crate::verbatim::verbatim_text;

#[derive(Default)]
pub struct FormatCTypeTuple;

impl FormatNodeRule<CTypeTuple> for FormatCTypeTuple {
    fn fmt_fields(&self, item: &CTypeTuple, f: &mut PyFormatter) -> FormatResult<()> {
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

        let CTypeTuple {
            range: _,
            node_index: _,
            components,
        } = item;

        // A C tuple is type syntax, not a Python tuple display, so it stays on one line and has
        // no magic trailing comma.
        token("(").fmt(f)?;

        f.join_with(format_args![token(","), space()])
            .entries(components.iter().map(AsFormat::format))
            .finish()?;

        // Without the trailing comma `(int)` would read back as a parenthesised type.
        if components.len() == 1 {
            token(",").fmt(f)?;
        }

        token(")").fmt(f)
    }
}
