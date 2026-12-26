//! This is a generated file. Don't modify it by hand! Run `crates/ruff_python_formatter/generate.py` to re-generate the file.
#![allow(unknown_lints, clippy::default_constructed_unit_structs)]

use crate::context::PyFormatContext;
use crate::{AsFormat, FormatNodeRule, IntoFormat, PyFormatter};
use ruff_formatter::{FormatOwnedWithRule, FormatRefWithRule, FormatResult, FormatRule};
use ruff_python_ast as ast;

impl FormatRule<ast::ModModule, PyFormatContext<'_>>
    for crate::module::mod_module::FormatModModule
{
    #[inline]
    fn fmt(&self, node: &ast::ModModule, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ModModule>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ModModule {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ModModule,
        crate::module::mod_module::FormatModModule,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::module::mod_module::FormatModModule::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ModModule {
    type Format = FormatOwnedWithRule<
        ast::ModModule,
        crate::module::mod_module::FormatModModule,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::module::mod_module::FormatModModule::default())
    }
}

impl FormatRule<ast::ModExpression, PyFormatContext<'_>>
    for crate::module::mod_expression::FormatModExpression
{
    #[inline]
    fn fmt(&self, node: &ast::ModExpression, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ModExpression>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ModExpression {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ModExpression,
        crate::module::mod_expression::FormatModExpression,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::module::mod_expression::FormatModExpression::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ModExpression {
    type Format = FormatOwnedWithRule<
        ast::ModExpression,
        crate::module::mod_expression::FormatModExpression,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::module::mod_expression::FormatModExpression::default(),
        )
    }
}

impl FormatRule<ast::StmtFunctionDef, PyFormatContext<'_>>
    for crate::statement::stmt_function_def::FormatStmtFunctionDef
{
    #[inline]
    fn fmt(&self, node: &ast::StmtFunctionDef, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtFunctionDef>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtFunctionDef {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtFunctionDef,
        crate::statement::stmt_function_def::FormatStmtFunctionDef,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_function_def::FormatStmtFunctionDef::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtFunctionDef {
    type Format = FormatOwnedWithRule<
        ast::StmtFunctionDef,
        crate::statement::stmt_function_def::FormatStmtFunctionDef,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_function_def::FormatStmtFunctionDef::default(),
        )
    }
}

impl FormatRule<ast::StmtClassDef, PyFormatContext<'_>>
    for crate::statement::stmt_class_def::FormatStmtClassDef
{
    #[inline]
    fn fmt(&self, node: &ast::StmtClassDef, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtClassDef>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtClassDef {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtClassDef,
        crate::statement::stmt_class_def::FormatStmtClassDef,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_class_def::FormatStmtClassDef::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtClassDef {
    type Format = FormatOwnedWithRule<
        ast::StmtClassDef,
        crate::statement::stmt_class_def::FormatStmtClassDef,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_class_def::FormatStmtClassDef::default(),
        )
    }
}

impl FormatRule<ast::StmtReturn, PyFormatContext<'_>>
    for crate::statement::stmt_return::FormatStmtReturn
{
    #[inline]
    fn fmt(&self, node: &ast::StmtReturn, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtReturn>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtReturn {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtReturn,
        crate::statement::stmt_return::FormatStmtReturn,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_return::FormatStmtReturn::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtReturn {
    type Format = FormatOwnedWithRule<
        ast::StmtReturn,
        crate::statement::stmt_return::FormatStmtReturn,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_return::FormatStmtReturn::default(),
        )
    }
}

impl FormatRule<ast::StmtDelete, PyFormatContext<'_>>
    for crate::statement::stmt_delete::FormatStmtDelete
{
    #[inline]
    fn fmt(&self, node: &ast::StmtDelete, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtDelete>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtDelete {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtDelete,
        crate::statement::stmt_delete::FormatStmtDelete,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_delete::FormatStmtDelete::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtDelete {
    type Format = FormatOwnedWithRule<
        ast::StmtDelete,
        crate::statement::stmt_delete::FormatStmtDelete,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_delete::FormatStmtDelete::default(),
        )
    }
}

impl FormatRule<ast::StmtTypeAlias, PyFormatContext<'_>>
    for crate::statement::stmt_type_alias::FormatStmtTypeAlias
{
    #[inline]
    fn fmt(&self, node: &ast::StmtTypeAlias, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtTypeAlias>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtTypeAlias {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtTypeAlias,
        crate::statement::stmt_type_alias::FormatStmtTypeAlias,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_type_alias::FormatStmtTypeAlias::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtTypeAlias {
    type Format = FormatOwnedWithRule<
        ast::StmtTypeAlias,
        crate::statement::stmt_type_alias::FormatStmtTypeAlias,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_type_alias::FormatStmtTypeAlias::default(),
        )
    }
}

impl FormatRule<ast::StmtAssign, PyFormatContext<'_>>
    for crate::statement::stmt_assign::FormatStmtAssign
{
    #[inline]
    fn fmt(&self, node: &ast::StmtAssign, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtAssign>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtAssign {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtAssign,
        crate::statement::stmt_assign::FormatStmtAssign,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_assign::FormatStmtAssign::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtAssign {
    type Format = FormatOwnedWithRule<
        ast::StmtAssign,
        crate::statement::stmt_assign::FormatStmtAssign,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_assign::FormatStmtAssign::default(),
        )
    }
}

impl FormatRule<ast::StmtAugAssign, PyFormatContext<'_>>
    for crate::statement::stmt_aug_assign::FormatStmtAugAssign
{
    #[inline]
    fn fmt(&self, node: &ast::StmtAugAssign, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtAugAssign>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtAugAssign {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtAugAssign,
        crate::statement::stmt_aug_assign::FormatStmtAugAssign,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_aug_assign::FormatStmtAugAssign::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtAugAssign {
    type Format = FormatOwnedWithRule<
        ast::StmtAugAssign,
        crate::statement::stmt_aug_assign::FormatStmtAugAssign,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_aug_assign::FormatStmtAugAssign::default(),
        )
    }
}

impl FormatRule<ast::StmtAnnAssign, PyFormatContext<'_>>
    for crate::statement::stmt_ann_assign::FormatStmtAnnAssign
{
    #[inline]
    fn fmt(&self, node: &ast::StmtAnnAssign, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtAnnAssign>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtAnnAssign {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtAnnAssign,
        crate::statement::stmt_ann_assign::FormatStmtAnnAssign,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_ann_assign::FormatStmtAnnAssign::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtAnnAssign {
    type Format = FormatOwnedWithRule<
        ast::StmtAnnAssign,
        crate::statement::stmt_ann_assign::FormatStmtAnnAssign,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_ann_assign::FormatStmtAnnAssign::default(),
        )
    }
}

impl FormatRule<ast::StmtFor, PyFormatContext<'_>> for crate::statement::stmt_for::FormatStmtFor {
    #[inline]
    fn fmt(&self, node: &ast::StmtFor, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtFor>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtFor {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtFor,
        crate::statement::stmt_for::FormatStmtFor,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::statement::stmt_for::FormatStmtFor::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtFor {
    type Format = FormatOwnedWithRule<
        ast::StmtFor,
        crate::statement::stmt_for::FormatStmtFor,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::statement::stmt_for::FormatStmtFor::default())
    }
}

impl FormatRule<ast::StmtWhile, PyFormatContext<'_>>
    for crate::statement::stmt_while::FormatStmtWhile
{
    #[inline]
    fn fmt(&self, node: &ast::StmtWhile, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtWhile>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtWhile {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtWhile,
        crate::statement::stmt_while::FormatStmtWhile,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_while::FormatStmtWhile::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtWhile {
    type Format = FormatOwnedWithRule<
        ast::StmtWhile,
        crate::statement::stmt_while::FormatStmtWhile,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_while::FormatStmtWhile::default(),
        )
    }
}

impl FormatRule<ast::StmtIf, PyFormatContext<'_>> for crate::statement::stmt_if::FormatStmtIf {
    #[inline]
    fn fmt(&self, node: &ast::StmtIf, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtIf>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtIf {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtIf,
        crate::statement::stmt_if::FormatStmtIf,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::statement::stmt_if::FormatStmtIf::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtIf {
    type Format = FormatOwnedWithRule<
        ast::StmtIf,
        crate::statement::stmt_if::FormatStmtIf,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::statement::stmt_if::FormatStmtIf::default())
    }
}

impl FormatRule<ast::StmtWith, PyFormatContext<'_>>
    for crate::statement::stmt_with::FormatStmtWith
{
    #[inline]
    fn fmt(&self, node: &ast::StmtWith, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtWith>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtWith {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtWith,
        crate::statement::stmt_with::FormatStmtWith,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::statement::stmt_with::FormatStmtWith::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtWith {
    type Format = FormatOwnedWithRule<
        ast::StmtWith,
        crate::statement::stmt_with::FormatStmtWith,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::statement::stmt_with::FormatStmtWith::default())
    }
}

impl FormatRule<ast::StmtMatch, PyFormatContext<'_>>
    for crate::statement::stmt_match::FormatStmtMatch
{
    #[inline]
    fn fmt(&self, node: &ast::StmtMatch, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtMatch>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtMatch {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtMatch,
        crate::statement::stmt_match::FormatStmtMatch,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_match::FormatStmtMatch::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtMatch {
    type Format = FormatOwnedWithRule<
        ast::StmtMatch,
        crate::statement::stmt_match::FormatStmtMatch,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_match::FormatStmtMatch::default(),
        )
    }
}

impl FormatRule<ast::StmtRaise, PyFormatContext<'_>>
    for crate::statement::stmt_raise::FormatStmtRaise
{
    #[inline]
    fn fmt(&self, node: &ast::StmtRaise, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtRaise>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtRaise {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtRaise,
        crate::statement::stmt_raise::FormatStmtRaise,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_raise::FormatStmtRaise::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtRaise {
    type Format = FormatOwnedWithRule<
        ast::StmtRaise,
        crate::statement::stmt_raise::FormatStmtRaise,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_raise::FormatStmtRaise::default(),
        )
    }
}

impl FormatRule<ast::StmtTry, PyFormatContext<'_>> for crate::statement::stmt_try::FormatStmtTry {
    #[inline]
    fn fmt(&self, node: &ast::StmtTry, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtTry>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtTry {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtTry,
        crate::statement::stmt_try::FormatStmtTry,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::statement::stmt_try::FormatStmtTry::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtTry {
    type Format = FormatOwnedWithRule<
        ast::StmtTry,
        crate::statement::stmt_try::FormatStmtTry,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::statement::stmt_try::FormatStmtTry::default())
    }
}

impl FormatRule<ast::StmtAssert, PyFormatContext<'_>>
    for crate::statement::stmt_assert::FormatStmtAssert
{
    #[inline]
    fn fmt(&self, node: &ast::StmtAssert, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtAssert>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtAssert {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtAssert,
        crate::statement::stmt_assert::FormatStmtAssert,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_assert::FormatStmtAssert::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtAssert {
    type Format = FormatOwnedWithRule<
        ast::StmtAssert,
        crate::statement::stmt_assert::FormatStmtAssert,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_assert::FormatStmtAssert::default(),
        )
    }
}

impl FormatRule<ast::StmtImport, PyFormatContext<'_>>
    for crate::statement::stmt_import::FormatStmtImport
{
    #[inline]
    fn fmt(&self, node: &ast::StmtImport, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtImport>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtImport {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtImport,
        crate::statement::stmt_import::FormatStmtImport,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_import::FormatStmtImport::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtImport {
    type Format = FormatOwnedWithRule<
        ast::StmtImport,
        crate::statement::stmt_import::FormatStmtImport,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_import::FormatStmtImport::default(),
        )
    }
}

impl FormatRule<ast::StmtImportFrom, PyFormatContext<'_>>
    for crate::statement::stmt_import_from::FormatStmtImportFrom
{
    #[inline]
    fn fmt(&self, node: &ast::StmtImportFrom, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtImportFrom>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtImportFrom {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtImportFrom,
        crate::statement::stmt_import_from::FormatStmtImportFrom,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_import_from::FormatStmtImportFrom::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtImportFrom {
    type Format = FormatOwnedWithRule<
        ast::StmtImportFrom,
        crate::statement::stmt_import_from::FormatStmtImportFrom,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_import_from::FormatStmtImportFrom::default(),
        )
    }
}

impl FormatRule<ast::StmtCImport, PyFormatContext<'_>>
    for crate::statement::stmt_c_import::FormatStmtCImport
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCImport, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCImport>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCImport {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCImport,
        crate::statement::stmt_c_import::FormatStmtCImport,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_import::FormatStmtCImport::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCImport {
    type Format = FormatOwnedWithRule<
        ast::StmtCImport,
        crate::statement::stmt_c_import::FormatStmtCImport,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_import::FormatStmtCImport::default(),
        )
    }
}

impl FormatRule<ast::StmtCImportFrom, PyFormatContext<'_>>
    for crate::statement::stmt_c_import_from::FormatStmtCImportFrom
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCImportFrom, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCImportFrom>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCImportFrom {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCImportFrom,
        crate::statement::stmt_c_import_from::FormatStmtCImportFrom,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_import_from::FormatStmtCImportFrom::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCImportFrom {
    type Format = FormatOwnedWithRule<
        ast::StmtCImportFrom,
        crate::statement::stmt_c_import_from::FormatStmtCImportFrom,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_import_from::FormatStmtCImportFrom::default(),
        )
    }
}

impl FormatRule<ast::StmtCDecl, PyFormatContext<'_>>
    for crate::statement::stmt_c_decl::FormatStmtCDecl
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCDecl, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCDecl>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCDecl {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCDecl,
        crate::statement::stmt_c_decl::FormatStmtCDecl,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_decl::FormatStmtCDecl::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCDecl {
    type Format = FormatOwnedWithRule<
        ast::StmtCDecl,
        crate::statement::stmt_c_decl::FormatStmtCDecl,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_decl::FormatStmtCDecl::default(),
        )
    }
}

impl FormatRule<ast::StmtCFunctionDef, PyFormatContext<'_>>
    for crate::statement::stmt_c_function_def::FormatStmtCFunctionDef
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCFunctionDef, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCFunctionDef>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCFunctionDef {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCFunctionDef,
        crate::statement::stmt_c_function_def::FormatStmtCFunctionDef,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_function_def::FormatStmtCFunctionDef::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCFunctionDef {
    type Format = FormatOwnedWithRule<
        ast::StmtCFunctionDef,
        crate::statement::stmt_c_function_def::FormatStmtCFunctionDef,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_function_def::FormatStmtCFunctionDef::default(),
        )
    }
}

impl FormatRule<ast::StmtCDefBlock, PyFormatContext<'_>>
    for crate::statement::stmt_c_def_block::FormatStmtCDefBlock
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCDefBlock, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCDefBlock>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCDefBlock {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCDefBlock,
        crate::statement::stmt_c_def_block::FormatStmtCDefBlock,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_def_block::FormatStmtCDefBlock::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCDefBlock {
    type Format = FormatOwnedWithRule<
        ast::StmtCDefBlock,
        crate::statement::stmt_c_def_block::FormatStmtCDefBlock,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_def_block::FormatStmtCDefBlock::default(),
        )
    }
}

impl FormatRule<ast::StmtCExtern, PyFormatContext<'_>>
    for crate::statement::stmt_c_extern::FormatStmtCExtern
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCExtern, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCExtern>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCExtern {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCExtern,
        crate::statement::stmt_c_extern::FormatStmtCExtern,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_extern::FormatStmtCExtern::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCExtern {
    type Format = FormatOwnedWithRule<
        ast::StmtCExtern,
        crate::statement::stmt_c_extern::FormatStmtCExtern,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_extern::FormatStmtCExtern::default(),
        )
    }
}

impl FormatRule<ast::StmtCTypedef, PyFormatContext<'_>>
    for crate::statement::stmt_c_typedef::FormatStmtCTypedef
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCTypedef, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCTypedef>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCTypedef {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCTypedef,
        crate::statement::stmt_c_typedef::FormatStmtCTypedef,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_typedef::FormatStmtCTypedef::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCTypedef {
    type Format = FormatOwnedWithRule<
        ast::StmtCTypedef,
        crate::statement::stmt_c_typedef::FormatStmtCTypedef,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_typedef::FormatStmtCTypedef::default(),
        )
    }
}

impl FormatRule<ast::StmtCStruct, PyFormatContext<'_>>
    for crate::statement::stmt_c_struct::FormatStmtCStruct
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCStruct, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCStruct>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCStruct {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCStruct,
        crate::statement::stmt_c_struct::FormatStmtCStruct,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_struct::FormatStmtCStruct::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCStruct {
    type Format = FormatOwnedWithRule<
        ast::StmtCStruct,
        crate::statement::stmt_c_struct::FormatStmtCStruct,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_struct::FormatStmtCStruct::default(),
        )
    }
}

impl FormatRule<ast::StmtCEnum, PyFormatContext<'_>>
    for crate::statement::stmt_c_enum::FormatStmtCEnum
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCEnum, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCEnum>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCEnum {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCEnum,
        crate::statement::stmt_c_enum::FormatStmtCEnum,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_enum::FormatStmtCEnum::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCEnum {
    type Format = FormatOwnedWithRule<
        ast::StmtCEnum,
        crate::statement::stmt_c_enum::FormatStmtCEnum,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_enum::FormatStmtCEnum::default(),
        )
    }
}

impl FormatRule<ast::StmtCFused, PyFormatContext<'_>>
    for crate::statement::stmt_c_fused::FormatStmtCFused
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCFused, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCFused>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCFused {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCFused,
        crate::statement::stmt_c_fused::FormatStmtCFused,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_fused::FormatStmtCFused::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCFused {
    type Format = FormatOwnedWithRule<
        ast::StmtCFused,
        crate::statement::stmt_c_fused::FormatStmtCFused,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_fused::FormatStmtCFused::default(),
        )
    }
}

impl FormatRule<ast::StmtCppClass, PyFormatContext<'_>>
    for crate::statement::stmt_cpp_class::FormatStmtCppClass
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCppClass, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCppClass>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCppClass {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCppClass,
        crate::statement::stmt_cpp_class::FormatStmtCppClass,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_cpp_class::FormatStmtCppClass::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCppClass {
    type Format = FormatOwnedWithRule<
        ast::StmtCppClass,
        crate::statement::stmt_cpp_class::FormatStmtCppClass,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_cpp_class::FormatStmtCppClass::default(),
        )
    }
}

impl FormatRule<ast::StmtCClassDef, PyFormatContext<'_>>
    for crate::statement::stmt_c_class_def::FormatStmtCClassDef
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCClassDef, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCClassDef>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCClassDef {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCClassDef,
        crate::statement::stmt_c_class_def::FormatStmtCClassDef,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_class_def::FormatStmtCClassDef::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCClassDef {
    type Format = FormatOwnedWithRule<
        ast::StmtCClassDef,
        crate::statement::stmt_c_class_def::FormatStmtCClassDef,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_class_def::FormatStmtCClassDef::default(),
        )
    }
}

impl FormatRule<ast::StmtCProperty, PyFormatContext<'_>>
    for crate::statement::stmt_c_property::FormatStmtCProperty
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCProperty, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCProperty>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCProperty {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCProperty,
        crate::statement::stmt_c_property::FormatStmtCProperty,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_property::FormatStmtCProperty::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCProperty {
    type Format = FormatOwnedWithRule<
        ast::StmtCProperty,
        crate::statement::stmt_c_property::FormatStmtCProperty,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_property::FormatStmtCProperty::default(),
        )
    }
}

impl FormatRule<ast::StmtCInclude, PyFormatContext<'_>>
    for crate::statement::stmt_c_include::FormatStmtCInclude
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCInclude, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCInclude>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCInclude {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCInclude,
        crate::statement::stmt_c_include::FormatStmtCInclude,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_include::FormatStmtCInclude::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCInclude {
    type Format = FormatOwnedWithRule<
        ast::StmtCInclude,
        crate::statement::stmt_c_include::FormatStmtCInclude,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_include::FormatStmtCInclude::default(),
        )
    }
}

impl FormatRule<ast::StmtCompileTimeDef, PyFormatContext<'_>>
    for crate::statement::stmt_compile_time_def::FormatStmtCompileTimeDef
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCompileTimeDef, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCompileTimeDef>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCompileTimeDef {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCompileTimeDef,
        crate::statement::stmt_compile_time_def::FormatStmtCompileTimeDef,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_compile_time_def::FormatStmtCompileTimeDef::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCompileTimeDef {
    type Format = FormatOwnedWithRule<
        ast::StmtCompileTimeDef,
        crate::statement::stmt_compile_time_def::FormatStmtCompileTimeDef,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_compile_time_def::FormatStmtCompileTimeDef::default(),
        )
    }
}

impl FormatRule<ast::StmtCompileTimeIf, PyFormatContext<'_>>
    for crate::statement::stmt_compile_time_if::FormatStmtCompileTimeIf
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCompileTimeIf, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCompileTimeIf>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCompileTimeIf {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCompileTimeIf,
        crate::statement::stmt_compile_time_if::FormatStmtCompileTimeIf,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_compile_time_if::FormatStmtCompileTimeIf::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCompileTimeIf {
    type Format = FormatOwnedWithRule<
        ast::StmtCompileTimeIf,
        crate::statement::stmt_compile_time_if::FormatStmtCompileTimeIf,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_compile_time_if::FormatStmtCompileTimeIf::default(),
        )
    }
}

impl FormatRule<ast::StmtCForFrom, PyFormatContext<'_>>
    for crate::statement::stmt_c_for_from::FormatStmtCForFrom
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCForFrom, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCForFrom>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCForFrom {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCForFrom,
        crate::statement::stmt_c_for_from::FormatStmtCForFrom,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_for_from::FormatStmtCForFrom::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCForFrom {
    type Format = FormatOwnedWithRule<
        ast::StmtCForFrom,
        crate::statement::stmt_c_for_from::FormatStmtCForFrom,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_for_from::FormatStmtCForFrom::default(),
        )
    }
}

impl FormatRule<ast::StmtCWithTemplate, PyFormatContext<'_>>
    for crate::statement::stmt_c_with_template::FormatStmtCWithTemplate
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCWithTemplate, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCWithTemplate>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCWithTemplate {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCWithTemplate,
        crate::statement::stmt_c_with_template::FormatStmtCWithTemplate,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_with_template::FormatStmtCWithTemplate::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCWithTemplate {
    type Format = FormatOwnedWithRule<
        ast::StmtCWithTemplate,
        crate::statement::stmt_c_with_template::FormatStmtCWithTemplate,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_with_template::FormatStmtCWithTemplate::default(),
        )
    }
}

impl FormatRule<ast::StmtCOpaque, PyFormatContext<'_>>
    for crate::statement::stmt_c_opaque::FormatStmtCOpaque
{
    #[inline]
    fn fmt(&self, node: &ast::StmtCOpaque, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtCOpaque>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtCOpaque {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtCOpaque,
        crate::statement::stmt_c_opaque::FormatStmtCOpaque,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_c_opaque::FormatStmtCOpaque::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtCOpaque {
    type Format = FormatOwnedWithRule<
        ast::StmtCOpaque,
        crate::statement::stmt_c_opaque::FormatStmtCOpaque,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_c_opaque::FormatStmtCOpaque::default(),
        )
    }
}

impl FormatRule<ast::StmtGlobal, PyFormatContext<'_>>
    for crate::statement::stmt_global::FormatStmtGlobal
{
    #[inline]
    fn fmt(&self, node: &ast::StmtGlobal, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtGlobal>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtGlobal {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtGlobal,
        crate::statement::stmt_global::FormatStmtGlobal,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_global::FormatStmtGlobal::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtGlobal {
    type Format = FormatOwnedWithRule<
        ast::StmtGlobal,
        crate::statement::stmt_global::FormatStmtGlobal,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_global::FormatStmtGlobal::default(),
        )
    }
}

impl FormatRule<ast::StmtNonlocal, PyFormatContext<'_>>
    for crate::statement::stmt_nonlocal::FormatStmtNonlocal
{
    #[inline]
    fn fmt(&self, node: &ast::StmtNonlocal, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtNonlocal>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtNonlocal {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtNonlocal,
        crate::statement::stmt_nonlocal::FormatStmtNonlocal,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_nonlocal::FormatStmtNonlocal::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtNonlocal {
    type Format = FormatOwnedWithRule<
        ast::StmtNonlocal,
        crate::statement::stmt_nonlocal::FormatStmtNonlocal,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_nonlocal::FormatStmtNonlocal::default(),
        )
    }
}

impl FormatRule<ast::StmtExpr, PyFormatContext<'_>>
    for crate::statement::stmt_expr::FormatStmtExpr
{
    #[inline]
    fn fmt(&self, node: &ast::StmtExpr, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtExpr>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtExpr {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtExpr,
        crate::statement::stmt_expr::FormatStmtExpr,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::statement::stmt_expr::FormatStmtExpr::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtExpr {
    type Format = FormatOwnedWithRule<
        ast::StmtExpr,
        crate::statement::stmt_expr::FormatStmtExpr,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::statement::stmt_expr::FormatStmtExpr::default())
    }
}

impl FormatRule<ast::StmtPass, PyFormatContext<'_>>
    for crate::statement::stmt_pass::FormatStmtPass
{
    #[inline]
    fn fmt(&self, node: &ast::StmtPass, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtPass>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtPass {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtPass,
        crate::statement::stmt_pass::FormatStmtPass,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::statement::stmt_pass::FormatStmtPass::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtPass {
    type Format = FormatOwnedWithRule<
        ast::StmtPass,
        crate::statement::stmt_pass::FormatStmtPass,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::statement::stmt_pass::FormatStmtPass::default())
    }
}

impl FormatRule<ast::StmtBreak, PyFormatContext<'_>>
    for crate::statement::stmt_break::FormatStmtBreak
{
    #[inline]
    fn fmt(&self, node: &ast::StmtBreak, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtBreak>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtBreak {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtBreak,
        crate::statement::stmt_break::FormatStmtBreak,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_break::FormatStmtBreak::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtBreak {
    type Format = FormatOwnedWithRule<
        ast::StmtBreak,
        crate::statement::stmt_break::FormatStmtBreak,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_break::FormatStmtBreak::default(),
        )
    }
}

impl FormatRule<ast::StmtContinue, PyFormatContext<'_>>
    for crate::statement::stmt_continue::FormatStmtContinue
{
    #[inline]
    fn fmt(&self, node: &ast::StmtContinue, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtContinue>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtContinue {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtContinue,
        crate::statement::stmt_continue::FormatStmtContinue,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_continue::FormatStmtContinue::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtContinue {
    type Format = FormatOwnedWithRule<
        ast::StmtContinue,
        crate::statement::stmt_continue::FormatStmtContinue,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_continue::FormatStmtContinue::default(),
        )
    }
}

impl FormatRule<ast::StmtIpyEscapeCommand, PyFormatContext<'_>>
    for crate::statement::stmt_ipy_escape_command::FormatStmtIpyEscapeCommand
{
    #[inline]
    fn fmt(&self, node: &ast::StmtIpyEscapeCommand, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StmtIpyEscapeCommand>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StmtIpyEscapeCommand {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StmtIpyEscapeCommand,
        crate::statement::stmt_ipy_escape_command::FormatStmtIpyEscapeCommand,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::statement::stmt_ipy_escape_command::FormatStmtIpyEscapeCommand::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StmtIpyEscapeCommand {
    type Format = FormatOwnedWithRule<
        ast::StmtIpyEscapeCommand,
        crate::statement::stmt_ipy_escape_command::FormatStmtIpyEscapeCommand,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::statement::stmt_ipy_escape_command::FormatStmtIpyEscapeCommand::default(),
        )
    }
}

impl FormatRule<ast::ExprBoolOp, PyFormatContext<'_>>
    for crate::expression::expr_bool_op::FormatExprBoolOp
{
    #[inline]
    fn fmt(&self, node: &ast::ExprBoolOp, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprBoolOp>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprBoolOp {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprBoolOp,
        crate::expression::expr_bool_op::FormatExprBoolOp,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_bool_op::FormatExprBoolOp::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprBoolOp {
    type Format = FormatOwnedWithRule<
        ast::ExprBoolOp,
        crate::expression::expr_bool_op::FormatExprBoolOp,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_bool_op::FormatExprBoolOp::default(),
        )
    }
}

impl FormatRule<ast::ExprNamed, PyFormatContext<'_>>
    for crate::expression::expr_named::FormatExprNamed
{
    #[inline]
    fn fmt(&self, node: &ast::ExprNamed, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprNamed>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprNamed {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprNamed,
        crate::expression::expr_named::FormatExprNamed,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_named::FormatExprNamed::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprNamed {
    type Format = FormatOwnedWithRule<
        ast::ExprNamed,
        crate::expression::expr_named::FormatExprNamed,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_named::FormatExprNamed::default(),
        )
    }
}

impl FormatRule<ast::ExprBinOp, PyFormatContext<'_>>
    for crate::expression::expr_bin_op::FormatExprBinOp
{
    #[inline]
    fn fmt(&self, node: &ast::ExprBinOp, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprBinOp>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprBinOp {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprBinOp,
        crate::expression::expr_bin_op::FormatExprBinOp,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_bin_op::FormatExprBinOp::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprBinOp {
    type Format = FormatOwnedWithRule<
        ast::ExprBinOp,
        crate::expression::expr_bin_op::FormatExprBinOp,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_bin_op::FormatExprBinOp::default(),
        )
    }
}

impl FormatRule<ast::ExprUnaryOp, PyFormatContext<'_>>
    for crate::expression::expr_unary_op::FormatExprUnaryOp
{
    #[inline]
    fn fmt(&self, node: &ast::ExprUnaryOp, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprUnaryOp>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprUnaryOp {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprUnaryOp,
        crate::expression::expr_unary_op::FormatExprUnaryOp,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_unary_op::FormatExprUnaryOp::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprUnaryOp {
    type Format = FormatOwnedWithRule<
        ast::ExprUnaryOp,
        crate::expression::expr_unary_op::FormatExprUnaryOp,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_unary_op::FormatExprUnaryOp::default(),
        )
    }
}

impl FormatRule<ast::ExprLambda, PyFormatContext<'_>>
    for crate::expression::expr_lambda::FormatExprLambda
{
    #[inline]
    fn fmt(&self, node: &ast::ExprLambda, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprLambda>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprLambda {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprLambda,
        crate::expression::expr_lambda::FormatExprLambda,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_lambda::FormatExprLambda::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprLambda {
    type Format = FormatOwnedWithRule<
        ast::ExprLambda,
        crate::expression::expr_lambda::FormatExprLambda,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_lambda::FormatExprLambda::default(),
        )
    }
}

impl FormatRule<ast::ExprIf, PyFormatContext<'_>> for crate::expression::expr_if::FormatExprIf {
    #[inline]
    fn fmt(&self, node: &ast::ExprIf, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprIf>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprIf {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprIf,
        crate::expression::expr_if::FormatExprIf,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::expression::expr_if::FormatExprIf::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprIf {
    type Format = FormatOwnedWithRule<
        ast::ExprIf,
        crate::expression::expr_if::FormatExprIf,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::expression::expr_if::FormatExprIf::default())
    }
}

impl FormatRule<ast::ExprDict, PyFormatContext<'_>>
    for crate::expression::expr_dict::FormatExprDict
{
    #[inline]
    fn fmt(&self, node: &ast::ExprDict, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprDict>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprDict {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprDict,
        crate::expression::expr_dict::FormatExprDict,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_dict::FormatExprDict::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprDict {
    type Format = FormatOwnedWithRule<
        ast::ExprDict,
        crate::expression::expr_dict::FormatExprDict,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_dict::FormatExprDict::default(),
        )
    }
}

impl FormatRule<ast::ExprSet, PyFormatContext<'_>> for crate::expression::expr_set::FormatExprSet {
    #[inline]
    fn fmt(&self, node: &ast::ExprSet, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprSet>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprSet {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprSet,
        crate::expression::expr_set::FormatExprSet,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::expression::expr_set::FormatExprSet::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprSet {
    type Format = FormatOwnedWithRule<
        ast::ExprSet,
        crate::expression::expr_set::FormatExprSet,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::expression::expr_set::FormatExprSet::default())
    }
}

impl FormatRule<ast::ExprListComp, PyFormatContext<'_>>
    for crate::expression::expr_list_comp::FormatExprListComp
{
    #[inline]
    fn fmt(&self, node: &ast::ExprListComp, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprListComp>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprListComp {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprListComp,
        crate::expression::expr_list_comp::FormatExprListComp,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_list_comp::FormatExprListComp::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprListComp {
    type Format = FormatOwnedWithRule<
        ast::ExprListComp,
        crate::expression::expr_list_comp::FormatExprListComp,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_list_comp::FormatExprListComp::default(),
        )
    }
}

impl FormatRule<ast::ExprSetComp, PyFormatContext<'_>>
    for crate::expression::expr_set_comp::FormatExprSetComp
{
    #[inline]
    fn fmt(&self, node: &ast::ExprSetComp, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprSetComp>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprSetComp {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprSetComp,
        crate::expression::expr_set_comp::FormatExprSetComp,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_set_comp::FormatExprSetComp::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprSetComp {
    type Format = FormatOwnedWithRule<
        ast::ExprSetComp,
        crate::expression::expr_set_comp::FormatExprSetComp,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_set_comp::FormatExprSetComp::default(),
        )
    }
}

impl FormatRule<ast::ExprDictComp, PyFormatContext<'_>>
    for crate::expression::expr_dict_comp::FormatExprDictComp
{
    #[inline]
    fn fmt(&self, node: &ast::ExprDictComp, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprDictComp>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprDictComp {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprDictComp,
        crate::expression::expr_dict_comp::FormatExprDictComp,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_dict_comp::FormatExprDictComp::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprDictComp {
    type Format = FormatOwnedWithRule<
        ast::ExprDictComp,
        crate::expression::expr_dict_comp::FormatExprDictComp,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_dict_comp::FormatExprDictComp::default(),
        )
    }
}

impl FormatRule<ast::ExprGenerator, PyFormatContext<'_>>
    for crate::expression::expr_generator::FormatExprGenerator
{
    #[inline]
    fn fmt(&self, node: &ast::ExprGenerator, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprGenerator>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprGenerator {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprGenerator,
        crate::expression::expr_generator::FormatExprGenerator,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_generator::FormatExprGenerator::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprGenerator {
    type Format = FormatOwnedWithRule<
        ast::ExprGenerator,
        crate::expression::expr_generator::FormatExprGenerator,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_generator::FormatExprGenerator::default(),
        )
    }
}

impl FormatRule<ast::ExprAwait, PyFormatContext<'_>>
    for crate::expression::expr_await::FormatExprAwait
{
    #[inline]
    fn fmt(&self, node: &ast::ExprAwait, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprAwait>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprAwait {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprAwait,
        crate::expression::expr_await::FormatExprAwait,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_await::FormatExprAwait::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprAwait {
    type Format = FormatOwnedWithRule<
        ast::ExprAwait,
        crate::expression::expr_await::FormatExprAwait,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_await::FormatExprAwait::default(),
        )
    }
}

impl FormatRule<ast::ExprYield, PyFormatContext<'_>>
    for crate::expression::expr_yield::FormatExprYield
{
    #[inline]
    fn fmt(&self, node: &ast::ExprYield, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprYield>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprYield {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprYield,
        crate::expression::expr_yield::FormatExprYield,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_yield::FormatExprYield::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprYield {
    type Format = FormatOwnedWithRule<
        ast::ExprYield,
        crate::expression::expr_yield::FormatExprYield,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_yield::FormatExprYield::default(),
        )
    }
}

impl FormatRule<ast::ExprYieldFrom, PyFormatContext<'_>>
    for crate::expression::expr_yield_from::FormatExprYieldFrom
{
    #[inline]
    fn fmt(&self, node: &ast::ExprYieldFrom, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprYieldFrom>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprYieldFrom {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprYieldFrom,
        crate::expression::expr_yield_from::FormatExprYieldFrom,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_yield_from::FormatExprYieldFrom::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprYieldFrom {
    type Format = FormatOwnedWithRule<
        ast::ExprYieldFrom,
        crate::expression::expr_yield_from::FormatExprYieldFrom,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_yield_from::FormatExprYieldFrom::default(),
        )
    }
}

impl FormatRule<ast::ExprCompare, PyFormatContext<'_>>
    for crate::expression::expr_compare::FormatExprCompare
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCompare, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCompare>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCompare {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCompare,
        crate::expression::expr_compare::FormatExprCompare,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_compare::FormatExprCompare::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCompare {
    type Format = FormatOwnedWithRule<
        ast::ExprCompare,
        crate::expression::expr_compare::FormatExprCompare,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_compare::FormatExprCompare::default(),
        )
    }
}

impl FormatRule<ast::ExprCall, PyFormatContext<'_>>
    for crate::expression::expr_call::FormatExprCall
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCall, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCall>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCall {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCall,
        crate::expression::expr_call::FormatExprCall,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_call::FormatExprCall::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCall {
    type Format = FormatOwnedWithRule<
        ast::ExprCall,
        crate::expression::expr_call::FormatExprCall,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_call::FormatExprCall::default(),
        )
    }
}

impl FormatRule<ast::ExprFString, PyFormatContext<'_>>
    for crate::expression::expr_f_string::FormatExprFString
{
    #[inline]
    fn fmt(&self, node: &ast::ExprFString, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprFString>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprFString {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprFString,
        crate::expression::expr_f_string::FormatExprFString,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_f_string::FormatExprFString::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprFString {
    type Format = FormatOwnedWithRule<
        ast::ExprFString,
        crate::expression::expr_f_string::FormatExprFString,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_f_string::FormatExprFString::default(),
        )
    }
}

impl FormatRule<ast::ExprTString, PyFormatContext<'_>>
    for crate::expression::expr_t_string::FormatExprTString
{
    #[inline]
    fn fmt(&self, node: &ast::ExprTString, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprTString>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprTString {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprTString,
        crate::expression::expr_t_string::FormatExprTString,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_t_string::FormatExprTString::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprTString {
    type Format = FormatOwnedWithRule<
        ast::ExprTString,
        crate::expression::expr_t_string::FormatExprTString,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_t_string::FormatExprTString::default(),
        )
    }
}

impl FormatRule<ast::ExprStringLiteral, PyFormatContext<'_>>
    for crate::expression::expr_string_literal::FormatExprStringLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::ExprStringLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprStringLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprStringLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprStringLiteral,
        crate::expression::expr_string_literal::FormatExprStringLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_string_literal::FormatExprStringLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprStringLiteral {
    type Format = FormatOwnedWithRule<
        ast::ExprStringLiteral,
        crate::expression::expr_string_literal::FormatExprStringLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_string_literal::FormatExprStringLiteral::default(),
        )
    }
}

impl FormatRule<ast::ExprBytesLiteral, PyFormatContext<'_>>
    for crate::expression::expr_bytes_literal::FormatExprBytesLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::ExprBytesLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprBytesLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprBytesLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprBytesLiteral,
        crate::expression::expr_bytes_literal::FormatExprBytesLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_bytes_literal::FormatExprBytesLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprBytesLiteral {
    type Format = FormatOwnedWithRule<
        ast::ExprBytesLiteral,
        crate::expression::expr_bytes_literal::FormatExprBytesLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_bytes_literal::FormatExprBytesLiteral::default(),
        )
    }
}

impl FormatRule<ast::ExprNumberLiteral, PyFormatContext<'_>>
    for crate::expression::expr_number_literal::FormatExprNumberLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::ExprNumberLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprNumberLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprNumberLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprNumberLiteral,
        crate::expression::expr_number_literal::FormatExprNumberLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_number_literal::FormatExprNumberLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprNumberLiteral {
    type Format = FormatOwnedWithRule<
        ast::ExprNumberLiteral,
        crate::expression::expr_number_literal::FormatExprNumberLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_number_literal::FormatExprNumberLiteral::default(),
        )
    }
}

impl FormatRule<ast::ExprBooleanLiteral, PyFormatContext<'_>>
    for crate::expression::expr_boolean_literal::FormatExprBooleanLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::ExprBooleanLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprBooleanLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprBooleanLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprBooleanLiteral,
        crate::expression::expr_boolean_literal::FormatExprBooleanLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_boolean_literal::FormatExprBooleanLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprBooleanLiteral {
    type Format = FormatOwnedWithRule<
        ast::ExprBooleanLiteral,
        crate::expression::expr_boolean_literal::FormatExprBooleanLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_boolean_literal::FormatExprBooleanLiteral::default(),
        )
    }
}

impl FormatRule<ast::ExprNoneLiteral, PyFormatContext<'_>>
    for crate::expression::expr_none_literal::FormatExprNoneLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::ExprNoneLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprNoneLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprNoneLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprNoneLiteral,
        crate::expression::expr_none_literal::FormatExprNoneLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_none_literal::FormatExprNoneLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprNoneLiteral {
    type Format = FormatOwnedWithRule<
        ast::ExprNoneLiteral,
        crate::expression::expr_none_literal::FormatExprNoneLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_none_literal::FormatExprNoneLiteral::default(),
        )
    }
}

impl FormatRule<ast::ExprEllipsisLiteral, PyFormatContext<'_>>
    for crate::expression::expr_ellipsis_literal::FormatExprEllipsisLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::ExprEllipsisLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprEllipsisLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprEllipsisLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprEllipsisLiteral,
        crate::expression::expr_ellipsis_literal::FormatExprEllipsisLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_ellipsis_literal::FormatExprEllipsisLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprEllipsisLiteral {
    type Format = FormatOwnedWithRule<
        ast::ExprEllipsisLiteral,
        crate::expression::expr_ellipsis_literal::FormatExprEllipsisLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_ellipsis_literal::FormatExprEllipsisLiteral::default(),
        )
    }
}

impl FormatRule<ast::ExprAttribute, PyFormatContext<'_>>
    for crate::expression::expr_attribute::FormatExprAttribute
{
    #[inline]
    fn fmt(&self, node: &ast::ExprAttribute, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprAttribute>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprAttribute {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprAttribute,
        crate::expression::expr_attribute::FormatExprAttribute,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_attribute::FormatExprAttribute::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprAttribute {
    type Format = FormatOwnedWithRule<
        ast::ExprAttribute,
        crate::expression::expr_attribute::FormatExprAttribute,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_attribute::FormatExprAttribute::default(),
        )
    }
}

impl FormatRule<ast::ExprSubscript, PyFormatContext<'_>>
    for crate::expression::expr_subscript::FormatExprSubscript
{
    #[inline]
    fn fmt(&self, node: &ast::ExprSubscript, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprSubscript>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprSubscript {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprSubscript,
        crate::expression::expr_subscript::FormatExprSubscript,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_subscript::FormatExprSubscript::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprSubscript {
    type Format = FormatOwnedWithRule<
        ast::ExprSubscript,
        crate::expression::expr_subscript::FormatExprSubscript,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_subscript::FormatExprSubscript::default(),
        )
    }
}

impl FormatRule<ast::ExprStarred, PyFormatContext<'_>>
    for crate::expression::expr_starred::FormatExprStarred
{
    #[inline]
    fn fmt(&self, node: &ast::ExprStarred, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprStarred>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprStarred {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprStarred,
        crate::expression::expr_starred::FormatExprStarred,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_starred::FormatExprStarred::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprStarred {
    type Format = FormatOwnedWithRule<
        ast::ExprStarred,
        crate::expression::expr_starred::FormatExprStarred,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_starred::FormatExprStarred::default(),
        )
    }
}

impl FormatRule<ast::ExprName, PyFormatContext<'_>>
    for crate::expression::expr_name::FormatExprName
{
    #[inline]
    fn fmt(&self, node: &ast::ExprName, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprName>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprName {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprName,
        crate::expression::expr_name::FormatExprName,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_name::FormatExprName::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprName {
    type Format = FormatOwnedWithRule<
        ast::ExprName,
        crate::expression::expr_name::FormatExprName,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_name::FormatExprName::default(),
        )
    }
}

impl FormatRule<ast::ExprList, PyFormatContext<'_>>
    for crate::expression::expr_list::FormatExprList
{
    #[inline]
    fn fmt(&self, node: &ast::ExprList, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprList>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprList {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprList,
        crate::expression::expr_list::FormatExprList,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_list::FormatExprList::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprList {
    type Format = FormatOwnedWithRule<
        ast::ExprList,
        crate::expression::expr_list::FormatExprList,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_list::FormatExprList::default(),
        )
    }
}

impl FormatRule<ast::ExprTuple, PyFormatContext<'_>>
    for crate::expression::expr_tuple::FormatExprTuple
{
    #[inline]
    fn fmt(&self, node: &ast::ExprTuple, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprTuple>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprTuple {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprTuple,
        crate::expression::expr_tuple::FormatExprTuple,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_tuple::FormatExprTuple::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprTuple {
    type Format = FormatOwnedWithRule<
        ast::ExprTuple,
        crate::expression::expr_tuple::FormatExprTuple,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_tuple::FormatExprTuple::default(),
        )
    }
}

impl FormatRule<ast::ExprSlice, PyFormatContext<'_>>
    for crate::expression::expr_slice::FormatExprSlice
{
    #[inline]
    fn fmt(&self, node: &ast::ExprSlice, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprSlice>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprSlice {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprSlice,
        crate::expression::expr_slice::FormatExprSlice,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_slice::FormatExprSlice::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprSlice {
    type Format = FormatOwnedWithRule<
        ast::ExprSlice,
        crate::expression::expr_slice::FormatExprSlice,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_slice::FormatExprSlice::default(),
        )
    }
}

impl FormatRule<ast::ExprIpyEscapeCommand, PyFormatContext<'_>>
    for crate::expression::expr_ipy_escape_command::FormatExprIpyEscapeCommand
{
    #[inline]
    fn fmt(&self, node: &ast::ExprIpyEscapeCommand, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprIpyEscapeCommand>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprIpyEscapeCommand {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprIpyEscapeCommand,
        crate::expression::expr_ipy_escape_command::FormatExprIpyEscapeCommand,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_ipy_escape_command::FormatExprIpyEscapeCommand::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprIpyEscapeCommand {
    type Format = FormatOwnedWithRule<
        ast::ExprIpyEscapeCommand,
        crate::expression::expr_ipy_escape_command::FormatExprIpyEscapeCommand,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_ipy_escape_command::FormatExprIpyEscapeCommand::default(),
        )
    }
}

impl FormatRule<ast::ExprCCast, PyFormatContext<'_>>
    for crate::expression::expr_c_cast::FormatExprCCast
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCCast, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCCast>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCCast {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCCast,
        crate::expression::expr_c_cast::FormatExprCCast,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_cast::FormatExprCCast::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCCast {
    type Format = FormatOwnedWithRule<
        ast::ExprCCast,
        crate::expression::expr_c_cast::FormatExprCCast,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_cast::FormatExprCCast::default(),
        )
    }
}

impl FormatRule<ast::ExprCSizeof, PyFormatContext<'_>>
    for crate::expression::expr_c_sizeof::FormatExprCSizeof
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCSizeof, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCSizeof>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCSizeof {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCSizeof,
        crate::expression::expr_c_sizeof::FormatExprCSizeof,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_sizeof::FormatExprCSizeof::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCSizeof {
    type Format = FormatOwnedWithRule<
        ast::ExprCSizeof,
        crate::expression::expr_c_sizeof::FormatExprCSizeof,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_sizeof::FormatExprCSizeof::default(),
        )
    }
}

impl FormatRule<ast::ExprCAddressOf, PyFormatContext<'_>>
    for crate::expression::expr_c_address_of::FormatExprCAddressOf
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCAddressOf, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCAddressOf>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCAddressOf {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCAddressOf,
        crate::expression::expr_c_address_of::FormatExprCAddressOf,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_address_of::FormatExprCAddressOf::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCAddressOf {
    type Format = FormatOwnedWithRule<
        ast::ExprCAddressOf,
        crate::expression::expr_c_address_of::FormatExprCAddressOf,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_address_of::FormatExprCAddressOf::default(),
        )
    }
}

impl FormatRule<ast::ExprCNew, PyFormatContext<'_>>
    for crate::expression::expr_c_new::FormatExprCNew
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCNew, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCNew>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCNew {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCNew,
        crate::expression::expr_c_new::FormatExprCNew,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_new::FormatExprCNew::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCNew {
    type Format = FormatOwnedWithRule<
        ast::ExprCNew,
        crate::expression::expr_c_new::FormatExprCNew,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_new::FormatExprCNew::default(),
        )
    }
}

impl FormatRule<ast::ExprCNull, PyFormatContext<'_>>
    for crate::expression::expr_c_null::FormatExprCNull
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCNull, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCNull>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCNull {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCNull,
        crate::expression::expr_c_null::FormatExprCNull,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_null::FormatExprCNull::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCNull {
    type Format = FormatOwnedWithRule<
        ast::ExprCNull,
        crate::expression::expr_c_null::FormatExprCNull,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_null::FormatExprCNull::default(),
        )
    }
}

impl FormatRule<ast::ExprCGil, PyFormatContext<'_>>
    for crate::expression::expr_c_gil::FormatExprCGil
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCGil, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCGil>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCGil {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCGil,
        crate::expression::expr_c_gil::FormatExprCGil,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_gil::FormatExprCGil::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCGil {
    type Format = FormatOwnedWithRule<
        ast::ExprCGil,
        crate::expression::expr_c_gil::FormatExprCGil,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_gil::FormatExprCGil::default(),
        )
    }
}

impl FormatRule<ast::ExprCForFromBounds, PyFormatContext<'_>>
    for crate::expression::expr_c_for_from_bounds::FormatExprCForFromBounds
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCForFromBounds, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCForFromBounds>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCForFromBounds {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCForFromBounds,
        crate::expression::expr_c_for_from_bounds::FormatExprCForFromBounds,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_for_from_bounds::FormatExprCForFromBounds::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCForFromBounds {
    type Format = FormatOwnedWithRule<
        ast::ExprCForFromBounds,
        crate::expression::expr_c_for_from_bounds::FormatExprCForFromBounds,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_for_from_bounds::FormatExprCForFromBounds::default(),
        )
    }
}

impl FormatRule<ast::ExprCCharLiteral, PyFormatContext<'_>>
    for crate::expression::expr_c_char_literal::FormatExprCCharLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCCharLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCCharLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCCharLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCCharLiteral,
        crate::expression::expr_c_char_literal::FormatExprCCharLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_char_literal::FormatExprCCharLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCCharLiteral {
    type Format = FormatOwnedWithRule<
        ast::ExprCCharLiteral,
        crate::expression::expr_c_char_literal::FormatExprCCharLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_char_literal::FormatExprCCharLiteral::default(),
        )
    }
}

impl FormatRule<ast::ExprCBackquote, PyFormatContext<'_>>
    for crate::expression::expr_c_backquote::FormatExprCBackquote
{
    #[inline]
    fn fmt(&self, node: &ast::ExprCBackquote, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExprCBackquote>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExprCBackquote {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExprCBackquote,
        crate::expression::expr_c_backquote::FormatExprCBackquote,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::expression::expr_c_backquote::FormatExprCBackquote::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExprCBackquote {
    type Format = FormatOwnedWithRule<
        ast::ExprCBackquote,
        crate::expression::expr_c_backquote::FormatExprCBackquote,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::expression::expr_c_backquote::FormatExprCBackquote::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchValue, PyFormatContext<'_>>
    for crate::pattern::pattern_match_value::FormatPatternMatchValue
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchValue, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchValue>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchValue {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchValue,
        crate::pattern::pattern_match_value::FormatPatternMatchValue,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_value::FormatPatternMatchValue::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchValue {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchValue,
        crate::pattern::pattern_match_value::FormatPatternMatchValue,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_value::FormatPatternMatchValue::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchSingleton, PyFormatContext<'_>>
    for crate::pattern::pattern_match_singleton::FormatPatternMatchSingleton
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchSingleton, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchSingleton>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchSingleton {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchSingleton,
        crate::pattern::pattern_match_singleton::FormatPatternMatchSingleton,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_singleton::FormatPatternMatchSingleton::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchSingleton {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchSingleton,
        crate::pattern::pattern_match_singleton::FormatPatternMatchSingleton,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_singleton::FormatPatternMatchSingleton::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchSequence, PyFormatContext<'_>>
    for crate::pattern::pattern_match_sequence::FormatPatternMatchSequence
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchSequence, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchSequence>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchSequence {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchSequence,
        crate::pattern::pattern_match_sequence::FormatPatternMatchSequence,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_sequence::FormatPatternMatchSequence::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchSequence {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchSequence,
        crate::pattern::pattern_match_sequence::FormatPatternMatchSequence,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_sequence::FormatPatternMatchSequence::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchMapping, PyFormatContext<'_>>
    for crate::pattern::pattern_match_mapping::FormatPatternMatchMapping
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchMapping, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchMapping>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchMapping {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchMapping,
        crate::pattern::pattern_match_mapping::FormatPatternMatchMapping,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_mapping::FormatPatternMatchMapping::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchMapping {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchMapping,
        crate::pattern::pattern_match_mapping::FormatPatternMatchMapping,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_mapping::FormatPatternMatchMapping::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchClass, PyFormatContext<'_>>
    for crate::pattern::pattern_match_class::FormatPatternMatchClass
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchClass, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchClass>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchClass {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchClass,
        crate::pattern::pattern_match_class::FormatPatternMatchClass,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_class::FormatPatternMatchClass::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchClass {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchClass,
        crate::pattern::pattern_match_class::FormatPatternMatchClass,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_class::FormatPatternMatchClass::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchStar, PyFormatContext<'_>>
    for crate::pattern::pattern_match_star::FormatPatternMatchStar
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchStar, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchStar>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchStar {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchStar,
        crate::pattern::pattern_match_star::FormatPatternMatchStar,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_star::FormatPatternMatchStar::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchStar {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchStar,
        crate::pattern::pattern_match_star::FormatPatternMatchStar,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_star::FormatPatternMatchStar::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchAs, PyFormatContext<'_>>
    for crate::pattern::pattern_match_as::FormatPatternMatchAs
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchAs, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchAs>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchAs {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchAs,
        crate::pattern::pattern_match_as::FormatPatternMatchAs,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_as::FormatPatternMatchAs::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchAs {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchAs,
        crate::pattern::pattern_match_as::FormatPatternMatchAs,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_as::FormatPatternMatchAs::default(),
        )
    }
}

impl FormatRule<ast::PatternMatchOr, PyFormatContext<'_>>
    for crate::pattern::pattern_match_or::FormatPatternMatchOr
{
    #[inline]
    fn fmt(&self, node: &ast::PatternMatchOr, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternMatchOr>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternMatchOr {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternMatchOr,
        crate::pattern::pattern_match_or::FormatPatternMatchOr,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_match_or::FormatPatternMatchOr::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternMatchOr {
    type Format = FormatOwnedWithRule<
        ast::PatternMatchOr,
        crate::pattern::pattern_match_or::FormatPatternMatchOr,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_match_or::FormatPatternMatchOr::default(),
        )
    }
}

impl FormatRule<ast::CTypeName, PyFormatContext<'_>>
    for crate::c_type::c_type_name::FormatCTypeName
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeName, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeName>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeName {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeName,
        crate::c_type::c_type_name::FormatCTypeName,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::c_type::c_type_name::FormatCTypeName::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeName {
    type Format = FormatOwnedWithRule<
        ast::CTypeName,
        crate::c_type::c_type_name::FormatCTypeName,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::c_type::c_type_name::FormatCTypeName::default())
    }
}

impl FormatRule<ast::CTypeQualified, PyFormatContext<'_>>
    for crate::c_type::c_type_qualified::FormatCTypeQualified
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeQualified, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeQualified>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeQualified {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeQualified,
        crate::c_type::c_type_qualified::FormatCTypeQualified,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_type::c_type_qualified::FormatCTypeQualified::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeQualified {
    type Format = FormatOwnedWithRule<
        ast::CTypeQualified,
        crate::c_type::c_type_qualified::FormatCTypeQualified,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_type::c_type_qualified::FormatCTypeQualified::default(),
        )
    }
}

impl FormatRule<ast::CTypeGrouped, PyFormatContext<'_>>
    for crate::c_type::c_type_grouped::FormatCTypeGrouped
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeGrouped, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeGrouped>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeGrouped {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeGrouped,
        crate::c_type::c_type_grouped::FormatCTypeGrouped,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_type::c_type_grouped::FormatCTypeGrouped::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeGrouped {
    type Format = FormatOwnedWithRule<
        ast::CTypeGrouped,
        crate::c_type::c_type_grouped::FormatCTypeGrouped,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_type::c_type_grouped::FormatCTypeGrouped::default(),
        )
    }
}

impl FormatRule<ast::CTypeTuple, PyFormatContext<'_>>
    for crate::c_type::c_type_tuple::FormatCTypeTuple
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeTuple, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeTuple>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeTuple {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeTuple,
        crate::c_type::c_type_tuple::FormatCTypeTuple,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_type::c_type_tuple::FormatCTypeTuple::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeTuple {
    type Format = FormatOwnedWithRule<
        ast::CTypeTuple,
        crate::c_type::c_type_tuple::FormatCTypeTuple,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_type::c_type_tuple::FormatCTypeTuple::default(),
        )
    }
}

impl FormatRule<ast::CTypeTemplated, PyFormatContext<'_>>
    for crate::c_type::c_type_templated::FormatCTypeTemplated
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeTemplated, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeTemplated>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeTemplated {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeTemplated,
        crate::c_type::c_type_templated::FormatCTypeTemplated,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_type::c_type_templated::FormatCTypeTemplated::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeTemplated {
    type Format = FormatOwnedWithRule<
        ast::CTypeTemplated,
        crate::c_type::c_type_templated::FormatCTypeTemplated,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_type::c_type_templated::FormatCTypeTemplated::default(),
        )
    }
}

impl FormatRule<ast::CTypeMemoryView, PyFormatContext<'_>>
    for crate::c_type::c_type_memory_view::FormatCTypeMemoryView
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeMemoryView, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeMemoryView>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeMemoryView {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeMemoryView,
        crate::c_type::c_type_memory_view::FormatCTypeMemoryView,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_type::c_type_memory_view::FormatCTypeMemoryView::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeMemoryView {
    type Format = FormatOwnedWithRule<
        ast::CTypeMemoryView,
        crate::c_type::c_type_memory_view::FormatCTypeMemoryView,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_type::c_type_memory_view::FormatCTypeMemoryView::default(),
        )
    }
}

impl FormatRule<ast::CTypeNested, PyFormatContext<'_>>
    for crate::c_type::c_type_nested::FormatCTypeNested
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeNested, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeNested>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeNested {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeNested,
        crate::c_type::c_type_nested::FormatCTypeNested,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_type::c_type_nested::FormatCTypeNested::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeNested {
    type Format = FormatOwnedWithRule<
        ast::CTypeNested,
        crate::c_type::c_type_nested::FormatCTypeNested,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_type::c_type_nested::FormatCTypeNested::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorName, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_name::FormatCDeclaratorName
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorName, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorName>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorName {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorName,
        crate::c_declarator::c_declarator_name::FormatCDeclaratorName,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_name::FormatCDeclaratorName::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorName {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorName,
        crate::c_declarator::c_declarator_name::FormatCDeclaratorName,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_name::FormatCDeclaratorName::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorOperator, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_operator::FormatCDeclaratorOperator
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorOperator, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorOperator>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorOperator {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorOperator,
        crate::c_declarator::c_declarator_operator::FormatCDeclaratorOperator,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_operator::FormatCDeclaratorOperator::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorOperator {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorOperator,
        crate::c_declarator::c_declarator_operator::FormatCDeclaratorOperator,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_operator::FormatCDeclaratorOperator::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorPointer, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_pointer::FormatCDeclaratorPointer
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorPointer, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorPointer>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorPointer {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorPointer,
        crate::c_declarator::c_declarator_pointer::FormatCDeclaratorPointer,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_pointer::FormatCDeclaratorPointer::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorPointer {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorPointer,
        crate::c_declarator::c_declarator_pointer::FormatCDeclaratorPointer,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_pointer::FormatCDeclaratorPointer::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorQualified, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_qualified::FormatCDeclaratorQualified
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorQualified, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorQualified>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorQualified {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorQualified,
        crate::c_declarator::c_declarator_qualified::FormatCDeclaratorQualified,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_qualified::FormatCDeclaratorQualified::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorQualified {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorQualified,
        crate::c_declarator::c_declarator_qualified::FormatCDeclaratorQualified,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_qualified::FormatCDeclaratorQualified::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorReference, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_reference::FormatCDeclaratorReference
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorReference, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorReference>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorReference {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorReference,
        crate::c_declarator::c_declarator_reference::FormatCDeclaratorReference,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_reference::FormatCDeclaratorReference::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorReference {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorReference,
        crate::c_declarator::c_declarator_reference::FormatCDeclaratorReference,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_reference::FormatCDeclaratorReference::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorArray, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_array::FormatCDeclaratorArray
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorArray, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorArray>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorArray {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorArray,
        crate::c_declarator::c_declarator_array::FormatCDeclaratorArray,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_array::FormatCDeclaratorArray::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorArray {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorArray,
        crate::c_declarator::c_declarator_array::FormatCDeclaratorArray,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_array::FormatCDeclaratorArray::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorFunction, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_function::FormatCDeclaratorFunction
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorFunction, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorFunction>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorFunction {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorFunction,
        crate::c_declarator::c_declarator_function::FormatCDeclaratorFunction,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_function::FormatCDeclaratorFunction::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorFunction {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorFunction,
        crate::c_declarator::c_declarator_function::FormatCDeclaratorFunction,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_function::FormatCDeclaratorFunction::default(),
        )
    }
}

impl FormatRule<ast::CDeclaratorGrouped, PyFormatContext<'_>>
    for crate::c_declarator::c_declarator_grouped::FormatCDeclaratorGrouped
{
    #[inline]
    fn fmt(&self, node: &ast::CDeclaratorGrouped, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CDeclaratorGrouped>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CDeclaratorGrouped {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CDeclaratorGrouped,
        crate::c_declarator::c_declarator_grouped::FormatCDeclaratorGrouped,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_declarator::c_declarator_grouped::FormatCDeclaratorGrouped::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CDeclaratorGrouped {
    type Format = FormatOwnedWithRule<
        ast::CDeclaratorGrouped,
        crate::c_declarator::c_declarator_grouped::FormatCDeclaratorGrouped,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_declarator::c_declarator_grouped::FormatCDeclaratorGrouped::default(),
        )
    }
}

impl FormatRule<ast::ExceptHandler, PyFormatContext<'_>>
    for crate::other::except_handler::FormatExceptHandler
{
    #[inline]
    fn fmt(&self, node: &ast::ExceptHandler, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ExceptHandler>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ExceptHandler {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ExceptHandler,
        crate::other::except_handler::FormatExceptHandler,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::except_handler::FormatExceptHandler::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ExceptHandler {
    type Format = FormatOwnedWithRule<
        ast::ExceptHandler,
        crate::other::except_handler::FormatExceptHandler,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::except_handler::FormatExceptHandler::default(),
        )
    }
}

impl FormatRule<ast::CTypeId, PyFormatContext<'_>> for crate::c_type::c_type_id::FormatCTypeId {
    #[inline]
    fn fmt(&self, node: &ast::CTypeId, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeId>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeId {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeId,
        crate::c_type::c_type_id::FormatCTypeId,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::c_type::c_type_id::FormatCTypeId::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeId {
    type Format = FormatOwnedWithRule<
        ast::CTypeId,
        crate::c_type::c_type_id::FormatCTypeId,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::c_type::c_type_id::FormatCTypeId::default())
    }
}

impl FormatRule<ast::CTypeKeyword, PyFormatContext<'_>>
    for crate::c_type::c_type_keyword::FormatCTypeKeyword
{
    #[inline]
    fn fmt(&self, node: &ast::CTypeKeyword, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTypeKeyword>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTypeKeyword {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTypeKeyword,
        crate::c_type::c_type_keyword::FormatCTypeKeyword,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::c_type::c_type_keyword::FormatCTypeKeyword::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTypeKeyword {
    type Format = FormatOwnedWithRule<
        ast::CTypeKeyword,
        crate::c_type::c_type_keyword::FormatCTypeKeyword,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::c_type::c_type_keyword::FormatCTypeKeyword::default(),
        )
    }
}

impl FormatRule<ast::CParameter, PyFormatContext<'_>>
    for crate::other::c_parameter::FormatCParameter
{
    #[inline]
    fn fmt(&self, node: &ast::CParameter, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CParameter>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CParameter {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CParameter,
        crate::other::c_parameter::FormatCParameter,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::c_parameter::FormatCParameter::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CParameter {
    type Format = FormatOwnedWithRule<
        ast::CParameter,
        crate::other::c_parameter::FormatCParameter,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::c_parameter::FormatCParameter::default())
    }
}

impl FormatRule<ast::CParameterType, PyFormatContext<'_>>
    for crate::other::c_parameter_type::FormatCParameterType
{
    #[inline]
    fn fmt(&self, node: &ast::CParameterType, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CParameterType>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CParameterType {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CParameterType,
        crate::other::c_parameter_type::FormatCParameterType,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::c_parameter_type::FormatCParameterType::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CParameterType {
    type Format = FormatOwnedWithRule<
        ast::CParameterType,
        crate::other::c_parameter_type::FormatCParameterType,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::c_parameter_type::FormatCParameterType::default(),
        )
    }
}

impl FormatRule<ast::CExceptionSpec, PyFormatContext<'_>>
    for crate::other::c_exception_spec::FormatCExceptionSpec
{
    #[inline]
    fn fmt(&self, node: &ast::CExceptionSpec, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CExceptionSpec>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CExceptionSpec {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CExceptionSpec,
        crate::other::c_exception_spec::FormatCExceptionSpec,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::c_exception_spec::FormatCExceptionSpec::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CExceptionSpec {
    type Format = FormatOwnedWithRule<
        ast::CExceptionSpec,
        crate::other::c_exception_spec::FormatCExceptionSpec,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::c_exception_spec::FormatCExceptionSpec::default(),
        )
    }
}

impl FormatRule<ast::CEnumItem, PyFormatContext<'_>>
    for crate::other::c_enum_item::FormatCEnumItem
{
    #[inline]
    fn fmt(&self, node: &ast::CEnumItem, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CEnumItem>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CEnumItem {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CEnumItem,
        crate::other::c_enum_item::FormatCEnumItem,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::c_enum_item::FormatCEnumItem::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CEnumItem {
    type Format = FormatOwnedWithRule<
        ast::CEnumItem,
        crate::other::c_enum_item::FormatCEnumItem,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::c_enum_item::FormatCEnumItem::default())
    }
}

impl FormatRule<ast::CTemplateParam, PyFormatContext<'_>>
    for crate::other::c_template_param::FormatCTemplateParam
{
    #[inline]
    fn fmt(&self, node: &ast::CTemplateParam, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CTemplateParam>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CTemplateParam {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CTemplateParam,
        crate::other::c_template_param::FormatCTemplateParam,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::c_template_param::FormatCTemplateParam::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CTemplateParam {
    type Format = FormatOwnedWithRule<
        ast::CTemplateParam,
        crate::other::c_template_param::FormatCTemplateParam,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::c_template_param::FormatCTemplateParam::default(),
        )
    }
}

impl FormatRule<ast::CClassOptions, PyFormatContext<'_>>
    for crate::other::c_class_options::FormatCClassOptions
{
    #[inline]
    fn fmt(&self, node: &ast::CClassOptions, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::CClassOptions>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::CClassOptions {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::CClassOptions,
        crate::other::c_class_options::FormatCClassOptions,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::c_class_options::FormatCClassOptions::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::CClassOptions {
    type Format = FormatOwnedWithRule<
        ast::CClassOptions,
        crate::other::c_class_options::FormatCClassOptions,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::c_class_options::FormatCClassOptions::default(),
        )
    }
}

impl FormatRule<ast::PatternArguments, PyFormatContext<'_>>
    for crate::pattern::pattern_arguments::FormatPatternArguments
{
    #[inline]
    fn fmt(&self, node: &ast::PatternArguments, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternArguments>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternArguments {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternArguments,
        crate::pattern::pattern_arguments::FormatPatternArguments,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_arguments::FormatPatternArguments::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternArguments {
    type Format = FormatOwnedWithRule<
        ast::PatternArguments,
        crate::pattern::pattern_arguments::FormatPatternArguments,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_arguments::FormatPatternArguments::default(),
        )
    }
}

impl FormatRule<ast::PatternKeyword, PyFormatContext<'_>>
    for crate::pattern::pattern_keyword::FormatPatternKeyword
{
    #[inline]
    fn fmt(&self, node: &ast::PatternKeyword, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::PatternKeyword>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::PatternKeyword {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::PatternKeyword,
        crate::pattern::pattern_keyword::FormatPatternKeyword,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::pattern::pattern_keyword::FormatPatternKeyword::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::PatternKeyword {
    type Format = FormatOwnedWithRule<
        ast::PatternKeyword,
        crate::pattern::pattern_keyword::FormatPatternKeyword,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::pattern::pattern_keyword::FormatPatternKeyword::default(),
        )
    }
}

impl FormatRule<ast::Comprehension, PyFormatContext<'_>>
    for crate::other::comprehension::FormatComprehension
{
    #[inline]
    fn fmt(&self, node: &ast::Comprehension, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::Comprehension>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::Comprehension {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::Comprehension,
        crate::other::comprehension::FormatComprehension,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::comprehension::FormatComprehension::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::Comprehension {
    type Format = FormatOwnedWithRule<
        ast::Comprehension,
        crate::other::comprehension::FormatComprehension,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::comprehension::FormatComprehension::default(),
        )
    }
}

impl FormatRule<ast::Arguments, PyFormatContext<'_>> for crate::other::arguments::FormatArguments {
    #[inline]
    fn fmt(&self, node: &ast::Arguments, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::Arguments>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::Arguments {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::Arguments,
        crate::other::arguments::FormatArguments,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::arguments::FormatArguments::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::Arguments {
    type Format = FormatOwnedWithRule<
        ast::Arguments,
        crate::other::arguments::FormatArguments,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::arguments::FormatArguments::default())
    }
}

impl FormatRule<ast::Parameters, PyFormatContext<'_>>
    for crate::other::parameters::FormatParameters
{
    #[inline]
    fn fmt(&self, node: &ast::Parameters, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::Parameters>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::Parameters {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::Parameters,
        crate::other::parameters::FormatParameters,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::parameters::FormatParameters::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::Parameters {
    type Format = FormatOwnedWithRule<
        ast::Parameters,
        crate::other::parameters::FormatParameters,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::parameters::FormatParameters::default())
    }
}

impl FormatRule<ast::Parameter, PyFormatContext<'_>> for crate::other::parameter::FormatParameter {
    #[inline]
    fn fmt(&self, node: &ast::Parameter, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::Parameter>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::Parameter {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::Parameter,
        crate::other::parameter::FormatParameter,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::parameter::FormatParameter::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::Parameter {
    type Format = FormatOwnedWithRule<
        ast::Parameter,
        crate::other::parameter::FormatParameter,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::parameter::FormatParameter::default())
    }
}

impl FormatRule<ast::Keyword, PyFormatContext<'_>> for crate::other::keyword::FormatKeyword {
    #[inline]
    fn fmt(&self, node: &ast::Keyword, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::Keyword>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::Keyword {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::Keyword,
        crate::other::keyword::FormatKeyword,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::keyword::FormatKeyword::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::Keyword {
    type Format = FormatOwnedWithRule<
        ast::Keyword,
        crate::other::keyword::FormatKeyword,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::keyword::FormatKeyword::default())
    }
}

impl FormatRule<ast::Alias, PyFormatContext<'_>> for crate::other::alias::FormatAlias {
    #[inline]
    fn fmt(&self, node: &ast::Alias, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::Alias>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::Alias {
    type Format<'a> =
        FormatRefWithRule<'a, ast::Alias, crate::other::alias::FormatAlias, PyFormatContext<'ast>>;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::alias::FormatAlias::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::Alias {
    type Format =
        FormatOwnedWithRule<ast::Alias, crate::other::alias::FormatAlias, PyFormatContext<'ast>>;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::alias::FormatAlias::default())
    }
}

impl FormatRule<ast::WithItem, PyFormatContext<'_>> for crate::other::with_item::FormatWithItem {
    #[inline]
    fn fmt(&self, node: &ast::WithItem, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::WithItem>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::WithItem {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::WithItem,
        crate::other::with_item::FormatWithItem,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::with_item::FormatWithItem::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::WithItem {
    type Format = FormatOwnedWithRule<
        ast::WithItem,
        crate::other::with_item::FormatWithItem,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::with_item::FormatWithItem::default())
    }
}

impl FormatRule<ast::MatchCase, PyFormatContext<'_>> for crate::other::match_case::FormatMatchCase {
    #[inline]
    fn fmt(&self, node: &ast::MatchCase, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::MatchCase>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::MatchCase {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::MatchCase,
        crate::other::match_case::FormatMatchCase,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::match_case::FormatMatchCase::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::MatchCase {
    type Format = FormatOwnedWithRule<
        ast::MatchCase,
        crate::other::match_case::FormatMatchCase,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::match_case::FormatMatchCase::default())
    }
}

impl FormatRule<ast::Decorator, PyFormatContext<'_>> for crate::other::decorator::FormatDecorator {
    #[inline]
    fn fmt(&self, node: &ast::Decorator, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::Decorator>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::Decorator {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::Decorator,
        crate::other::decorator::FormatDecorator,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::decorator::FormatDecorator::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::Decorator {
    type Format = FormatOwnedWithRule<
        ast::Decorator,
        crate::other::decorator::FormatDecorator,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::decorator::FormatDecorator::default())
    }
}

impl FormatRule<ast::ElifElseClause, PyFormatContext<'_>>
    for crate::other::elif_else_clause::FormatElifElseClause
{
    #[inline]
    fn fmt(&self, node: &ast::ElifElseClause, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::ElifElseClause>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::ElifElseClause {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::ElifElseClause,
        crate::other::elif_else_clause::FormatElifElseClause,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::elif_else_clause::FormatElifElseClause::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::ElifElseClause {
    type Format = FormatOwnedWithRule<
        ast::ElifElseClause,
        crate::other::elif_else_clause::FormatElifElseClause,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::elif_else_clause::FormatElifElseClause::default(),
        )
    }
}

impl FormatRule<ast::TypeParams, PyFormatContext<'_>>
    for crate::other::type_params::FormatTypeParams
{
    #[inline]
    fn fmt(&self, node: &ast::TypeParams, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::TypeParams>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::TypeParams {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::TypeParams,
        crate::other::type_params::FormatTypeParams,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::type_params::FormatTypeParams::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::TypeParams {
    type Format = FormatOwnedWithRule<
        ast::TypeParams,
        crate::other::type_params::FormatTypeParams,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::type_params::FormatTypeParams::default())
    }
}

impl FormatRule<ast::TypeParam, PyFormatContext<'_>> for crate::other::type_param::FormatTypeParam {
    #[inline]
    fn fmt(&self, node: &ast::TypeParam, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::TypeParam>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::TypeParam {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::TypeParam,
        crate::other::type_param::FormatTypeParam,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::type_param::FormatTypeParam::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::TypeParam {
    type Format = FormatOwnedWithRule<
        ast::TypeParam,
        crate::other::type_param::FormatTypeParam,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::type_param::FormatTypeParam::default())
    }
}

impl FormatRule<ast::FString, PyFormatContext<'_>> for crate::other::f_string::FormatFString {
    #[inline]
    fn fmt(&self, node: &ast::FString, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::FString>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::FString {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::FString,
        crate::other::f_string::FormatFString,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::f_string::FormatFString::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::FString {
    type Format = FormatOwnedWithRule<
        ast::FString,
        crate::other::f_string::FormatFString,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::f_string::FormatFString::default())
    }
}

impl FormatRule<ast::TString, PyFormatContext<'_>> for crate::other::t_string::FormatTString {
    #[inline]
    fn fmt(&self, node: &ast::TString, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::TString>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::TString {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::TString,
        crate::other::t_string::FormatTString,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(self, crate::other::t_string::FormatTString::default())
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::TString {
    type Format = FormatOwnedWithRule<
        ast::TString,
        crate::other::t_string::FormatTString,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(self, crate::other::t_string::FormatTString::default())
    }
}

impl FormatRule<ast::StringLiteral, PyFormatContext<'_>>
    for crate::other::string_literal::FormatStringLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::StringLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::StringLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::StringLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::StringLiteral,
        crate::other::string_literal::FormatStringLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::string_literal::FormatStringLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::StringLiteral {
    type Format = FormatOwnedWithRule<
        ast::StringLiteral,
        crate::other::string_literal::FormatStringLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::string_literal::FormatStringLiteral::default(),
        )
    }
}

impl FormatRule<ast::BytesLiteral, PyFormatContext<'_>>
    for crate::other::bytes_literal::FormatBytesLiteral
{
    #[inline]
    fn fmt(&self, node: &ast::BytesLiteral, f: &mut PyFormatter) -> FormatResult<()> {
        FormatNodeRule::<ast::BytesLiteral>::fmt(self, node, f)
    }
}
impl<'ast> AsFormat<PyFormatContext<'ast>> for ast::BytesLiteral {
    type Format<'a> = FormatRefWithRule<
        'a,
        ast::BytesLiteral,
        crate::other::bytes_literal::FormatBytesLiteral,
        PyFormatContext<'ast>,
    >;
    fn format(&self) -> Self::Format<'_> {
        FormatRefWithRule::new(
            self,
            crate::other::bytes_literal::FormatBytesLiteral::default(),
        )
    }
}
impl<'ast> IntoFormat<PyFormatContext<'ast>> for ast::BytesLiteral {
    type Format = FormatOwnedWithRule<
        ast::BytesLiteral,
        crate::other::bytes_literal::FormatBytesLiteral,
        PyFormatContext<'ast>,
    >;
    fn into_format(self) -> Self::Format {
        FormatOwnedWithRule::new(
            self,
            crate::other::bytes_literal::FormatBytesLiteral::default(),
        )
    }
}
