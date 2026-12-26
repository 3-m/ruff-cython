use ruff_formatter::write;
use ruff_python_ast::{Stmt, StmtCProperty};
use ruff_text_size::Ranged;

use crate::prelude::*;
use crate::statement::clause::{ClauseHeader, CythonClause, clause, clause_header};
use crate::statement::suite::SuiteKind;

#[derive(Default)]
pub struct FormatStmtCProperty;

impl FormatNodeRule<StmtCProperty> for FormatStmtCProperty {
    fn fmt_fields(&self, item: &StmtCProperty, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCProperty {
            range: _,
            node_index: _,
            name,
            body,
        } = item;

        let comments = f.context().comments().clone();
        let header = format_with(|f| write!(f, [token("property"), space(), name.format()]));

        // Cython accepts `pass` in a property block only on the header line, as in
        // `property x: pass`, and rejects it on its own line in an indented body. An own-line
        // comment before the `pass`, or a comment after the colon, cannot be kept on one line, so
        // those keep the indented form.
        if let [pass @ Stmt::Pass(_)] = body.as_slice()
            && comments.dangling(item).is_empty()
            && comments.leading(pass).is_empty()
        {
            return write!(
                f,
                [
                    clause_header(
                        ClauseHeader::Cython(CythonClause::new(item, body, name.end())),
                        &[],
                        &header,
                    ),
                    space(),
                    pass.format(),
                ]
            );
        }

        clause(
            ClauseHeader::Cython(CythonClause::new(item, body, name.end())),
            &header,
            comments.dangling(item),
            body,
            SuiteKind::Class,
        )
        .fmt(f)
    }
}
