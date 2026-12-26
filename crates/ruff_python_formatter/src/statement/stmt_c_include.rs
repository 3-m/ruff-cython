use ruff_formatter::write;
use ruff_python_ast::{CPathLiteral, StmtCInclude};

use crate::prelude::*;

#[derive(Default)]
pub struct FormatStmtCInclude;

impl FormatNodeRule<StmtCInclude> for FormatStmtCInclude {
    fn fmt_fields(&self, item: &StmtCInclude, f: &mut PyFormatter) -> FormatResult<()> {
        let StmtCInclude {
            range: _,
            node_index: _,
            path,
        } = item;

        write!(f, [token("include"), space()])?;
        // A byte string such as `b"helpers.pxi"` is kept as written.
        match &**path {
            CPathLiteral::String(string) => string.format().fmt(f),
            CPathLiteral::Bytes(bytes) => bytes.format().fmt(f),
        }
    }
}
