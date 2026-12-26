use ruff_formatter::write;
use ruff_python_ast::{CCallingConvention, CDeclaratorReference};

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorReference;

impl FormatNodeRule<CDeclaratorReference> for FormatCDeclaratorReference {
    fn fmt_fields(&self, item: &CDeclaratorReference, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorReference {
            range: _,
            node_index: _,
            base,
            is_rvalue,
            calling_convention,
        } = item;

        // The convention stays in front of the `&` it was written on.
        if *calling_convention != CCallingConvention::Unspecified {
            write!(f, [token(calling_convention.as_str()), space()])?;
        }

        let operator = if *is_rvalue { "&&" } else { "&" };

        write!(f, [token(operator), base.format()])
    }
}
