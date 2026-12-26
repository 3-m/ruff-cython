use ruff_formatter::{FormatOwnedWithRule, FormatRefWithRule, FormatRule};
use ruff_python_ast::{CType, CTypeArgument};

use crate::prelude::*;

pub(crate) mod c_type_grouped;
pub(crate) mod c_type_id;
pub(crate) mod c_type_keyword;
pub(crate) mod c_type_memory_view;
pub(crate) mod c_type_name;
pub(crate) mod c_type_nested;
pub(crate) mod c_type_qualified;
pub(crate) mod c_type_templated;
pub(crate) mod c_type_tuple;

#[derive(Default)]
pub struct FormatCType;

impl FormatRule<CType, PyFormatContext<'_>> for FormatCType {
    fn fmt(&self, item: &CType, f: &mut PyFormatter) -> FormatResult<()> {
        match item {
            CType::Name(ty) => ty.format().fmt(f),
            CType::Qualified(ty) => ty.format().fmt(f),
            CType::Grouped(ty) => ty.format().fmt(f),
            CType::Tuple(ty) => ty.format().fmt(f),
            CType::Templated(ty) => ty.format().fmt(f),
            CType::MemoryView(ty) => ty.format().fmt(f),
            CType::Nested(ty) => ty.format().fmt(f),
        }
    }
}

impl<'ast> AsFormat<PyFormatContext<'ast>> for CType {
    type Format<'a> = FormatRefWithRule<'a, CType, FormatCType, PyFormatContext<'ast>>;

    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, FormatCType)
    }
}

impl<'ast> IntoFormat<PyFormatContext<'ast>> for CType {
    type Format = FormatOwnedWithRule<CType, FormatCType, PyFormatContext<'ast>>;

    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, FormatCType)
    }
}

#[derive(Default)]
pub struct FormatCTypeArgument;

impl FormatRule<CTypeArgument, PyFormatContext<'_>> for FormatCTypeArgument {
    fn fmt(&self, item: &CTypeArgument, f: &mut PyFormatter) -> FormatResult<()> {
        match item {
            CTypeArgument::Type(ty) => ty.format().fmt(f),
            CTypeArgument::Value(expr) => expr.format().fmt(f),
        }
    }
}

impl<'ast> AsFormat<PyFormatContext<'ast>> for CTypeArgument {
    type Format<'a> =
        FormatRefWithRule<'a, CTypeArgument, FormatCTypeArgument, PyFormatContext<'ast>>;

    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, FormatCTypeArgument)
    }
}

impl<'ast> IntoFormat<PyFormatContext<'ast>> for CTypeArgument {
    type Format = FormatOwnedWithRule<CTypeArgument, FormatCTypeArgument, PyFormatContext<'ast>>;

    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, FormatCTypeArgument)
    }
}
