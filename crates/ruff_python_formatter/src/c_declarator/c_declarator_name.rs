use ruff_formatter::write;
use ruff_python_ast::{CCallingConvention, CDeclaratorName};

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorName;

impl FormatNodeRule<CDeclaratorName> for FormatCDeclaratorName {
    fn fmt_fields(&self, item: &CDeclaratorName, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorName {
            range: _,
            node_index: _,
            name,
            cname,
            default,
            calling_convention,
        } = item;

        // A calling convention written directly before the name, as in
        // `cdef extern int __stdcall f(int)`, binds to that declarator rather than to the base type.
        match calling_convention {
            CCallingConvention::Unspecified => {}
            convention => write!(f, [token(convention.as_str()), space()])?,
        }

        if let Some(name) = name {
            name.format().fmt(f)?;
        }

        // The C name is copied into the generated C verbatim, so it is a string literal rather
        // than an identifier: `cdef int y "actual_c_name"`.
        if let Some(cname) = cname {
            write!(f, [space(), cname.format()])?;
        }

        if let Some(default) = default {
            write!(f, [space(), token("="), space(), default.format()])?;
        }

        Ok(())
    }
}
