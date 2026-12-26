use ruff_formatter::write;
use ruff_python_ast::{CDefKind, CFunctionDefPayload, NodeKind, StmtCFunctionDef};
use ruff_text_size::Ranged;

use crate::comments::format::empty_lines_before_trailing_comments;
use crate::cython::format_c_type_and_declarator;
use crate::cython::format_c_visibility;
use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause};
use crate::statement::stmt_class_def::format_definition_decorators;
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCFunctionDef;

impl FormatNodeRule<StmtCFunctionDef> for FormatStmtCFunctionDef {
    fn fmt_fields(&self, item: &StmtCFunctionDef, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCFunctionDef {
            range: _,
            node_index: _,
            payload,
            body,
        } = item;
        let CFunctionDefPayload {
            return_type,
            declarator,
            decorator_list,
            kind,
            visibility,
            api,
            inline_count,
        } = &**payload;

        let comments = f.context().comments().clone();
        let header_comments =
            format_definition_decorators(item.into(), decorator_list, &comments, f)?;
        let header_start = decorator_list
            .last()
            .map_or_else(|| item.start(), Ranged::end);

        let header = format_with(|f| {
            match kind {
                CDefKind::Implicit => {}
                kind => write!(f, [token(kind.as_str()), space()])?,
            }
            format_c_visibility(*visibility, *api, f)?;
            for _ in 0..*inline_count {
                write!(f, [token("inline"), space()])?;
            }
            format_c_type_and_declarator(return_type.as_deref(), declarator, f)
        });

        clause(
            ClauseHeader::Cython(CythonClause::new_with_header_start(
                item,
                body,
                header_start,
                declarator.end(),
            )),
            &header,
            header_comments,
            body,
            SuiteKind::Function,
        )
        .fmt(f)?;

        empty_lines_before_trailing_comments(comments.trailing(item), NodeKind::StmtCFunctionDef)
            .fmt(f)
    }
}
