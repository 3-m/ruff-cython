use ruff_formatter::write;
use ruff_python_ast::{CLongness, CSignedness, CTypeName};
use ruff_text_size::Ranged;

use crate::prelude::*;
use crate::verbatim::verbatim_text;

#[derive(Default)]
pub struct FormatCTypeName;

impl FormatNodeRule<CTypeName> for FormatCTypeName {
    fn fmt_fields(&self, item: &CTypeName, f: &mut PyFormatter) -> FormatResult<()> {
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

        let CTypeName {
            range: _,
            node_index: _,
            path,
            name,
            signedness,
            longness,
            is_complex,
            is_basic: _,
        } = item;

        // The sign and width are stored as meanings, so `long unsigned` prints as `unsigned long`.
        let keywords = [signedness.as_str(), longness.as_str()]
            .into_iter()
            .filter(|keyword| !keyword.is_empty());
        f.join_with(space()).entries(keywords.map(token)).finish()?;

        // `cdef unsigned n` writes no type name at all, because C implies `int`.
        let has_keywords =
            *signedness != CSignedness::Unspecified || *longness != CLongness::Unspecified;
        let has_name = !path.is_empty() || name.is_some();
        if has_keywords && has_name {
            space().fmt(f)?;
        }

        for segment in path {
            write!(f, [segment.format(), token(".")])?;
        }
        if let Some(name) = name {
            name.format().fmt(f)?;
        }

        if *is_complex {
            write!(f, [space(), token("complex")])?;
        }

        Ok(())
    }
}
