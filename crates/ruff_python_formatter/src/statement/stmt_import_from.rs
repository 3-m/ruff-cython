use ruff_formatter::write;
use ruff_python_ast::{Alias, AnyNodeRef, Identifier, StmtImportFrom};
use ruff_text_size::Ranged;

use crate::builders::{PyFormatterExtensions, TrailingComma, parenthesize_if_expands};
use crate::expression::parentheses::parenthesized;
use crate::other::identifier::DotDelimitedIdentifier;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatStmtImportFrom;

impl FormatNodeRule<StmtImportFrom> for FormatStmtImportFrom {
    fn fmt_fields(&self, item: &StmtImportFrom, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtImportFrom {
            module,
            names,
            level,
            is_lazy,
            range: _,
            node_index: _,
        } = item;

        if *is_lazy {
            write!(f, [token("lazy"), space()])?;
        }

        format_import_from(item.into(), *level, module.as_ref(), names, "import", f)
    }
}

pub(super) fn format_import_from(
    item: AnyNodeRef,
    level: u32,
    module: Option<&Identifier>,
    names: &[Alias],
    keyword: &'static str,
    f: &mut PyFormatter,
) -> FormatResult<()> {
    write!(
        f,
        [
            token("from"),
            space(),
            format_with(|f| {
                for _ in 0..level {
                    token(".").fmt(f)?;
                }
                Ok(())
            }),
            module.map(DotDelimitedIdentifier::new),
            space(),
            token(keyword),
            space(),
        ]
    )?;

    // A wildcard can't be surrounded by parentheses.
    if let [name] = names
        && name.name.as_str() == "*"
    {
        return token("*").fmt(f);
    }

    let names = format_with(|f| {
        f.join_comma_separated(item.end())
            .with_trailing_comma(TrailingComma::OneOrMore)
            .entries(names.iter().map(|name| (name, name.format())))
            .finish()
    });

    // A dangling comment on an import is a parenthesized comment, like:
    // ```python
    // from example import (  # comment
    //     A,
    //     B,
    // )
    // ```
    let comments = f.context().comments().clone();
    let parenthesized_comments = comments.dangling(item);

    if parenthesized_comments.is_empty() {
        parenthesize_if_expands(&names).fmt(f)
    } else {
        parenthesized("(", &names, ")")
            .with_dangling_comments(parenthesized_comments)
            .fmt(f)
    }
}
