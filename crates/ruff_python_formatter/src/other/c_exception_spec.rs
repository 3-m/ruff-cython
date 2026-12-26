use ruff_formatter::write;
use ruff_python_ast::{CExceptionKind, CExceptionSpec, CPlusHandler};

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCExceptionSpec;

impl FormatNodeRule<CExceptionSpec> for FormatCExceptionSpec {
    fn fmt_fields(&self, item: &CExceptionSpec, f: &mut PyFormatter) -> FormatResult<()> {
        let CExceptionSpec {
            range: _,
            node_index: _,
            kind,
        } = item;

        match kind {
            CExceptionKind::NoExcept => token("noexcept").fmt(f),
            CExceptionKind::Star => write!(f, [token("except"), space(), token("*")]),
            CExceptionKind::Value { value, check } => {
                token("except").fmt(f)?;
                if *check {
                    token("?").fmt(f)?;
                }
                write!(f, [space(), value.format()])
            }
            CExceptionKind::Plus { handler } => {
                write!(f, [token("except"), space(), token("+")])?;
                // The handler sits tight against the `+`: `except +handler` names a C++ handler,
                // while `except + nogil` is the default translation followed by `nogil`.
                match handler {
                    None => Ok(()),
                    Some(CPlusHandler::Star) => token("*").fmt(f),
                    Some(CPlusHandler::Name(name)) => name.format().fmt(f),
                }
            }
        }
    }
}
