use ruff_formatter::write;
use ruff_python_ast::{CNoneCheck, CParameterType, Identifier};

use crate::cython::format_c_type_and_declarator;
use crate::prelude::*;

#[derive(Default)]
pub struct FormatCParameterType;

impl FormatNodeRule<CParameterType> for FormatCParameterType {
    fn fmt_fields(&self, item: &CParameterType, f: &mut PyFormatter) -> FormatResult<()> {
        let CParameterType {
            range: _,
            node_index: _,
            base_type,
            declarator,
            none_check,
        } = item;

        if let Some(declarator) = declarator {
            format_c_type_and_declarator(base_type.as_deref(), declarator, f)?;
        } else if let Some(base_type) = base_type {
            base_type.format().fmt(f)?;
        }

        format_none_check(*none_check, f)
    }
}

pub(crate) fn format_c_parameter_type(
    item: &CParameterType,
    name: &Identifier,
    f: &mut PyFormatter,
) -> FormatResult<()> {
    if let Some(declarator) = &item.declarator {
        format_c_type_and_declarator(item.base_type.as_deref(), declarator, f)?;
    } else {
        if let Some(base_type) = &item.base_type {
            write!(f, [base_type.format(), space()])?;
        }
        name.format().fmt(f)?;
    }

    format_none_check(item.none_check, f)
}

fn format_none_check(none_check: CNoneCheck, f: &mut PyFormatter) -> FormatResult<()> {
    match none_check {
        CNoneCheck::Unspecified => Ok(()),
        CNoneCheck::NotNone => write!(f, [space(), token("not"), space(), token("None")]),
        CNoneCheck::OrNone => write!(f, [space(), token("or"), space(), token("None")]),
    }
}
