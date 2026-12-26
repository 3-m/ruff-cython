use ruff_formatter::{format_args, write};
use ruff_python_ast::CTypeTemplated;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCTypeTemplated;

impl FormatNodeRule<CTypeTemplated> for FormatCTypeTemplated {
    fn fmt_fields(&self, item: &CTypeTemplated, f: &mut PyFormatter) -> FormatResult<()> {
        let CTypeTemplated {
            range: _,
            node_index: _,
            base_type,
            arguments,
            keywords,
        } = item;

        write!(f, [base_type.format(), token("[")])?;

        f.join_with(format_args![token(","), space()])
            .entries(arguments.iter().map(AsFormat::format))
            .entries(keywords.iter().map(AsFormat::format))
            .finish()?;

        token("]").fmt(f)
    }
}
