use ruff_formatter::{format_args, write};
use ruff_python_ast::{CDeclaratorFunction, CParameter};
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
            .entries(
                (0..parameters.len())
                    .map(|index| format_with(move |f| format_marked(parameters, index, f))),
            )
            .entry(&token("..."))
            .finish();
    }

    // `item.end()` only bounds the scan for a magic trailing comma; the scan itself stops at the
    // first token after the last parameter, which is either that comma or the closing `)`.
    let mut joiner = f.join_comma_separated(item.end());
    for (index, parameter) in parameters.iter().enumerate() {
        joiner.entry(
            parameter,
            &format_with(move |f| format_marked(parameters, index, f)),
        );
    }
    joiner.finish()
}

/// Writes one parameter along with any `*` or `/` marker that the surrounding list requires.
///
/// ```cython
/// def parse(data, /, *, limit=10)
/// ```
///
/// Cython reuses Python's markers, which are properties of the boundary between parameters and so
/// cannot be written by the parameter itself.
fn format_marked(parameters: &[CParameter], index: usize, f: &mut PyFormatter) -> FormatResult<()> {
    let parameter = &parameters[index];

    if parameter.kw_only && !parameters[..index].iter().any(|earlier| earlier.kw_only) {
        write!(f, [token("*"), token(","), space()])?;
    }

    parameter.format().fmt(f)?;

    if parameter.pos_only && !parameters[index + 1..].iter().any(|later| later.pos_only) {
        write!(f, [token(","), space(), token("/")])?;
    }

    Ok(())
}
