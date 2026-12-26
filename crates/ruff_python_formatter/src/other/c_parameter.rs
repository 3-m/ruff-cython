use ruff_formatter::write;
use ruff_python_ast::{CNoneCheck, CParameter, CPxdDefault};

use crate::cython::format_c_type_and_declarator;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatCParameter;

impl FormatNodeRule<CParameter> for FormatCParameter {
    fn fmt_fields(&self, item: &CParameter, f: &mut PyFormatter) -> FormatResult<()> {
        let CParameter {
            range: _,
            node_index: _,
            base_type,
            declarator,
            annotation,
            default,
            pxd_default,
            none_check,
            kw_only: _,
            pos_only: _,
        } = item;

        // The `*` and `/` markers are written by the signature, which is the only place that can
        // see where one group of parameters ends and the next begins.

        format_c_type_and_declarator(base_type.as_deref(), declarator, f)?;

        match none_check {
            CNoneCheck::Unspecified => {}
            CNoneCheck::NotNone => write!(f, [space(), token("not"), space(), token("None")])?,
            CNoneCheck::OrNone => write!(f, [space(), token("or"), space(), token("None")])?,
        }

        if let Some(annotation) = annotation {
            write!(f, [token(":"), space(), annotation.format()])?;
        }

        match pxd_default {
            CPxdDefault::Unspecified => {}
            CPxdDefault::Star => write!(f, [token("="), token("*")])?,
            CPxdDefault::Question => write!(f, [token("="), token("?")])?,
        }

        if let Some(default) = default {
            // A parameter that carries a C type or no type at all spells its default the C way,
            // with no spaces: `int minimum=0`. A PEP 484 annotation makes it a Python parameter
            // and Ruff's Python spacing applies: `limit: int = 10`.
            if annotation.is_some() {
                write!(f, [space(), token("="), space(), default.format()])?;
            } else {
                write!(f, [token("="), default.format()])?;
            }
        }

        Ok(())
    }
}
