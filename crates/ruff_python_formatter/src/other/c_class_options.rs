use ruff_formatter::{format_args, write};
use ruff_python_ast::{CClassOptions, Identifier};
use ruff_text_size::Ranged;

use crate::expression::parentheses::parenthesized;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatCClassOptions;

impl FormatNodeRule<CClassOptions> for FormatCClassOptions {
    fn fmt_fields(&self, item: &CClassOptions, f: &mut PyFormatter) -> FormatResult<()> {
        let CClassOptions {
            range: _,
            node_index: _,
            objstruct_name,
            typeobj_name,
            check_size,
        } = item;

        let mut options = [
            objstruct_name.as_ref().map(|name| ("object", name)),
            typeobj_name.as_ref().map(|name| ("type", name)),
            check_size.as_ref().map(|name| ("check_size", name)),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        options.sort_unstable_by_key(|(_, name)| name.start());

        let content = format_with(|f| {
            f.join_with(format_args![token(","), soft_line_break_or_space()])
                .entries(
                    options
                        .iter()
                        .map(|(keyword, name)| FormatClassOption { keyword, name }),
                )
                .finish()?;
            write!(f, [if_group_breaks(&token(","))])
        });

        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);
        parenthesized("[", &content, "]")
            .with_dangling_comments(dangling)
            .fmt(f)
    }
}

struct FormatClassOption<'a> {
    keyword: &'static str,
    name: &'a Identifier,
}

impl Format<PyFormatContext<'_>> for FormatClassOption<'_> {
    fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
        write!(f, [token(self.keyword), space(), self.name.format()])
    }
}
