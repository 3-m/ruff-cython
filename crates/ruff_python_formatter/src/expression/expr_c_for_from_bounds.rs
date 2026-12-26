use ruff_formatter::{FormatResult, write};
use ruff_python_ast::{AnyNodeRef, CForFromBounds, ExprCForFromBounds};
use ruff_text_size::Ranged;

use crate::comments::{leading_comments, trailing_comments};
use crate::expression::parentheses::{NeedsParentheses, OptionalParentheses, Parentheses};
use crate::prelude::*;

#[derive(Default)]
pub struct FormatExprCForFromBounds;

impl FormatNodeRule<ExprCForFromBounds> for FormatExprCForFromBounds {
    fn fmt_fields(&self, item: &ExprCForFromBounds, f: &mut PyFormatter) -> FormatResult<()> {
        let CForFromBounds {
            bound1,
            relation1,
            name,
            relation2,
            bound2,
            step,
            has_from,
        } = &*item.payload;
        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);
        let (before_bound1, dangling) =
            dangling.split_at(dangling.partition_point(|comment| comment.end() < bound1.start()));
        let (after_bound1, dangling) =
            dangling.split_at(dangling.partition_point(|comment| comment.end() < name.start()));
        let (after_name, dangling) =
            dangling.split_at(dangling.partition_point(|comment| comment.end() < bound2.start()));
        let step_start = step.as_deref().map_or(item.end(), Ranged::start);
        let (after_bound2, after_step) =
            dangling.split_at(dangling.partition_point(|comment| comment.end() < step_start));

        if *has_from {
            write!(f, [token("from"), space()])?;
        }
        write!(
            f,
            [
                leading_comments(before_bound1),
                bound1.format().with_options(Parentheses::Preserve),
                trailing_comments(after_bound1),
                space(),
                token(relation1.as_str()),
                space(),
                name.format(),
                trailing_comments(after_name),
                space(),
                token(relation2.as_str()),
                space(),
                bound2.format().with_options(Parentheses::Preserve),
                trailing_comments(after_bound2),
            ]
        )?;
        if let Some(step) = step {
            write!(
                f,
                [
                    space(),
                    token("by"),
                    space(),
                    step.format().with_options(Parentheses::Preserve),
                    trailing_comments(after_step),
                ]
            )?;
        } else {
            write!(f, [trailing_comments(after_step)])?;
        }

        Ok(())
    }
}

impl NeedsParentheses for ExprCForFromBounds {
    fn needs_parentheses(
        &self,
        _parent: AnyNodeRef,
        _context: &PyFormatContext,
    ) -> OptionalParentheses {
        OptionalParentheses::Never
    }
}
