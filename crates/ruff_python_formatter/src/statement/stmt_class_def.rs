use ruff_formatter::write;
use ruff_python_ast::{AnyNodeRef, Decorator, NodeKind, StmtClassDef};
use ruff_python_trivia::lines_after_ignoring_end_of_line_trivia;
use ruff_text_size::Ranged;

use crate::comments::format::{
    empty_lines_after_leading_comments, empty_lines_before_trailing_comments,
};
use crate::comments::{Comments, SourceComment, leading_comments, trailing_comments};
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, clause};
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtClassDef;

impl FormatNodeRule<StmtClassDef> for FormatStmtClassDef {
    fn fmt_fields(&self, item: &StmtClassDef, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtClassDef {
            range: _,
            node_index: _,
            name,
            arguments,
            body,
            type_params,
            decorator_list,
        } = item;

        let comments = f.context().comments().clone();

        // If the class contains leading comments, insert newlines before them.
        // For example, given:
        // ```python
        // # comment
        //
        // class Class:
        //     ...
        // ```
        //
        // At the top-level in a non-stub file, reformat as:
        // ```python
        // # comment
        //
        //
        // class Class:
        //     ...
        // ```
        // Note that this is only really relevant for the specific case in which there's a single
        // newline between the comment and the node, but we _require_ two newlines. If there are
        // _no_ newlines between the comment and the node, we don't insert _any_ newlines; if there
        // are more than two, then `leading_comments` will preserve the correct number of newlines.
        let trailing_definition_comments =
            format_definition_decorators(item.into(), decorator_list, &comments, f)?;

        write!(
            f,
            [clause(
                ClauseHeader::Class(item),
                &format_with(|f| {
                    write!(f, [token("class"), space(), name.format()])?;

                    if let Some(type_params) = type_params.as_deref() {
                        write!(f, [type_params.format()])?;
                    }

                    if let Some(arguments) = arguments.as_deref() {
                        // Drop empty the arguments node entirely (i.e., remove the parentheses) if it is empty,
                        // e.g., given:
                        // ```python
                        // class A():
                        //     ...
                        // ```
                        //
                        // Format as:
                        // ```python
                        // class A:
                        //     ...
                        // ```
                        //
                        // However, preserve any dangling end-of-line comments, e.g., given:
                        // ```python
                        // class A(  # comment
                        // ):
                        //     ...
                        //
                        // Format as:
                        // ```python
                        // class A:  # comment
                        //     ...
                        // ```
                        //
                        // However, the arguments contain any dangling own-line comments, we retain the
                        // parentheses, e.g., given:
                        // ```python
                        // class A(  # comment
                        //     # comment
                        // ):
                        //     ...
                        // ```
                        //
                        // Format as:
                        // ```python
                        // class A(  # comment
                        //     # comment
                        // ):
                        //     ...
                        // ```
                        if arguments.is_empty()
                            && comments
                                .dangling(arguments)
                                .iter()
                                .all(|comment| comment.line_position().is_end_of_line())
                        {
                            let dangling = comments.dangling(arguments);
                            write!(f, [trailing_comments(dangling)])?;
                        } else {
                            write!(f, [arguments.format()])?;
                        }
                    }

                    Ok(())
                }),
                trailing_definition_comments,
                body,
                SuiteKind::Class,
            ),]
        )?;

        // If the class contains trailing comments, insert newlines before them.
        // For example, given:
        // ```python
        // class Class:
        //     ...
        // # comment
        // ```
        //
        // At the top-level in a non-stub file, reformat as:
        // ```python
        // class Class:
        //     ...
        //
        //
        // # comment
        // ```
        empty_lines_before_trailing_comments(comments.trailing(item), NodeKind::StmtClassDef)
            .fmt(f)?;

        Ok(())
    }
}

/// Formats decorators and any comments before the definition, returning the
/// comments that belong to the clause header.
pub(super) fn format_definition_decorators<'a, 'ast>(
    item: AnyNodeRef<'ast>,
    decorators: &[Decorator],
    comments: &'a Comments<'ast>,
    f: &mut PyFormatter,
) -> FormatResult<&'a [SourceComment]> {
    let dangling = comments.dangling(item);
    let (leading_definition_comments, header) = dangling
        .split_at(dangling.partition_point(|comment| comment.line_position().is_own_line()));
    empty_lines_after_leading_comments(comments.leading(item)).fmt(f)?;
    FormatDecorators {
        decorators,
        leading_definition_comments,
    }
    .fmt(f)?;
    Ok(header)
}

pub(crate) struct FormatDecorators<'a> {
    pub(crate) decorators: &'a [Decorator],
    pub(crate) leading_definition_comments: &'a [SourceComment],
}

impl Format<PyFormatContext<'_>> for FormatDecorators<'_> {
    fn fmt(&self, f: &mut Formatter<PyFormatContext<'_>>) -> FormatResult<()> {
        if let Some(last_decorator) = self.decorators.last() {
            f.join_with(hard_line_break())
                .entries(self.decorators.iter().formatted())
                .finish()?;

            if self.leading_definition_comments.is_empty() {
                write!(f, [hard_line_break()])?;
            } else {
                // Write any leading definition comments (between last decorator and the header)
                // while maintaining the right amount of empty lines between the comment
                // and the last decorator.
                let leading_line = if lines_after_ignoring_end_of_line_trivia(
                    last_decorator.end(),
                    f.context().source(),
                ) <= 1
                {
                    hard_line_break()
                } else {
                    empty_line()
                };

                write!(
                    f,
                    [
                        leading_line,
                        leading_comments(self.leading_definition_comments)
                    ]
                )?;
            }
        }

        Ok(())
    }
}
