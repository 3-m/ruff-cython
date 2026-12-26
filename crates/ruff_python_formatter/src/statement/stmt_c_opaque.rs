use ruff_formatter::FormatError;
use ruff_python_ast::StmtCOpaque;
use ruff_text_size::Ranged;

use crate::prelude::*;

#[derive(Default)]
pub struct FormatStmtCOpaque;

impl FormatNodeRule<StmtCOpaque> for FormatStmtCOpaque {
    fn fmt_fields(&self, item: &StmtCOpaque, f: &mut PyFormatter) -> FormatResult<()> {
        // A Python 2 statement such as `print x` is one logical line, so it is kept as written,
        // like an IPython escape command. A `def` with a Python 2 tuple parameter has an indented
        // body whose indentation would not follow the formatter's, so it is not formatted at all.
        if item.is_simple_statement() {
            // The node has no children, so a comment inside it is dangling and part of the copied
            // text.
            for comment in f.context().comments().dangling(item) {
                comment.mark_formatted();
            }
            source_text_slice(item.range()).fmt(f)
        } else {
            Err(FormatError::syntax_error(
                "Python 2 tuple parameters are not supported",
            ))
        }
    }
}
