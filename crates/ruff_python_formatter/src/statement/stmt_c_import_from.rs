use ruff_formatter::write;
use ruff_python_ast::StmtCImportFrom;
use ruff_text_size::Ranged;

use crate::builders::{PyFormatterExtensions, TrailingComma, parenthesize_if_expands};
use crate::expression::parentheses::parenthesized;
use crate::other::identifier::DotDelimitedIdentifier;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatStmtCImportFrom;

impl FormatNodeRule<StmtCImportFrom> for FormatStmtCImportFrom {
    fn fmt_fields(&self, item: &StmtCImportFrom, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCImportFrom {
            range: _,
            node_index: _,
            module,
            names,
            level,
        } = item;

        write!(
            f,
            [
                token("from"),
                space(),
                format_with(|f| {
                    for _ in 0..*level {
                        token(".").fmt(f)?;
                    }
                    Ok(())
                }),
                module.as_ref().map(DotDelimitedIdentifier::new),
                space(),
                token("cimport"),
                space(),
            ]
        )?;

        if let [name] = names.as_slice()
            && name.name.as_str() == "*"
        {
            // `from x cimport *` cannot be parenthesised.
            return token("*").fmt(f);
        }

        let names = format_with(|f| {
            f.join_comma_separated(item.end())
                .with_trailing_comma(TrailingComma::OneOrMore)
                .entries(names.iter().map(|name| (name, name.format())))
                .finish()
        });

        // A dangling comment sits on the same line as the opening parenthesis:
        // ```cython
        // from libc.stdint cimport (  # fixed width integers
        //     int32_t,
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
}
