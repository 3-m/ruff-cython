//! Helpers shared by every Cython rule that prints a base type followed by its declarators, as in
//! `cdef int *a, b[4]`.

use ruff_formatter::format_args;
use ruff_python_ast::{CDeclarator, CType};

use crate::prelude::*;

/// Writes a base type followed by the single declarator that wraps it, as in `int *p`.
///
/// Either half may be empty (`<int>x` has no declarator and `cdef spam` has no base type), and
/// the separating space is only written when both are present.
pub(crate) fn format_c_type_and_declarator(
    base_type: Option<&CType>,
    declarator: &CDeclarator,
    f: &mut PyFormatter,
) -> FormatResult<()> {
    if let Some(base_type) = base_type {
        base_type.format().fmt(f)?;
    }
    if !declarator.is_empty() {
        if base_type.is_some() {
            space().fmt(f)?;
        }
        declarator.format().fmt(f)?;
    }
    Ok(())
}

/// Writes one base type shared by several declarators, as in `cdef int *a, b[4]`.
///
/// Grouped declarators stay on one line: splitting them would either duplicate the base type or
/// change which pointer and array modifiers belong to which name.
pub(crate) fn format_c_type_and_declarators(
    base_type: Option<&CType>,
    declarators: &[CDeclarator],
    f: &mut PyFormatter,
) -> FormatResult<()> {
    if let Some(base_type) = base_type {
        base_type.format().fmt(f)?;
        if !declarators.is_empty() {
            space().fmt(f)?;
        }
    }

    f.join_with(format_args![token(","), space()])
        .entries(declarators.iter().map(AsFormat::format))
        .finish()
}
