use ruff_formatter::{FormatOwnedWithRule, FormatRefWithRule, FormatRule};
use ruff_python_ast::CDeclarator;

use crate::prelude::*;

pub(crate) mod c_declarator_array;
pub(crate) mod c_declarator_function;
pub(crate) mod c_declarator_grouped;
pub(crate) mod c_declarator_name;
pub(crate) mod c_declarator_operator;
pub(crate) mod c_declarator_pointer;
pub(crate) mod c_declarator_qualified;
pub(crate) mod c_declarator_reference;

#[derive(Default)]
pub struct FormatCDeclarator;

impl FormatRule<CDeclarator, PyFormatContext<'_>> for FormatCDeclarator {
    fn fmt(&self, item: &CDeclarator, f: &mut PyFormatter) -> FormatResult<()> {
        match item {
            CDeclarator::Name(declarator) => declarator.format().fmt(f),
            CDeclarator::Operator(declarator) => declarator.format().fmt(f),
            CDeclarator::Pointer(declarator) => declarator.format().fmt(f),
            CDeclarator::Qualified(declarator) => declarator.format().fmt(f),
            CDeclarator::Reference(declarator) => declarator.format().fmt(f),
            CDeclarator::Array(declarator) => declarator.format().fmt(f),
            CDeclarator::Function(declarator) => declarator.format().fmt(f),
            CDeclarator::Grouped(declarator) => declarator.format().fmt(f),
        }
    }
}

impl<'ast> AsFormat<PyFormatContext<'ast>> for CDeclarator {
    type Format<'a> = FormatRefWithRule<'a, CDeclarator, FormatCDeclarator, PyFormatContext<'ast>>;

    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, FormatCDeclarator)
    }
}

impl<'ast> IntoFormat<PyFormatContext<'ast>> for CDeclarator {
    type Format = FormatOwnedWithRule<CDeclarator, FormatCDeclarator, PyFormatContext<'ast>>;

    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, FormatCDeclarator)
    }
}
