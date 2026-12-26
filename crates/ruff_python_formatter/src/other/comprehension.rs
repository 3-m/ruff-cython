use ruff_formatter::{Buffer, FormatResult, format_args, write};
use ruff_python_ast::token::parentheses_iterator;
use ruff_python_ast::{Comprehension, Expr};
use ruff_text_size::Ranged;

use crate::comments::{leading_comments, trailing_comments};
use crate::expression::expr_tuple::TupleParentheses;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatComprehension;

impl FormatNodeRule<Comprehension> for FormatComprehension {
    fn fmt_fields(&self, item: &Comprehension, f: &mut PyFormatter) -> FormatResult<()> {
        struct Spacer<'a> {
            expression: &'a Expr,
            preserve_parentheses: bool,
        }

        impl Format<PyFormatContext<'_>> for Spacer<'_> {
            fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
                let Some(first) = f.context().comments().leading(self.expression).first() else {
                    return space().fmt(f);
                };

                // Break before a leading comment unless it will be rendered inside
                // the parentheses. In that case, keep the `(` next to the keyword:
                // ```python
                // [
                //     x for x in (
                //         # comment
                //         items
                //     )
                // ]
                // ```
                let inside_parentheses = self.preserve_parentheses
                    && parentheses_iterator(self.expression.into(), None, f.context().tokens())
                        .last()
                        .is_some_and(|range| range.start() < first.start());

                if inside_parentheses {
                    space().fmt(f)
                } else {
                    soft_line_break_or_space().fmt(f)
                }
            }
        }

        let Comprehension {
            range: _,
            node_index: _,
            target,
            iter,
            ifs,
            is_async,
        } = item;

        if *is_async {
            write!(f, [token("async"), space()])?;
        }

        let comments = f.context().comments().clone();
        let dangling_item_comments = comments.dangling(item);
        let dangling_if_comments = if let Some(bounds) = iter.as_c_for_from_bounds_expr() {
            let (before_for_comments, between_target_and_bounds, comments_after_target) =
                if bounds.payload.has_from {
                    let (before_target, rest) = dangling_item_comments.split_at(
                        dangling_item_comments
                            .partition_point(|comment| comment.end() < target.start()),
                    );
                    let (between_target_and_bounds, rest) =
                        rest.split_at(rest.partition_point(|comment| comment.end() < iter.start()));
                    (before_target, between_target_and_bounds, rest)
                } else {
                    let (before_bounds, rest) = dangling_item_comments.split_at(
                        dangling_item_comments
                            .partition_point(|comment| comment.end() < iter.start()),
                    );
                    (before_bounds, &[][..], rest)
                };
            let (header_comments, comments_after_bounds) = comments_after_target.split_at(
                comments_after_target.partition_point(|comment| comment.start() < iter.end()),
            );
            let target_bounds_spacer = format_with(|f| {
                if between_target_and_bounds.is_empty() {
                    space().fmt(f)
                } else {
                    soft_line_break_or_space().fmt(f)
                }
            });
            let iter_spacer = format_with(|f| {
                if bounds.payload.has_from {
                    Ok(())
                } else {
                    Spacer {
                        expression: iter,
                        preserve_parentheses: true,
                    }
                    .fmt(f)
                }
            });
            let target = format_with(|f| {
                if bounds.payload.has_from {
                    write!(
                        f,
                        [
                            trailing_comments(before_for_comments),
                            Spacer {
                                expression: target,
                                preserve_parentheses: !target.is_tuple_expr(),
                            },
                            ExprTupleWithoutParentheses(target),
                            target_bounds_spacer,
                            leading_comments(between_target_and_bounds),
                        ]
                    )
                } else {
                    write!(f, [trailing_comments(before_for_comments)])
                }
            });

            write!(
                f,
                [
                    token("for"),
                    target,
                    iter_spacer,
                    iter.format(),
                    trailing_comments(header_comments),
                ]
            )?;
            comments_after_bounds
        } else {
            let (before_target_comments, dangling_comments) = dangling_item_comments.split_at(
                dangling_item_comments.partition_point(|comment| comment.end() < target.start()),
            );

            let (in_comments, dangling_if_comments) = dangling_comments.split_at(
                dangling_comments.partition_point(|comment| comment.start() < iter.start()),
            );
            // `handle_comprehension_comment` leaves own-line comments before `in` and
            // end-of-line comments after it. Other comments belong to the operands.
            let (before_in_comments, trailing_in_comments) = in_comments.split_at(
                in_comments.partition_point(|comment| comment.line_position().is_own_line()),
            );

            let in_spacer = format_with(|f| {
                if before_in_comments.is_empty() {
                    space().fmt(f)
                } else {
                    soft_line_break_or_space().fmt(f)
                }
            });

            write!(
                f,
                [
                    token("for"),
                    trailing_comments(before_target_comments),
                    Spacer {
                        expression: target,
                        preserve_parentheses: !target.is_tuple_expr()
                    },
                    ExprTupleWithoutParentheses(target),
                    in_spacer,
                    leading_comments(before_in_comments),
                    token("in"),
                    trailing_comments(trailing_in_comments),
                    Spacer {
                        expression: iter,
                        preserve_parentheses: true
                    },
                    iter.format(),
                ]
            )?;
            dangling_if_comments
        };

        if !ifs.is_empty() {
            let joined = format_with(|f| {
                let mut joiner = f.join_with(soft_line_break_or_space());
                let mut dangling_if_comments = dangling_if_comments;

                for if_case in ifs {
                    let (if_comments, rest) = dangling_if_comments.split_at(
                        dangling_if_comments
                            .partition_point(|comment| comment.start() < if_case.start()),
                    );

                    let (own_line_if_comments, end_of_line_if_comments) = if_comments.split_at(
                        if_comments
                            .partition_point(|comment| comment.line_position().is_own_line()),
                    );

                    joiner.entry(&format_args!(
                        leading_comments(own_line_if_comments),
                        token("if"),
                        trailing_comments(end_of_line_if_comments),
                        Spacer {
                            expression: if_case,
                            preserve_parentheses: true
                        },
                        if_case.format(),
                    ));

                    dangling_if_comments = rest;
                }

                debug_assert!(dangling_if_comments.is_empty());

                joiner.finish()
            });

            write!(f, [soft_line_break_or_space(), joined])?;
        }
        Ok(())
    }
}

struct ExprTupleWithoutParentheses<'a>(&'a Expr);

impl Format<PyFormatContext<'_>> for ExprTupleWithoutParentheses<'_> {
    fn fmt(&self, f: &mut PyFormatter) -> FormatResult<()> {
        match self.0 {
            Expr::Tuple(expr_tuple) => expr_tuple
                .format()
                .with_options(TupleParentheses::Never)
                .fmt(f),
            other => other.format().fmt(f),
        }
    }
}
