use ruff_formatter::write;
use ruff_python_ast::{CCallingConvention, CDeclarator, CDeclaratorPointer};

use crate::prelude::*;

#[derive(Default)]
pub struct FormatCDeclaratorPointer;

impl FormatNodeRule<CDeclaratorPointer> for FormatCDeclaratorPointer {
    fn fmt_fields(&self, item: &CDeclaratorPointer, f: &mut PyFormatter) -> FormatResult<()> {
        let CDeclaratorPointer {
            range: _,
            node_index: _,
            base,
            written_as_double,
            calling_convention,
        } = item;

        // The convention stays in front of the `*` it was written on, as in the
        // `(__cdecl *handler)(int)` of a function pointer. Cython rejects it after the `*`.
        if *calling_convention != CCallingConvention::Unspecified {
            write!(f, [token(calling_convention.as_str()), space()])?;
        }

        // `**argv` is a single token that produced two nested nodes, so when the outer node prints
        // `**` the inner node is the other half of that token and must not print a `*` of its own.
        let (stars, rest) = if *written_as_double {
            match &**base {
                CDeclarator::Pointer(inner) => ("**", &*inner.base),
                base => ("**", base),
            }
        } else {
            ("*", &**base)
        };

        token(stars).fmt(f)?;

        // `char * *p` is two tokens while `char **p` is one, and they nest the pointers the other
        // way round, so pointer tokens that were written apart are kept apart. Without the space
        // `char * **p` would collapse to `char ***p`, which reparses as `**` followed by `*`.
        if matches!(rest, CDeclarator::Pointer(_)) {
            space().fmt(f)?;
        }

        rest.format().fmt(f)
    }
}
