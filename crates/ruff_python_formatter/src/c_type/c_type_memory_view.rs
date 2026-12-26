use ruff_formatter::format_args;
use ruff_python_ast::{CTypeMemoryView, Expr};

use crate::expression::expr_slice::SliceSpacing;
use crate::expression::parentheses::parenthesized;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatCTypeMemoryView;

impl FormatNodeRule<CTypeMemoryView> for FormatCTypeMemoryView {
    fn fmt_fields(&self, item: &CTypeMemoryView, f: &mut PyFormatter) -> FormatResult<()> {
        let CTypeMemoryView {
            range: _,
            node_index: _,
            base_type,
            axes,
        } = item;

        base_type.format().fmt(f)?;

        let comments = f.context().comments().clone();
        if axes
            .iter()
            .any(|axis| comments.contains_comments(axis.into()))
        {
            // A comment forces a line break, so put each axis on its own indented line rather than
            // running the comment into the next axis.
            let format_axes = format_with(|f: &mut PyFormatter| {
                format_axes(axes, &soft_line_break_or_space(), f)
            });
            parenthesized("[", &format_axes, "]").fmt(f)
        } else {
            // Without comments the axes stay on one line, however long the declaration is.
            token("[").fmt(f)?;
            format_axes(axes, &space(), f)?;
            token("]").fmt(f)
        }
    }
}

fn format_axes<'ast>(
    axes: &[Expr],
    separator: &dyn Format<PyFormatContext<'ast>>,
    f: &mut PyFormatter<'ast, '_, '_>,
) -> FormatResult<()> {
    f.join_with(format_args![token(","), separator])
        .entries(
            axes.iter()
                .map(|axis| format_with(move |f| format_axis(axis, f))),
        )
        .finish()
}

/// Formats one memoryview axis, such as the `:` of `int[:]` or the `::1` of `int[::1]`.
///
/// An axis is a slice but not a subscript: `::1` and `::view.indirect_contiguous` are spellings
/// of an access mode rather than arithmetic, so the colons never take the surrounding spaces that
/// Ruff gives a Python slice with non-trivial operands.
fn format_axis(axis: &Expr, f: &mut PyFormatter) -> FormatResult<()> {
    match axis {
        Expr::Slice(slice) => slice.format().with_options(SliceSpacing::Compact).fmt(f),
        _ => axis.format().fmt(f),
    }
}
