use ruff_formatter::write;
use ruff_python_ast::{CClassDefPayload, NodeKind, StmtCClassDef};
use ruff_text_size::Ranged;

use crate::comments::format::{
    empty_lines_after_leading_comments, empty_lines_before_trailing_comments,
};
use crate::cython::{format_c_visibility, format_definition_keyword};
use crate::expression::parentheses::parenthesized;
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause};
use crate::statement::stmt_class_def::FormatDecorators;
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCClassDef;

impl FormatNodeRule<StmtCClassDef> for FormatStmtCClassDef {
    fn fmt_fields(&self, item: &StmtCClassDef, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCClassDef {
            range: _,
            node_index: _,
            payload,
            body,
        } = item;
        let CClassDefPayload {
            module_path,
            name,
            as_name,
            bases,
            options,
            decorator_list,
            visibility,
            api,
            is_ctypedef,
            has_body,
        } = &**payload;

        let comments = f.context().comments().clone();
        let dangling = comments.dangling(item);
        let trailing_definition_comments_start =
            dangling.partition_point(|comment| comment.line_position().is_own_line());
        let (leading_definition_comments, header_comments) =
            dangling.split_at(trailing_definition_comments_start);
        let header_start = decorator_list
            .last()
            .map_or_else(|| item.start(), Ranged::end);

        empty_lines_after_leading_comments(comments.leading(item)).fmt(f)?;
        write!(
            f,
            [FormatDecorators {
                decorators: decorator_list,
                leading_definition_comments,
            }]
        )?;

        let header = format_with(|f| {
            format_definition_keyword(is_ctypedef.then_some("ctypedef"), header_start, f)?;
            format_c_visibility(*visibility, *api, f)?;
            write!(f, [token("class"), space()])?;

            for segment in module_path {
                write!(f, [segment.format(), token(".")])?;
            }
            name.format().fmt(f)?;

            if let Some(as_name) = as_name {
                write!(f, [space(), token("as"), space(), as_name.format()])?;
            }

            if !bases.is_empty() {
                let formatted_bases = format_with(|f| {
                    let mut joiner = f.join_comma_separated(
                        options.as_ref().map_or_else(|| item.end(), Ranged::start),
                    );
                    for base in bases {
                        joiner.entry(base, &base.format());
                    }
                    joiner.finish()
                });
                parenthesized("(", &formatted_bases, ")").fmt(f)?;
            }

            if let Some(options) = options {
                write!(f, [space(), options.format()])?;
            }

            Ok(())
        });

        if !*has_body {
            return header.fmt(f);
        }

        let header_end = options
            .as_ref()
            .map(Ranged::end)
            .or_else(|| bases.last().map(Ranged::end))
            .or_else(|| as_name.as_ref().map(Ranged::end))
            .unwrap_or_else(|| name.end());

        clause(
            ClauseHeader::Cython(CythonClause::new_with_header_start(
                item,
                body,
                header_start,
                header_end,
            )),
            &header,
            header_comments,
            body,
            SuiteKind::Class,
        )
        .fmt(f)?;

        empty_lines_before_trailing_comments(comments.trailing(item), NodeKind::StmtCClassDef)
            .fmt(f)
    }
}
