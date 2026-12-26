use ruff_formatter::{format_args, write};
use ruff_python_ast::CDeclaratorFunction;
use ruff_text_size::Ranged;

use crate::builders::PyFormatterExtensions;
use crate::expression::parentheses::parenthesized;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorFunction;

impl FormatNodeRule<CDeclaratorFunction> for FormatCDeclaratorFunction {
    fn fmt_fields(&self, item: &CDeclaratorFunction, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorFunction {
            range: _,
            node_index: _,
            base,
            parameters: _,
            has_varargs: _,
            exception,
            nogil,
            with_gil,
            is_const_method,
        } = item;

        base.format().fmt(f)?;

        let list = format_with(|f| format_parameters(item, f));

        // A comment between the parentheses has nowhere else to go, so it is attached to the
        // declarator and printed inside them.
        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);

        parenthesized("(", &list, ")")
            .with_dangling_comments(dangling)
            .fmt(f)?;

        if let Some(exception) = exception {
            write!(f, [space(), exception.format()])?;
        }

        if *nogil {
            write!(f, [space(), token("nogil")])?;
        }

        if *with_gil {
            write!(f, [space(), token("with"), space(), token("gil")])?;
        }

        // A trailing `const` makes a C++ method callable on a const instance:
        // `int size() const`.
        if *is_const_method {
            write!(f, [space(), token("const")])?;
        }

        Ok(())
    }
}

/// Writes the contents of the parameter list, without its parentheses.
fn format_parameters(item: &CDeclaratorFunction, f: &mut PyFormatter) -> FormatResult<()> {
    let CDeclaratorFunction {
        parameters,
        has_varargs,
        ..
    } = item;

    if *has_varargs {
        // The comma before `...` is required by the grammar rather than a trailing comma, so the
        // list must never gain one after it, which rules out the shared comma builder.
        return f
            .join_with(format_args![token(","), soft_line_break_or_space()])
            .entries(parameters.iter().formatted())
            .entry(&token("..."))
            .finish();
    }

    // `item.end()` only bounds the scan for a magic trailing comma; the scan itself stops at the
    // first token after the last parameter, which is either that comma or the closing `)`.
    f.join_comma_separated(item.end())
        .nodes(parameters.iter())
        .finish()
}
