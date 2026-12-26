// This is a generated file. Don't modify it by hand!
// Run `crates/ruff_python_ast/generate.py` to re-generate the file.

use crate::name::Name;
use crate::visitor::source_order::SourceOrderVisitor;

/// See also [mod](https://docs.python.org/3/library/ast.html#ast.mod)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum Mod {
    Module(crate::ModModule),
    Expression(crate::ModExpression),
}

impl From<crate::ModModule> for Mod {
    fn from(node: crate::ModModule) -> Self {
        Self::Module(node)
    }
}

impl From<crate::ModExpression> for Mod {
    fn from(node: crate::ModExpression) -> Self {
        Self::Expression(node)
    }
}

impl ruff_text_size::Ranged for Mod {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Module(node) => node.range(),
            Self::Expression(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for Mod {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Module(node) => node.node_index(),
            Self::Expression(node) => node.node_index(),
        }
    }
}

#[allow(dead_code, clippy::match_wildcard_for_single_variants)]
impl Mod {
    #[inline]
    pub const fn is_module(&self) -> bool {
        matches!(self, Self::Module(_))
    }

    #[inline]
    pub fn module(self) -> Option<crate::ModModule> {
        match self {
            Self::Module(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_module(self) -> crate::ModModule {
        match self {
            Self::Module(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_module_mut(&mut self) -> Option<&mut crate::ModModule> {
        match self {
            Self::Module(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_module(&self) -> Option<&crate::ModModule> {
        match self {
            Self::Module(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_expression(&self) -> bool {
        matches!(self, Self::Expression(_))
    }

    #[inline]
    pub fn expression(self) -> Option<crate::ModExpression> {
        match self {
            Self::Expression(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_expression(self) -> crate::ModExpression {
        match self {
            Self::Expression(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_expression_mut(&mut self) -> Option<&mut crate::ModExpression> {
        match self {
            Self::Expression(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_expression(&self) -> Option<&crate::ModExpression> {
        match self {
            Self::Expression(val) => Some(val),
            _ => None,
        }
    }
}

/// See also [stmt](https://docs.python.org/3/library/ast.html#ast.stmt)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum Stmt {
    FunctionDef(crate::StmtFunctionDef),
    ClassDef(crate::StmtClassDef),
    Return(crate::StmtReturn),
    Delete(crate::StmtDelete),
    TypeAlias(crate::StmtTypeAlias),
    Assign(crate::StmtAssign),
    AugAssign(crate::StmtAugAssign),
    AnnAssign(crate::StmtAnnAssign),
    For(crate::StmtFor),
    While(crate::StmtWhile),
    If(crate::StmtIf),
    With(crate::StmtWith),
    Match(crate::StmtMatch),
    Raise(crate::StmtRaise),
    Try(crate::StmtTry),
    Assert(crate::StmtAssert),
    Import(crate::StmtImport),
    ImportFrom(crate::StmtImportFrom),
    CImport(crate::StmtCImport),
    CImportFrom(crate::StmtCImportFrom),
    CDecl(crate::StmtCDecl),
    CFunctionDef(crate::StmtCFunctionDef),
    CDefBlock(crate::StmtCDefBlock),
    CExtern(crate::StmtCExtern),
    CTypedef(crate::StmtCTypedef),
    CStruct(crate::StmtCStruct),
    CEnum(crate::StmtCEnum),
    CFused(crate::StmtCFused),
    CppClass(crate::StmtCppClass),
    CClassDef(crate::StmtCClassDef),
    CProperty(crate::StmtCProperty),
    CInclude(crate::StmtCInclude),
    CompileTimeDef(crate::StmtCompileTimeDef),
    CompileTimeIf(crate::StmtCompileTimeIf),
    CForFrom(crate::StmtCForFrom),
    CWithTemplate(crate::StmtCWithTemplate),
    COpaque(crate::StmtCOpaque),
    Global(crate::StmtGlobal),
    Nonlocal(crate::StmtNonlocal),
    Expr(crate::StmtExpr),
    Pass(crate::StmtPass),
    Break(crate::StmtBreak),
    Continue(crate::StmtContinue),
    IpyEscapeCommand(crate::StmtIpyEscapeCommand),
}

impl From<crate::StmtFunctionDef> for Stmt {
    fn from(node: crate::StmtFunctionDef) -> Self {
        Self::FunctionDef(node)
    }
}

impl From<crate::StmtClassDef> for Stmt {
    fn from(node: crate::StmtClassDef) -> Self {
        Self::ClassDef(node)
    }
}

impl From<crate::StmtReturn> for Stmt {
    fn from(node: crate::StmtReturn) -> Self {
        Self::Return(node)
    }
}

impl From<crate::StmtDelete> for Stmt {
    fn from(node: crate::StmtDelete) -> Self {
        Self::Delete(node)
    }
}

impl From<crate::StmtTypeAlias> for Stmt {
    fn from(node: crate::StmtTypeAlias) -> Self {
        Self::TypeAlias(node)
    }
}

impl From<crate::StmtAssign> for Stmt {
    fn from(node: crate::StmtAssign) -> Self {
        Self::Assign(node)
    }
}

impl From<crate::StmtAugAssign> for Stmt {
    fn from(node: crate::StmtAugAssign) -> Self {
        Self::AugAssign(node)
    }
}

impl From<crate::StmtAnnAssign> for Stmt {
    fn from(node: crate::StmtAnnAssign) -> Self {
        Self::AnnAssign(node)
    }
}

impl From<crate::StmtFor> for Stmt {
    fn from(node: crate::StmtFor) -> Self {
        Self::For(node)
    }
}

impl From<crate::StmtWhile> for Stmt {
    fn from(node: crate::StmtWhile) -> Self {
        Self::While(node)
    }
}

impl From<crate::StmtIf> for Stmt {
    fn from(node: crate::StmtIf) -> Self {
        Self::If(node)
    }
}

impl From<crate::StmtWith> for Stmt {
    fn from(node: crate::StmtWith) -> Self {
        Self::With(node)
    }
}

impl From<crate::StmtMatch> for Stmt {
    fn from(node: crate::StmtMatch) -> Self {
        Self::Match(node)
    }
}

impl From<crate::StmtRaise> for Stmt {
    fn from(node: crate::StmtRaise) -> Self {
        Self::Raise(node)
    }
}

impl From<crate::StmtTry> for Stmt {
    fn from(node: crate::StmtTry) -> Self {
        Self::Try(node)
    }
}

impl From<crate::StmtAssert> for Stmt {
    fn from(node: crate::StmtAssert) -> Self {
        Self::Assert(node)
    }
}

impl From<crate::StmtImport> for Stmt {
    fn from(node: crate::StmtImport) -> Self {
        Self::Import(node)
    }
}

impl From<crate::StmtImportFrom> for Stmt {
    fn from(node: crate::StmtImportFrom) -> Self {
        Self::ImportFrom(node)
    }
}

impl From<crate::StmtCImport> for Stmt {
    fn from(node: crate::StmtCImport) -> Self {
        Self::CImport(node)
    }
}

impl From<crate::StmtCImportFrom> for Stmt {
    fn from(node: crate::StmtCImportFrom) -> Self {
        Self::CImportFrom(node)
    }
}

impl From<crate::StmtCDecl> for Stmt {
    fn from(node: crate::StmtCDecl) -> Self {
        Self::CDecl(node)
    }
}

impl From<crate::StmtCFunctionDef> for Stmt {
    fn from(node: crate::StmtCFunctionDef) -> Self {
        Self::CFunctionDef(node)
    }
}

impl From<crate::StmtCDefBlock> for Stmt {
    fn from(node: crate::StmtCDefBlock) -> Self {
        Self::CDefBlock(node)
    }
}

impl From<crate::StmtCExtern> for Stmt {
    fn from(node: crate::StmtCExtern) -> Self {
        Self::CExtern(node)
    }
}

impl From<crate::StmtCTypedef> for Stmt {
    fn from(node: crate::StmtCTypedef) -> Self {
        Self::CTypedef(node)
    }
}

impl From<crate::StmtCStruct> for Stmt {
    fn from(node: crate::StmtCStruct) -> Self {
        Self::CStruct(node)
    }
}

impl From<crate::StmtCEnum> for Stmt {
    fn from(node: crate::StmtCEnum) -> Self {
        Self::CEnum(node)
    }
}

impl From<crate::StmtCFused> for Stmt {
    fn from(node: crate::StmtCFused) -> Self {
        Self::CFused(node)
    }
}

impl From<crate::StmtCppClass> for Stmt {
    fn from(node: crate::StmtCppClass) -> Self {
        Self::CppClass(node)
    }
}

impl From<crate::StmtCClassDef> for Stmt {
    fn from(node: crate::StmtCClassDef) -> Self {
        Self::CClassDef(node)
    }
}

impl From<crate::StmtCProperty> for Stmt {
    fn from(node: crate::StmtCProperty) -> Self {
        Self::CProperty(node)
    }
}

impl From<crate::StmtCInclude> for Stmt {
    fn from(node: crate::StmtCInclude) -> Self {
        Self::CInclude(node)
    }
}

impl From<crate::StmtCompileTimeDef> for Stmt {
    fn from(node: crate::StmtCompileTimeDef) -> Self {
        Self::CompileTimeDef(node)
    }
}

impl From<crate::StmtCompileTimeIf> for Stmt {
    fn from(node: crate::StmtCompileTimeIf) -> Self {
        Self::CompileTimeIf(node)
    }
}

impl From<crate::StmtCForFrom> for Stmt {
    fn from(node: crate::StmtCForFrom) -> Self {
        Self::CForFrom(node)
    }
}

impl From<crate::StmtCWithTemplate> for Stmt {
    fn from(node: crate::StmtCWithTemplate) -> Self {
        Self::CWithTemplate(node)
    }
}

impl From<crate::StmtCOpaque> for Stmt {
    fn from(node: crate::StmtCOpaque) -> Self {
        Self::COpaque(node)
    }
}

impl From<crate::StmtGlobal> for Stmt {
    fn from(node: crate::StmtGlobal) -> Self {
        Self::Global(node)
    }
}

impl From<crate::StmtNonlocal> for Stmt {
    fn from(node: crate::StmtNonlocal) -> Self {
        Self::Nonlocal(node)
    }
}

impl From<crate::StmtExpr> for Stmt {
    fn from(node: crate::StmtExpr) -> Self {
        Self::Expr(node)
    }
}

impl From<crate::StmtPass> for Stmt {
    fn from(node: crate::StmtPass) -> Self {
        Self::Pass(node)
    }
}

impl From<crate::StmtBreak> for Stmt {
    fn from(node: crate::StmtBreak) -> Self {
        Self::Break(node)
    }
}

impl From<crate::StmtContinue> for Stmt {
    fn from(node: crate::StmtContinue) -> Self {
        Self::Continue(node)
    }
}

impl From<crate::StmtIpyEscapeCommand> for Stmt {
    fn from(node: crate::StmtIpyEscapeCommand) -> Self {
        Self::IpyEscapeCommand(node)
    }
}

impl ruff_text_size::Ranged for Stmt {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::FunctionDef(node) => node.range(),
            Self::ClassDef(node) => node.range(),
            Self::Return(node) => node.range(),
            Self::Delete(node) => node.range(),
            Self::TypeAlias(node) => node.range(),
            Self::Assign(node) => node.range(),
            Self::AugAssign(node) => node.range(),
            Self::AnnAssign(node) => node.range(),
            Self::For(node) => node.range(),
            Self::While(node) => node.range(),
            Self::If(node) => node.range(),
            Self::With(node) => node.range(),
            Self::Match(node) => node.range(),
            Self::Raise(node) => node.range(),
            Self::Try(node) => node.range(),
            Self::Assert(node) => node.range(),
            Self::Import(node) => node.range(),
            Self::ImportFrom(node) => node.range(),
            Self::CImport(node) => node.range(),
            Self::CImportFrom(node) => node.range(),
            Self::CDecl(node) => node.range(),
            Self::CFunctionDef(node) => node.range(),
            Self::CDefBlock(node) => node.range(),
            Self::CExtern(node) => node.range(),
            Self::CTypedef(node) => node.range(),
            Self::CStruct(node) => node.range(),
            Self::CEnum(node) => node.range(),
            Self::CFused(node) => node.range(),
            Self::CppClass(node) => node.range(),
            Self::CClassDef(node) => node.range(),
            Self::CProperty(node) => node.range(),
            Self::CInclude(node) => node.range(),
            Self::CompileTimeDef(node) => node.range(),
            Self::CompileTimeIf(node) => node.range(),
            Self::CForFrom(node) => node.range(),
            Self::CWithTemplate(node) => node.range(),
            Self::COpaque(node) => node.range(),
            Self::Global(node) => node.range(),
            Self::Nonlocal(node) => node.range(),
            Self::Expr(node) => node.range(),
            Self::Pass(node) => node.range(),
            Self::Break(node) => node.range(),
            Self::Continue(node) => node.range(),
            Self::IpyEscapeCommand(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for Stmt {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::FunctionDef(node) => node.node_index(),
            Self::ClassDef(node) => node.node_index(),
            Self::Return(node) => node.node_index(),
            Self::Delete(node) => node.node_index(),
            Self::TypeAlias(node) => node.node_index(),
            Self::Assign(node) => node.node_index(),
            Self::AugAssign(node) => node.node_index(),
            Self::AnnAssign(node) => node.node_index(),
            Self::For(node) => node.node_index(),
            Self::While(node) => node.node_index(),
            Self::If(node) => node.node_index(),
            Self::With(node) => node.node_index(),
            Self::Match(node) => node.node_index(),
            Self::Raise(node) => node.node_index(),
            Self::Try(node) => node.node_index(),
            Self::Assert(node) => node.node_index(),
            Self::Import(node) => node.node_index(),
            Self::ImportFrom(node) => node.node_index(),
            Self::CImport(node) => node.node_index(),
            Self::CImportFrom(node) => node.node_index(),
            Self::CDecl(node) => node.node_index(),
            Self::CFunctionDef(node) => node.node_index(),
            Self::CDefBlock(node) => node.node_index(),
            Self::CExtern(node) => node.node_index(),
            Self::CTypedef(node) => node.node_index(),
            Self::CStruct(node) => node.node_index(),
            Self::CEnum(node) => node.node_index(),
            Self::CFused(node) => node.node_index(),
            Self::CppClass(node) => node.node_index(),
            Self::CClassDef(node) => node.node_index(),
            Self::CProperty(node) => node.node_index(),
            Self::CInclude(node) => node.node_index(),
            Self::CompileTimeDef(node) => node.node_index(),
            Self::CompileTimeIf(node) => node.node_index(),
            Self::CForFrom(node) => node.node_index(),
            Self::CWithTemplate(node) => node.node_index(),
            Self::COpaque(node) => node.node_index(),
            Self::Global(node) => node.node_index(),
            Self::Nonlocal(node) => node.node_index(),
            Self::Expr(node) => node.node_index(),
            Self::Pass(node) => node.node_index(),
            Self::Break(node) => node.node_index(),
            Self::Continue(node) => node.node_index(),
            Self::IpyEscapeCommand(node) => node.node_index(),
        }
    }
}

#[allow(dead_code, clippy::match_wildcard_for_single_variants)]
impl Stmt {
    #[inline]
    pub const fn is_function_def_stmt(&self) -> bool {
        matches!(self, Self::FunctionDef(_))
    }

    #[inline]
    pub fn function_def_stmt(self) -> Option<crate::StmtFunctionDef> {
        match self {
            Self::FunctionDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_function_def_stmt(self) -> crate::StmtFunctionDef {
        match self {
            Self::FunctionDef(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_function_def_stmt_mut(&mut self) -> Option<&mut crate::StmtFunctionDef> {
        match self {
            Self::FunctionDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_function_def_stmt(&self) -> Option<&crate::StmtFunctionDef> {
        match self {
            Self::FunctionDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_class_def_stmt(&self) -> bool {
        matches!(self, Self::ClassDef(_))
    }

    #[inline]
    pub fn class_def_stmt(self) -> Option<crate::StmtClassDef> {
        match self {
            Self::ClassDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_class_def_stmt(self) -> crate::StmtClassDef {
        match self {
            Self::ClassDef(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_class_def_stmt_mut(&mut self) -> Option<&mut crate::StmtClassDef> {
        match self {
            Self::ClassDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_class_def_stmt(&self) -> Option<&crate::StmtClassDef> {
        match self {
            Self::ClassDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_return_stmt(&self) -> bool {
        matches!(self, Self::Return(_))
    }

    #[inline]
    pub fn return_stmt(self) -> Option<crate::StmtReturn> {
        match self {
            Self::Return(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_return_stmt(self) -> crate::StmtReturn {
        match self {
            Self::Return(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_return_stmt_mut(&mut self) -> Option<&mut crate::StmtReturn> {
        match self {
            Self::Return(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_return_stmt(&self) -> Option<&crate::StmtReturn> {
        match self {
            Self::Return(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_delete_stmt(&self) -> bool {
        matches!(self, Self::Delete(_))
    }

    #[inline]
    pub fn delete_stmt(self) -> Option<crate::StmtDelete> {
        match self {
            Self::Delete(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_delete_stmt(self) -> crate::StmtDelete {
        match self {
            Self::Delete(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_delete_stmt_mut(&mut self) -> Option<&mut crate::StmtDelete> {
        match self {
            Self::Delete(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_delete_stmt(&self) -> Option<&crate::StmtDelete> {
        match self {
            Self::Delete(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_type_alias_stmt(&self) -> bool {
        matches!(self, Self::TypeAlias(_))
    }

    #[inline]
    pub fn type_alias_stmt(self) -> Option<crate::StmtTypeAlias> {
        match self {
            Self::TypeAlias(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_type_alias_stmt(self) -> crate::StmtTypeAlias {
        match self {
            Self::TypeAlias(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_type_alias_stmt_mut(&mut self) -> Option<&mut crate::StmtTypeAlias> {
        match self {
            Self::TypeAlias(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_type_alias_stmt(&self) -> Option<&crate::StmtTypeAlias> {
        match self {
            Self::TypeAlias(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_assign_stmt(&self) -> bool {
        matches!(self, Self::Assign(_))
    }

    #[inline]
    pub fn assign_stmt(self) -> Option<crate::StmtAssign> {
        match self {
            Self::Assign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_assign_stmt(self) -> crate::StmtAssign {
        match self {
            Self::Assign(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_assign_stmt_mut(&mut self) -> Option<&mut crate::StmtAssign> {
        match self {
            Self::Assign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_assign_stmt(&self) -> Option<&crate::StmtAssign> {
        match self {
            Self::Assign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_aug_assign_stmt(&self) -> bool {
        matches!(self, Self::AugAssign(_))
    }

    #[inline]
    pub fn aug_assign_stmt(self) -> Option<crate::StmtAugAssign> {
        match self {
            Self::AugAssign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_aug_assign_stmt(self) -> crate::StmtAugAssign {
        match self {
            Self::AugAssign(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_aug_assign_stmt_mut(&mut self) -> Option<&mut crate::StmtAugAssign> {
        match self {
            Self::AugAssign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_aug_assign_stmt(&self) -> Option<&crate::StmtAugAssign> {
        match self {
            Self::AugAssign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_ann_assign_stmt(&self) -> bool {
        matches!(self, Self::AnnAssign(_))
    }

    #[inline]
    pub fn ann_assign_stmt(self) -> Option<crate::StmtAnnAssign> {
        match self {
            Self::AnnAssign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_ann_assign_stmt(self) -> crate::StmtAnnAssign {
        match self {
            Self::AnnAssign(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_ann_assign_stmt_mut(&mut self) -> Option<&mut crate::StmtAnnAssign> {
        match self {
            Self::AnnAssign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_ann_assign_stmt(&self) -> Option<&crate::StmtAnnAssign> {
        match self {
            Self::AnnAssign(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_for_stmt(&self) -> bool {
        matches!(self, Self::For(_))
    }

    #[inline]
    pub fn for_stmt(self) -> Option<crate::StmtFor> {
        match self {
            Self::For(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_for_stmt(self) -> crate::StmtFor {
        match self {
            Self::For(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_for_stmt_mut(&mut self) -> Option<&mut crate::StmtFor> {
        match self {
            Self::For(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_for_stmt(&self) -> Option<&crate::StmtFor> {
        match self {
            Self::For(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_while_stmt(&self) -> bool {
        matches!(self, Self::While(_))
    }

    #[inline]
    pub fn while_stmt(self) -> Option<crate::StmtWhile> {
        match self {
            Self::While(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_while_stmt(self) -> crate::StmtWhile {
        match self {
            Self::While(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_while_stmt_mut(&mut self) -> Option<&mut crate::StmtWhile> {
        match self {
            Self::While(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_while_stmt(&self) -> Option<&crate::StmtWhile> {
        match self {
            Self::While(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_if_stmt(&self) -> bool {
        matches!(self, Self::If(_))
    }

    #[inline]
    pub fn if_stmt(self) -> Option<crate::StmtIf> {
        match self {
            Self::If(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_if_stmt(self) -> crate::StmtIf {
        match self {
            Self::If(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_if_stmt_mut(&mut self) -> Option<&mut crate::StmtIf> {
        match self {
            Self::If(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_if_stmt(&self) -> Option<&crate::StmtIf> {
        match self {
            Self::If(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_with_stmt(&self) -> bool {
        matches!(self, Self::With(_))
    }

    #[inline]
    pub fn with_stmt(self) -> Option<crate::StmtWith> {
        match self {
            Self::With(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_with_stmt(self) -> crate::StmtWith {
        match self {
            Self::With(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_with_stmt_mut(&mut self) -> Option<&mut crate::StmtWith> {
        match self {
            Self::With(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_with_stmt(&self) -> Option<&crate::StmtWith> {
        match self {
            Self::With(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_stmt(&self) -> bool {
        matches!(self, Self::Match(_))
    }

    #[inline]
    pub fn match_stmt(self) -> Option<crate::StmtMatch> {
        match self {
            Self::Match(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_stmt(self) -> crate::StmtMatch {
        match self {
            Self::Match(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_stmt_mut(&mut self) -> Option<&mut crate::StmtMatch> {
        match self {
            Self::Match(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_stmt(&self) -> Option<&crate::StmtMatch> {
        match self {
            Self::Match(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_raise_stmt(&self) -> bool {
        matches!(self, Self::Raise(_))
    }

    #[inline]
    pub fn raise_stmt(self) -> Option<crate::StmtRaise> {
        match self {
            Self::Raise(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_raise_stmt(self) -> crate::StmtRaise {
        match self {
            Self::Raise(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_raise_stmt_mut(&mut self) -> Option<&mut crate::StmtRaise> {
        match self {
            Self::Raise(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_raise_stmt(&self) -> Option<&crate::StmtRaise> {
        match self {
            Self::Raise(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_try_stmt(&self) -> bool {
        matches!(self, Self::Try(_))
    }

    #[inline]
    pub fn try_stmt(self) -> Option<crate::StmtTry> {
        match self {
            Self::Try(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_try_stmt(self) -> crate::StmtTry {
        match self {
            Self::Try(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_try_stmt_mut(&mut self) -> Option<&mut crate::StmtTry> {
        match self {
            Self::Try(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_try_stmt(&self) -> Option<&crate::StmtTry> {
        match self {
            Self::Try(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_assert_stmt(&self) -> bool {
        matches!(self, Self::Assert(_))
    }

    #[inline]
    pub fn assert_stmt(self) -> Option<crate::StmtAssert> {
        match self {
            Self::Assert(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_assert_stmt(self) -> crate::StmtAssert {
        match self {
            Self::Assert(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_assert_stmt_mut(&mut self) -> Option<&mut crate::StmtAssert> {
        match self {
            Self::Assert(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_assert_stmt(&self) -> Option<&crate::StmtAssert> {
        match self {
            Self::Assert(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_import_stmt(&self) -> bool {
        matches!(self, Self::Import(_))
    }

    #[inline]
    pub fn import_stmt(self) -> Option<crate::StmtImport> {
        match self {
            Self::Import(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_import_stmt(self) -> crate::StmtImport {
        match self {
            Self::Import(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_import_stmt_mut(&mut self) -> Option<&mut crate::StmtImport> {
        match self {
            Self::Import(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_import_stmt(&self) -> Option<&crate::StmtImport> {
        match self {
            Self::Import(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_import_from_stmt(&self) -> bool {
        matches!(self, Self::ImportFrom(_))
    }

    #[inline]
    pub fn import_from_stmt(self) -> Option<crate::StmtImportFrom> {
        match self {
            Self::ImportFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_import_from_stmt(self) -> crate::StmtImportFrom {
        match self {
            Self::ImportFrom(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_import_from_stmt_mut(&mut self) -> Option<&mut crate::StmtImportFrom> {
        match self {
            Self::ImportFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_import_from_stmt(&self) -> Option<&crate::StmtImportFrom> {
        match self {
            Self::ImportFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_import_stmt(&self) -> bool {
        matches!(self, Self::CImport(_))
    }

    #[inline]
    pub fn c_import_stmt(self) -> Option<crate::StmtCImport> {
        match self {
            Self::CImport(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_import_stmt(self) -> crate::StmtCImport {
        match self {
            Self::CImport(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_import_stmt_mut(&mut self) -> Option<&mut crate::StmtCImport> {
        match self {
            Self::CImport(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_import_stmt(&self) -> Option<&crate::StmtCImport> {
        match self {
            Self::CImport(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_import_from_stmt(&self) -> bool {
        matches!(self, Self::CImportFrom(_))
    }

    #[inline]
    pub fn c_import_from_stmt(self) -> Option<crate::StmtCImportFrom> {
        match self {
            Self::CImportFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_import_from_stmt(self) -> crate::StmtCImportFrom {
        match self {
            Self::CImportFrom(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_import_from_stmt_mut(&mut self) -> Option<&mut crate::StmtCImportFrom> {
        match self {
            Self::CImportFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_import_from_stmt(&self) -> Option<&crate::StmtCImportFrom> {
        match self {
            Self::CImportFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_decl_stmt(&self) -> bool {
        matches!(self, Self::CDecl(_))
    }

    #[inline]
    pub fn c_decl_stmt(self) -> Option<crate::StmtCDecl> {
        match self {
            Self::CDecl(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_decl_stmt(self) -> crate::StmtCDecl {
        match self {
            Self::CDecl(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_decl_stmt_mut(&mut self) -> Option<&mut crate::StmtCDecl> {
        match self {
            Self::CDecl(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_decl_stmt(&self) -> Option<&crate::StmtCDecl> {
        match self {
            Self::CDecl(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_function_def_stmt(&self) -> bool {
        matches!(self, Self::CFunctionDef(_))
    }

    #[inline]
    pub fn c_function_def_stmt(self) -> Option<crate::StmtCFunctionDef> {
        match self {
            Self::CFunctionDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_function_def_stmt(self) -> crate::StmtCFunctionDef {
        match self {
            Self::CFunctionDef(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_function_def_stmt_mut(&mut self) -> Option<&mut crate::StmtCFunctionDef> {
        match self {
            Self::CFunctionDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_function_def_stmt(&self) -> Option<&crate::StmtCFunctionDef> {
        match self {
            Self::CFunctionDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_def_block_stmt(&self) -> bool {
        matches!(self, Self::CDefBlock(_))
    }

    #[inline]
    pub fn c_def_block_stmt(self) -> Option<crate::StmtCDefBlock> {
        match self {
            Self::CDefBlock(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_def_block_stmt(self) -> crate::StmtCDefBlock {
        match self {
            Self::CDefBlock(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_def_block_stmt_mut(&mut self) -> Option<&mut crate::StmtCDefBlock> {
        match self {
            Self::CDefBlock(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_def_block_stmt(&self) -> Option<&crate::StmtCDefBlock> {
        match self {
            Self::CDefBlock(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_extern_stmt(&self) -> bool {
        matches!(self, Self::CExtern(_))
    }

    #[inline]
    pub fn c_extern_stmt(self) -> Option<crate::StmtCExtern> {
        match self {
            Self::CExtern(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_extern_stmt(self) -> crate::StmtCExtern {
        match self {
            Self::CExtern(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_extern_stmt_mut(&mut self) -> Option<&mut crate::StmtCExtern> {
        match self {
            Self::CExtern(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_extern_stmt(&self) -> Option<&crate::StmtCExtern> {
        match self {
            Self::CExtern(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_typedef_stmt(&self) -> bool {
        matches!(self, Self::CTypedef(_))
    }

    #[inline]
    pub fn c_typedef_stmt(self) -> Option<crate::StmtCTypedef> {
        match self {
            Self::CTypedef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_typedef_stmt(self) -> crate::StmtCTypedef {
        match self {
            Self::CTypedef(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_typedef_stmt_mut(&mut self) -> Option<&mut crate::StmtCTypedef> {
        match self {
            Self::CTypedef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_typedef_stmt(&self) -> Option<&crate::StmtCTypedef> {
        match self {
            Self::CTypedef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_struct_stmt(&self) -> bool {
        matches!(self, Self::CStruct(_))
    }

    #[inline]
    pub fn c_struct_stmt(self) -> Option<crate::StmtCStruct> {
        match self {
            Self::CStruct(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_struct_stmt(self) -> crate::StmtCStruct {
        match self {
            Self::CStruct(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_struct_stmt_mut(&mut self) -> Option<&mut crate::StmtCStruct> {
        match self {
            Self::CStruct(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_struct_stmt(&self) -> Option<&crate::StmtCStruct> {
        match self {
            Self::CStruct(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_enum_stmt(&self) -> bool {
        matches!(self, Self::CEnum(_))
    }

    #[inline]
    pub fn c_enum_stmt(self) -> Option<crate::StmtCEnum> {
        match self {
            Self::CEnum(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_enum_stmt(self) -> crate::StmtCEnum {
        match self {
            Self::CEnum(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_enum_stmt_mut(&mut self) -> Option<&mut crate::StmtCEnum> {
        match self {
            Self::CEnum(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_enum_stmt(&self) -> Option<&crate::StmtCEnum> {
        match self {
            Self::CEnum(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_fused_stmt(&self) -> bool {
        matches!(self, Self::CFused(_))
    }

    #[inline]
    pub fn c_fused_stmt(self) -> Option<crate::StmtCFused> {
        match self {
            Self::CFused(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_fused_stmt(self) -> crate::StmtCFused {
        match self {
            Self::CFused(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_fused_stmt_mut(&mut self) -> Option<&mut crate::StmtCFused> {
        match self {
            Self::CFused(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_fused_stmt(&self) -> Option<&crate::StmtCFused> {
        match self {
            Self::CFused(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_cpp_class_stmt(&self) -> bool {
        matches!(self, Self::CppClass(_))
    }

    #[inline]
    pub fn cpp_class_stmt(self) -> Option<crate::StmtCppClass> {
        match self {
            Self::CppClass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_cpp_class_stmt(self) -> crate::StmtCppClass {
        match self {
            Self::CppClass(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_cpp_class_stmt_mut(&mut self) -> Option<&mut crate::StmtCppClass> {
        match self {
            Self::CppClass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_cpp_class_stmt(&self) -> Option<&crate::StmtCppClass> {
        match self {
            Self::CppClass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_class_def_stmt(&self) -> bool {
        matches!(self, Self::CClassDef(_))
    }

    #[inline]
    pub fn c_class_def_stmt(self) -> Option<crate::StmtCClassDef> {
        match self {
            Self::CClassDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_class_def_stmt(self) -> crate::StmtCClassDef {
        match self {
            Self::CClassDef(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_class_def_stmt_mut(&mut self) -> Option<&mut crate::StmtCClassDef> {
        match self {
            Self::CClassDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_class_def_stmt(&self) -> Option<&crate::StmtCClassDef> {
        match self {
            Self::CClassDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_property_stmt(&self) -> bool {
        matches!(self, Self::CProperty(_))
    }

    #[inline]
    pub fn c_property_stmt(self) -> Option<crate::StmtCProperty> {
        match self {
            Self::CProperty(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_property_stmt(self) -> crate::StmtCProperty {
        match self {
            Self::CProperty(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_property_stmt_mut(&mut self) -> Option<&mut crate::StmtCProperty> {
        match self {
            Self::CProperty(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_property_stmt(&self) -> Option<&crate::StmtCProperty> {
        match self {
            Self::CProperty(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_include_stmt(&self) -> bool {
        matches!(self, Self::CInclude(_))
    }

    #[inline]
    pub fn c_include_stmt(self) -> Option<crate::StmtCInclude> {
        match self {
            Self::CInclude(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_include_stmt(self) -> crate::StmtCInclude {
        match self {
            Self::CInclude(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_include_stmt_mut(&mut self) -> Option<&mut crate::StmtCInclude> {
        match self {
            Self::CInclude(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_include_stmt(&self) -> Option<&crate::StmtCInclude> {
        match self {
            Self::CInclude(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_compile_time_def_stmt(&self) -> bool {
        matches!(self, Self::CompileTimeDef(_))
    }

    #[inline]
    pub fn compile_time_def_stmt(self) -> Option<crate::StmtCompileTimeDef> {
        match self {
            Self::CompileTimeDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_compile_time_def_stmt(self) -> crate::StmtCompileTimeDef {
        match self {
            Self::CompileTimeDef(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_compile_time_def_stmt_mut(&mut self) -> Option<&mut crate::StmtCompileTimeDef> {
        match self {
            Self::CompileTimeDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_compile_time_def_stmt(&self) -> Option<&crate::StmtCompileTimeDef> {
        match self {
            Self::CompileTimeDef(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_compile_time_if_stmt(&self) -> bool {
        matches!(self, Self::CompileTimeIf(_))
    }

    #[inline]
    pub fn compile_time_if_stmt(self) -> Option<crate::StmtCompileTimeIf> {
        match self {
            Self::CompileTimeIf(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_compile_time_if_stmt(self) -> crate::StmtCompileTimeIf {
        match self {
            Self::CompileTimeIf(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_compile_time_if_stmt_mut(&mut self) -> Option<&mut crate::StmtCompileTimeIf> {
        match self {
            Self::CompileTimeIf(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_compile_time_if_stmt(&self) -> Option<&crate::StmtCompileTimeIf> {
        match self {
            Self::CompileTimeIf(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_for_from_stmt(&self) -> bool {
        matches!(self, Self::CForFrom(_))
    }

    #[inline]
    pub fn c_for_from_stmt(self) -> Option<crate::StmtCForFrom> {
        match self {
            Self::CForFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_for_from_stmt(self) -> crate::StmtCForFrom {
        match self {
            Self::CForFrom(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_for_from_stmt_mut(&mut self) -> Option<&mut crate::StmtCForFrom> {
        match self {
            Self::CForFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_for_from_stmt(&self) -> Option<&crate::StmtCForFrom> {
        match self {
            Self::CForFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_with_template_stmt(&self) -> bool {
        matches!(self, Self::CWithTemplate(_))
    }

    #[inline]
    pub fn c_with_template_stmt(self) -> Option<crate::StmtCWithTemplate> {
        match self {
            Self::CWithTemplate(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_with_template_stmt(self) -> crate::StmtCWithTemplate {
        match self {
            Self::CWithTemplate(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_with_template_stmt_mut(&mut self) -> Option<&mut crate::StmtCWithTemplate> {
        match self {
            Self::CWithTemplate(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_with_template_stmt(&self) -> Option<&crate::StmtCWithTemplate> {
        match self {
            Self::CWithTemplate(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_opaque_stmt(&self) -> bool {
        matches!(self, Self::COpaque(_))
    }

    #[inline]
    pub fn c_opaque_stmt(self) -> Option<crate::StmtCOpaque> {
        match self {
            Self::COpaque(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_opaque_stmt(self) -> crate::StmtCOpaque {
        match self {
            Self::COpaque(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_opaque_stmt_mut(&mut self) -> Option<&mut crate::StmtCOpaque> {
        match self {
            Self::COpaque(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_opaque_stmt(&self) -> Option<&crate::StmtCOpaque> {
        match self {
            Self::COpaque(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_global_stmt(&self) -> bool {
        matches!(self, Self::Global(_))
    }

    #[inline]
    pub fn global_stmt(self) -> Option<crate::StmtGlobal> {
        match self {
            Self::Global(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_global_stmt(self) -> crate::StmtGlobal {
        match self {
            Self::Global(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_global_stmt_mut(&mut self) -> Option<&mut crate::StmtGlobal> {
        match self {
            Self::Global(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_global_stmt(&self) -> Option<&crate::StmtGlobal> {
        match self {
            Self::Global(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_nonlocal_stmt(&self) -> bool {
        matches!(self, Self::Nonlocal(_))
    }

    #[inline]
    pub fn nonlocal_stmt(self) -> Option<crate::StmtNonlocal> {
        match self {
            Self::Nonlocal(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_nonlocal_stmt(self) -> crate::StmtNonlocal {
        match self {
            Self::Nonlocal(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_nonlocal_stmt_mut(&mut self) -> Option<&mut crate::StmtNonlocal> {
        match self {
            Self::Nonlocal(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_nonlocal_stmt(&self) -> Option<&crate::StmtNonlocal> {
        match self {
            Self::Nonlocal(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_expr_stmt(&self) -> bool {
        matches!(self, Self::Expr(_))
    }

    #[inline]
    pub fn expr_stmt(self) -> Option<crate::StmtExpr> {
        match self {
            Self::Expr(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_expr_stmt(self) -> crate::StmtExpr {
        match self {
            Self::Expr(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_expr_stmt_mut(&mut self) -> Option<&mut crate::StmtExpr> {
        match self {
            Self::Expr(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_expr_stmt(&self) -> Option<&crate::StmtExpr> {
        match self {
            Self::Expr(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_pass_stmt(&self) -> bool {
        matches!(self, Self::Pass(_))
    }

    #[inline]
    pub fn pass_stmt(self) -> Option<crate::StmtPass> {
        match self {
            Self::Pass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_pass_stmt(self) -> crate::StmtPass {
        match self {
            Self::Pass(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_pass_stmt_mut(&mut self) -> Option<&mut crate::StmtPass> {
        match self {
            Self::Pass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_pass_stmt(&self) -> Option<&crate::StmtPass> {
        match self {
            Self::Pass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_break_stmt(&self) -> bool {
        matches!(self, Self::Break(_))
    }

    #[inline]
    pub fn break_stmt(self) -> Option<crate::StmtBreak> {
        match self {
            Self::Break(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_break_stmt(self) -> crate::StmtBreak {
        match self {
            Self::Break(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_break_stmt_mut(&mut self) -> Option<&mut crate::StmtBreak> {
        match self {
            Self::Break(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_break_stmt(&self) -> Option<&crate::StmtBreak> {
        match self {
            Self::Break(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_continue_stmt(&self) -> bool {
        matches!(self, Self::Continue(_))
    }

    #[inline]
    pub fn continue_stmt(self) -> Option<crate::StmtContinue> {
        match self {
            Self::Continue(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_continue_stmt(self) -> crate::StmtContinue {
        match self {
            Self::Continue(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_continue_stmt_mut(&mut self) -> Option<&mut crate::StmtContinue> {
        match self {
            Self::Continue(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_continue_stmt(&self) -> Option<&crate::StmtContinue> {
        match self {
            Self::Continue(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_ipy_escape_command_stmt(&self) -> bool {
        matches!(self, Self::IpyEscapeCommand(_))
    }

    #[inline]
    pub fn ipy_escape_command_stmt(self) -> Option<crate::StmtIpyEscapeCommand> {
        match self {
            Self::IpyEscapeCommand(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_ipy_escape_command_stmt(self) -> crate::StmtIpyEscapeCommand {
        match self {
            Self::IpyEscapeCommand(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_ipy_escape_command_stmt_mut(&mut self) -> Option<&mut crate::StmtIpyEscapeCommand> {
        match self {
            Self::IpyEscapeCommand(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_ipy_escape_command_stmt(&self) -> Option<&crate::StmtIpyEscapeCommand> {
        match self {
            Self::IpyEscapeCommand(val) => Some(val),
            _ => None,
        }
    }
}

/// See also [expr](https://docs.python.org/3/library/ast.html#ast.expr)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum Expr {
    BoolOp(crate::ExprBoolOp),
    Named(crate::ExprNamed),
    BinOp(crate::ExprBinOp),
    UnaryOp(crate::ExprUnaryOp),
    Lambda(crate::ExprLambda),
    If(crate::ExprIf),
    Dict(crate::ExprDict),
    Set(crate::ExprSet),
    ListComp(crate::ExprListComp),
    SetComp(crate::ExprSetComp),
    DictComp(crate::ExprDictComp),
    Generator(crate::ExprGenerator),
    Await(crate::ExprAwait),
    Yield(crate::ExprYield),
    YieldFrom(crate::ExprYieldFrom),
    Compare(crate::ExprCompare),
    Call(crate::ExprCall),
    FString(crate::ExprFString),
    TString(crate::ExprTString),
    StringLiteral(crate::ExprStringLiteral),
    BytesLiteral(crate::ExprBytesLiteral),
    NumberLiteral(crate::ExprNumberLiteral),
    BooleanLiteral(crate::ExprBooleanLiteral),
    NoneLiteral(crate::ExprNoneLiteral),
    EllipsisLiteral(crate::ExprEllipsisLiteral),
    Attribute(crate::ExprAttribute),
    Subscript(crate::ExprSubscript),
    Starred(crate::ExprStarred),
    Name(crate::ExprName),
    List(crate::ExprList),
    Tuple(crate::ExprTuple),
    Slice(crate::ExprSlice),
    IpyEscapeCommand(crate::ExprIpyEscapeCommand),
    CCast(crate::ExprCCast),
    CSizeof(crate::ExprCSizeof),
    CAddressOf(crate::ExprCAddressOf),
    CNew(crate::ExprCNew),
    CNull(crate::ExprCNull),
    CGil(crate::ExprCGil),
    CForFromBounds(crate::ExprCForFromBounds),
    CCharLiteral(crate::ExprCCharLiteral),
    CBackquote(crate::ExprCBackquote),
}

impl From<crate::ExprBoolOp> for Expr {
    fn from(node: crate::ExprBoolOp) -> Self {
        Self::BoolOp(node)
    }
}

impl From<crate::ExprNamed> for Expr {
    fn from(node: crate::ExprNamed) -> Self {
        Self::Named(node)
    }
}

impl From<crate::ExprBinOp> for Expr {
    fn from(node: crate::ExprBinOp) -> Self {
        Self::BinOp(node)
    }
}

impl From<crate::ExprUnaryOp> for Expr {
    fn from(node: crate::ExprUnaryOp) -> Self {
        Self::UnaryOp(node)
    }
}

impl From<crate::ExprLambda> for Expr {
    fn from(node: crate::ExprLambda) -> Self {
        Self::Lambda(node)
    }
}

impl From<crate::ExprIf> for Expr {
    fn from(node: crate::ExprIf) -> Self {
        Self::If(node)
    }
}

impl From<crate::ExprDict> for Expr {
    fn from(node: crate::ExprDict) -> Self {
        Self::Dict(node)
    }
}

impl From<crate::ExprSet> for Expr {
    fn from(node: crate::ExprSet) -> Self {
        Self::Set(node)
    }
}

impl From<crate::ExprListComp> for Expr {
    fn from(node: crate::ExprListComp) -> Self {
        Self::ListComp(node)
    }
}

impl From<crate::ExprSetComp> for Expr {
    fn from(node: crate::ExprSetComp) -> Self {
        Self::SetComp(node)
    }
}

impl From<crate::ExprDictComp> for Expr {
    fn from(node: crate::ExprDictComp) -> Self {
        Self::DictComp(node)
    }
}

impl From<crate::ExprGenerator> for Expr {
    fn from(node: crate::ExprGenerator) -> Self {
        Self::Generator(node)
    }
}

impl From<crate::ExprAwait> for Expr {
    fn from(node: crate::ExprAwait) -> Self {
        Self::Await(node)
    }
}

impl From<crate::ExprYield> for Expr {
    fn from(node: crate::ExprYield) -> Self {
        Self::Yield(node)
    }
}

impl From<crate::ExprYieldFrom> for Expr {
    fn from(node: crate::ExprYieldFrom) -> Self {
        Self::YieldFrom(node)
    }
}

impl From<crate::ExprCompare> for Expr {
    fn from(node: crate::ExprCompare) -> Self {
        Self::Compare(node)
    }
}

impl From<crate::ExprCall> for Expr {
    fn from(node: crate::ExprCall) -> Self {
        Self::Call(node)
    }
}

impl From<crate::ExprFString> for Expr {
    fn from(node: crate::ExprFString) -> Self {
        Self::FString(node)
    }
}

impl From<crate::ExprTString> for Expr {
    fn from(node: crate::ExprTString) -> Self {
        Self::TString(node)
    }
}

impl From<crate::ExprStringLiteral> for Expr {
    fn from(node: crate::ExprStringLiteral) -> Self {
        Self::StringLiteral(node)
    }
}

impl From<crate::ExprBytesLiteral> for Expr {
    fn from(node: crate::ExprBytesLiteral) -> Self {
        Self::BytesLiteral(node)
    }
}

impl From<crate::ExprNumberLiteral> for Expr {
    fn from(node: crate::ExprNumberLiteral) -> Self {
        Self::NumberLiteral(node)
    }
}

impl From<crate::ExprBooleanLiteral> for Expr {
    fn from(node: crate::ExprBooleanLiteral) -> Self {
        Self::BooleanLiteral(node)
    }
}

impl From<crate::ExprNoneLiteral> for Expr {
    fn from(node: crate::ExprNoneLiteral) -> Self {
        Self::NoneLiteral(node)
    }
}

impl From<crate::ExprEllipsisLiteral> for Expr {
    fn from(node: crate::ExprEllipsisLiteral) -> Self {
        Self::EllipsisLiteral(node)
    }
}

impl From<crate::ExprAttribute> for Expr {
    fn from(node: crate::ExprAttribute) -> Self {
        Self::Attribute(node)
    }
}

impl From<crate::ExprSubscript> for Expr {
    fn from(node: crate::ExprSubscript) -> Self {
        Self::Subscript(node)
    }
}

impl From<crate::ExprStarred> for Expr {
    fn from(node: crate::ExprStarred) -> Self {
        Self::Starred(node)
    }
}

impl From<crate::ExprName> for Expr {
    fn from(node: crate::ExprName) -> Self {
        Self::Name(node)
    }
}

impl From<crate::ExprList> for Expr {
    fn from(node: crate::ExprList) -> Self {
        Self::List(node)
    }
}

impl From<crate::ExprTuple> for Expr {
    fn from(node: crate::ExprTuple) -> Self {
        Self::Tuple(node)
    }
}

impl From<crate::ExprSlice> for Expr {
    fn from(node: crate::ExprSlice) -> Self {
        Self::Slice(node)
    }
}

impl From<crate::ExprIpyEscapeCommand> for Expr {
    fn from(node: crate::ExprIpyEscapeCommand) -> Self {
        Self::IpyEscapeCommand(node)
    }
}

impl From<crate::ExprCCast> for Expr {
    fn from(node: crate::ExprCCast) -> Self {
        Self::CCast(node)
    }
}

impl From<crate::ExprCSizeof> for Expr {
    fn from(node: crate::ExprCSizeof) -> Self {
        Self::CSizeof(node)
    }
}

impl From<crate::ExprCAddressOf> for Expr {
    fn from(node: crate::ExprCAddressOf) -> Self {
        Self::CAddressOf(node)
    }
}

impl From<crate::ExprCNew> for Expr {
    fn from(node: crate::ExprCNew) -> Self {
        Self::CNew(node)
    }
}

impl From<crate::ExprCNull> for Expr {
    fn from(node: crate::ExprCNull) -> Self {
        Self::CNull(node)
    }
}

impl From<crate::ExprCGil> for Expr {
    fn from(node: crate::ExprCGil) -> Self {
        Self::CGil(node)
    }
}

impl From<crate::ExprCForFromBounds> for Expr {
    fn from(node: crate::ExprCForFromBounds) -> Self {
        Self::CForFromBounds(node)
    }
}

impl From<crate::ExprCCharLiteral> for Expr {
    fn from(node: crate::ExprCCharLiteral) -> Self {
        Self::CCharLiteral(node)
    }
}

impl From<crate::ExprCBackquote> for Expr {
    fn from(node: crate::ExprCBackquote) -> Self {
        Self::CBackquote(node)
    }
}

impl ruff_text_size::Ranged for Expr {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::BoolOp(node) => node.range(),
            Self::Named(node) => node.range(),
            Self::BinOp(node) => node.range(),
            Self::UnaryOp(node) => node.range(),
            Self::Lambda(node) => node.range(),
            Self::If(node) => node.range(),
            Self::Dict(node) => node.range(),
            Self::Set(node) => node.range(),
            Self::ListComp(node) => node.range(),
            Self::SetComp(node) => node.range(),
            Self::DictComp(node) => node.range(),
            Self::Generator(node) => node.range(),
            Self::Await(node) => node.range(),
            Self::Yield(node) => node.range(),
            Self::YieldFrom(node) => node.range(),
            Self::Compare(node) => node.range(),
            Self::Call(node) => node.range(),
            Self::FString(node) => node.range(),
            Self::TString(node) => node.range(),
            Self::StringLiteral(node) => node.range(),
            Self::BytesLiteral(node) => node.range(),
            Self::NumberLiteral(node) => node.range(),
            Self::BooleanLiteral(node) => node.range(),
            Self::NoneLiteral(node) => node.range(),
            Self::EllipsisLiteral(node) => node.range(),
            Self::Attribute(node) => node.range(),
            Self::Subscript(node) => node.range(),
            Self::Starred(node) => node.range(),
            Self::Name(node) => node.range(),
            Self::List(node) => node.range(),
            Self::Tuple(node) => node.range(),
            Self::Slice(node) => node.range(),
            Self::IpyEscapeCommand(node) => node.range(),
            Self::CCast(node) => node.range(),
            Self::CSizeof(node) => node.range(),
            Self::CAddressOf(node) => node.range(),
            Self::CNew(node) => node.range(),
            Self::CNull(node) => node.range(),
            Self::CGil(node) => node.range(),
            Self::CForFromBounds(node) => node.range(),
            Self::CCharLiteral(node) => node.range(),
            Self::CBackquote(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for Expr {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::BoolOp(node) => node.node_index(),
            Self::Named(node) => node.node_index(),
            Self::BinOp(node) => node.node_index(),
            Self::UnaryOp(node) => node.node_index(),
            Self::Lambda(node) => node.node_index(),
            Self::If(node) => node.node_index(),
            Self::Dict(node) => node.node_index(),
            Self::Set(node) => node.node_index(),
            Self::ListComp(node) => node.node_index(),
            Self::SetComp(node) => node.node_index(),
            Self::DictComp(node) => node.node_index(),
            Self::Generator(node) => node.node_index(),
            Self::Await(node) => node.node_index(),
            Self::Yield(node) => node.node_index(),
            Self::YieldFrom(node) => node.node_index(),
            Self::Compare(node) => node.node_index(),
            Self::Call(node) => node.node_index(),
            Self::FString(node) => node.node_index(),
            Self::TString(node) => node.node_index(),
            Self::StringLiteral(node) => node.node_index(),
            Self::BytesLiteral(node) => node.node_index(),
            Self::NumberLiteral(node) => node.node_index(),
            Self::BooleanLiteral(node) => node.node_index(),
            Self::NoneLiteral(node) => node.node_index(),
            Self::EllipsisLiteral(node) => node.node_index(),
            Self::Attribute(node) => node.node_index(),
            Self::Subscript(node) => node.node_index(),
            Self::Starred(node) => node.node_index(),
            Self::Name(node) => node.node_index(),
            Self::List(node) => node.node_index(),
            Self::Tuple(node) => node.node_index(),
            Self::Slice(node) => node.node_index(),
            Self::IpyEscapeCommand(node) => node.node_index(),
            Self::CCast(node) => node.node_index(),
            Self::CSizeof(node) => node.node_index(),
            Self::CAddressOf(node) => node.node_index(),
            Self::CNew(node) => node.node_index(),
            Self::CNull(node) => node.node_index(),
            Self::CGil(node) => node.node_index(),
            Self::CForFromBounds(node) => node.node_index(),
            Self::CCharLiteral(node) => node.node_index(),
            Self::CBackquote(node) => node.node_index(),
        }
    }
}

#[allow(dead_code, clippy::match_wildcard_for_single_variants)]
impl Expr {
    #[inline]
    pub const fn is_bool_op_expr(&self) -> bool {
        matches!(self, Self::BoolOp(_))
    }

    #[inline]
    pub fn bool_op_expr(self) -> Option<crate::ExprBoolOp> {
        match self {
            Self::BoolOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_bool_op_expr(self) -> crate::ExprBoolOp {
        match self {
            Self::BoolOp(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_bool_op_expr_mut(&mut self) -> Option<&mut crate::ExprBoolOp> {
        match self {
            Self::BoolOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_bool_op_expr(&self) -> Option<&crate::ExprBoolOp> {
        match self {
            Self::BoolOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_named_expr(&self) -> bool {
        matches!(self, Self::Named(_))
    }

    #[inline]
    pub fn named_expr(self) -> Option<crate::ExprNamed> {
        match self {
            Self::Named(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_named_expr(self) -> crate::ExprNamed {
        match self {
            Self::Named(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_named_expr_mut(&mut self) -> Option<&mut crate::ExprNamed> {
        match self {
            Self::Named(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_named_expr(&self) -> Option<&crate::ExprNamed> {
        match self {
            Self::Named(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_bin_op_expr(&self) -> bool {
        matches!(self, Self::BinOp(_))
    }

    #[inline]
    pub fn bin_op_expr(self) -> Option<crate::ExprBinOp> {
        match self {
            Self::BinOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_bin_op_expr(self) -> crate::ExprBinOp {
        match self {
            Self::BinOp(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_bin_op_expr_mut(&mut self) -> Option<&mut crate::ExprBinOp> {
        match self {
            Self::BinOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_bin_op_expr(&self) -> Option<&crate::ExprBinOp> {
        match self {
            Self::BinOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_unary_op_expr(&self) -> bool {
        matches!(self, Self::UnaryOp(_))
    }

    #[inline]
    pub fn unary_op_expr(self) -> Option<crate::ExprUnaryOp> {
        match self {
            Self::UnaryOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_unary_op_expr(self) -> crate::ExprUnaryOp {
        match self {
            Self::UnaryOp(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_unary_op_expr_mut(&mut self) -> Option<&mut crate::ExprUnaryOp> {
        match self {
            Self::UnaryOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_unary_op_expr(&self) -> Option<&crate::ExprUnaryOp> {
        match self {
            Self::UnaryOp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_lambda_expr(&self) -> bool {
        matches!(self, Self::Lambda(_))
    }

    #[inline]
    pub fn lambda_expr(self) -> Option<crate::ExprLambda> {
        match self {
            Self::Lambda(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_lambda_expr(self) -> crate::ExprLambda {
        match self {
            Self::Lambda(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_lambda_expr_mut(&mut self) -> Option<&mut crate::ExprLambda> {
        match self {
            Self::Lambda(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_lambda_expr(&self) -> Option<&crate::ExprLambda> {
        match self {
            Self::Lambda(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_if_expr(&self) -> bool {
        matches!(self, Self::If(_))
    }

    #[inline]
    pub fn if_expr(self) -> Option<crate::ExprIf> {
        match self {
            Self::If(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_if_expr(self) -> crate::ExprIf {
        match self {
            Self::If(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_if_expr_mut(&mut self) -> Option<&mut crate::ExprIf> {
        match self {
            Self::If(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_if_expr(&self) -> Option<&crate::ExprIf> {
        match self {
            Self::If(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_dict_expr(&self) -> bool {
        matches!(self, Self::Dict(_))
    }

    #[inline]
    pub fn dict_expr(self) -> Option<crate::ExprDict> {
        match self {
            Self::Dict(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_dict_expr(self) -> crate::ExprDict {
        match self {
            Self::Dict(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_dict_expr_mut(&mut self) -> Option<&mut crate::ExprDict> {
        match self {
            Self::Dict(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_dict_expr(&self) -> Option<&crate::ExprDict> {
        match self {
            Self::Dict(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_set_expr(&self) -> bool {
        matches!(self, Self::Set(_))
    }

    #[inline]
    pub fn set_expr(self) -> Option<crate::ExprSet> {
        match self {
            Self::Set(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_set_expr(self) -> crate::ExprSet {
        match self {
            Self::Set(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_set_expr_mut(&mut self) -> Option<&mut crate::ExprSet> {
        match self {
            Self::Set(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_set_expr(&self) -> Option<&crate::ExprSet> {
        match self {
            Self::Set(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_list_comp_expr(&self) -> bool {
        matches!(self, Self::ListComp(_))
    }

    #[inline]
    pub fn list_comp_expr(self) -> Option<crate::ExprListComp> {
        match self {
            Self::ListComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_list_comp_expr(self) -> crate::ExprListComp {
        match self {
            Self::ListComp(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_list_comp_expr_mut(&mut self) -> Option<&mut crate::ExprListComp> {
        match self {
            Self::ListComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_list_comp_expr(&self) -> Option<&crate::ExprListComp> {
        match self {
            Self::ListComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_set_comp_expr(&self) -> bool {
        matches!(self, Self::SetComp(_))
    }

    #[inline]
    pub fn set_comp_expr(self) -> Option<crate::ExprSetComp> {
        match self {
            Self::SetComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_set_comp_expr(self) -> crate::ExprSetComp {
        match self {
            Self::SetComp(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_set_comp_expr_mut(&mut self) -> Option<&mut crate::ExprSetComp> {
        match self {
            Self::SetComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_set_comp_expr(&self) -> Option<&crate::ExprSetComp> {
        match self {
            Self::SetComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_dict_comp_expr(&self) -> bool {
        matches!(self, Self::DictComp(_))
    }

    #[inline]
    pub fn dict_comp_expr(self) -> Option<crate::ExprDictComp> {
        match self {
            Self::DictComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_dict_comp_expr(self) -> crate::ExprDictComp {
        match self {
            Self::DictComp(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_dict_comp_expr_mut(&mut self) -> Option<&mut crate::ExprDictComp> {
        match self {
            Self::DictComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_dict_comp_expr(&self) -> Option<&crate::ExprDictComp> {
        match self {
            Self::DictComp(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_generator_expr(&self) -> bool {
        matches!(self, Self::Generator(_))
    }

    #[inline]
    pub fn generator_expr(self) -> Option<crate::ExprGenerator> {
        match self {
            Self::Generator(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_generator_expr(self) -> crate::ExprGenerator {
        match self {
            Self::Generator(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_generator_expr_mut(&mut self) -> Option<&mut crate::ExprGenerator> {
        match self {
            Self::Generator(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_generator_expr(&self) -> Option<&crate::ExprGenerator> {
        match self {
            Self::Generator(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_await_expr(&self) -> bool {
        matches!(self, Self::Await(_))
    }

    #[inline]
    pub fn await_expr(self) -> Option<crate::ExprAwait> {
        match self {
            Self::Await(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_await_expr(self) -> crate::ExprAwait {
        match self {
            Self::Await(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_await_expr_mut(&mut self) -> Option<&mut crate::ExprAwait> {
        match self {
            Self::Await(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_await_expr(&self) -> Option<&crate::ExprAwait> {
        match self {
            Self::Await(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_yield_expr(&self) -> bool {
        matches!(self, Self::Yield(_))
    }

    #[inline]
    pub fn yield_expr(self) -> Option<crate::ExprYield> {
        match self {
            Self::Yield(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_yield_expr(self) -> crate::ExprYield {
        match self {
            Self::Yield(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_yield_expr_mut(&mut self) -> Option<&mut crate::ExprYield> {
        match self {
            Self::Yield(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_yield_expr(&self) -> Option<&crate::ExprYield> {
        match self {
            Self::Yield(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_yield_from_expr(&self) -> bool {
        matches!(self, Self::YieldFrom(_))
    }

    #[inline]
    pub fn yield_from_expr(self) -> Option<crate::ExprYieldFrom> {
        match self {
            Self::YieldFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_yield_from_expr(self) -> crate::ExprYieldFrom {
        match self {
            Self::YieldFrom(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_yield_from_expr_mut(&mut self) -> Option<&mut crate::ExprYieldFrom> {
        match self {
            Self::YieldFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_yield_from_expr(&self) -> Option<&crate::ExprYieldFrom> {
        match self {
            Self::YieldFrom(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_compare_expr(&self) -> bool {
        matches!(self, Self::Compare(_))
    }

    #[inline]
    pub fn compare_expr(self) -> Option<crate::ExprCompare> {
        match self {
            Self::Compare(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_compare_expr(self) -> crate::ExprCompare {
        match self {
            Self::Compare(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_compare_expr_mut(&mut self) -> Option<&mut crate::ExprCompare> {
        match self {
            Self::Compare(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_compare_expr(&self) -> Option<&crate::ExprCompare> {
        match self {
            Self::Compare(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_call_expr(&self) -> bool {
        matches!(self, Self::Call(_))
    }

    #[inline]
    pub fn call_expr(self) -> Option<crate::ExprCall> {
        match self {
            Self::Call(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_call_expr(self) -> crate::ExprCall {
        match self {
            Self::Call(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_call_expr_mut(&mut self) -> Option<&mut crate::ExprCall> {
        match self {
            Self::Call(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_call_expr(&self) -> Option<&crate::ExprCall> {
        match self {
            Self::Call(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_f_string_expr(&self) -> bool {
        matches!(self, Self::FString(_))
    }

    #[inline]
    pub fn f_string_expr(self) -> Option<crate::ExprFString> {
        match self {
            Self::FString(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_f_string_expr(self) -> crate::ExprFString {
        match self {
            Self::FString(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_f_string_expr_mut(&mut self) -> Option<&mut crate::ExprFString> {
        match self {
            Self::FString(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_f_string_expr(&self) -> Option<&crate::ExprFString> {
        match self {
            Self::FString(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_t_string_expr(&self) -> bool {
        matches!(self, Self::TString(_))
    }

    #[inline]
    pub fn t_string_expr(self) -> Option<crate::ExprTString> {
        match self {
            Self::TString(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_t_string_expr(self) -> crate::ExprTString {
        match self {
            Self::TString(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_t_string_expr_mut(&mut self) -> Option<&mut crate::ExprTString> {
        match self {
            Self::TString(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_t_string_expr(&self) -> Option<&crate::ExprTString> {
        match self {
            Self::TString(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_string_literal_expr(&self) -> bool {
        matches!(self, Self::StringLiteral(_))
    }

    #[inline]
    pub fn string_literal_expr(self) -> Option<crate::ExprStringLiteral> {
        match self {
            Self::StringLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_string_literal_expr(self) -> crate::ExprStringLiteral {
        match self {
            Self::StringLiteral(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_string_literal_expr_mut(&mut self) -> Option<&mut crate::ExprStringLiteral> {
        match self {
            Self::StringLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_string_literal_expr(&self) -> Option<&crate::ExprStringLiteral> {
        match self {
            Self::StringLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_bytes_literal_expr(&self) -> bool {
        matches!(self, Self::BytesLiteral(_))
    }

    #[inline]
    pub fn bytes_literal_expr(self) -> Option<crate::ExprBytesLiteral> {
        match self {
            Self::BytesLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_bytes_literal_expr(self) -> crate::ExprBytesLiteral {
        match self {
            Self::BytesLiteral(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_bytes_literal_expr_mut(&mut self) -> Option<&mut crate::ExprBytesLiteral> {
        match self {
            Self::BytesLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_bytes_literal_expr(&self) -> Option<&crate::ExprBytesLiteral> {
        match self {
            Self::BytesLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_number_literal_expr(&self) -> bool {
        matches!(self, Self::NumberLiteral(_))
    }

    #[inline]
    pub fn number_literal_expr(self) -> Option<crate::ExprNumberLiteral> {
        match self {
            Self::NumberLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_number_literal_expr(self) -> crate::ExprNumberLiteral {
        match self {
            Self::NumberLiteral(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_number_literal_expr_mut(&mut self) -> Option<&mut crate::ExprNumberLiteral> {
        match self {
            Self::NumberLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_number_literal_expr(&self) -> Option<&crate::ExprNumberLiteral> {
        match self {
            Self::NumberLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_boolean_literal_expr(&self) -> bool {
        matches!(self, Self::BooleanLiteral(_))
    }

    #[inline]
    pub fn boolean_literal_expr(self) -> Option<crate::ExprBooleanLiteral> {
        match self {
            Self::BooleanLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_boolean_literal_expr(self) -> crate::ExprBooleanLiteral {
        match self {
            Self::BooleanLiteral(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_boolean_literal_expr_mut(&mut self) -> Option<&mut crate::ExprBooleanLiteral> {
        match self {
            Self::BooleanLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_boolean_literal_expr(&self) -> Option<&crate::ExprBooleanLiteral> {
        match self {
            Self::BooleanLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_none_literal_expr(&self) -> bool {
        matches!(self, Self::NoneLiteral(_))
    }

    #[inline]
    pub fn none_literal_expr(self) -> Option<crate::ExprNoneLiteral> {
        match self {
            Self::NoneLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_none_literal_expr(self) -> crate::ExprNoneLiteral {
        match self {
            Self::NoneLiteral(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_none_literal_expr_mut(&mut self) -> Option<&mut crate::ExprNoneLiteral> {
        match self {
            Self::NoneLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_none_literal_expr(&self) -> Option<&crate::ExprNoneLiteral> {
        match self {
            Self::NoneLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_ellipsis_literal_expr(&self) -> bool {
        matches!(self, Self::EllipsisLiteral(_))
    }

    #[inline]
    pub fn ellipsis_literal_expr(self) -> Option<crate::ExprEllipsisLiteral> {
        match self {
            Self::EllipsisLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_ellipsis_literal_expr(self) -> crate::ExprEllipsisLiteral {
        match self {
            Self::EllipsisLiteral(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_ellipsis_literal_expr_mut(&mut self) -> Option<&mut crate::ExprEllipsisLiteral> {
        match self {
            Self::EllipsisLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_ellipsis_literal_expr(&self) -> Option<&crate::ExprEllipsisLiteral> {
        match self {
            Self::EllipsisLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_attribute_expr(&self) -> bool {
        matches!(self, Self::Attribute(_))
    }

    #[inline]
    pub fn attribute_expr(self) -> Option<crate::ExprAttribute> {
        match self {
            Self::Attribute(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_attribute_expr(self) -> crate::ExprAttribute {
        match self {
            Self::Attribute(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_attribute_expr_mut(&mut self) -> Option<&mut crate::ExprAttribute> {
        match self {
            Self::Attribute(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_attribute_expr(&self) -> Option<&crate::ExprAttribute> {
        match self {
            Self::Attribute(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_subscript_expr(&self) -> bool {
        matches!(self, Self::Subscript(_))
    }

    #[inline]
    pub fn subscript_expr(self) -> Option<crate::ExprSubscript> {
        match self {
            Self::Subscript(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_subscript_expr(self) -> crate::ExprSubscript {
        match self {
            Self::Subscript(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_subscript_expr_mut(&mut self) -> Option<&mut crate::ExprSubscript> {
        match self {
            Self::Subscript(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_subscript_expr(&self) -> Option<&crate::ExprSubscript> {
        match self {
            Self::Subscript(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_starred_expr(&self) -> bool {
        matches!(self, Self::Starred(_))
    }

    #[inline]
    pub fn starred_expr(self) -> Option<crate::ExprStarred> {
        match self {
            Self::Starred(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_starred_expr(self) -> crate::ExprStarred {
        match self {
            Self::Starred(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_starred_expr_mut(&mut self) -> Option<&mut crate::ExprStarred> {
        match self {
            Self::Starred(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_starred_expr(&self) -> Option<&crate::ExprStarred> {
        match self {
            Self::Starred(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_name_expr(&self) -> bool {
        matches!(self, Self::Name(_))
    }

    #[inline]
    pub fn name_expr(self) -> Option<crate::ExprName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_name_expr(self) -> crate::ExprName {
        match self {
            Self::Name(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_name_expr_mut(&mut self) -> Option<&mut crate::ExprName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_name_expr(&self) -> Option<&crate::ExprName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_list_expr(&self) -> bool {
        matches!(self, Self::List(_))
    }

    #[inline]
    pub fn list_expr(self) -> Option<crate::ExprList> {
        match self {
            Self::List(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_list_expr(self) -> crate::ExprList {
        match self {
            Self::List(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_list_expr_mut(&mut self) -> Option<&mut crate::ExprList> {
        match self {
            Self::List(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_list_expr(&self) -> Option<&crate::ExprList> {
        match self {
            Self::List(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_tuple_expr(&self) -> bool {
        matches!(self, Self::Tuple(_))
    }

    #[inline]
    pub fn tuple_expr(self) -> Option<crate::ExprTuple> {
        match self {
            Self::Tuple(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_tuple_expr(self) -> crate::ExprTuple {
        match self {
            Self::Tuple(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_tuple_expr_mut(&mut self) -> Option<&mut crate::ExprTuple> {
        match self {
            Self::Tuple(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_tuple_expr(&self) -> Option<&crate::ExprTuple> {
        match self {
            Self::Tuple(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_slice_expr(&self) -> bool {
        matches!(self, Self::Slice(_))
    }

    #[inline]
    pub fn slice_expr(self) -> Option<crate::ExprSlice> {
        match self {
            Self::Slice(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_slice_expr(self) -> crate::ExprSlice {
        match self {
            Self::Slice(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_slice_expr_mut(&mut self) -> Option<&mut crate::ExprSlice> {
        match self {
            Self::Slice(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_slice_expr(&self) -> Option<&crate::ExprSlice> {
        match self {
            Self::Slice(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_ipy_escape_command_expr(&self) -> bool {
        matches!(self, Self::IpyEscapeCommand(_))
    }

    #[inline]
    pub fn ipy_escape_command_expr(self) -> Option<crate::ExprIpyEscapeCommand> {
        match self {
            Self::IpyEscapeCommand(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_ipy_escape_command_expr(self) -> crate::ExprIpyEscapeCommand {
        match self {
            Self::IpyEscapeCommand(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_ipy_escape_command_expr_mut(&mut self) -> Option<&mut crate::ExprIpyEscapeCommand> {
        match self {
            Self::IpyEscapeCommand(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_ipy_escape_command_expr(&self) -> Option<&crate::ExprIpyEscapeCommand> {
        match self {
            Self::IpyEscapeCommand(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_cast_expr(&self) -> bool {
        matches!(self, Self::CCast(_))
    }

    #[inline]
    pub fn c_cast_expr(self) -> Option<crate::ExprCCast> {
        match self {
            Self::CCast(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_cast_expr(self) -> crate::ExprCCast {
        match self {
            Self::CCast(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_cast_expr_mut(&mut self) -> Option<&mut crate::ExprCCast> {
        match self {
            Self::CCast(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_cast_expr(&self) -> Option<&crate::ExprCCast> {
        match self {
            Self::CCast(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_sizeof_expr(&self) -> bool {
        matches!(self, Self::CSizeof(_))
    }

    #[inline]
    pub fn c_sizeof_expr(self) -> Option<crate::ExprCSizeof> {
        match self {
            Self::CSizeof(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_sizeof_expr(self) -> crate::ExprCSizeof {
        match self {
            Self::CSizeof(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_sizeof_expr_mut(&mut self) -> Option<&mut crate::ExprCSizeof> {
        match self {
            Self::CSizeof(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_sizeof_expr(&self) -> Option<&crate::ExprCSizeof> {
        match self {
            Self::CSizeof(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_address_of_expr(&self) -> bool {
        matches!(self, Self::CAddressOf(_))
    }

    #[inline]
    pub fn c_address_of_expr(self) -> Option<crate::ExprCAddressOf> {
        match self {
            Self::CAddressOf(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_address_of_expr(self) -> crate::ExprCAddressOf {
        match self {
            Self::CAddressOf(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_address_of_expr_mut(&mut self) -> Option<&mut crate::ExprCAddressOf> {
        match self {
            Self::CAddressOf(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_address_of_expr(&self) -> Option<&crate::ExprCAddressOf> {
        match self {
            Self::CAddressOf(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_new_expr(&self) -> bool {
        matches!(self, Self::CNew(_))
    }

    #[inline]
    pub fn c_new_expr(self) -> Option<crate::ExprCNew> {
        match self {
            Self::CNew(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_new_expr(self) -> crate::ExprCNew {
        match self {
            Self::CNew(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_new_expr_mut(&mut self) -> Option<&mut crate::ExprCNew> {
        match self {
            Self::CNew(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_new_expr(&self) -> Option<&crate::ExprCNew> {
        match self {
            Self::CNew(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_null_expr(&self) -> bool {
        matches!(self, Self::CNull(_))
    }

    #[inline]
    pub fn c_null_expr(self) -> Option<crate::ExprCNull> {
        match self {
            Self::CNull(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_null_expr(self) -> crate::ExprCNull {
        match self {
            Self::CNull(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_null_expr_mut(&mut self) -> Option<&mut crate::ExprCNull> {
        match self {
            Self::CNull(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_null_expr(&self) -> Option<&crate::ExprCNull> {
        match self {
            Self::CNull(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_gil_expr(&self) -> bool {
        matches!(self, Self::CGil(_))
    }

    #[inline]
    pub fn c_gil_expr(self) -> Option<crate::ExprCGil> {
        match self {
            Self::CGil(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_gil_expr(self) -> crate::ExprCGil {
        match self {
            Self::CGil(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_gil_expr_mut(&mut self) -> Option<&mut crate::ExprCGil> {
        match self {
            Self::CGil(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_gil_expr(&self) -> Option<&crate::ExprCGil> {
        match self {
            Self::CGil(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_for_from_bounds_expr(&self) -> bool {
        matches!(self, Self::CForFromBounds(_))
    }

    #[inline]
    pub fn c_for_from_bounds_expr(self) -> Option<crate::ExprCForFromBounds> {
        match self {
            Self::CForFromBounds(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_for_from_bounds_expr(self) -> crate::ExprCForFromBounds {
        match self {
            Self::CForFromBounds(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_for_from_bounds_expr_mut(&mut self) -> Option<&mut crate::ExprCForFromBounds> {
        match self {
            Self::CForFromBounds(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_for_from_bounds_expr(&self) -> Option<&crate::ExprCForFromBounds> {
        match self {
            Self::CForFromBounds(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_char_literal_expr(&self) -> bool {
        matches!(self, Self::CCharLiteral(_))
    }

    #[inline]
    pub fn c_char_literal_expr(self) -> Option<crate::ExprCCharLiteral> {
        match self {
            Self::CCharLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_char_literal_expr(self) -> crate::ExprCCharLiteral {
        match self {
            Self::CCharLiteral(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_char_literal_expr_mut(&mut self) -> Option<&mut crate::ExprCCharLiteral> {
        match self {
            Self::CCharLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_char_literal_expr(&self) -> Option<&crate::ExprCCharLiteral> {
        match self {
            Self::CCharLiteral(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_c_backquote_expr(&self) -> bool {
        matches!(self, Self::CBackquote(_))
    }

    #[inline]
    pub fn c_backquote_expr(self) -> Option<crate::ExprCBackquote> {
        match self {
            Self::CBackquote(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_c_backquote_expr(self) -> crate::ExprCBackquote {
        match self {
            Self::CBackquote(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_c_backquote_expr_mut(&mut self) -> Option<&mut crate::ExprCBackquote> {
        match self {
            Self::CBackquote(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_c_backquote_expr(&self) -> Option<&crate::ExprCBackquote> {
        match self {
            Self::CBackquote(val) => Some(val),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum InterpolatedStringElement {
    Interpolation(crate::InterpolatedElement),
    Literal(crate::InterpolatedStringLiteralElement),
}

impl From<crate::InterpolatedElement> for InterpolatedStringElement {
    fn from(node: crate::InterpolatedElement) -> Self {
        Self::Interpolation(node)
    }
}

impl From<crate::InterpolatedStringLiteralElement> for InterpolatedStringElement {
    fn from(node: crate::InterpolatedStringLiteralElement) -> Self {
        Self::Literal(node)
    }
}

impl ruff_text_size::Ranged for InterpolatedStringElement {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Interpolation(node) => node.range(),
            Self::Literal(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for InterpolatedStringElement {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Interpolation(node) => node.node_index(),
            Self::Literal(node) => node.node_index(),
        }
    }
}

#[allow(dead_code, clippy::match_wildcard_for_single_variants)]
impl InterpolatedStringElement {
    #[inline]
    pub const fn is_interpolation(&self) -> bool {
        matches!(self, Self::Interpolation(_))
    }

    #[inline]
    pub fn interpolation(self) -> Option<crate::InterpolatedElement> {
        match self {
            Self::Interpolation(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_interpolation(self) -> crate::InterpolatedElement {
        match self {
            Self::Interpolation(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_interpolation_mut(&mut self) -> Option<&mut crate::InterpolatedElement> {
        match self {
            Self::Interpolation(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_interpolation(&self) -> Option<&crate::InterpolatedElement> {
        match self {
            Self::Interpolation(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_literal(&self) -> bool {
        matches!(self, Self::Literal(_))
    }

    #[inline]
    pub fn literal(self) -> Option<crate::InterpolatedStringLiteralElement> {
        match self {
            Self::Literal(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_literal(self) -> crate::InterpolatedStringLiteralElement {
        match self {
            Self::Literal(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_literal_mut(&mut self) -> Option<&mut crate::InterpolatedStringLiteralElement> {
        match self {
            Self::Literal(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_literal(&self) -> Option<&crate::InterpolatedStringLiteralElement> {
        match self {
            Self::Literal(val) => Some(val),
            _ => None,
        }
    }
}

/// See also [pattern](https://docs.python.org/3/library/ast.html#ast.pattern)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum Pattern {
    MatchValue(crate::PatternMatchValue),
    MatchSingleton(crate::PatternMatchSingleton),
    MatchSequence(crate::PatternMatchSequence),
    MatchMapping(crate::PatternMatchMapping),
    MatchClass(crate::PatternMatchClass),
    MatchStar(crate::PatternMatchStar),
    MatchAs(crate::PatternMatchAs),
    MatchOr(crate::PatternMatchOr),
}

impl From<crate::PatternMatchValue> for Pattern {
    fn from(node: crate::PatternMatchValue) -> Self {
        Self::MatchValue(node)
    }
}

impl From<crate::PatternMatchSingleton> for Pattern {
    fn from(node: crate::PatternMatchSingleton) -> Self {
        Self::MatchSingleton(node)
    }
}

impl From<crate::PatternMatchSequence> for Pattern {
    fn from(node: crate::PatternMatchSequence) -> Self {
        Self::MatchSequence(node)
    }
}

impl From<crate::PatternMatchMapping> for Pattern {
    fn from(node: crate::PatternMatchMapping) -> Self {
        Self::MatchMapping(node)
    }
}

impl From<crate::PatternMatchClass> for Pattern {
    fn from(node: crate::PatternMatchClass) -> Self {
        Self::MatchClass(node)
    }
}

impl From<crate::PatternMatchStar> for Pattern {
    fn from(node: crate::PatternMatchStar) -> Self {
        Self::MatchStar(node)
    }
}

impl From<crate::PatternMatchAs> for Pattern {
    fn from(node: crate::PatternMatchAs) -> Self {
        Self::MatchAs(node)
    }
}

impl From<crate::PatternMatchOr> for Pattern {
    fn from(node: crate::PatternMatchOr) -> Self {
        Self::MatchOr(node)
    }
}

impl ruff_text_size::Ranged for Pattern {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::MatchValue(node) => node.range(),
            Self::MatchSingleton(node) => node.range(),
            Self::MatchSequence(node) => node.range(),
            Self::MatchMapping(node) => node.range(),
            Self::MatchClass(node) => node.range(),
            Self::MatchStar(node) => node.range(),
            Self::MatchAs(node) => node.range(),
            Self::MatchOr(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for Pattern {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::MatchValue(node) => node.node_index(),
            Self::MatchSingleton(node) => node.node_index(),
            Self::MatchSequence(node) => node.node_index(),
            Self::MatchMapping(node) => node.node_index(),
            Self::MatchClass(node) => node.node_index(),
            Self::MatchStar(node) => node.node_index(),
            Self::MatchAs(node) => node.node_index(),
            Self::MatchOr(node) => node.node_index(),
        }
    }
}

#[allow(dead_code, clippy::match_wildcard_for_single_variants)]
impl Pattern {
    #[inline]
    pub const fn is_match_value(&self) -> bool {
        matches!(self, Self::MatchValue(_))
    }

    #[inline]
    pub fn match_value(self) -> Option<crate::PatternMatchValue> {
        match self {
            Self::MatchValue(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_value(self) -> crate::PatternMatchValue {
        match self {
            Self::MatchValue(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_value_mut(&mut self) -> Option<&mut crate::PatternMatchValue> {
        match self {
            Self::MatchValue(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_value(&self) -> Option<&crate::PatternMatchValue> {
        match self {
            Self::MatchValue(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_singleton(&self) -> bool {
        matches!(self, Self::MatchSingleton(_))
    }

    #[inline]
    pub fn match_singleton(self) -> Option<crate::PatternMatchSingleton> {
        match self {
            Self::MatchSingleton(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_singleton(self) -> crate::PatternMatchSingleton {
        match self {
            Self::MatchSingleton(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_singleton_mut(&mut self) -> Option<&mut crate::PatternMatchSingleton> {
        match self {
            Self::MatchSingleton(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_singleton(&self) -> Option<&crate::PatternMatchSingleton> {
        match self {
            Self::MatchSingleton(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_sequence(&self) -> bool {
        matches!(self, Self::MatchSequence(_))
    }

    #[inline]
    pub fn match_sequence(self) -> Option<crate::PatternMatchSequence> {
        match self {
            Self::MatchSequence(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_sequence(self) -> crate::PatternMatchSequence {
        match self {
            Self::MatchSequence(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_sequence_mut(&mut self) -> Option<&mut crate::PatternMatchSequence> {
        match self {
            Self::MatchSequence(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_sequence(&self) -> Option<&crate::PatternMatchSequence> {
        match self {
            Self::MatchSequence(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_mapping(&self) -> bool {
        matches!(self, Self::MatchMapping(_))
    }

    #[inline]
    pub fn match_mapping(self) -> Option<crate::PatternMatchMapping> {
        match self {
            Self::MatchMapping(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_mapping(self) -> crate::PatternMatchMapping {
        match self {
            Self::MatchMapping(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_mapping_mut(&mut self) -> Option<&mut crate::PatternMatchMapping> {
        match self {
            Self::MatchMapping(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_mapping(&self) -> Option<&crate::PatternMatchMapping> {
        match self {
            Self::MatchMapping(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_class(&self) -> bool {
        matches!(self, Self::MatchClass(_))
    }

    #[inline]
    pub fn match_class(self) -> Option<crate::PatternMatchClass> {
        match self {
            Self::MatchClass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_class(self) -> crate::PatternMatchClass {
        match self {
            Self::MatchClass(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_class_mut(&mut self) -> Option<&mut crate::PatternMatchClass> {
        match self {
            Self::MatchClass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_class(&self) -> Option<&crate::PatternMatchClass> {
        match self {
            Self::MatchClass(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_star(&self) -> bool {
        matches!(self, Self::MatchStar(_))
    }

    #[inline]
    pub fn match_star(self) -> Option<crate::PatternMatchStar> {
        match self {
            Self::MatchStar(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_star(self) -> crate::PatternMatchStar {
        match self {
            Self::MatchStar(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_star_mut(&mut self) -> Option<&mut crate::PatternMatchStar> {
        match self {
            Self::MatchStar(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_star(&self) -> Option<&crate::PatternMatchStar> {
        match self {
            Self::MatchStar(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_as(&self) -> bool {
        matches!(self, Self::MatchAs(_))
    }

    #[inline]
    pub fn match_as(self) -> Option<crate::PatternMatchAs> {
        match self {
            Self::MatchAs(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_as(self) -> crate::PatternMatchAs {
        match self {
            Self::MatchAs(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_as_mut(&mut self) -> Option<&mut crate::PatternMatchAs> {
        match self {
            Self::MatchAs(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_as(&self) -> Option<&crate::PatternMatchAs> {
        match self {
            Self::MatchAs(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_match_or(&self) -> bool {
        matches!(self, Self::MatchOr(_))
    }

    #[inline]
    pub fn match_or(self) -> Option<crate::PatternMatchOr> {
        match self {
            Self::MatchOr(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_match_or(self) -> crate::PatternMatchOr {
        match self {
            Self::MatchOr(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_match_or_mut(&mut self) -> Option<&mut crate::PatternMatchOr> {
        match self {
            Self::MatchOr(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_match_or(&self) -> Option<&crate::PatternMatchOr> {
        match self {
            Self::MatchOr(val) => Some(val),
            _ => None,
        }
    }
}

/// A Cython C base type: the part of a C declaration shared by every name it introduces.
///
/// ```cython
/// cdef unsigned long *a, b[4]
/// ```
///
/// See [type system](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CType {
    Name(crate::CTypeName),
    Qualified(crate::CTypeQualified),
    Grouped(crate::CTypeGrouped),
    Tuple(crate::CTypeTuple),
    Templated(crate::CTypeTemplated),
    MemoryView(crate::CTypeMemoryView),
    Nested(crate::CTypeNested),
}

impl From<crate::CTypeName> for CType {
    fn from(node: crate::CTypeName) -> Self {
        Self::Name(node)
    }
}

impl From<crate::CTypeQualified> for CType {
    fn from(node: crate::CTypeQualified) -> Self {
        Self::Qualified(node)
    }
}

impl From<crate::CTypeGrouped> for CType {
    fn from(node: crate::CTypeGrouped) -> Self {
        Self::Grouped(node)
    }
}

impl From<crate::CTypeTuple> for CType {
    fn from(node: crate::CTypeTuple) -> Self {
        Self::Tuple(node)
    }
}

impl From<crate::CTypeTemplated> for CType {
    fn from(node: crate::CTypeTemplated) -> Self {
        Self::Templated(node)
    }
}

impl From<crate::CTypeMemoryView> for CType {
    fn from(node: crate::CTypeMemoryView) -> Self {
        Self::MemoryView(node)
    }
}

impl From<crate::CTypeNested> for CType {
    fn from(node: crate::CTypeNested) -> Self {
        Self::Nested(node)
    }
}

impl ruff_text_size::Ranged for CType {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Name(node) => node.range(),
            Self::Qualified(node) => node.range(),
            Self::Grouped(node) => node.range(),
            Self::Tuple(node) => node.range(),
            Self::Templated(node) => node.range(),
            Self::MemoryView(node) => node.range(),
            Self::Nested(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for CType {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Name(node) => node.node_index(),
            Self::Qualified(node) => node.node_index(),
            Self::Grouped(node) => node.node_index(),
            Self::Tuple(node) => node.node_index(),
            Self::Templated(node) => node.node_index(),
            Self::MemoryView(node) => node.node_index(),
            Self::Nested(node) => node.node_index(),
        }
    }
}

#[allow(dead_code, clippy::match_wildcard_for_single_variants)]
impl CType {
    #[inline]
    pub const fn is_name_c_type(&self) -> bool {
        matches!(self, Self::Name(_))
    }

    #[inline]
    pub fn name_c_type(self) -> Option<crate::CTypeName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_name_c_type(self) -> crate::CTypeName {
        match self {
            Self::Name(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_name_c_type_mut(&mut self) -> Option<&mut crate::CTypeName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_name_c_type(&self) -> Option<&crate::CTypeName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_qualified_c_type(&self) -> bool {
        matches!(self, Self::Qualified(_))
    }

    #[inline]
    pub fn qualified_c_type(self) -> Option<crate::CTypeQualified> {
        match self {
            Self::Qualified(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_qualified_c_type(self) -> crate::CTypeQualified {
        match self {
            Self::Qualified(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_qualified_c_type_mut(&mut self) -> Option<&mut crate::CTypeQualified> {
        match self {
            Self::Qualified(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_qualified_c_type(&self) -> Option<&crate::CTypeQualified> {
        match self {
            Self::Qualified(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_grouped_c_type(&self) -> bool {
        matches!(self, Self::Grouped(_))
    }

    #[inline]
    pub fn grouped_c_type(self) -> Option<crate::CTypeGrouped> {
        match self {
            Self::Grouped(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_grouped_c_type(self) -> crate::CTypeGrouped {
        match self {
            Self::Grouped(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_grouped_c_type_mut(&mut self) -> Option<&mut crate::CTypeGrouped> {
        match self {
            Self::Grouped(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_grouped_c_type(&self) -> Option<&crate::CTypeGrouped> {
        match self {
            Self::Grouped(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_tuple_c_type(&self) -> bool {
        matches!(self, Self::Tuple(_))
    }

    #[inline]
    pub fn tuple_c_type(self) -> Option<crate::CTypeTuple> {
        match self {
            Self::Tuple(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_tuple_c_type(self) -> crate::CTypeTuple {
        match self {
            Self::Tuple(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_tuple_c_type_mut(&mut self) -> Option<&mut crate::CTypeTuple> {
        match self {
            Self::Tuple(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_tuple_c_type(&self) -> Option<&crate::CTypeTuple> {
        match self {
            Self::Tuple(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_templated_c_type(&self) -> bool {
        matches!(self, Self::Templated(_))
    }

    #[inline]
    pub fn templated_c_type(self) -> Option<crate::CTypeTemplated> {
        match self {
            Self::Templated(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_templated_c_type(self) -> crate::CTypeTemplated {
        match self {
            Self::Templated(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_templated_c_type_mut(&mut self) -> Option<&mut crate::CTypeTemplated> {
        match self {
            Self::Templated(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_templated_c_type(&self) -> Option<&crate::CTypeTemplated> {
        match self {
            Self::Templated(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_memory_view_c_type(&self) -> bool {
        matches!(self, Self::MemoryView(_))
    }

    #[inline]
    pub fn memory_view_c_type(self) -> Option<crate::CTypeMemoryView> {
        match self {
            Self::MemoryView(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_memory_view_c_type(self) -> crate::CTypeMemoryView {
        match self {
            Self::MemoryView(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_memory_view_c_type_mut(&mut self) -> Option<&mut crate::CTypeMemoryView> {
        match self {
            Self::MemoryView(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_memory_view_c_type(&self) -> Option<&crate::CTypeMemoryView> {
        match self {
            Self::MemoryView(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_nested_c_type(&self) -> bool {
        matches!(self, Self::Nested(_))
    }

    #[inline]
    pub fn nested_c_type(self) -> Option<crate::CTypeNested> {
        match self {
            Self::Nested(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_nested_c_type(self) -> crate::CTypeNested {
        match self {
            Self::Nested(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_nested_c_type_mut(&mut self) -> Option<&mut crate::CTypeNested> {
        match self {
            Self::Nested(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_nested_c_type(&self) -> Option<&crate::CTypeNested> {
        match self {
            Self::Nested(val) => Some(val),
            _ => None,
        }
    }
}

/// The per-name part of a Cython C declaration that wraps a base type.
///
/// ```cython
/// int (*f)(char)
/// ```
///
/// See [declarators](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CDeclarator {
    Name(crate::CDeclaratorName),
    Operator(crate::CDeclaratorOperator),
    Pointer(crate::CDeclaratorPointer),
    Qualified(crate::CDeclaratorQualified),
    Reference(crate::CDeclaratorReference),
    Array(crate::CDeclaratorArray),
    Function(crate::CDeclaratorFunction),
    Grouped(crate::CDeclaratorGrouped),
}

impl From<crate::CDeclaratorName> for CDeclarator {
    fn from(node: crate::CDeclaratorName) -> Self {
        Self::Name(node)
    }
}

impl From<crate::CDeclaratorOperator> for CDeclarator {
    fn from(node: crate::CDeclaratorOperator) -> Self {
        Self::Operator(node)
    }
}

impl From<crate::CDeclaratorPointer> for CDeclarator {
    fn from(node: crate::CDeclaratorPointer) -> Self {
        Self::Pointer(node)
    }
}

impl From<crate::CDeclaratorQualified> for CDeclarator {
    fn from(node: crate::CDeclaratorQualified) -> Self {
        Self::Qualified(node)
    }
}

impl From<crate::CDeclaratorReference> for CDeclarator {
    fn from(node: crate::CDeclaratorReference) -> Self {
        Self::Reference(node)
    }
}

impl From<crate::CDeclaratorArray> for CDeclarator {
    fn from(node: crate::CDeclaratorArray) -> Self {
        Self::Array(node)
    }
}

impl From<crate::CDeclaratorFunction> for CDeclarator {
    fn from(node: crate::CDeclaratorFunction) -> Self {
        Self::Function(node)
    }
}

impl From<crate::CDeclaratorGrouped> for CDeclarator {
    fn from(node: crate::CDeclaratorGrouped) -> Self {
        Self::Grouped(node)
    }
}

impl ruff_text_size::Ranged for CDeclarator {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Name(node) => node.range(),
            Self::Operator(node) => node.range(),
            Self::Pointer(node) => node.range(),
            Self::Qualified(node) => node.range(),
            Self::Reference(node) => node.range(),
            Self::Array(node) => node.range(),
            Self::Function(node) => node.range(),
            Self::Grouped(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for CDeclarator {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Name(node) => node.node_index(),
            Self::Operator(node) => node.node_index(),
            Self::Pointer(node) => node.node_index(),
            Self::Qualified(node) => node.node_index(),
            Self::Reference(node) => node.node_index(),
            Self::Array(node) => node.node_index(),
            Self::Function(node) => node.node_index(),
            Self::Grouped(node) => node.node_index(),
        }
    }
}

#[allow(dead_code, clippy::match_wildcard_for_single_variants)]
impl CDeclarator {
    #[inline]
    pub const fn is_name_c_declarator(&self) -> bool {
        matches!(self, Self::Name(_))
    }

    #[inline]
    pub fn name_c_declarator(self) -> Option<crate::CDeclaratorName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_name_c_declarator(self) -> crate::CDeclaratorName {
        match self {
            Self::Name(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_name_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_name_c_declarator(&self) -> Option<&crate::CDeclaratorName> {
        match self {
            Self::Name(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_operator_c_declarator(&self) -> bool {
        matches!(self, Self::Operator(_))
    }

    #[inline]
    pub fn operator_c_declarator(self) -> Option<crate::CDeclaratorOperator> {
        match self {
            Self::Operator(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_operator_c_declarator(self) -> crate::CDeclaratorOperator {
        match self {
            Self::Operator(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_operator_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorOperator> {
        match self {
            Self::Operator(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_operator_c_declarator(&self) -> Option<&crate::CDeclaratorOperator> {
        match self {
            Self::Operator(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_pointer_c_declarator(&self) -> bool {
        matches!(self, Self::Pointer(_))
    }

    #[inline]
    pub fn pointer_c_declarator(self) -> Option<crate::CDeclaratorPointer> {
        match self {
            Self::Pointer(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_pointer_c_declarator(self) -> crate::CDeclaratorPointer {
        match self {
            Self::Pointer(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_pointer_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorPointer> {
        match self {
            Self::Pointer(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_pointer_c_declarator(&self) -> Option<&crate::CDeclaratorPointer> {
        match self {
            Self::Pointer(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_qualified_c_declarator(&self) -> bool {
        matches!(self, Self::Qualified(_))
    }

    #[inline]
    pub fn qualified_c_declarator(self) -> Option<crate::CDeclaratorQualified> {
        match self {
            Self::Qualified(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_qualified_c_declarator(self) -> crate::CDeclaratorQualified {
        match self {
            Self::Qualified(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_qualified_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorQualified> {
        match self {
            Self::Qualified(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_qualified_c_declarator(&self) -> Option<&crate::CDeclaratorQualified> {
        match self {
            Self::Qualified(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_reference_c_declarator(&self) -> bool {
        matches!(self, Self::Reference(_))
    }

    #[inline]
    pub fn reference_c_declarator(self) -> Option<crate::CDeclaratorReference> {
        match self {
            Self::Reference(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_reference_c_declarator(self) -> crate::CDeclaratorReference {
        match self {
            Self::Reference(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_reference_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorReference> {
        match self {
            Self::Reference(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_reference_c_declarator(&self) -> Option<&crate::CDeclaratorReference> {
        match self {
            Self::Reference(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_array_c_declarator(&self) -> bool {
        matches!(self, Self::Array(_))
    }

    #[inline]
    pub fn array_c_declarator(self) -> Option<crate::CDeclaratorArray> {
        match self {
            Self::Array(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_array_c_declarator(self) -> crate::CDeclaratorArray {
        match self {
            Self::Array(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_array_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorArray> {
        match self {
            Self::Array(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_array_c_declarator(&self) -> Option<&crate::CDeclaratorArray> {
        match self {
            Self::Array(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_function_c_declarator(&self) -> bool {
        matches!(self, Self::Function(_))
    }

    #[inline]
    pub fn function_c_declarator(self) -> Option<crate::CDeclaratorFunction> {
        match self {
            Self::Function(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_function_c_declarator(self) -> crate::CDeclaratorFunction {
        match self {
            Self::Function(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_function_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorFunction> {
        match self {
            Self::Function(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_function_c_declarator(&self) -> Option<&crate::CDeclaratorFunction> {
        match self {
            Self::Function(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_grouped_c_declarator(&self) -> bool {
        matches!(self, Self::Grouped(_))
    }

    #[inline]
    pub fn grouped_c_declarator(self) -> Option<crate::CDeclaratorGrouped> {
        match self {
            Self::Grouped(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn expect_grouped_c_declarator(self) -> crate::CDeclaratorGrouped {
        match self {
            Self::Grouped(val) => val,
            _ => panic!("called expect on {self:?}"),
        }
    }

    #[inline]
    pub fn as_grouped_c_declarator_mut(&mut self) -> Option<&mut crate::CDeclaratorGrouped> {
        match self {
            Self::Grouped(val) => Some(val),
            _ => None,
        }
    }

    #[inline]
    pub fn as_grouped_c_declarator(&self) -> Option<&crate::CDeclaratorGrouped> {
        match self {
            Self::Grouped(val) => Some(val),
            _ => None,
        }
    }
}

impl ruff_text_size::Ranged for crate::ModModule {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ModExpression {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtFunctionDef {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtClassDef {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtReturn {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtDelete {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtTypeAlias {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtAssign {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtAugAssign {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtAnnAssign {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtFor {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtWhile {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtIf {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtWith {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtMatch {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtRaise {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtTry {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtAssert {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtImport {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtImportFrom {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCImport {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCImportFrom {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCDecl {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCFunctionDef {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCDefBlock {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCExtern {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCTypedef {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCStruct {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCEnum {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCFused {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCppClass {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCClassDef {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCProperty {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCInclude {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCompileTimeDef {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCompileTimeIf {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCForFrom {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCWithTemplate {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtCOpaque {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtGlobal {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtNonlocal {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtExpr {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtPass {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtBreak {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtContinue {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StmtIpyEscapeCommand {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprBoolOp {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprNamed {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprBinOp {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprUnaryOp {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprLambda {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprIf {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprDict {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprSet {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprListComp {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprSetComp {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprDictComp {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprGenerator {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprAwait {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprYield {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprYieldFrom {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCompare {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprFString {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprTString {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprStringLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprBytesLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprNumberLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprBooleanLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprNoneLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprEllipsisLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprAttribute {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprSubscript {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprStarred {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprName {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprList {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprTuple {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprSlice {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprIpyEscapeCommand {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCCast {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCSizeof {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCAddressOf {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCNew {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCNull {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCGil {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCForFromBounds {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCCharLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExprCBackquote {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::InterpolatedElement {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::InterpolatedStringLiteralElement {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchValue {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchSingleton {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchSequence {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchMapping {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchClass {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchStar {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchAs {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternMatchOr {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeName {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeQualified {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeGrouped {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeTuple {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeTemplated {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeMemoryView {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeNested {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorName {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorOperator {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorPointer {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorQualified {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorReference {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorArray {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorFunction {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CDeclaratorGrouped {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ExceptHandler {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::InterpolatedStringFormatSpec {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeId {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTypeKeyword {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CParameter {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CParameterType {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CExceptionSpec {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CEnumItem {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CTemplateParam {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::CClassOptions {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternArguments {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::PatternKeyword {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Comprehension {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Arguments {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Parameters {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Parameter {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Keyword {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Alias {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::WithItem {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::MatchCase {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Decorator {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::ElifElseClause {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::TypeParams {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::TypeParam {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::FString {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::TString {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::StringLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::BytesLiteral {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl ruff_text_size::Ranged for crate::Identifier {
    fn range(&self) -> ruff_text_size::TextRange {
        self.range
    }
}

impl crate::HasNodeIndex for crate::ModModule {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ModExpression {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtFunctionDef {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtClassDef {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtReturn {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtDelete {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtTypeAlias {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtAssign {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtAugAssign {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtAnnAssign {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtFor {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtWhile {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtIf {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtWith {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtMatch {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtRaise {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtTry {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtAssert {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtImport {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtImportFrom {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCImport {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCImportFrom {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCDecl {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCFunctionDef {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCDefBlock {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCExtern {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCTypedef {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCStruct {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCEnum {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCFused {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCppClass {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCClassDef {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCProperty {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCInclude {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCompileTimeDef {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCompileTimeIf {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCForFrom {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCWithTemplate {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtCOpaque {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtGlobal {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtNonlocal {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtExpr {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtPass {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtBreak {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtContinue {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StmtIpyEscapeCommand {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprBoolOp {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprNamed {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprBinOp {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprUnaryOp {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprLambda {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprIf {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprDict {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprSet {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprListComp {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprSetComp {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprDictComp {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprGenerator {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprAwait {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprYield {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprYieldFrom {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCompare {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCall {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprFString {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprTString {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprStringLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprBytesLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprNumberLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprBooleanLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprNoneLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprEllipsisLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprAttribute {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprSubscript {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprStarred {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprName {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprList {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprTuple {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprSlice {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprIpyEscapeCommand {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCCast {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCSizeof {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCAddressOf {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCNew {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCNull {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCGil {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCForFromBounds {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCCharLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExprCBackquote {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::InterpolatedElement {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::InterpolatedStringLiteralElement {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchValue {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchSingleton {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchSequence {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchMapping {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchClass {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchStar {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchAs {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternMatchOr {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeName {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeQualified {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeGrouped {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeTuple {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeTemplated {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeMemoryView {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeNested {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorName {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorOperator {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorPointer {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorQualified {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorReference {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorArray {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorFunction {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CDeclaratorGrouped {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ExceptHandler {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::InterpolatedStringFormatSpec {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeId {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTypeKeyword {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CParameter {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CParameterType {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CExceptionSpec {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CEnumItem {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CTemplateParam {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::CClassOptions {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternArguments {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::PatternKeyword {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Comprehension {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Arguments {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Parameters {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Parameter {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Keyword {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Alias {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::WithItem {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::MatchCase {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Decorator {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::ElifElseClause {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::TypeParams {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::TypeParam {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::FString {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::TString {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::StringLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::BytesLiteral {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl crate::HasNodeIndex for crate::Identifier {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        &self.node_index
    }
}

impl Mod {
    #[allow(unused)]
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            Mod::Module(node) => node.visit_source_order(visitor),
            Mod::Expression(node) => node.visit_source_order(visitor),
        }
    }
}

impl Stmt {
    #[allow(unused)]
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            Stmt::FunctionDef(node) => node.visit_source_order(visitor),
            Stmt::ClassDef(node) => node.visit_source_order(visitor),
            Stmt::Return(node) => node.visit_source_order(visitor),
            Stmt::Delete(node) => node.visit_source_order(visitor),
            Stmt::TypeAlias(node) => node.visit_source_order(visitor),
            Stmt::Assign(node) => node.visit_source_order(visitor),
            Stmt::AugAssign(node) => node.visit_source_order(visitor),
            Stmt::AnnAssign(node) => node.visit_source_order(visitor),
            Stmt::For(node) => node.visit_source_order(visitor),
            Stmt::While(node) => node.visit_source_order(visitor),
            Stmt::If(node) => node.visit_source_order(visitor),
            Stmt::With(node) => node.visit_source_order(visitor),
            Stmt::Match(node) => node.visit_source_order(visitor),
            Stmt::Raise(node) => node.visit_source_order(visitor),
            Stmt::Try(node) => node.visit_source_order(visitor),
            Stmt::Assert(node) => node.visit_source_order(visitor),
            Stmt::Import(node) => node.visit_source_order(visitor),
            Stmt::ImportFrom(node) => node.visit_source_order(visitor),
            Stmt::CImport(node) => node.visit_source_order(visitor),
            Stmt::CImportFrom(node) => node.visit_source_order(visitor),
            Stmt::CDecl(node) => node.visit_source_order(visitor),
            Stmt::CFunctionDef(node) => node.visit_source_order(visitor),
            Stmt::CDefBlock(node) => node.visit_source_order(visitor),
            Stmt::CExtern(node) => node.visit_source_order(visitor),
            Stmt::CTypedef(node) => node.visit_source_order(visitor),
            Stmt::CStruct(node) => node.visit_source_order(visitor),
            Stmt::CEnum(node) => node.visit_source_order(visitor),
            Stmt::CFused(node) => node.visit_source_order(visitor),
            Stmt::CppClass(node) => node.visit_source_order(visitor),
            Stmt::CClassDef(node) => node.visit_source_order(visitor),
            Stmt::CProperty(node) => node.visit_source_order(visitor),
            Stmt::CInclude(node) => node.visit_source_order(visitor),
            Stmt::CompileTimeDef(node) => node.visit_source_order(visitor),
            Stmt::CompileTimeIf(node) => node.visit_source_order(visitor),
            Stmt::CForFrom(node) => node.visit_source_order(visitor),
            Stmt::CWithTemplate(node) => node.visit_source_order(visitor),
            Stmt::COpaque(node) => node.visit_source_order(visitor),
            Stmt::Global(node) => node.visit_source_order(visitor),
            Stmt::Nonlocal(node) => node.visit_source_order(visitor),
            Stmt::Expr(node) => node.visit_source_order(visitor),
            Stmt::Pass(node) => node.visit_source_order(visitor),
            Stmt::Break(node) => node.visit_source_order(visitor),
            Stmt::Continue(node) => node.visit_source_order(visitor),
            Stmt::IpyEscapeCommand(node) => node.visit_source_order(visitor),
        }
    }
}

impl Expr {
    #[allow(unused)]
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            Expr::BoolOp(node) => node.visit_source_order(visitor),
            Expr::Named(node) => node.visit_source_order(visitor),
            Expr::BinOp(node) => node.visit_source_order(visitor),
            Expr::UnaryOp(node) => node.visit_source_order(visitor),
            Expr::Lambda(node) => node.visit_source_order(visitor),
            Expr::If(node) => node.visit_source_order(visitor),
            Expr::Dict(node) => node.visit_source_order(visitor),
            Expr::Set(node) => node.visit_source_order(visitor),
            Expr::ListComp(node) => node.visit_source_order(visitor),
            Expr::SetComp(node) => node.visit_source_order(visitor),
            Expr::DictComp(node) => node.visit_source_order(visitor),
            Expr::Generator(node) => node.visit_source_order(visitor),
            Expr::Await(node) => node.visit_source_order(visitor),
            Expr::Yield(node) => node.visit_source_order(visitor),
            Expr::YieldFrom(node) => node.visit_source_order(visitor),
            Expr::Compare(node) => node.visit_source_order(visitor),
            Expr::Call(node) => node.visit_source_order(visitor),
            Expr::FString(node) => node.visit_source_order(visitor),
            Expr::TString(node) => node.visit_source_order(visitor),
            Expr::StringLiteral(node) => node.visit_source_order(visitor),
            Expr::BytesLiteral(node) => node.visit_source_order(visitor),
            Expr::NumberLiteral(node) => node.visit_source_order(visitor),
            Expr::BooleanLiteral(node) => node.visit_source_order(visitor),
            Expr::NoneLiteral(node) => node.visit_source_order(visitor),
            Expr::EllipsisLiteral(node) => node.visit_source_order(visitor),
            Expr::Attribute(node) => node.visit_source_order(visitor),
            Expr::Subscript(node) => node.visit_source_order(visitor),
            Expr::Starred(node) => node.visit_source_order(visitor),
            Expr::Name(node) => node.visit_source_order(visitor),
            Expr::List(node) => node.visit_source_order(visitor),
            Expr::Tuple(node) => node.visit_source_order(visitor),
            Expr::Slice(node) => node.visit_source_order(visitor),
            Expr::IpyEscapeCommand(node) => node.visit_source_order(visitor),
            Expr::CCast(node) => node.visit_source_order(visitor),
            Expr::CSizeof(node) => node.visit_source_order(visitor),
            Expr::CAddressOf(node) => node.visit_source_order(visitor),
            Expr::CNew(node) => node.visit_source_order(visitor),
            Expr::CNull(node) => node.visit_source_order(visitor),
            Expr::CGil(node) => node.visit_source_order(visitor),
            Expr::CForFromBounds(node) => node.visit_source_order(visitor),
            Expr::CCharLiteral(node) => node.visit_source_order(visitor),
            Expr::CBackquote(node) => node.visit_source_order(visitor),
        }
    }
}

impl InterpolatedStringElement {
    #[allow(unused)]
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            InterpolatedStringElement::Interpolation(node) => node.visit_source_order(visitor),
            InterpolatedStringElement::Literal(node) => node.visit_source_order(visitor),
        }
    }
}

impl Pattern {
    #[allow(unused)]
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            Pattern::MatchValue(node) => node.visit_source_order(visitor),
            Pattern::MatchSingleton(node) => node.visit_source_order(visitor),
            Pattern::MatchSequence(node) => node.visit_source_order(visitor),
            Pattern::MatchMapping(node) => node.visit_source_order(visitor),
            Pattern::MatchClass(node) => node.visit_source_order(visitor),
            Pattern::MatchStar(node) => node.visit_source_order(visitor),
            Pattern::MatchAs(node) => node.visit_source_order(visitor),
            Pattern::MatchOr(node) => node.visit_source_order(visitor),
        }
    }
}

impl CType {
    #[allow(unused)]
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            CType::Name(node) => node.visit_source_order(visitor),
            CType::Qualified(node) => node.visit_source_order(visitor),
            CType::Grouped(node) => node.visit_source_order(visitor),
            CType::Tuple(node) => node.visit_source_order(visitor),
            CType::Templated(node) => node.visit_source_order(visitor),
            CType::MemoryView(node) => node.visit_source_order(visitor),
            CType::Nested(node) => node.visit_source_order(visitor),
        }
    }
}

impl CDeclarator {
    #[allow(unused)]
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            CDeclarator::Name(node) => node.visit_source_order(visitor),
            CDeclarator::Operator(node) => node.visit_source_order(visitor),
            CDeclarator::Pointer(node) => node.visit_source_order(visitor),
            CDeclarator::Qualified(node) => node.visit_source_order(visitor),
            CDeclarator::Reference(node) => node.visit_source_order(visitor),
            CDeclarator::Array(node) => node.visit_source_order(visitor),
            CDeclarator::Function(node) => node.visit_source_order(visitor),
            CDeclarator::Grouped(node) => node.visit_source_order(visitor),
        }
    }
}

/// See also [mod](https://docs.python.org/3/library/ast.html#ast.mod)
#[derive(Clone, Copy, Debug, PartialEq, is_macro::Is)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum ModRef<'a> {
    Module(&'a crate::ModModule),
    Expression(&'a crate::ModExpression),
}

impl<'a> From<&'a Mod> for ModRef<'a> {
    fn from(node: &'a Mod) -> Self {
        match node {
            Mod::Module(node) => ModRef::Module(node),
            Mod::Expression(node) => ModRef::Expression(node),
        }
    }
}

impl<'a> From<&'a crate::ModModule> for ModRef<'a> {
    fn from(node: &'a crate::ModModule) -> Self {
        Self::Module(node)
    }
}

impl<'a> From<&'a crate::ModExpression> for ModRef<'a> {
    fn from(node: &'a crate::ModExpression) -> Self {
        Self::Expression(node)
    }
}

impl ruff_text_size::Ranged for ModRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Module(node) => node.range(),
            Self::Expression(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for ModRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Module(node) => node.node_index(),
            Self::Expression(node) => node.node_index(),
        }
    }
}

/// See also [stmt](https://docs.python.org/3/library/ast.html#ast.stmt)
#[derive(Clone, Copy, Debug, PartialEq, is_macro::Is)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum StmtRef<'a> {
    #[is(name = "function_def_stmt")]
    FunctionDef(&'a crate::StmtFunctionDef),
    #[is(name = "class_def_stmt")]
    ClassDef(&'a crate::StmtClassDef),
    #[is(name = "return_stmt")]
    Return(&'a crate::StmtReturn),
    #[is(name = "delete_stmt")]
    Delete(&'a crate::StmtDelete),
    #[is(name = "type_alias_stmt")]
    TypeAlias(&'a crate::StmtTypeAlias),
    #[is(name = "assign_stmt")]
    Assign(&'a crate::StmtAssign),
    #[is(name = "aug_assign_stmt")]
    AugAssign(&'a crate::StmtAugAssign),
    #[is(name = "ann_assign_stmt")]
    AnnAssign(&'a crate::StmtAnnAssign),
    #[is(name = "for_stmt")]
    For(&'a crate::StmtFor),
    #[is(name = "while_stmt")]
    While(&'a crate::StmtWhile),
    #[is(name = "if_stmt")]
    If(&'a crate::StmtIf),
    #[is(name = "with_stmt")]
    With(&'a crate::StmtWith),
    #[is(name = "match_stmt")]
    Match(&'a crate::StmtMatch),
    #[is(name = "raise_stmt")]
    Raise(&'a crate::StmtRaise),
    #[is(name = "try_stmt")]
    Try(&'a crate::StmtTry),
    #[is(name = "assert_stmt")]
    Assert(&'a crate::StmtAssert),
    #[is(name = "import_stmt")]
    Import(&'a crate::StmtImport),
    #[is(name = "import_from_stmt")]
    ImportFrom(&'a crate::StmtImportFrom),
    #[is(name = "c_import_stmt")]
    CImport(&'a crate::StmtCImport),
    #[is(name = "c_import_from_stmt")]
    CImportFrom(&'a crate::StmtCImportFrom),
    #[is(name = "c_decl_stmt")]
    CDecl(&'a crate::StmtCDecl),
    #[is(name = "c_function_def_stmt")]
    CFunctionDef(&'a crate::StmtCFunctionDef),
    #[is(name = "c_def_block_stmt")]
    CDefBlock(&'a crate::StmtCDefBlock),
    #[is(name = "c_extern_stmt")]
    CExtern(&'a crate::StmtCExtern),
    #[is(name = "c_typedef_stmt")]
    CTypedef(&'a crate::StmtCTypedef),
    #[is(name = "c_struct_stmt")]
    CStruct(&'a crate::StmtCStruct),
    #[is(name = "c_enum_stmt")]
    CEnum(&'a crate::StmtCEnum),
    #[is(name = "c_fused_stmt")]
    CFused(&'a crate::StmtCFused),
    #[is(name = "cpp_class_stmt")]
    CppClass(&'a crate::StmtCppClass),
    #[is(name = "c_class_def_stmt")]
    CClassDef(&'a crate::StmtCClassDef),
    #[is(name = "c_property_stmt")]
    CProperty(&'a crate::StmtCProperty),
    #[is(name = "c_include_stmt")]
    CInclude(&'a crate::StmtCInclude),
    #[is(name = "compile_time_def_stmt")]
    CompileTimeDef(&'a crate::StmtCompileTimeDef),
    #[is(name = "compile_time_if_stmt")]
    CompileTimeIf(&'a crate::StmtCompileTimeIf),
    #[is(name = "c_for_from_stmt")]
    CForFrom(&'a crate::StmtCForFrom),
    #[is(name = "c_with_template_stmt")]
    CWithTemplate(&'a crate::StmtCWithTemplate),
    #[is(name = "c_opaque_stmt")]
    COpaque(&'a crate::StmtCOpaque),
    #[is(name = "global_stmt")]
    Global(&'a crate::StmtGlobal),
    #[is(name = "nonlocal_stmt")]
    Nonlocal(&'a crate::StmtNonlocal),
    #[is(name = "expr_stmt")]
    Expr(&'a crate::StmtExpr),
    #[is(name = "pass_stmt")]
    Pass(&'a crate::StmtPass),
    #[is(name = "break_stmt")]
    Break(&'a crate::StmtBreak),
    #[is(name = "continue_stmt")]
    Continue(&'a crate::StmtContinue),
    #[is(name = "ipy_escape_command_stmt")]
    IpyEscapeCommand(&'a crate::StmtIpyEscapeCommand),
}

impl<'a> From<&'a Stmt> for StmtRef<'a> {
    fn from(node: &'a Stmt) -> Self {
        match node {
            Stmt::FunctionDef(node) => StmtRef::FunctionDef(node),
            Stmt::ClassDef(node) => StmtRef::ClassDef(node),
            Stmt::Return(node) => StmtRef::Return(node),
            Stmt::Delete(node) => StmtRef::Delete(node),
            Stmt::TypeAlias(node) => StmtRef::TypeAlias(node),
            Stmt::Assign(node) => StmtRef::Assign(node),
            Stmt::AugAssign(node) => StmtRef::AugAssign(node),
            Stmt::AnnAssign(node) => StmtRef::AnnAssign(node),
            Stmt::For(node) => StmtRef::For(node),
            Stmt::While(node) => StmtRef::While(node),
            Stmt::If(node) => StmtRef::If(node),
            Stmt::With(node) => StmtRef::With(node),
            Stmt::Match(node) => StmtRef::Match(node),
            Stmt::Raise(node) => StmtRef::Raise(node),
            Stmt::Try(node) => StmtRef::Try(node),
            Stmt::Assert(node) => StmtRef::Assert(node),
            Stmt::Import(node) => StmtRef::Import(node),
            Stmt::ImportFrom(node) => StmtRef::ImportFrom(node),
            Stmt::CImport(node) => StmtRef::CImport(node),
            Stmt::CImportFrom(node) => StmtRef::CImportFrom(node),
            Stmt::CDecl(node) => StmtRef::CDecl(node),
            Stmt::CFunctionDef(node) => StmtRef::CFunctionDef(node),
            Stmt::CDefBlock(node) => StmtRef::CDefBlock(node),
            Stmt::CExtern(node) => StmtRef::CExtern(node),
            Stmt::CTypedef(node) => StmtRef::CTypedef(node),
            Stmt::CStruct(node) => StmtRef::CStruct(node),
            Stmt::CEnum(node) => StmtRef::CEnum(node),
            Stmt::CFused(node) => StmtRef::CFused(node),
            Stmt::CppClass(node) => StmtRef::CppClass(node),
            Stmt::CClassDef(node) => StmtRef::CClassDef(node),
            Stmt::CProperty(node) => StmtRef::CProperty(node),
            Stmt::CInclude(node) => StmtRef::CInclude(node),
            Stmt::CompileTimeDef(node) => StmtRef::CompileTimeDef(node),
            Stmt::CompileTimeIf(node) => StmtRef::CompileTimeIf(node),
            Stmt::CForFrom(node) => StmtRef::CForFrom(node),
            Stmt::CWithTemplate(node) => StmtRef::CWithTemplate(node),
            Stmt::COpaque(node) => StmtRef::COpaque(node),
            Stmt::Global(node) => StmtRef::Global(node),
            Stmt::Nonlocal(node) => StmtRef::Nonlocal(node),
            Stmt::Expr(node) => StmtRef::Expr(node),
            Stmt::Pass(node) => StmtRef::Pass(node),
            Stmt::Break(node) => StmtRef::Break(node),
            Stmt::Continue(node) => StmtRef::Continue(node),
            Stmt::IpyEscapeCommand(node) => StmtRef::IpyEscapeCommand(node),
        }
    }
}

impl<'a> From<&'a crate::StmtFunctionDef> for StmtRef<'a> {
    fn from(node: &'a crate::StmtFunctionDef) -> Self {
        Self::FunctionDef(node)
    }
}

impl<'a> From<&'a crate::StmtClassDef> for StmtRef<'a> {
    fn from(node: &'a crate::StmtClassDef) -> Self {
        Self::ClassDef(node)
    }
}

impl<'a> From<&'a crate::StmtReturn> for StmtRef<'a> {
    fn from(node: &'a crate::StmtReturn) -> Self {
        Self::Return(node)
    }
}

impl<'a> From<&'a crate::StmtDelete> for StmtRef<'a> {
    fn from(node: &'a crate::StmtDelete) -> Self {
        Self::Delete(node)
    }
}

impl<'a> From<&'a crate::StmtTypeAlias> for StmtRef<'a> {
    fn from(node: &'a crate::StmtTypeAlias) -> Self {
        Self::TypeAlias(node)
    }
}

impl<'a> From<&'a crate::StmtAssign> for StmtRef<'a> {
    fn from(node: &'a crate::StmtAssign) -> Self {
        Self::Assign(node)
    }
}

impl<'a> From<&'a crate::StmtAugAssign> for StmtRef<'a> {
    fn from(node: &'a crate::StmtAugAssign) -> Self {
        Self::AugAssign(node)
    }
}

impl<'a> From<&'a crate::StmtAnnAssign> for StmtRef<'a> {
    fn from(node: &'a crate::StmtAnnAssign) -> Self {
        Self::AnnAssign(node)
    }
}

impl<'a> From<&'a crate::StmtFor> for StmtRef<'a> {
    fn from(node: &'a crate::StmtFor) -> Self {
        Self::For(node)
    }
}

impl<'a> From<&'a crate::StmtWhile> for StmtRef<'a> {
    fn from(node: &'a crate::StmtWhile) -> Self {
        Self::While(node)
    }
}

impl<'a> From<&'a crate::StmtIf> for StmtRef<'a> {
    fn from(node: &'a crate::StmtIf) -> Self {
        Self::If(node)
    }
}

impl<'a> From<&'a crate::StmtWith> for StmtRef<'a> {
    fn from(node: &'a crate::StmtWith) -> Self {
        Self::With(node)
    }
}

impl<'a> From<&'a crate::StmtMatch> for StmtRef<'a> {
    fn from(node: &'a crate::StmtMatch) -> Self {
        Self::Match(node)
    }
}

impl<'a> From<&'a crate::StmtRaise> for StmtRef<'a> {
    fn from(node: &'a crate::StmtRaise) -> Self {
        Self::Raise(node)
    }
}

impl<'a> From<&'a crate::StmtTry> for StmtRef<'a> {
    fn from(node: &'a crate::StmtTry) -> Self {
        Self::Try(node)
    }
}

impl<'a> From<&'a crate::StmtAssert> for StmtRef<'a> {
    fn from(node: &'a crate::StmtAssert) -> Self {
        Self::Assert(node)
    }
}

impl<'a> From<&'a crate::StmtImport> for StmtRef<'a> {
    fn from(node: &'a crate::StmtImport) -> Self {
        Self::Import(node)
    }
}

impl<'a> From<&'a crate::StmtImportFrom> for StmtRef<'a> {
    fn from(node: &'a crate::StmtImportFrom) -> Self {
        Self::ImportFrom(node)
    }
}

impl<'a> From<&'a crate::StmtCImport> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCImport) -> Self {
        Self::CImport(node)
    }
}

impl<'a> From<&'a crate::StmtCImportFrom> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCImportFrom) -> Self {
        Self::CImportFrom(node)
    }
}

impl<'a> From<&'a crate::StmtCDecl> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCDecl) -> Self {
        Self::CDecl(node)
    }
}

impl<'a> From<&'a crate::StmtCFunctionDef> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCFunctionDef) -> Self {
        Self::CFunctionDef(node)
    }
}

impl<'a> From<&'a crate::StmtCDefBlock> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCDefBlock) -> Self {
        Self::CDefBlock(node)
    }
}

impl<'a> From<&'a crate::StmtCExtern> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCExtern) -> Self {
        Self::CExtern(node)
    }
}

impl<'a> From<&'a crate::StmtCTypedef> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCTypedef) -> Self {
        Self::CTypedef(node)
    }
}

impl<'a> From<&'a crate::StmtCStruct> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCStruct) -> Self {
        Self::CStruct(node)
    }
}

impl<'a> From<&'a crate::StmtCEnum> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCEnum) -> Self {
        Self::CEnum(node)
    }
}

impl<'a> From<&'a crate::StmtCFused> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCFused) -> Self {
        Self::CFused(node)
    }
}

impl<'a> From<&'a crate::StmtCppClass> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCppClass) -> Self {
        Self::CppClass(node)
    }
}

impl<'a> From<&'a crate::StmtCClassDef> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCClassDef) -> Self {
        Self::CClassDef(node)
    }
}

impl<'a> From<&'a crate::StmtCProperty> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCProperty) -> Self {
        Self::CProperty(node)
    }
}

impl<'a> From<&'a crate::StmtCInclude> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCInclude) -> Self {
        Self::CInclude(node)
    }
}

impl<'a> From<&'a crate::StmtCompileTimeDef> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCompileTimeDef) -> Self {
        Self::CompileTimeDef(node)
    }
}

impl<'a> From<&'a crate::StmtCompileTimeIf> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCompileTimeIf) -> Self {
        Self::CompileTimeIf(node)
    }
}

impl<'a> From<&'a crate::StmtCForFrom> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCForFrom) -> Self {
        Self::CForFrom(node)
    }
}

impl<'a> From<&'a crate::StmtCWithTemplate> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCWithTemplate) -> Self {
        Self::CWithTemplate(node)
    }
}

impl<'a> From<&'a crate::StmtCOpaque> for StmtRef<'a> {
    fn from(node: &'a crate::StmtCOpaque) -> Self {
        Self::COpaque(node)
    }
}

impl<'a> From<&'a crate::StmtGlobal> for StmtRef<'a> {
    fn from(node: &'a crate::StmtGlobal) -> Self {
        Self::Global(node)
    }
}

impl<'a> From<&'a crate::StmtNonlocal> for StmtRef<'a> {
    fn from(node: &'a crate::StmtNonlocal) -> Self {
        Self::Nonlocal(node)
    }
}

impl<'a> From<&'a crate::StmtExpr> for StmtRef<'a> {
    fn from(node: &'a crate::StmtExpr) -> Self {
        Self::Expr(node)
    }
}

impl<'a> From<&'a crate::StmtPass> for StmtRef<'a> {
    fn from(node: &'a crate::StmtPass) -> Self {
        Self::Pass(node)
    }
}

impl<'a> From<&'a crate::StmtBreak> for StmtRef<'a> {
    fn from(node: &'a crate::StmtBreak) -> Self {
        Self::Break(node)
    }
}

impl<'a> From<&'a crate::StmtContinue> for StmtRef<'a> {
    fn from(node: &'a crate::StmtContinue) -> Self {
        Self::Continue(node)
    }
}

impl<'a> From<&'a crate::StmtIpyEscapeCommand> for StmtRef<'a> {
    fn from(node: &'a crate::StmtIpyEscapeCommand) -> Self {
        Self::IpyEscapeCommand(node)
    }
}

impl ruff_text_size::Ranged for StmtRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::FunctionDef(node) => node.range(),
            Self::ClassDef(node) => node.range(),
            Self::Return(node) => node.range(),
            Self::Delete(node) => node.range(),
            Self::TypeAlias(node) => node.range(),
            Self::Assign(node) => node.range(),
            Self::AugAssign(node) => node.range(),
            Self::AnnAssign(node) => node.range(),
            Self::For(node) => node.range(),
            Self::While(node) => node.range(),
            Self::If(node) => node.range(),
            Self::With(node) => node.range(),
            Self::Match(node) => node.range(),
            Self::Raise(node) => node.range(),
            Self::Try(node) => node.range(),
            Self::Assert(node) => node.range(),
            Self::Import(node) => node.range(),
            Self::ImportFrom(node) => node.range(),
            Self::CImport(node) => node.range(),
            Self::CImportFrom(node) => node.range(),
            Self::CDecl(node) => node.range(),
            Self::CFunctionDef(node) => node.range(),
            Self::CDefBlock(node) => node.range(),
            Self::CExtern(node) => node.range(),
            Self::CTypedef(node) => node.range(),
            Self::CStruct(node) => node.range(),
            Self::CEnum(node) => node.range(),
            Self::CFused(node) => node.range(),
            Self::CppClass(node) => node.range(),
            Self::CClassDef(node) => node.range(),
            Self::CProperty(node) => node.range(),
            Self::CInclude(node) => node.range(),
            Self::CompileTimeDef(node) => node.range(),
            Self::CompileTimeIf(node) => node.range(),
            Self::CForFrom(node) => node.range(),
            Self::CWithTemplate(node) => node.range(),
            Self::COpaque(node) => node.range(),
            Self::Global(node) => node.range(),
            Self::Nonlocal(node) => node.range(),
            Self::Expr(node) => node.range(),
            Self::Pass(node) => node.range(),
            Self::Break(node) => node.range(),
            Self::Continue(node) => node.range(),
            Self::IpyEscapeCommand(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for StmtRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::FunctionDef(node) => node.node_index(),
            Self::ClassDef(node) => node.node_index(),
            Self::Return(node) => node.node_index(),
            Self::Delete(node) => node.node_index(),
            Self::TypeAlias(node) => node.node_index(),
            Self::Assign(node) => node.node_index(),
            Self::AugAssign(node) => node.node_index(),
            Self::AnnAssign(node) => node.node_index(),
            Self::For(node) => node.node_index(),
            Self::While(node) => node.node_index(),
            Self::If(node) => node.node_index(),
            Self::With(node) => node.node_index(),
            Self::Match(node) => node.node_index(),
            Self::Raise(node) => node.node_index(),
            Self::Try(node) => node.node_index(),
            Self::Assert(node) => node.node_index(),
            Self::Import(node) => node.node_index(),
            Self::ImportFrom(node) => node.node_index(),
            Self::CImport(node) => node.node_index(),
            Self::CImportFrom(node) => node.node_index(),
            Self::CDecl(node) => node.node_index(),
            Self::CFunctionDef(node) => node.node_index(),
            Self::CDefBlock(node) => node.node_index(),
            Self::CExtern(node) => node.node_index(),
            Self::CTypedef(node) => node.node_index(),
            Self::CStruct(node) => node.node_index(),
            Self::CEnum(node) => node.node_index(),
            Self::CFused(node) => node.node_index(),
            Self::CppClass(node) => node.node_index(),
            Self::CClassDef(node) => node.node_index(),
            Self::CProperty(node) => node.node_index(),
            Self::CInclude(node) => node.node_index(),
            Self::CompileTimeDef(node) => node.node_index(),
            Self::CompileTimeIf(node) => node.node_index(),
            Self::CForFrom(node) => node.node_index(),
            Self::CWithTemplate(node) => node.node_index(),
            Self::COpaque(node) => node.node_index(),
            Self::Global(node) => node.node_index(),
            Self::Nonlocal(node) => node.node_index(),
            Self::Expr(node) => node.node_index(),
            Self::Pass(node) => node.node_index(),
            Self::Break(node) => node.node_index(),
            Self::Continue(node) => node.node_index(),
            Self::IpyEscapeCommand(node) => node.node_index(),
        }
    }
}

/// See also [expr](https://docs.python.org/3/library/ast.html#ast.expr)
#[derive(Clone, Copy, Debug, PartialEq, is_macro::Is)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum ExprRef<'a> {
    #[is(name = "bool_op_expr")]
    BoolOp(&'a crate::ExprBoolOp),
    #[is(name = "named_expr")]
    Named(&'a crate::ExprNamed),
    #[is(name = "bin_op_expr")]
    BinOp(&'a crate::ExprBinOp),
    #[is(name = "unary_op_expr")]
    UnaryOp(&'a crate::ExprUnaryOp),
    #[is(name = "lambda_expr")]
    Lambda(&'a crate::ExprLambda),
    #[is(name = "if_expr")]
    If(&'a crate::ExprIf),
    #[is(name = "dict_expr")]
    Dict(&'a crate::ExprDict),
    #[is(name = "set_expr")]
    Set(&'a crate::ExprSet),
    #[is(name = "list_comp_expr")]
    ListComp(&'a crate::ExprListComp),
    #[is(name = "set_comp_expr")]
    SetComp(&'a crate::ExprSetComp),
    #[is(name = "dict_comp_expr")]
    DictComp(&'a crate::ExprDictComp),
    #[is(name = "generator_expr")]
    Generator(&'a crate::ExprGenerator),
    #[is(name = "await_expr")]
    Await(&'a crate::ExprAwait),
    #[is(name = "yield_expr")]
    Yield(&'a crate::ExprYield),
    #[is(name = "yield_from_expr")]
    YieldFrom(&'a crate::ExprYieldFrom),
    #[is(name = "compare_expr")]
    Compare(&'a crate::ExprCompare),
    #[is(name = "call_expr")]
    Call(&'a crate::ExprCall),
    #[is(name = "f_string_expr")]
    FString(&'a crate::ExprFString),
    #[is(name = "t_string_expr")]
    TString(&'a crate::ExprTString),
    #[is(name = "string_literal_expr")]
    StringLiteral(&'a crate::ExprStringLiteral),
    #[is(name = "bytes_literal_expr")]
    BytesLiteral(&'a crate::ExprBytesLiteral),
    #[is(name = "number_literal_expr")]
    NumberLiteral(&'a crate::ExprNumberLiteral),
    #[is(name = "boolean_literal_expr")]
    BooleanLiteral(&'a crate::ExprBooleanLiteral),
    #[is(name = "none_literal_expr")]
    NoneLiteral(&'a crate::ExprNoneLiteral),
    #[is(name = "ellipsis_literal_expr")]
    EllipsisLiteral(&'a crate::ExprEllipsisLiteral),
    #[is(name = "attribute_expr")]
    Attribute(&'a crate::ExprAttribute),
    #[is(name = "subscript_expr")]
    Subscript(&'a crate::ExprSubscript),
    #[is(name = "starred_expr")]
    Starred(&'a crate::ExprStarred),
    #[is(name = "name_expr")]
    Name(&'a crate::ExprName),
    #[is(name = "list_expr")]
    List(&'a crate::ExprList),
    #[is(name = "tuple_expr")]
    Tuple(&'a crate::ExprTuple),
    #[is(name = "slice_expr")]
    Slice(&'a crate::ExprSlice),
    #[is(name = "ipy_escape_command_expr")]
    IpyEscapeCommand(&'a crate::ExprIpyEscapeCommand),
    #[is(name = "c_cast_expr")]
    CCast(&'a crate::ExprCCast),
    #[is(name = "c_sizeof_expr")]
    CSizeof(&'a crate::ExprCSizeof),
    #[is(name = "c_address_of_expr")]
    CAddressOf(&'a crate::ExprCAddressOf),
    #[is(name = "c_new_expr")]
    CNew(&'a crate::ExprCNew),
    #[is(name = "c_null_expr")]
    CNull(&'a crate::ExprCNull),
    #[is(name = "c_gil_expr")]
    CGil(&'a crate::ExprCGil),
    #[is(name = "c_for_from_bounds_expr")]
    CForFromBounds(&'a crate::ExprCForFromBounds),
    #[is(name = "c_char_literal_expr")]
    CCharLiteral(&'a crate::ExprCCharLiteral),
    #[is(name = "c_backquote_expr")]
    CBackquote(&'a crate::ExprCBackquote),
}

impl<'a> From<&'a Expr> for ExprRef<'a> {
    fn from(node: &'a Expr) -> Self {
        match node {
            Expr::BoolOp(node) => ExprRef::BoolOp(node),
            Expr::Named(node) => ExprRef::Named(node),
            Expr::BinOp(node) => ExprRef::BinOp(node),
            Expr::UnaryOp(node) => ExprRef::UnaryOp(node),
            Expr::Lambda(node) => ExprRef::Lambda(node),
            Expr::If(node) => ExprRef::If(node),
            Expr::Dict(node) => ExprRef::Dict(node),
            Expr::Set(node) => ExprRef::Set(node),
            Expr::ListComp(node) => ExprRef::ListComp(node),
            Expr::SetComp(node) => ExprRef::SetComp(node),
            Expr::DictComp(node) => ExprRef::DictComp(node),
            Expr::Generator(node) => ExprRef::Generator(node),
            Expr::Await(node) => ExprRef::Await(node),
            Expr::Yield(node) => ExprRef::Yield(node),
            Expr::YieldFrom(node) => ExprRef::YieldFrom(node),
            Expr::Compare(node) => ExprRef::Compare(node),
            Expr::Call(node) => ExprRef::Call(node),
            Expr::FString(node) => ExprRef::FString(node),
            Expr::TString(node) => ExprRef::TString(node),
            Expr::StringLiteral(node) => ExprRef::StringLiteral(node),
            Expr::BytesLiteral(node) => ExprRef::BytesLiteral(node),
            Expr::NumberLiteral(node) => ExprRef::NumberLiteral(node),
            Expr::BooleanLiteral(node) => ExprRef::BooleanLiteral(node),
            Expr::NoneLiteral(node) => ExprRef::NoneLiteral(node),
            Expr::EllipsisLiteral(node) => ExprRef::EllipsisLiteral(node),
            Expr::Attribute(node) => ExprRef::Attribute(node),
            Expr::Subscript(node) => ExprRef::Subscript(node),
            Expr::Starred(node) => ExprRef::Starred(node),
            Expr::Name(node) => ExprRef::Name(node),
            Expr::List(node) => ExprRef::List(node),
            Expr::Tuple(node) => ExprRef::Tuple(node),
            Expr::Slice(node) => ExprRef::Slice(node),
            Expr::IpyEscapeCommand(node) => ExprRef::IpyEscapeCommand(node),
            Expr::CCast(node) => ExprRef::CCast(node),
            Expr::CSizeof(node) => ExprRef::CSizeof(node),
            Expr::CAddressOf(node) => ExprRef::CAddressOf(node),
            Expr::CNew(node) => ExprRef::CNew(node),
            Expr::CNull(node) => ExprRef::CNull(node),
            Expr::CGil(node) => ExprRef::CGil(node),
            Expr::CForFromBounds(node) => ExprRef::CForFromBounds(node),
            Expr::CCharLiteral(node) => ExprRef::CCharLiteral(node),
            Expr::CBackquote(node) => ExprRef::CBackquote(node),
        }
    }
}

impl<'a> From<&'a crate::ExprBoolOp> for ExprRef<'a> {
    fn from(node: &'a crate::ExprBoolOp) -> Self {
        Self::BoolOp(node)
    }
}

impl<'a> From<&'a crate::ExprNamed> for ExprRef<'a> {
    fn from(node: &'a crate::ExprNamed) -> Self {
        Self::Named(node)
    }
}

impl<'a> From<&'a crate::ExprBinOp> for ExprRef<'a> {
    fn from(node: &'a crate::ExprBinOp) -> Self {
        Self::BinOp(node)
    }
}

impl<'a> From<&'a crate::ExprUnaryOp> for ExprRef<'a> {
    fn from(node: &'a crate::ExprUnaryOp) -> Self {
        Self::UnaryOp(node)
    }
}

impl<'a> From<&'a crate::ExprLambda> for ExprRef<'a> {
    fn from(node: &'a crate::ExprLambda) -> Self {
        Self::Lambda(node)
    }
}

impl<'a> From<&'a crate::ExprIf> for ExprRef<'a> {
    fn from(node: &'a crate::ExprIf) -> Self {
        Self::If(node)
    }
}

impl<'a> From<&'a crate::ExprDict> for ExprRef<'a> {
    fn from(node: &'a crate::ExprDict) -> Self {
        Self::Dict(node)
    }
}

impl<'a> From<&'a crate::ExprSet> for ExprRef<'a> {
    fn from(node: &'a crate::ExprSet) -> Self {
        Self::Set(node)
    }
}

impl<'a> From<&'a crate::ExprListComp> for ExprRef<'a> {
    fn from(node: &'a crate::ExprListComp) -> Self {
        Self::ListComp(node)
    }
}

impl<'a> From<&'a crate::ExprSetComp> for ExprRef<'a> {
    fn from(node: &'a crate::ExprSetComp) -> Self {
        Self::SetComp(node)
    }
}

impl<'a> From<&'a crate::ExprDictComp> for ExprRef<'a> {
    fn from(node: &'a crate::ExprDictComp) -> Self {
        Self::DictComp(node)
    }
}

impl<'a> From<&'a crate::ExprGenerator> for ExprRef<'a> {
    fn from(node: &'a crate::ExprGenerator) -> Self {
        Self::Generator(node)
    }
}

impl<'a> From<&'a crate::ExprAwait> for ExprRef<'a> {
    fn from(node: &'a crate::ExprAwait) -> Self {
        Self::Await(node)
    }
}

impl<'a> From<&'a crate::ExprYield> for ExprRef<'a> {
    fn from(node: &'a crate::ExprYield) -> Self {
        Self::Yield(node)
    }
}

impl<'a> From<&'a crate::ExprYieldFrom> for ExprRef<'a> {
    fn from(node: &'a crate::ExprYieldFrom) -> Self {
        Self::YieldFrom(node)
    }
}

impl<'a> From<&'a crate::ExprCompare> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCompare) -> Self {
        Self::Compare(node)
    }
}

impl<'a> From<&'a crate::ExprCall> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCall) -> Self {
        Self::Call(node)
    }
}

impl<'a> From<&'a crate::ExprFString> for ExprRef<'a> {
    fn from(node: &'a crate::ExprFString) -> Self {
        Self::FString(node)
    }
}

impl<'a> From<&'a crate::ExprTString> for ExprRef<'a> {
    fn from(node: &'a crate::ExprTString) -> Self {
        Self::TString(node)
    }
}

impl<'a> From<&'a crate::ExprStringLiteral> for ExprRef<'a> {
    fn from(node: &'a crate::ExprStringLiteral) -> Self {
        Self::StringLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprBytesLiteral> for ExprRef<'a> {
    fn from(node: &'a crate::ExprBytesLiteral) -> Self {
        Self::BytesLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprNumberLiteral> for ExprRef<'a> {
    fn from(node: &'a crate::ExprNumberLiteral) -> Self {
        Self::NumberLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprBooleanLiteral> for ExprRef<'a> {
    fn from(node: &'a crate::ExprBooleanLiteral) -> Self {
        Self::BooleanLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprNoneLiteral> for ExprRef<'a> {
    fn from(node: &'a crate::ExprNoneLiteral) -> Self {
        Self::NoneLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprEllipsisLiteral> for ExprRef<'a> {
    fn from(node: &'a crate::ExprEllipsisLiteral) -> Self {
        Self::EllipsisLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprAttribute> for ExprRef<'a> {
    fn from(node: &'a crate::ExprAttribute) -> Self {
        Self::Attribute(node)
    }
}

impl<'a> From<&'a crate::ExprSubscript> for ExprRef<'a> {
    fn from(node: &'a crate::ExprSubscript) -> Self {
        Self::Subscript(node)
    }
}

impl<'a> From<&'a crate::ExprStarred> for ExprRef<'a> {
    fn from(node: &'a crate::ExprStarred) -> Self {
        Self::Starred(node)
    }
}

impl<'a> From<&'a crate::ExprName> for ExprRef<'a> {
    fn from(node: &'a crate::ExprName) -> Self {
        Self::Name(node)
    }
}

impl<'a> From<&'a crate::ExprList> for ExprRef<'a> {
    fn from(node: &'a crate::ExprList) -> Self {
        Self::List(node)
    }
}

impl<'a> From<&'a crate::ExprTuple> for ExprRef<'a> {
    fn from(node: &'a crate::ExprTuple) -> Self {
        Self::Tuple(node)
    }
}

impl<'a> From<&'a crate::ExprSlice> for ExprRef<'a> {
    fn from(node: &'a crate::ExprSlice) -> Self {
        Self::Slice(node)
    }
}

impl<'a> From<&'a crate::ExprIpyEscapeCommand> for ExprRef<'a> {
    fn from(node: &'a crate::ExprIpyEscapeCommand) -> Self {
        Self::IpyEscapeCommand(node)
    }
}

impl<'a> From<&'a crate::ExprCCast> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCCast) -> Self {
        Self::CCast(node)
    }
}

impl<'a> From<&'a crate::ExprCSizeof> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCSizeof) -> Self {
        Self::CSizeof(node)
    }
}

impl<'a> From<&'a crate::ExprCAddressOf> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCAddressOf) -> Self {
        Self::CAddressOf(node)
    }
}

impl<'a> From<&'a crate::ExprCNew> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCNew) -> Self {
        Self::CNew(node)
    }
}

impl<'a> From<&'a crate::ExprCNull> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCNull) -> Self {
        Self::CNull(node)
    }
}

impl<'a> From<&'a crate::ExprCGil> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCGil) -> Self {
        Self::CGil(node)
    }
}

impl<'a> From<&'a crate::ExprCForFromBounds> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCForFromBounds) -> Self {
        Self::CForFromBounds(node)
    }
}

impl<'a> From<&'a crate::ExprCCharLiteral> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCCharLiteral) -> Self {
        Self::CCharLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprCBackquote> for ExprRef<'a> {
    fn from(node: &'a crate::ExprCBackquote) -> Self {
        Self::CBackquote(node)
    }
}

impl ruff_text_size::Ranged for ExprRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::BoolOp(node) => node.range(),
            Self::Named(node) => node.range(),
            Self::BinOp(node) => node.range(),
            Self::UnaryOp(node) => node.range(),
            Self::Lambda(node) => node.range(),
            Self::If(node) => node.range(),
            Self::Dict(node) => node.range(),
            Self::Set(node) => node.range(),
            Self::ListComp(node) => node.range(),
            Self::SetComp(node) => node.range(),
            Self::DictComp(node) => node.range(),
            Self::Generator(node) => node.range(),
            Self::Await(node) => node.range(),
            Self::Yield(node) => node.range(),
            Self::YieldFrom(node) => node.range(),
            Self::Compare(node) => node.range(),
            Self::Call(node) => node.range(),
            Self::FString(node) => node.range(),
            Self::TString(node) => node.range(),
            Self::StringLiteral(node) => node.range(),
            Self::BytesLiteral(node) => node.range(),
            Self::NumberLiteral(node) => node.range(),
            Self::BooleanLiteral(node) => node.range(),
            Self::NoneLiteral(node) => node.range(),
            Self::EllipsisLiteral(node) => node.range(),
            Self::Attribute(node) => node.range(),
            Self::Subscript(node) => node.range(),
            Self::Starred(node) => node.range(),
            Self::Name(node) => node.range(),
            Self::List(node) => node.range(),
            Self::Tuple(node) => node.range(),
            Self::Slice(node) => node.range(),
            Self::IpyEscapeCommand(node) => node.range(),
            Self::CCast(node) => node.range(),
            Self::CSizeof(node) => node.range(),
            Self::CAddressOf(node) => node.range(),
            Self::CNew(node) => node.range(),
            Self::CNull(node) => node.range(),
            Self::CGil(node) => node.range(),
            Self::CForFromBounds(node) => node.range(),
            Self::CCharLiteral(node) => node.range(),
            Self::CBackquote(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for ExprRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::BoolOp(node) => node.node_index(),
            Self::Named(node) => node.node_index(),
            Self::BinOp(node) => node.node_index(),
            Self::UnaryOp(node) => node.node_index(),
            Self::Lambda(node) => node.node_index(),
            Self::If(node) => node.node_index(),
            Self::Dict(node) => node.node_index(),
            Self::Set(node) => node.node_index(),
            Self::ListComp(node) => node.node_index(),
            Self::SetComp(node) => node.node_index(),
            Self::DictComp(node) => node.node_index(),
            Self::Generator(node) => node.node_index(),
            Self::Await(node) => node.node_index(),
            Self::Yield(node) => node.node_index(),
            Self::YieldFrom(node) => node.node_index(),
            Self::Compare(node) => node.node_index(),
            Self::Call(node) => node.node_index(),
            Self::FString(node) => node.node_index(),
            Self::TString(node) => node.node_index(),
            Self::StringLiteral(node) => node.node_index(),
            Self::BytesLiteral(node) => node.node_index(),
            Self::NumberLiteral(node) => node.node_index(),
            Self::BooleanLiteral(node) => node.node_index(),
            Self::NoneLiteral(node) => node.node_index(),
            Self::EllipsisLiteral(node) => node.node_index(),
            Self::Attribute(node) => node.node_index(),
            Self::Subscript(node) => node.node_index(),
            Self::Starred(node) => node.node_index(),
            Self::Name(node) => node.node_index(),
            Self::List(node) => node.node_index(),
            Self::Tuple(node) => node.node_index(),
            Self::Slice(node) => node.node_index(),
            Self::IpyEscapeCommand(node) => node.node_index(),
            Self::CCast(node) => node.node_index(),
            Self::CSizeof(node) => node.node_index(),
            Self::CAddressOf(node) => node.node_index(),
            Self::CNew(node) => node.node_index(),
            Self::CNull(node) => node.node_index(),
            Self::CGil(node) => node.node_index(),
            Self::CForFromBounds(node) => node.node_index(),
            Self::CCharLiteral(node) => node.node_index(),
            Self::CBackquote(node) => node.node_index(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, is_macro::Is)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum InterpolatedStringElementRef<'a> {
    Interpolation(&'a crate::InterpolatedElement),
    Literal(&'a crate::InterpolatedStringLiteralElement),
}

impl<'a> From<&'a InterpolatedStringElement> for InterpolatedStringElementRef<'a> {
    fn from(node: &'a InterpolatedStringElement) -> Self {
        match node {
            InterpolatedStringElement::Interpolation(node) => {
                InterpolatedStringElementRef::Interpolation(node)
            }
            InterpolatedStringElement::Literal(node) => InterpolatedStringElementRef::Literal(node),
        }
    }
}

impl<'a> From<&'a crate::InterpolatedElement> for InterpolatedStringElementRef<'a> {
    fn from(node: &'a crate::InterpolatedElement) -> Self {
        Self::Interpolation(node)
    }
}

impl<'a> From<&'a crate::InterpolatedStringLiteralElement> for InterpolatedStringElementRef<'a> {
    fn from(node: &'a crate::InterpolatedStringLiteralElement) -> Self {
        Self::Literal(node)
    }
}

impl ruff_text_size::Ranged for InterpolatedStringElementRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Interpolation(node) => node.range(),
            Self::Literal(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for InterpolatedStringElementRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Interpolation(node) => node.node_index(),
            Self::Literal(node) => node.node_index(),
        }
    }
}

/// See also [pattern](https://docs.python.org/3/library/ast.html#ast.pattern)
#[derive(Clone, Copy, Debug, PartialEq, is_macro::Is)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum PatternRef<'a> {
    MatchValue(&'a crate::PatternMatchValue),
    MatchSingleton(&'a crate::PatternMatchSingleton),
    MatchSequence(&'a crate::PatternMatchSequence),
    MatchMapping(&'a crate::PatternMatchMapping),
    MatchClass(&'a crate::PatternMatchClass),
    MatchStar(&'a crate::PatternMatchStar),
    MatchAs(&'a crate::PatternMatchAs),
    MatchOr(&'a crate::PatternMatchOr),
}

impl<'a> From<&'a Pattern> for PatternRef<'a> {
    fn from(node: &'a Pattern) -> Self {
        match node {
            Pattern::MatchValue(node) => PatternRef::MatchValue(node),
            Pattern::MatchSingleton(node) => PatternRef::MatchSingleton(node),
            Pattern::MatchSequence(node) => PatternRef::MatchSequence(node),
            Pattern::MatchMapping(node) => PatternRef::MatchMapping(node),
            Pattern::MatchClass(node) => PatternRef::MatchClass(node),
            Pattern::MatchStar(node) => PatternRef::MatchStar(node),
            Pattern::MatchAs(node) => PatternRef::MatchAs(node),
            Pattern::MatchOr(node) => PatternRef::MatchOr(node),
        }
    }
}

impl<'a> From<&'a crate::PatternMatchValue> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchValue) -> Self {
        Self::MatchValue(node)
    }
}

impl<'a> From<&'a crate::PatternMatchSingleton> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchSingleton) -> Self {
        Self::MatchSingleton(node)
    }
}

impl<'a> From<&'a crate::PatternMatchSequence> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchSequence) -> Self {
        Self::MatchSequence(node)
    }
}

impl<'a> From<&'a crate::PatternMatchMapping> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchMapping) -> Self {
        Self::MatchMapping(node)
    }
}

impl<'a> From<&'a crate::PatternMatchClass> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchClass) -> Self {
        Self::MatchClass(node)
    }
}

impl<'a> From<&'a crate::PatternMatchStar> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchStar) -> Self {
        Self::MatchStar(node)
    }
}

impl<'a> From<&'a crate::PatternMatchAs> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchAs) -> Self {
        Self::MatchAs(node)
    }
}

impl<'a> From<&'a crate::PatternMatchOr> for PatternRef<'a> {
    fn from(node: &'a crate::PatternMatchOr) -> Self {
        Self::MatchOr(node)
    }
}

impl ruff_text_size::Ranged for PatternRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::MatchValue(node) => node.range(),
            Self::MatchSingleton(node) => node.range(),
            Self::MatchSequence(node) => node.range(),
            Self::MatchMapping(node) => node.range(),
            Self::MatchClass(node) => node.range(),
            Self::MatchStar(node) => node.range(),
            Self::MatchAs(node) => node.range(),
            Self::MatchOr(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for PatternRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::MatchValue(node) => node.node_index(),
            Self::MatchSingleton(node) => node.node_index(),
            Self::MatchSequence(node) => node.node_index(),
            Self::MatchMapping(node) => node.node_index(),
            Self::MatchClass(node) => node.node_index(),
            Self::MatchStar(node) => node.node_index(),
            Self::MatchAs(node) => node.node_index(),
            Self::MatchOr(node) => node.node_index(),
        }
    }
}

/// A Cython C base type: the part of a C declaration shared by every name it introduces.
///
/// ```cython
/// cdef unsigned long *a, b[4]
/// ```
///
/// See [type system](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Copy, Debug, PartialEq, is_macro::Is)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CTypeRef<'a> {
    #[is(name = "name_c_type")]
    Name(&'a crate::CTypeName),
    #[is(name = "qualified_c_type")]
    Qualified(&'a crate::CTypeQualified),
    #[is(name = "grouped_c_type")]
    Grouped(&'a crate::CTypeGrouped),
    #[is(name = "tuple_c_type")]
    Tuple(&'a crate::CTypeTuple),
    #[is(name = "templated_c_type")]
    Templated(&'a crate::CTypeTemplated),
    #[is(name = "memory_view_c_type")]
    MemoryView(&'a crate::CTypeMemoryView),
    #[is(name = "nested_c_type")]
    Nested(&'a crate::CTypeNested),
}

impl<'a> From<&'a CType> for CTypeRef<'a> {
    fn from(node: &'a CType) -> Self {
        match node {
            CType::Name(node) => CTypeRef::Name(node),
            CType::Qualified(node) => CTypeRef::Qualified(node),
            CType::Grouped(node) => CTypeRef::Grouped(node),
            CType::Tuple(node) => CTypeRef::Tuple(node),
            CType::Templated(node) => CTypeRef::Templated(node),
            CType::MemoryView(node) => CTypeRef::MemoryView(node),
            CType::Nested(node) => CTypeRef::Nested(node),
        }
    }
}

impl<'a> From<&'a crate::CTypeName> for CTypeRef<'a> {
    fn from(node: &'a crate::CTypeName) -> Self {
        Self::Name(node)
    }
}

impl<'a> From<&'a crate::CTypeQualified> for CTypeRef<'a> {
    fn from(node: &'a crate::CTypeQualified) -> Self {
        Self::Qualified(node)
    }
}

impl<'a> From<&'a crate::CTypeGrouped> for CTypeRef<'a> {
    fn from(node: &'a crate::CTypeGrouped) -> Self {
        Self::Grouped(node)
    }
}

impl<'a> From<&'a crate::CTypeTuple> for CTypeRef<'a> {
    fn from(node: &'a crate::CTypeTuple) -> Self {
        Self::Tuple(node)
    }
}

impl<'a> From<&'a crate::CTypeTemplated> for CTypeRef<'a> {
    fn from(node: &'a crate::CTypeTemplated) -> Self {
        Self::Templated(node)
    }
}

impl<'a> From<&'a crate::CTypeMemoryView> for CTypeRef<'a> {
    fn from(node: &'a crate::CTypeMemoryView) -> Self {
        Self::MemoryView(node)
    }
}

impl<'a> From<&'a crate::CTypeNested> for CTypeRef<'a> {
    fn from(node: &'a crate::CTypeNested) -> Self {
        Self::Nested(node)
    }
}

impl ruff_text_size::Ranged for CTypeRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Name(node) => node.range(),
            Self::Qualified(node) => node.range(),
            Self::Grouped(node) => node.range(),
            Self::Tuple(node) => node.range(),
            Self::Templated(node) => node.range(),
            Self::MemoryView(node) => node.range(),
            Self::Nested(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for CTypeRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Name(node) => node.node_index(),
            Self::Qualified(node) => node.node_index(),
            Self::Grouped(node) => node.node_index(),
            Self::Tuple(node) => node.node_index(),
            Self::Templated(node) => node.node_index(),
            Self::MemoryView(node) => node.node_index(),
            Self::Nested(node) => node.node_index(),
        }
    }
}

/// The per-name part of a Cython C declaration that wraps a base type.
///
/// ```cython
/// int (*f)(char)
/// ```
///
/// See [declarators](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Copy, Debug, PartialEq, is_macro::Is)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CDeclaratorRef<'a> {
    #[is(name = "name_c_declarator")]
    Name(&'a crate::CDeclaratorName),
    #[is(name = "operator_c_declarator")]
    Operator(&'a crate::CDeclaratorOperator),
    #[is(name = "pointer_c_declarator")]
    Pointer(&'a crate::CDeclaratorPointer),
    #[is(name = "qualified_c_declarator")]
    Qualified(&'a crate::CDeclaratorQualified),
    #[is(name = "reference_c_declarator")]
    Reference(&'a crate::CDeclaratorReference),
    #[is(name = "array_c_declarator")]
    Array(&'a crate::CDeclaratorArray),
    #[is(name = "function_c_declarator")]
    Function(&'a crate::CDeclaratorFunction),
    #[is(name = "grouped_c_declarator")]
    Grouped(&'a crate::CDeclaratorGrouped),
}

impl<'a> From<&'a CDeclarator> for CDeclaratorRef<'a> {
    fn from(node: &'a CDeclarator) -> Self {
        match node {
            CDeclarator::Name(node) => CDeclaratorRef::Name(node),
            CDeclarator::Operator(node) => CDeclaratorRef::Operator(node),
            CDeclarator::Pointer(node) => CDeclaratorRef::Pointer(node),
            CDeclarator::Qualified(node) => CDeclaratorRef::Qualified(node),
            CDeclarator::Reference(node) => CDeclaratorRef::Reference(node),
            CDeclarator::Array(node) => CDeclaratorRef::Array(node),
            CDeclarator::Function(node) => CDeclaratorRef::Function(node),
            CDeclarator::Grouped(node) => CDeclaratorRef::Grouped(node),
        }
    }
}

impl<'a> From<&'a crate::CDeclaratorName> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorName) -> Self {
        Self::Name(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorOperator> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorOperator) -> Self {
        Self::Operator(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorPointer> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorPointer) -> Self {
        Self::Pointer(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorQualified> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorQualified) -> Self {
        Self::Qualified(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorReference> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorReference) -> Self {
        Self::Reference(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorArray> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorArray) -> Self {
        Self::Array(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorFunction> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorFunction) -> Self {
        Self::Function(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorGrouped> for CDeclaratorRef<'a> {
    fn from(node: &'a crate::CDeclaratorGrouped) -> Self {
        Self::Grouped(node)
    }
}

impl ruff_text_size::Ranged for CDeclaratorRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            Self::Name(node) => node.range(),
            Self::Operator(node) => node.range(),
            Self::Pointer(node) => node.range(),
            Self::Qualified(node) => node.range(),
            Self::Reference(node) => node.range(),
            Self::Array(node) => node.range(),
            Self::Function(node) => node.range(),
            Self::Grouped(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for CDeclaratorRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            Self::Name(node) => node.node_index(),
            Self::Operator(node) => node.node_index(),
            Self::Pointer(node) => node.node_index(),
            Self::Qualified(node) => node.node_index(),
            Self::Reference(node) => node.node_index(),
            Self::Array(node) => node.node_index(),
            Self::Function(node) => node.node_index(),
            Self::Grouped(node) => node.node_index(),
        }
    }
}

/// A flattened enumeration of all AST nodes.
#[derive(Copy, Clone, Debug, is_macro::Is, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum AnyNodeRef<'a> {
    ModModule(&'a crate::ModModule),
    ModExpression(&'a crate::ModExpression),
    StmtFunctionDef(&'a crate::StmtFunctionDef),
    StmtClassDef(&'a crate::StmtClassDef),
    StmtReturn(&'a crate::StmtReturn),
    StmtDelete(&'a crate::StmtDelete),
    StmtTypeAlias(&'a crate::StmtTypeAlias),
    StmtAssign(&'a crate::StmtAssign),
    StmtAugAssign(&'a crate::StmtAugAssign),
    StmtAnnAssign(&'a crate::StmtAnnAssign),
    StmtFor(&'a crate::StmtFor),
    StmtWhile(&'a crate::StmtWhile),
    StmtIf(&'a crate::StmtIf),
    StmtWith(&'a crate::StmtWith),
    StmtMatch(&'a crate::StmtMatch),
    StmtRaise(&'a crate::StmtRaise),
    StmtTry(&'a crate::StmtTry),
    StmtAssert(&'a crate::StmtAssert),
    StmtImport(&'a crate::StmtImport),
    StmtImportFrom(&'a crate::StmtImportFrom),
    StmtCImport(&'a crate::StmtCImport),
    StmtCImportFrom(&'a crate::StmtCImportFrom),
    StmtCDecl(&'a crate::StmtCDecl),
    StmtCFunctionDef(&'a crate::StmtCFunctionDef),
    StmtCDefBlock(&'a crate::StmtCDefBlock),
    StmtCExtern(&'a crate::StmtCExtern),
    StmtCTypedef(&'a crate::StmtCTypedef),
    StmtCStruct(&'a crate::StmtCStruct),
    StmtCEnum(&'a crate::StmtCEnum),
    StmtCFused(&'a crate::StmtCFused),
    StmtCppClass(&'a crate::StmtCppClass),
    StmtCClassDef(&'a crate::StmtCClassDef),
    StmtCProperty(&'a crate::StmtCProperty),
    StmtCInclude(&'a crate::StmtCInclude),
    StmtCompileTimeDef(&'a crate::StmtCompileTimeDef),
    StmtCompileTimeIf(&'a crate::StmtCompileTimeIf),
    StmtCForFrom(&'a crate::StmtCForFrom),
    StmtCWithTemplate(&'a crate::StmtCWithTemplate),
    StmtCOpaque(&'a crate::StmtCOpaque),
    StmtGlobal(&'a crate::StmtGlobal),
    StmtNonlocal(&'a crate::StmtNonlocal),
    StmtExpr(&'a crate::StmtExpr),
    StmtPass(&'a crate::StmtPass),
    StmtBreak(&'a crate::StmtBreak),
    StmtContinue(&'a crate::StmtContinue),
    StmtIpyEscapeCommand(&'a crate::StmtIpyEscapeCommand),
    ExprBoolOp(&'a crate::ExprBoolOp),
    ExprNamed(&'a crate::ExprNamed),
    ExprBinOp(&'a crate::ExprBinOp),
    ExprUnaryOp(&'a crate::ExprUnaryOp),
    ExprLambda(&'a crate::ExprLambda),
    ExprIf(&'a crate::ExprIf),
    ExprDict(&'a crate::ExprDict),
    ExprSet(&'a crate::ExprSet),
    ExprListComp(&'a crate::ExprListComp),
    ExprSetComp(&'a crate::ExprSetComp),
    ExprDictComp(&'a crate::ExprDictComp),
    ExprGenerator(&'a crate::ExprGenerator),
    ExprAwait(&'a crate::ExprAwait),
    ExprYield(&'a crate::ExprYield),
    ExprYieldFrom(&'a crate::ExprYieldFrom),
    ExprCompare(&'a crate::ExprCompare),
    ExprCall(&'a crate::ExprCall),
    ExprFString(&'a crate::ExprFString),
    ExprTString(&'a crate::ExprTString),
    ExprStringLiteral(&'a crate::ExprStringLiteral),
    ExprBytesLiteral(&'a crate::ExprBytesLiteral),
    ExprNumberLiteral(&'a crate::ExprNumberLiteral),
    ExprBooleanLiteral(&'a crate::ExprBooleanLiteral),
    ExprNoneLiteral(&'a crate::ExprNoneLiteral),
    ExprEllipsisLiteral(&'a crate::ExprEllipsisLiteral),
    ExprAttribute(&'a crate::ExprAttribute),
    ExprSubscript(&'a crate::ExprSubscript),
    ExprStarred(&'a crate::ExprStarred),
    ExprName(&'a crate::ExprName),
    ExprList(&'a crate::ExprList),
    ExprTuple(&'a crate::ExprTuple),
    ExprSlice(&'a crate::ExprSlice),
    ExprIpyEscapeCommand(&'a crate::ExprIpyEscapeCommand),
    ExprCCast(&'a crate::ExprCCast),
    ExprCSizeof(&'a crate::ExprCSizeof),
    ExprCAddressOf(&'a crate::ExprCAddressOf),
    ExprCNew(&'a crate::ExprCNew),
    ExprCNull(&'a crate::ExprCNull),
    ExprCGil(&'a crate::ExprCGil),
    ExprCForFromBounds(&'a crate::ExprCForFromBounds),
    ExprCCharLiteral(&'a crate::ExprCCharLiteral),
    ExprCBackquote(&'a crate::ExprCBackquote),
    InterpolatedElement(&'a crate::InterpolatedElement),
    InterpolatedStringLiteralElement(&'a crate::InterpolatedStringLiteralElement),
    PatternMatchValue(&'a crate::PatternMatchValue),
    PatternMatchSingleton(&'a crate::PatternMatchSingleton),
    PatternMatchSequence(&'a crate::PatternMatchSequence),
    PatternMatchMapping(&'a crate::PatternMatchMapping),
    PatternMatchClass(&'a crate::PatternMatchClass),
    PatternMatchStar(&'a crate::PatternMatchStar),
    PatternMatchAs(&'a crate::PatternMatchAs),
    PatternMatchOr(&'a crate::PatternMatchOr),
    CTypeName(&'a crate::CTypeName),
    CTypeQualified(&'a crate::CTypeQualified),
    CTypeGrouped(&'a crate::CTypeGrouped),
    CTypeTuple(&'a crate::CTypeTuple),
    CTypeTemplated(&'a crate::CTypeTemplated),
    CTypeMemoryView(&'a crate::CTypeMemoryView),
    CTypeNested(&'a crate::CTypeNested),
    CDeclaratorName(&'a crate::CDeclaratorName),
    CDeclaratorOperator(&'a crate::CDeclaratorOperator),
    CDeclaratorPointer(&'a crate::CDeclaratorPointer),
    CDeclaratorQualified(&'a crate::CDeclaratorQualified),
    CDeclaratorReference(&'a crate::CDeclaratorReference),
    CDeclaratorArray(&'a crate::CDeclaratorArray),
    CDeclaratorFunction(&'a crate::CDeclaratorFunction),
    CDeclaratorGrouped(&'a crate::CDeclaratorGrouped),
    ExceptHandler(&'a crate::ExceptHandler),
    InterpolatedStringFormatSpec(&'a crate::InterpolatedStringFormatSpec),
    CTypeId(&'a crate::CTypeId),
    CTypeKeyword(&'a crate::CTypeKeyword),
    CParameter(&'a crate::CParameter),
    CParameterType(&'a crate::CParameterType),
    CExceptionSpec(&'a crate::CExceptionSpec),
    CEnumItem(&'a crate::CEnumItem),
    CTemplateParam(&'a crate::CTemplateParam),
    CClassOptions(&'a crate::CClassOptions),
    PatternArguments(&'a crate::PatternArguments),
    PatternKeyword(&'a crate::PatternKeyword),
    Comprehension(&'a crate::Comprehension),
    Arguments(&'a crate::Arguments),
    Parameters(&'a crate::Parameters),
    Parameter(&'a crate::Parameter),
    Keyword(&'a crate::Keyword),
    Alias(&'a crate::Alias),
    WithItem(&'a crate::WithItem),
    MatchCase(&'a crate::MatchCase),
    Decorator(&'a crate::Decorator),
    ElifElseClause(&'a crate::ElifElseClause),
    TypeParams(&'a crate::TypeParams),
    TypeParam(&'a crate::TypeParam),
    FString(&'a crate::FString),
    TString(&'a crate::TString),
    StringLiteral(&'a crate::StringLiteral),
    BytesLiteral(&'a crate::BytesLiteral),
    Identifier(&'a crate::Identifier),
}

impl<'a> From<&'a Mod> for AnyNodeRef<'a> {
    fn from(node: &'a Mod) -> AnyNodeRef<'a> {
        match node {
            Mod::Module(node) => AnyNodeRef::ModModule(node),
            Mod::Expression(node) => AnyNodeRef::ModExpression(node),
        }
    }
}

impl<'a> From<ModRef<'a>> for AnyNodeRef<'a> {
    fn from(node: ModRef<'a>) -> AnyNodeRef<'a> {
        match node {
            ModRef::Module(node) => AnyNodeRef::ModModule(node),
            ModRef::Expression(node) => AnyNodeRef::ModExpression(node),
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn as_mod_ref(self) -> Option<ModRef<'a>> {
        match self {
            Self::ModModule(node) => Some(ModRef::Module(node)),
            Self::ModExpression(node) => Some(ModRef::Expression(node)),

            _ => None,
        }
    }
}

impl<'a> From<&'a Stmt> for AnyNodeRef<'a> {
    fn from(node: &'a Stmt) -> AnyNodeRef<'a> {
        match node {
            Stmt::FunctionDef(node) => AnyNodeRef::StmtFunctionDef(node),
            Stmt::ClassDef(node) => AnyNodeRef::StmtClassDef(node),
            Stmt::Return(node) => AnyNodeRef::StmtReturn(node),
            Stmt::Delete(node) => AnyNodeRef::StmtDelete(node),
            Stmt::TypeAlias(node) => AnyNodeRef::StmtTypeAlias(node),
            Stmt::Assign(node) => AnyNodeRef::StmtAssign(node),
            Stmt::AugAssign(node) => AnyNodeRef::StmtAugAssign(node),
            Stmt::AnnAssign(node) => AnyNodeRef::StmtAnnAssign(node),
            Stmt::For(node) => AnyNodeRef::StmtFor(node),
            Stmt::While(node) => AnyNodeRef::StmtWhile(node),
            Stmt::If(node) => AnyNodeRef::StmtIf(node),
            Stmt::With(node) => AnyNodeRef::StmtWith(node),
            Stmt::Match(node) => AnyNodeRef::StmtMatch(node),
            Stmt::Raise(node) => AnyNodeRef::StmtRaise(node),
            Stmt::Try(node) => AnyNodeRef::StmtTry(node),
            Stmt::Assert(node) => AnyNodeRef::StmtAssert(node),
            Stmt::Import(node) => AnyNodeRef::StmtImport(node),
            Stmt::ImportFrom(node) => AnyNodeRef::StmtImportFrom(node),
            Stmt::CImport(node) => AnyNodeRef::StmtCImport(node),
            Stmt::CImportFrom(node) => AnyNodeRef::StmtCImportFrom(node),
            Stmt::CDecl(node) => AnyNodeRef::StmtCDecl(node),
            Stmt::CFunctionDef(node) => AnyNodeRef::StmtCFunctionDef(node),
            Stmt::CDefBlock(node) => AnyNodeRef::StmtCDefBlock(node),
            Stmt::CExtern(node) => AnyNodeRef::StmtCExtern(node),
            Stmt::CTypedef(node) => AnyNodeRef::StmtCTypedef(node),
            Stmt::CStruct(node) => AnyNodeRef::StmtCStruct(node),
            Stmt::CEnum(node) => AnyNodeRef::StmtCEnum(node),
            Stmt::CFused(node) => AnyNodeRef::StmtCFused(node),
            Stmt::CppClass(node) => AnyNodeRef::StmtCppClass(node),
            Stmt::CClassDef(node) => AnyNodeRef::StmtCClassDef(node),
            Stmt::CProperty(node) => AnyNodeRef::StmtCProperty(node),
            Stmt::CInclude(node) => AnyNodeRef::StmtCInclude(node),
            Stmt::CompileTimeDef(node) => AnyNodeRef::StmtCompileTimeDef(node),
            Stmt::CompileTimeIf(node) => AnyNodeRef::StmtCompileTimeIf(node),
            Stmt::CForFrom(node) => AnyNodeRef::StmtCForFrom(node),
            Stmt::CWithTemplate(node) => AnyNodeRef::StmtCWithTemplate(node),
            Stmt::COpaque(node) => AnyNodeRef::StmtCOpaque(node),
            Stmt::Global(node) => AnyNodeRef::StmtGlobal(node),
            Stmt::Nonlocal(node) => AnyNodeRef::StmtNonlocal(node),
            Stmt::Expr(node) => AnyNodeRef::StmtExpr(node),
            Stmt::Pass(node) => AnyNodeRef::StmtPass(node),
            Stmt::Break(node) => AnyNodeRef::StmtBreak(node),
            Stmt::Continue(node) => AnyNodeRef::StmtContinue(node),
            Stmt::IpyEscapeCommand(node) => AnyNodeRef::StmtIpyEscapeCommand(node),
        }
    }
}

impl<'a> From<StmtRef<'a>> for AnyNodeRef<'a> {
    fn from(node: StmtRef<'a>) -> AnyNodeRef<'a> {
        match node {
            StmtRef::FunctionDef(node) => AnyNodeRef::StmtFunctionDef(node),
            StmtRef::ClassDef(node) => AnyNodeRef::StmtClassDef(node),
            StmtRef::Return(node) => AnyNodeRef::StmtReturn(node),
            StmtRef::Delete(node) => AnyNodeRef::StmtDelete(node),
            StmtRef::TypeAlias(node) => AnyNodeRef::StmtTypeAlias(node),
            StmtRef::Assign(node) => AnyNodeRef::StmtAssign(node),
            StmtRef::AugAssign(node) => AnyNodeRef::StmtAugAssign(node),
            StmtRef::AnnAssign(node) => AnyNodeRef::StmtAnnAssign(node),
            StmtRef::For(node) => AnyNodeRef::StmtFor(node),
            StmtRef::While(node) => AnyNodeRef::StmtWhile(node),
            StmtRef::If(node) => AnyNodeRef::StmtIf(node),
            StmtRef::With(node) => AnyNodeRef::StmtWith(node),
            StmtRef::Match(node) => AnyNodeRef::StmtMatch(node),
            StmtRef::Raise(node) => AnyNodeRef::StmtRaise(node),
            StmtRef::Try(node) => AnyNodeRef::StmtTry(node),
            StmtRef::Assert(node) => AnyNodeRef::StmtAssert(node),
            StmtRef::Import(node) => AnyNodeRef::StmtImport(node),
            StmtRef::ImportFrom(node) => AnyNodeRef::StmtImportFrom(node),
            StmtRef::CImport(node) => AnyNodeRef::StmtCImport(node),
            StmtRef::CImportFrom(node) => AnyNodeRef::StmtCImportFrom(node),
            StmtRef::CDecl(node) => AnyNodeRef::StmtCDecl(node),
            StmtRef::CFunctionDef(node) => AnyNodeRef::StmtCFunctionDef(node),
            StmtRef::CDefBlock(node) => AnyNodeRef::StmtCDefBlock(node),
            StmtRef::CExtern(node) => AnyNodeRef::StmtCExtern(node),
            StmtRef::CTypedef(node) => AnyNodeRef::StmtCTypedef(node),
            StmtRef::CStruct(node) => AnyNodeRef::StmtCStruct(node),
            StmtRef::CEnum(node) => AnyNodeRef::StmtCEnum(node),
            StmtRef::CFused(node) => AnyNodeRef::StmtCFused(node),
            StmtRef::CppClass(node) => AnyNodeRef::StmtCppClass(node),
            StmtRef::CClassDef(node) => AnyNodeRef::StmtCClassDef(node),
            StmtRef::CProperty(node) => AnyNodeRef::StmtCProperty(node),
            StmtRef::CInclude(node) => AnyNodeRef::StmtCInclude(node),
            StmtRef::CompileTimeDef(node) => AnyNodeRef::StmtCompileTimeDef(node),
            StmtRef::CompileTimeIf(node) => AnyNodeRef::StmtCompileTimeIf(node),
            StmtRef::CForFrom(node) => AnyNodeRef::StmtCForFrom(node),
            StmtRef::CWithTemplate(node) => AnyNodeRef::StmtCWithTemplate(node),
            StmtRef::COpaque(node) => AnyNodeRef::StmtCOpaque(node),
            StmtRef::Global(node) => AnyNodeRef::StmtGlobal(node),
            StmtRef::Nonlocal(node) => AnyNodeRef::StmtNonlocal(node),
            StmtRef::Expr(node) => AnyNodeRef::StmtExpr(node),
            StmtRef::Pass(node) => AnyNodeRef::StmtPass(node),
            StmtRef::Break(node) => AnyNodeRef::StmtBreak(node),
            StmtRef::Continue(node) => AnyNodeRef::StmtContinue(node),
            StmtRef::IpyEscapeCommand(node) => AnyNodeRef::StmtIpyEscapeCommand(node),
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn as_stmt_ref(self) -> Option<StmtRef<'a>> {
        match self {
            Self::StmtFunctionDef(node) => Some(StmtRef::FunctionDef(node)),
            Self::StmtClassDef(node) => Some(StmtRef::ClassDef(node)),
            Self::StmtReturn(node) => Some(StmtRef::Return(node)),
            Self::StmtDelete(node) => Some(StmtRef::Delete(node)),
            Self::StmtTypeAlias(node) => Some(StmtRef::TypeAlias(node)),
            Self::StmtAssign(node) => Some(StmtRef::Assign(node)),
            Self::StmtAugAssign(node) => Some(StmtRef::AugAssign(node)),
            Self::StmtAnnAssign(node) => Some(StmtRef::AnnAssign(node)),
            Self::StmtFor(node) => Some(StmtRef::For(node)),
            Self::StmtWhile(node) => Some(StmtRef::While(node)),
            Self::StmtIf(node) => Some(StmtRef::If(node)),
            Self::StmtWith(node) => Some(StmtRef::With(node)),
            Self::StmtMatch(node) => Some(StmtRef::Match(node)),
            Self::StmtRaise(node) => Some(StmtRef::Raise(node)),
            Self::StmtTry(node) => Some(StmtRef::Try(node)),
            Self::StmtAssert(node) => Some(StmtRef::Assert(node)),
            Self::StmtImport(node) => Some(StmtRef::Import(node)),
            Self::StmtImportFrom(node) => Some(StmtRef::ImportFrom(node)),
            Self::StmtCImport(node) => Some(StmtRef::CImport(node)),
            Self::StmtCImportFrom(node) => Some(StmtRef::CImportFrom(node)),
            Self::StmtCDecl(node) => Some(StmtRef::CDecl(node)),
            Self::StmtCFunctionDef(node) => Some(StmtRef::CFunctionDef(node)),
            Self::StmtCDefBlock(node) => Some(StmtRef::CDefBlock(node)),
            Self::StmtCExtern(node) => Some(StmtRef::CExtern(node)),
            Self::StmtCTypedef(node) => Some(StmtRef::CTypedef(node)),
            Self::StmtCStruct(node) => Some(StmtRef::CStruct(node)),
            Self::StmtCEnum(node) => Some(StmtRef::CEnum(node)),
            Self::StmtCFused(node) => Some(StmtRef::CFused(node)),
            Self::StmtCppClass(node) => Some(StmtRef::CppClass(node)),
            Self::StmtCClassDef(node) => Some(StmtRef::CClassDef(node)),
            Self::StmtCProperty(node) => Some(StmtRef::CProperty(node)),
            Self::StmtCInclude(node) => Some(StmtRef::CInclude(node)),
            Self::StmtCompileTimeDef(node) => Some(StmtRef::CompileTimeDef(node)),
            Self::StmtCompileTimeIf(node) => Some(StmtRef::CompileTimeIf(node)),
            Self::StmtCForFrom(node) => Some(StmtRef::CForFrom(node)),
            Self::StmtCWithTemplate(node) => Some(StmtRef::CWithTemplate(node)),
            Self::StmtCOpaque(node) => Some(StmtRef::COpaque(node)),
            Self::StmtGlobal(node) => Some(StmtRef::Global(node)),
            Self::StmtNonlocal(node) => Some(StmtRef::Nonlocal(node)),
            Self::StmtExpr(node) => Some(StmtRef::Expr(node)),
            Self::StmtPass(node) => Some(StmtRef::Pass(node)),
            Self::StmtBreak(node) => Some(StmtRef::Break(node)),
            Self::StmtContinue(node) => Some(StmtRef::Continue(node)),
            Self::StmtIpyEscapeCommand(node) => Some(StmtRef::IpyEscapeCommand(node)),

            _ => None,
        }
    }
}

impl<'a> From<&'a Expr> for AnyNodeRef<'a> {
    fn from(node: &'a Expr) -> AnyNodeRef<'a> {
        match node {
            Expr::BoolOp(node) => AnyNodeRef::ExprBoolOp(node),
            Expr::Named(node) => AnyNodeRef::ExprNamed(node),
            Expr::BinOp(node) => AnyNodeRef::ExprBinOp(node),
            Expr::UnaryOp(node) => AnyNodeRef::ExprUnaryOp(node),
            Expr::Lambda(node) => AnyNodeRef::ExprLambda(node),
            Expr::If(node) => AnyNodeRef::ExprIf(node),
            Expr::Dict(node) => AnyNodeRef::ExprDict(node),
            Expr::Set(node) => AnyNodeRef::ExprSet(node),
            Expr::ListComp(node) => AnyNodeRef::ExprListComp(node),
            Expr::SetComp(node) => AnyNodeRef::ExprSetComp(node),
            Expr::DictComp(node) => AnyNodeRef::ExprDictComp(node),
            Expr::Generator(node) => AnyNodeRef::ExprGenerator(node),
            Expr::Await(node) => AnyNodeRef::ExprAwait(node),
            Expr::Yield(node) => AnyNodeRef::ExprYield(node),
            Expr::YieldFrom(node) => AnyNodeRef::ExprYieldFrom(node),
            Expr::Compare(node) => AnyNodeRef::ExprCompare(node),
            Expr::Call(node) => AnyNodeRef::ExprCall(node),
            Expr::FString(node) => AnyNodeRef::ExprFString(node),
            Expr::TString(node) => AnyNodeRef::ExprTString(node),
            Expr::StringLiteral(node) => AnyNodeRef::ExprStringLiteral(node),
            Expr::BytesLiteral(node) => AnyNodeRef::ExprBytesLiteral(node),
            Expr::NumberLiteral(node) => AnyNodeRef::ExprNumberLiteral(node),
            Expr::BooleanLiteral(node) => AnyNodeRef::ExprBooleanLiteral(node),
            Expr::NoneLiteral(node) => AnyNodeRef::ExprNoneLiteral(node),
            Expr::EllipsisLiteral(node) => AnyNodeRef::ExprEllipsisLiteral(node),
            Expr::Attribute(node) => AnyNodeRef::ExprAttribute(node),
            Expr::Subscript(node) => AnyNodeRef::ExprSubscript(node),
            Expr::Starred(node) => AnyNodeRef::ExprStarred(node),
            Expr::Name(node) => AnyNodeRef::ExprName(node),
            Expr::List(node) => AnyNodeRef::ExprList(node),
            Expr::Tuple(node) => AnyNodeRef::ExprTuple(node),
            Expr::Slice(node) => AnyNodeRef::ExprSlice(node),
            Expr::IpyEscapeCommand(node) => AnyNodeRef::ExprIpyEscapeCommand(node),
            Expr::CCast(node) => AnyNodeRef::ExprCCast(node),
            Expr::CSizeof(node) => AnyNodeRef::ExprCSizeof(node),
            Expr::CAddressOf(node) => AnyNodeRef::ExprCAddressOf(node),
            Expr::CNew(node) => AnyNodeRef::ExprCNew(node),
            Expr::CNull(node) => AnyNodeRef::ExprCNull(node),
            Expr::CGil(node) => AnyNodeRef::ExprCGil(node),
            Expr::CForFromBounds(node) => AnyNodeRef::ExprCForFromBounds(node),
            Expr::CCharLiteral(node) => AnyNodeRef::ExprCCharLiteral(node),
            Expr::CBackquote(node) => AnyNodeRef::ExprCBackquote(node),
        }
    }
}

impl<'a> From<ExprRef<'a>> for AnyNodeRef<'a> {
    fn from(node: ExprRef<'a>) -> AnyNodeRef<'a> {
        match node {
            ExprRef::BoolOp(node) => AnyNodeRef::ExprBoolOp(node),
            ExprRef::Named(node) => AnyNodeRef::ExprNamed(node),
            ExprRef::BinOp(node) => AnyNodeRef::ExprBinOp(node),
            ExprRef::UnaryOp(node) => AnyNodeRef::ExprUnaryOp(node),
            ExprRef::Lambda(node) => AnyNodeRef::ExprLambda(node),
            ExprRef::If(node) => AnyNodeRef::ExprIf(node),
            ExprRef::Dict(node) => AnyNodeRef::ExprDict(node),
            ExprRef::Set(node) => AnyNodeRef::ExprSet(node),
            ExprRef::ListComp(node) => AnyNodeRef::ExprListComp(node),
            ExprRef::SetComp(node) => AnyNodeRef::ExprSetComp(node),
            ExprRef::DictComp(node) => AnyNodeRef::ExprDictComp(node),
            ExprRef::Generator(node) => AnyNodeRef::ExprGenerator(node),
            ExprRef::Await(node) => AnyNodeRef::ExprAwait(node),
            ExprRef::Yield(node) => AnyNodeRef::ExprYield(node),
            ExprRef::YieldFrom(node) => AnyNodeRef::ExprYieldFrom(node),
            ExprRef::Compare(node) => AnyNodeRef::ExprCompare(node),
            ExprRef::Call(node) => AnyNodeRef::ExprCall(node),
            ExprRef::FString(node) => AnyNodeRef::ExprFString(node),
            ExprRef::TString(node) => AnyNodeRef::ExprTString(node),
            ExprRef::StringLiteral(node) => AnyNodeRef::ExprStringLiteral(node),
            ExprRef::BytesLiteral(node) => AnyNodeRef::ExprBytesLiteral(node),
            ExprRef::NumberLiteral(node) => AnyNodeRef::ExprNumberLiteral(node),
            ExprRef::BooleanLiteral(node) => AnyNodeRef::ExprBooleanLiteral(node),
            ExprRef::NoneLiteral(node) => AnyNodeRef::ExprNoneLiteral(node),
            ExprRef::EllipsisLiteral(node) => AnyNodeRef::ExprEllipsisLiteral(node),
            ExprRef::Attribute(node) => AnyNodeRef::ExprAttribute(node),
            ExprRef::Subscript(node) => AnyNodeRef::ExprSubscript(node),
            ExprRef::Starred(node) => AnyNodeRef::ExprStarred(node),
            ExprRef::Name(node) => AnyNodeRef::ExprName(node),
            ExprRef::List(node) => AnyNodeRef::ExprList(node),
            ExprRef::Tuple(node) => AnyNodeRef::ExprTuple(node),
            ExprRef::Slice(node) => AnyNodeRef::ExprSlice(node),
            ExprRef::IpyEscapeCommand(node) => AnyNodeRef::ExprIpyEscapeCommand(node),
            ExprRef::CCast(node) => AnyNodeRef::ExprCCast(node),
            ExprRef::CSizeof(node) => AnyNodeRef::ExprCSizeof(node),
            ExprRef::CAddressOf(node) => AnyNodeRef::ExprCAddressOf(node),
            ExprRef::CNew(node) => AnyNodeRef::ExprCNew(node),
            ExprRef::CNull(node) => AnyNodeRef::ExprCNull(node),
            ExprRef::CGil(node) => AnyNodeRef::ExprCGil(node),
            ExprRef::CForFromBounds(node) => AnyNodeRef::ExprCForFromBounds(node),
            ExprRef::CCharLiteral(node) => AnyNodeRef::ExprCCharLiteral(node),
            ExprRef::CBackquote(node) => AnyNodeRef::ExprCBackquote(node),
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn as_expr_ref(self) -> Option<ExprRef<'a>> {
        match self {
            Self::ExprBoolOp(node) => Some(ExprRef::BoolOp(node)),
            Self::ExprNamed(node) => Some(ExprRef::Named(node)),
            Self::ExprBinOp(node) => Some(ExprRef::BinOp(node)),
            Self::ExprUnaryOp(node) => Some(ExprRef::UnaryOp(node)),
            Self::ExprLambda(node) => Some(ExprRef::Lambda(node)),
            Self::ExprIf(node) => Some(ExprRef::If(node)),
            Self::ExprDict(node) => Some(ExprRef::Dict(node)),
            Self::ExprSet(node) => Some(ExprRef::Set(node)),
            Self::ExprListComp(node) => Some(ExprRef::ListComp(node)),
            Self::ExprSetComp(node) => Some(ExprRef::SetComp(node)),
            Self::ExprDictComp(node) => Some(ExprRef::DictComp(node)),
            Self::ExprGenerator(node) => Some(ExprRef::Generator(node)),
            Self::ExprAwait(node) => Some(ExprRef::Await(node)),
            Self::ExprYield(node) => Some(ExprRef::Yield(node)),
            Self::ExprYieldFrom(node) => Some(ExprRef::YieldFrom(node)),
            Self::ExprCompare(node) => Some(ExprRef::Compare(node)),
            Self::ExprCall(node) => Some(ExprRef::Call(node)),
            Self::ExprFString(node) => Some(ExprRef::FString(node)),
            Self::ExprTString(node) => Some(ExprRef::TString(node)),
            Self::ExprStringLiteral(node) => Some(ExprRef::StringLiteral(node)),
            Self::ExprBytesLiteral(node) => Some(ExprRef::BytesLiteral(node)),
            Self::ExprNumberLiteral(node) => Some(ExprRef::NumberLiteral(node)),
            Self::ExprBooleanLiteral(node) => Some(ExprRef::BooleanLiteral(node)),
            Self::ExprNoneLiteral(node) => Some(ExprRef::NoneLiteral(node)),
            Self::ExprEllipsisLiteral(node) => Some(ExprRef::EllipsisLiteral(node)),
            Self::ExprAttribute(node) => Some(ExprRef::Attribute(node)),
            Self::ExprSubscript(node) => Some(ExprRef::Subscript(node)),
            Self::ExprStarred(node) => Some(ExprRef::Starred(node)),
            Self::ExprName(node) => Some(ExprRef::Name(node)),
            Self::ExprList(node) => Some(ExprRef::List(node)),
            Self::ExprTuple(node) => Some(ExprRef::Tuple(node)),
            Self::ExprSlice(node) => Some(ExprRef::Slice(node)),
            Self::ExprIpyEscapeCommand(node) => Some(ExprRef::IpyEscapeCommand(node)),
            Self::ExprCCast(node) => Some(ExprRef::CCast(node)),
            Self::ExprCSizeof(node) => Some(ExprRef::CSizeof(node)),
            Self::ExprCAddressOf(node) => Some(ExprRef::CAddressOf(node)),
            Self::ExprCNew(node) => Some(ExprRef::CNew(node)),
            Self::ExprCNull(node) => Some(ExprRef::CNull(node)),
            Self::ExprCGil(node) => Some(ExprRef::CGil(node)),
            Self::ExprCForFromBounds(node) => Some(ExprRef::CForFromBounds(node)),
            Self::ExprCCharLiteral(node) => Some(ExprRef::CCharLiteral(node)),
            Self::ExprCBackquote(node) => Some(ExprRef::CBackquote(node)),

            _ => None,
        }
    }
}

impl<'a> From<&'a InterpolatedStringElement> for AnyNodeRef<'a> {
    fn from(node: &'a InterpolatedStringElement) -> AnyNodeRef<'a> {
        match node {
            InterpolatedStringElement::Interpolation(node) => AnyNodeRef::InterpolatedElement(node),
            InterpolatedStringElement::Literal(node) => {
                AnyNodeRef::InterpolatedStringLiteralElement(node)
            }
        }
    }
}

impl<'a> From<InterpolatedStringElementRef<'a>> for AnyNodeRef<'a> {
    fn from(node: InterpolatedStringElementRef<'a>) -> AnyNodeRef<'a> {
        match node {
            InterpolatedStringElementRef::Interpolation(node) => {
                AnyNodeRef::InterpolatedElement(node)
            }
            InterpolatedStringElementRef::Literal(node) => {
                AnyNodeRef::InterpolatedStringLiteralElement(node)
            }
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn as_interpolated_string_element_ref(self) -> Option<InterpolatedStringElementRef<'a>> {
        match self {
            Self::InterpolatedElement(node) => {
                Some(InterpolatedStringElementRef::Interpolation(node))
            }
            Self::InterpolatedStringLiteralElement(node) => {
                Some(InterpolatedStringElementRef::Literal(node))
            }

            _ => None,
        }
    }
}

impl<'a> From<&'a Pattern> for AnyNodeRef<'a> {
    fn from(node: &'a Pattern) -> AnyNodeRef<'a> {
        match node {
            Pattern::MatchValue(node) => AnyNodeRef::PatternMatchValue(node),
            Pattern::MatchSingleton(node) => AnyNodeRef::PatternMatchSingleton(node),
            Pattern::MatchSequence(node) => AnyNodeRef::PatternMatchSequence(node),
            Pattern::MatchMapping(node) => AnyNodeRef::PatternMatchMapping(node),
            Pattern::MatchClass(node) => AnyNodeRef::PatternMatchClass(node),
            Pattern::MatchStar(node) => AnyNodeRef::PatternMatchStar(node),
            Pattern::MatchAs(node) => AnyNodeRef::PatternMatchAs(node),
            Pattern::MatchOr(node) => AnyNodeRef::PatternMatchOr(node),
        }
    }
}

impl<'a> From<PatternRef<'a>> for AnyNodeRef<'a> {
    fn from(node: PatternRef<'a>) -> AnyNodeRef<'a> {
        match node {
            PatternRef::MatchValue(node) => AnyNodeRef::PatternMatchValue(node),
            PatternRef::MatchSingleton(node) => AnyNodeRef::PatternMatchSingleton(node),
            PatternRef::MatchSequence(node) => AnyNodeRef::PatternMatchSequence(node),
            PatternRef::MatchMapping(node) => AnyNodeRef::PatternMatchMapping(node),
            PatternRef::MatchClass(node) => AnyNodeRef::PatternMatchClass(node),
            PatternRef::MatchStar(node) => AnyNodeRef::PatternMatchStar(node),
            PatternRef::MatchAs(node) => AnyNodeRef::PatternMatchAs(node),
            PatternRef::MatchOr(node) => AnyNodeRef::PatternMatchOr(node),
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn as_pattern_ref(self) -> Option<PatternRef<'a>> {
        match self {
            Self::PatternMatchValue(node) => Some(PatternRef::MatchValue(node)),
            Self::PatternMatchSingleton(node) => Some(PatternRef::MatchSingleton(node)),
            Self::PatternMatchSequence(node) => Some(PatternRef::MatchSequence(node)),
            Self::PatternMatchMapping(node) => Some(PatternRef::MatchMapping(node)),
            Self::PatternMatchClass(node) => Some(PatternRef::MatchClass(node)),
            Self::PatternMatchStar(node) => Some(PatternRef::MatchStar(node)),
            Self::PatternMatchAs(node) => Some(PatternRef::MatchAs(node)),
            Self::PatternMatchOr(node) => Some(PatternRef::MatchOr(node)),

            _ => None,
        }
    }
}

impl<'a> From<&'a CType> for AnyNodeRef<'a> {
    fn from(node: &'a CType) -> AnyNodeRef<'a> {
        match node {
            CType::Name(node) => AnyNodeRef::CTypeName(node),
            CType::Qualified(node) => AnyNodeRef::CTypeQualified(node),
            CType::Grouped(node) => AnyNodeRef::CTypeGrouped(node),
            CType::Tuple(node) => AnyNodeRef::CTypeTuple(node),
            CType::Templated(node) => AnyNodeRef::CTypeTemplated(node),
            CType::MemoryView(node) => AnyNodeRef::CTypeMemoryView(node),
            CType::Nested(node) => AnyNodeRef::CTypeNested(node),
        }
    }
}

impl<'a> From<CTypeRef<'a>> for AnyNodeRef<'a> {
    fn from(node: CTypeRef<'a>) -> AnyNodeRef<'a> {
        match node {
            CTypeRef::Name(node) => AnyNodeRef::CTypeName(node),
            CTypeRef::Qualified(node) => AnyNodeRef::CTypeQualified(node),
            CTypeRef::Grouped(node) => AnyNodeRef::CTypeGrouped(node),
            CTypeRef::Tuple(node) => AnyNodeRef::CTypeTuple(node),
            CTypeRef::Templated(node) => AnyNodeRef::CTypeTemplated(node),
            CTypeRef::MemoryView(node) => AnyNodeRef::CTypeMemoryView(node),
            CTypeRef::Nested(node) => AnyNodeRef::CTypeNested(node),
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn as_c_type_ref(self) -> Option<CTypeRef<'a>> {
        match self {
            Self::CTypeName(node) => Some(CTypeRef::Name(node)),
            Self::CTypeQualified(node) => Some(CTypeRef::Qualified(node)),
            Self::CTypeGrouped(node) => Some(CTypeRef::Grouped(node)),
            Self::CTypeTuple(node) => Some(CTypeRef::Tuple(node)),
            Self::CTypeTemplated(node) => Some(CTypeRef::Templated(node)),
            Self::CTypeMemoryView(node) => Some(CTypeRef::MemoryView(node)),
            Self::CTypeNested(node) => Some(CTypeRef::Nested(node)),

            _ => None,
        }
    }
}

impl<'a> From<&'a CDeclarator> for AnyNodeRef<'a> {
    fn from(node: &'a CDeclarator) -> AnyNodeRef<'a> {
        match node {
            CDeclarator::Name(node) => AnyNodeRef::CDeclaratorName(node),
            CDeclarator::Operator(node) => AnyNodeRef::CDeclaratorOperator(node),
            CDeclarator::Pointer(node) => AnyNodeRef::CDeclaratorPointer(node),
            CDeclarator::Qualified(node) => AnyNodeRef::CDeclaratorQualified(node),
            CDeclarator::Reference(node) => AnyNodeRef::CDeclaratorReference(node),
            CDeclarator::Array(node) => AnyNodeRef::CDeclaratorArray(node),
            CDeclarator::Function(node) => AnyNodeRef::CDeclaratorFunction(node),
            CDeclarator::Grouped(node) => AnyNodeRef::CDeclaratorGrouped(node),
        }
    }
}

impl<'a> From<CDeclaratorRef<'a>> for AnyNodeRef<'a> {
    fn from(node: CDeclaratorRef<'a>) -> AnyNodeRef<'a> {
        match node {
            CDeclaratorRef::Name(node) => AnyNodeRef::CDeclaratorName(node),
            CDeclaratorRef::Operator(node) => AnyNodeRef::CDeclaratorOperator(node),
            CDeclaratorRef::Pointer(node) => AnyNodeRef::CDeclaratorPointer(node),
            CDeclaratorRef::Qualified(node) => AnyNodeRef::CDeclaratorQualified(node),
            CDeclaratorRef::Reference(node) => AnyNodeRef::CDeclaratorReference(node),
            CDeclaratorRef::Array(node) => AnyNodeRef::CDeclaratorArray(node),
            CDeclaratorRef::Function(node) => AnyNodeRef::CDeclaratorFunction(node),
            CDeclaratorRef::Grouped(node) => AnyNodeRef::CDeclaratorGrouped(node),
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn as_c_declarator_ref(self) -> Option<CDeclaratorRef<'a>> {
        match self {
            Self::CDeclaratorName(node) => Some(CDeclaratorRef::Name(node)),
            Self::CDeclaratorOperator(node) => Some(CDeclaratorRef::Operator(node)),
            Self::CDeclaratorPointer(node) => Some(CDeclaratorRef::Pointer(node)),
            Self::CDeclaratorQualified(node) => Some(CDeclaratorRef::Qualified(node)),
            Self::CDeclaratorReference(node) => Some(CDeclaratorRef::Reference(node)),
            Self::CDeclaratorArray(node) => Some(CDeclaratorRef::Array(node)),
            Self::CDeclaratorFunction(node) => Some(CDeclaratorRef::Function(node)),
            Self::CDeclaratorGrouped(node) => Some(CDeclaratorRef::Grouped(node)),

            _ => None,
        }
    }
}

impl<'a> From<&'a crate::ModModule> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ModModule) -> AnyNodeRef<'a> {
        AnyNodeRef::ModModule(node)
    }
}

impl<'a> From<&'a crate::ModExpression> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ModExpression) -> AnyNodeRef<'a> {
        AnyNodeRef::ModExpression(node)
    }
}

impl<'a> From<&'a crate::StmtFunctionDef> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtFunctionDef) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtFunctionDef(node)
    }
}

impl<'a> From<&'a crate::StmtClassDef> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtClassDef) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtClassDef(node)
    }
}

impl<'a> From<&'a crate::StmtReturn> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtReturn) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtReturn(node)
    }
}

impl<'a> From<&'a crate::StmtDelete> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtDelete) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtDelete(node)
    }
}

impl<'a> From<&'a crate::StmtTypeAlias> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtTypeAlias) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtTypeAlias(node)
    }
}

impl<'a> From<&'a crate::StmtAssign> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtAssign) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtAssign(node)
    }
}

impl<'a> From<&'a crate::StmtAugAssign> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtAugAssign) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtAugAssign(node)
    }
}

impl<'a> From<&'a crate::StmtAnnAssign> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtAnnAssign) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtAnnAssign(node)
    }
}

impl<'a> From<&'a crate::StmtFor> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtFor) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtFor(node)
    }
}

impl<'a> From<&'a crate::StmtWhile> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtWhile) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtWhile(node)
    }
}

impl<'a> From<&'a crate::StmtIf> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtIf) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtIf(node)
    }
}

impl<'a> From<&'a crate::StmtWith> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtWith) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtWith(node)
    }
}

impl<'a> From<&'a crate::StmtMatch> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtMatch) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtMatch(node)
    }
}

impl<'a> From<&'a crate::StmtRaise> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtRaise) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtRaise(node)
    }
}

impl<'a> From<&'a crate::StmtTry> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtTry) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtTry(node)
    }
}

impl<'a> From<&'a crate::StmtAssert> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtAssert) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtAssert(node)
    }
}

impl<'a> From<&'a crate::StmtImport> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtImport) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtImport(node)
    }
}

impl<'a> From<&'a crate::StmtImportFrom> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtImportFrom) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtImportFrom(node)
    }
}

impl<'a> From<&'a crate::StmtCImport> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCImport) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCImport(node)
    }
}

impl<'a> From<&'a crate::StmtCImportFrom> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCImportFrom) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCImportFrom(node)
    }
}

impl<'a> From<&'a crate::StmtCDecl> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCDecl) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCDecl(node)
    }
}

impl<'a> From<&'a crate::StmtCFunctionDef> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCFunctionDef) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCFunctionDef(node)
    }
}

impl<'a> From<&'a crate::StmtCDefBlock> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCDefBlock) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCDefBlock(node)
    }
}

impl<'a> From<&'a crate::StmtCExtern> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCExtern) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCExtern(node)
    }
}

impl<'a> From<&'a crate::StmtCTypedef> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCTypedef) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCTypedef(node)
    }
}

impl<'a> From<&'a crate::StmtCStruct> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCStruct) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCStruct(node)
    }
}

impl<'a> From<&'a crate::StmtCEnum> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCEnum) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCEnum(node)
    }
}

impl<'a> From<&'a crate::StmtCFused> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCFused) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCFused(node)
    }
}

impl<'a> From<&'a crate::StmtCppClass> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCppClass) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCppClass(node)
    }
}

impl<'a> From<&'a crate::StmtCClassDef> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCClassDef) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCClassDef(node)
    }
}

impl<'a> From<&'a crate::StmtCProperty> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCProperty) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCProperty(node)
    }
}

impl<'a> From<&'a crate::StmtCInclude> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCInclude) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCInclude(node)
    }
}

impl<'a> From<&'a crate::StmtCompileTimeDef> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCompileTimeDef) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCompileTimeDef(node)
    }
}

impl<'a> From<&'a crate::StmtCompileTimeIf> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCompileTimeIf) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCompileTimeIf(node)
    }
}

impl<'a> From<&'a crate::StmtCForFrom> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCForFrom) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCForFrom(node)
    }
}

impl<'a> From<&'a crate::StmtCWithTemplate> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCWithTemplate) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCWithTemplate(node)
    }
}

impl<'a> From<&'a crate::StmtCOpaque> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtCOpaque) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtCOpaque(node)
    }
}

impl<'a> From<&'a crate::StmtGlobal> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtGlobal) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtGlobal(node)
    }
}

impl<'a> From<&'a crate::StmtNonlocal> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtNonlocal) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtNonlocal(node)
    }
}

impl<'a> From<&'a crate::StmtExpr> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtExpr) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtExpr(node)
    }
}

impl<'a> From<&'a crate::StmtPass> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtPass) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtPass(node)
    }
}

impl<'a> From<&'a crate::StmtBreak> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtBreak) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtBreak(node)
    }
}

impl<'a> From<&'a crate::StmtContinue> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtContinue) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtContinue(node)
    }
}

impl<'a> From<&'a crate::StmtIpyEscapeCommand> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StmtIpyEscapeCommand) -> AnyNodeRef<'a> {
        AnyNodeRef::StmtIpyEscapeCommand(node)
    }
}

impl<'a> From<&'a crate::ExprBoolOp> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprBoolOp) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprBoolOp(node)
    }
}

impl<'a> From<&'a crate::ExprNamed> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprNamed) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprNamed(node)
    }
}

impl<'a> From<&'a crate::ExprBinOp> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprBinOp) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprBinOp(node)
    }
}

impl<'a> From<&'a crate::ExprUnaryOp> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprUnaryOp) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprUnaryOp(node)
    }
}

impl<'a> From<&'a crate::ExprLambda> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprLambda) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprLambda(node)
    }
}

impl<'a> From<&'a crate::ExprIf> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprIf) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprIf(node)
    }
}

impl<'a> From<&'a crate::ExprDict> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprDict) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprDict(node)
    }
}

impl<'a> From<&'a crate::ExprSet> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprSet) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprSet(node)
    }
}

impl<'a> From<&'a crate::ExprListComp> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprListComp) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprListComp(node)
    }
}

impl<'a> From<&'a crate::ExprSetComp> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprSetComp) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprSetComp(node)
    }
}

impl<'a> From<&'a crate::ExprDictComp> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprDictComp) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprDictComp(node)
    }
}

impl<'a> From<&'a crate::ExprGenerator> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprGenerator) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprGenerator(node)
    }
}

impl<'a> From<&'a crate::ExprAwait> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprAwait) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprAwait(node)
    }
}

impl<'a> From<&'a crate::ExprYield> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprYield) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprYield(node)
    }
}

impl<'a> From<&'a crate::ExprYieldFrom> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprYieldFrom) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprYieldFrom(node)
    }
}

impl<'a> From<&'a crate::ExprCompare> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCompare) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCompare(node)
    }
}

impl<'a> From<&'a crate::ExprCall> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCall) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCall(node)
    }
}

impl<'a> From<&'a crate::ExprFString> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprFString) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprFString(node)
    }
}

impl<'a> From<&'a crate::ExprTString> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprTString) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprTString(node)
    }
}

impl<'a> From<&'a crate::ExprStringLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprStringLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprStringLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprBytesLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprBytesLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprBytesLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprNumberLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprNumberLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprNumberLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprBooleanLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprBooleanLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprBooleanLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprNoneLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprNoneLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprNoneLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprEllipsisLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprEllipsisLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprEllipsisLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprAttribute> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprAttribute) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprAttribute(node)
    }
}

impl<'a> From<&'a crate::ExprSubscript> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprSubscript) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprSubscript(node)
    }
}

impl<'a> From<&'a crate::ExprStarred> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprStarred) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprStarred(node)
    }
}

impl<'a> From<&'a crate::ExprName> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprName) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprName(node)
    }
}

impl<'a> From<&'a crate::ExprList> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprList) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprList(node)
    }
}

impl<'a> From<&'a crate::ExprTuple> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprTuple) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprTuple(node)
    }
}

impl<'a> From<&'a crate::ExprSlice> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprSlice) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprSlice(node)
    }
}

impl<'a> From<&'a crate::ExprIpyEscapeCommand> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprIpyEscapeCommand) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprIpyEscapeCommand(node)
    }
}

impl<'a> From<&'a crate::ExprCCast> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCCast) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCCast(node)
    }
}

impl<'a> From<&'a crate::ExprCSizeof> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCSizeof) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCSizeof(node)
    }
}

impl<'a> From<&'a crate::ExprCAddressOf> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCAddressOf) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCAddressOf(node)
    }
}

impl<'a> From<&'a crate::ExprCNew> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCNew) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCNew(node)
    }
}

impl<'a> From<&'a crate::ExprCNull> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCNull) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCNull(node)
    }
}

impl<'a> From<&'a crate::ExprCGil> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCGil) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCGil(node)
    }
}

impl<'a> From<&'a crate::ExprCForFromBounds> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCForFromBounds) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCForFromBounds(node)
    }
}

impl<'a> From<&'a crate::ExprCCharLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCCharLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCCharLiteral(node)
    }
}

impl<'a> From<&'a crate::ExprCBackquote> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExprCBackquote) -> AnyNodeRef<'a> {
        AnyNodeRef::ExprCBackquote(node)
    }
}

impl<'a> From<&'a crate::InterpolatedElement> for AnyNodeRef<'a> {
    fn from(node: &'a crate::InterpolatedElement) -> AnyNodeRef<'a> {
        AnyNodeRef::InterpolatedElement(node)
    }
}

impl<'a> From<&'a crate::InterpolatedStringLiteralElement> for AnyNodeRef<'a> {
    fn from(node: &'a crate::InterpolatedStringLiteralElement) -> AnyNodeRef<'a> {
        AnyNodeRef::InterpolatedStringLiteralElement(node)
    }
}

impl<'a> From<&'a crate::PatternMatchValue> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchValue) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchValue(node)
    }
}

impl<'a> From<&'a crate::PatternMatchSingleton> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchSingleton) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchSingleton(node)
    }
}

impl<'a> From<&'a crate::PatternMatchSequence> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchSequence) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchSequence(node)
    }
}

impl<'a> From<&'a crate::PatternMatchMapping> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchMapping) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchMapping(node)
    }
}

impl<'a> From<&'a crate::PatternMatchClass> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchClass) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchClass(node)
    }
}

impl<'a> From<&'a crate::PatternMatchStar> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchStar) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchStar(node)
    }
}

impl<'a> From<&'a crate::PatternMatchAs> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchAs) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchAs(node)
    }
}

impl<'a> From<&'a crate::PatternMatchOr> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternMatchOr) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternMatchOr(node)
    }
}

impl<'a> From<&'a crate::CTypeName> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeName) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeName(node)
    }
}

impl<'a> From<&'a crate::CTypeQualified> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeQualified) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeQualified(node)
    }
}

impl<'a> From<&'a crate::CTypeGrouped> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeGrouped) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeGrouped(node)
    }
}

impl<'a> From<&'a crate::CTypeTuple> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeTuple) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeTuple(node)
    }
}

impl<'a> From<&'a crate::CTypeTemplated> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeTemplated) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeTemplated(node)
    }
}

impl<'a> From<&'a crate::CTypeMemoryView> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeMemoryView) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeMemoryView(node)
    }
}

impl<'a> From<&'a crate::CTypeNested> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeNested) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeNested(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorName> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorName) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorName(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorOperator> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorOperator) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorOperator(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorPointer> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorPointer) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorPointer(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorQualified> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorQualified) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorQualified(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorReference> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorReference) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorReference(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorArray> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorArray) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorArray(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorFunction> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorFunction) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorFunction(node)
    }
}

impl<'a> From<&'a crate::CDeclaratorGrouped> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CDeclaratorGrouped) -> AnyNodeRef<'a> {
        AnyNodeRef::CDeclaratorGrouped(node)
    }
}

impl<'a> From<&'a crate::ExceptHandler> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ExceptHandler) -> AnyNodeRef<'a> {
        AnyNodeRef::ExceptHandler(node)
    }
}

impl<'a> From<&'a crate::InterpolatedStringFormatSpec> for AnyNodeRef<'a> {
    fn from(node: &'a crate::InterpolatedStringFormatSpec) -> AnyNodeRef<'a> {
        AnyNodeRef::InterpolatedStringFormatSpec(node)
    }
}

impl<'a> From<&'a crate::CTypeId> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeId) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeId(node)
    }
}

impl<'a> From<&'a crate::CTypeKeyword> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTypeKeyword) -> AnyNodeRef<'a> {
        AnyNodeRef::CTypeKeyword(node)
    }
}

impl<'a> From<&'a crate::CParameter> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CParameter) -> AnyNodeRef<'a> {
        AnyNodeRef::CParameter(node)
    }
}

impl<'a> From<&'a crate::CParameterType> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CParameterType) -> AnyNodeRef<'a> {
        AnyNodeRef::CParameterType(node)
    }
}

impl<'a> From<&'a crate::CExceptionSpec> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CExceptionSpec) -> AnyNodeRef<'a> {
        AnyNodeRef::CExceptionSpec(node)
    }
}

impl<'a> From<&'a crate::CEnumItem> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CEnumItem) -> AnyNodeRef<'a> {
        AnyNodeRef::CEnumItem(node)
    }
}

impl<'a> From<&'a crate::CTemplateParam> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CTemplateParam) -> AnyNodeRef<'a> {
        AnyNodeRef::CTemplateParam(node)
    }
}

impl<'a> From<&'a crate::CClassOptions> for AnyNodeRef<'a> {
    fn from(node: &'a crate::CClassOptions) -> AnyNodeRef<'a> {
        AnyNodeRef::CClassOptions(node)
    }
}

impl<'a> From<&'a crate::PatternArguments> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternArguments) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternArguments(node)
    }
}

impl<'a> From<&'a crate::PatternKeyword> for AnyNodeRef<'a> {
    fn from(node: &'a crate::PatternKeyword) -> AnyNodeRef<'a> {
        AnyNodeRef::PatternKeyword(node)
    }
}

impl<'a> From<&'a crate::Comprehension> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Comprehension) -> AnyNodeRef<'a> {
        AnyNodeRef::Comprehension(node)
    }
}

impl<'a> From<&'a crate::Arguments> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Arguments) -> AnyNodeRef<'a> {
        AnyNodeRef::Arguments(node)
    }
}

impl<'a> From<&'a crate::Parameters> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Parameters) -> AnyNodeRef<'a> {
        AnyNodeRef::Parameters(node)
    }
}

impl<'a> From<&'a crate::Parameter> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Parameter) -> AnyNodeRef<'a> {
        AnyNodeRef::Parameter(node)
    }
}

impl<'a> From<&'a crate::Keyword> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Keyword) -> AnyNodeRef<'a> {
        AnyNodeRef::Keyword(node)
    }
}

impl<'a> From<&'a crate::Alias> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Alias) -> AnyNodeRef<'a> {
        AnyNodeRef::Alias(node)
    }
}

impl<'a> From<&'a crate::WithItem> for AnyNodeRef<'a> {
    fn from(node: &'a crate::WithItem) -> AnyNodeRef<'a> {
        AnyNodeRef::WithItem(node)
    }
}

impl<'a> From<&'a crate::MatchCase> for AnyNodeRef<'a> {
    fn from(node: &'a crate::MatchCase) -> AnyNodeRef<'a> {
        AnyNodeRef::MatchCase(node)
    }
}

impl<'a> From<&'a crate::Decorator> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Decorator) -> AnyNodeRef<'a> {
        AnyNodeRef::Decorator(node)
    }
}

impl<'a> From<&'a crate::ElifElseClause> for AnyNodeRef<'a> {
    fn from(node: &'a crate::ElifElseClause) -> AnyNodeRef<'a> {
        AnyNodeRef::ElifElseClause(node)
    }
}

impl<'a> From<&'a crate::TypeParams> for AnyNodeRef<'a> {
    fn from(node: &'a crate::TypeParams) -> AnyNodeRef<'a> {
        AnyNodeRef::TypeParams(node)
    }
}

impl<'a> From<&'a crate::TypeParam> for AnyNodeRef<'a> {
    fn from(node: &'a crate::TypeParam) -> AnyNodeRef<'a> {
        AnyNodeRef::TypeParam(node)
    }
}

impl<'a> From<&'a crate::FString> for AnyNodeRef<'a> {
    fn from(node: &'a crate::FString) -> AnyNodeRef<'a> {
        AnyNodeRef::FString(node)
    }
}

impl<'a> From<&'a crate::TString> for AnyNodeRef<'a> {
    fn from(node: &'a crate::TString) -> AnyNodeRef<'a> {
        AnyNodeRef::TString(node)
    }
}

impl<'a> From<&'a crate::StringLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::StringLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::StringLiteral(node)
    }
}

impl<'a> From<&'a crate::BytesLiteral> for AnyNodeRef<'a> {
    fn from(node: &'a crate::BytesLiteral) -> AnyNodeRef<'a> {
        AnyNodeRef::BytesLiteral(node)
    }
}

impl<'a> From<&'a crate::Identifier> for AnyNodeRef<'a> {
    fn from(node: &'a crate::Identifier) -> AnyNodeRef<'a> {
        AnyNodeRef::Identifier(node)
    }
}

impl ruff_text_size::Ranged for AnyNodeRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            AnyNodeRef::ModModule(node) => node.range(),
            AnyNodeRef::ModExpression(node) => node.range(),
            AnyNodeRef::StmtFunctionDef(node) => node.range(),
            AnyNodeRef::StmtClassDef(node) => node.range(),
            AnyNodeRef::StmtReturn(node) => node.range(),
            AnyNodeRef::StmtDelete(node) => node.range(),
            AnyNodeRef::StmtTypeAlias(node) => node.range(),
            AnyNodeRef::StmtAssign(node) => node.range(),
            AnyNodeRef::StmtAugAssign(node) => node.range(),
            AnyNodeRef::StmtAnnAssign(node) => node.range(),
            AnyNodeRef::StmtFor(node) => node.range(),
            AnyNodeRef::StmtWhile(node) => node.range(),
            AnyNodeRef::StmtIf(node) => node.range(),
            AnyNodeRef::StmtWith(node) => node.range(),
            AnyNodeRef::StmtMatch(node) => node.range(),
            AnyNodeRef::StmtRaise(node) => node.range(),
            AnyNodeRef::StmtTry(node) => node.range(),
            AnyNodeRef::StmtAssert(node) => node.range(),
            AnyNodeRef::StmtImport(node) => node.range(),
            AnyNodeRef::StmtImportFrom(node) => node.range(),
            AnyNodeRef::StmtCImport(node) => node.range(),
            AnyNodeRef::StmtCImportFrom(node) => node.range(),
            AnyNodeRef::StmtCDecl(node) => node.range(),
            AnyNodeRef::StmtCFunctionDef(node) => node.range(),
            AnyNodeRef::StmtCDefBlock(node) => node.range(),
            AnyNodeRef::StmtCExtern(node) => node.range(),
            AnyNodeRef::StmtCTypedef(node) => node.range(),
            AnyNodeRef::StmtCStruct(node) => node.range(),
            AnyNodeRef::StmtCEnum(node) => node.range(),
            AnyNodeRef::StmtCFused(node) => node.range(),
            AnyNodeRef::StmtCppClass(node) => node.range(),
            AnyNodeRef::StmtCClassDef(node) => node.range(),
            AnyNodeRef::StmtCProperty(node) => node.range(),
            AnyNodeRef::StmtCInclude(node) => node.range(),
            AnyNodeRef::StmtCompileTimeDef(node) => node.range(),
            AnyNodeRef::StmtCompileTimeIf(node) => node.range(),
            AnyNodeRef::StmtCForFrom(node) => node.range(),
            AnyNodeRef::StmtCWithTemplate(node) => node.range(),
            AnyNodeRef::StmtCOpaque(node) => node.range(),
            AnyNodeRef::StmtGlobal(node) => node.range(),
            AnyNodeRef::StmtNonlocal(node) => node.range(),
            AnyNodeRef::StmtExpr(node) => node.range(),
            AnyNodeRef::StmtPass(node) => node.range(),
            AnyNodeRef::StmtBreak(node) => node.range(),
            AnyNodeRef::StmtContinue(node) => node.range(),
            AnyNodeRef::StmtIpyEscapeCommand(node) => node.range(),
            AnyNodeRef::ExprBoolOp(node) => node.range(),
            AnyNodeRef::ExprNamed(node) => node.range(),
            AnyNodeRef::ExprBinOp(node) => node.range(),
            AnyNodeRef::ExprUnaryOp(node) => node.range(),
            AnyNodeRef::ExprLambda(node) => node.range(),
            AnyNodeRef::ExprIf(node) => node.range(),
            AnyNodeRef::ExprDict(node) => node.range(),
            AnyNodeRef::ExprSet(node) => node.range(),
            AnyNodeRef::ExprListComp(node) => node.range(),
            AnyNodeRef::ExprSetComp(node) => node.range(),
            AnyNodeRef::ExprDictComp(node) => node.range(),
            AnyNodeRef::ExprGenerator(node) => node.range(),
            AnyNodeRef::ExprAwait(node) => node.range(),
            AnyNodeRef::ExprYield(node) => node.range(),
            AnyNodeRef::ExprYieldFrom(node) => node.range(),
            AnyNodeRef::ExprCompare(node) => node.range(),
            AnyNodeRef::ExprCall(node) => node.range(),
            AnyNodeRef::ExprFString(node) => node.range(),
            AnyNodeRef::ExprTString(node) => node.range(),
            AnyNodeRef::ExprStringLiteral(node) => node.range(),
            AnyNodeRef::ExprBytesLiteral(node) => node.range(),
            AnyNodeRef::ExprNumberLiteral(node) => node.range(),
            AnyNodeRef::ExprBooleanLiteral(node) => node.range(),
            AnyNodeRef::ExprNoneLiteral(node) => node.range(),
            AnyNodeRef::ExprEllipsisLiteral(node) => node.range(),
            AnyNodeRef::ExprAttribute(node) => node.range(),
            AnyNodeRef::ExprSubscript(node) => node.range(),
            AnyNodeRef::ExprStarred(node) => node.range(),
            AnyNodeRef::ExprName(node) => node.range(),
            AnyNodeRef::ExprList(node) => node.range(),
            AnyNodeRef::ExprTuple(node) => node.range(),
            AnyNodeRef::ExprSlice(node) => node.range(),
            AnyNodeRef::ExprIpyEscapeCommand(node) => node.range(),
            AnyNodeRef::ExprCCast(node) => node.range(),
            AnyNodeRef::ExprCSizeof(node) => node.range(),
            AnyNodeRef::ExprCAddressOf(node) => node.range(),
            AnyNodeRef::ExprCNew(node) => node.range(),
            AnyNodeRef::ExprCNull(node) => node.range(),
            AnyNodeRef::ExprCGil(node) => node.range(),
            AnyNodeRef::ExprCForFromBounds(node) => node.range(),
            AnyNodeRef::ExprCCharLiteral(node) => node.range(),
            AnyNodeRef::ExprCBackquote(node) => node.range(),
            AnyNodeRef::InterpolatedElement(node) => node.range(),
            AnyNodeRef::InterpolatedStringLiteralElement(node) => node.range(),
            AnyNodeRef::PatternMatchValue(node) => node.range(),
            AnyNodeRef::PatternMatchSingleton(node) => node.range(),
            AnyNodeRef::PatternMatchSequence(node) => node.range(),
            AnyNodeRef::PatternMatchMapping(node) => node.range(),
            AnyNodeRef::PatternMatchClass(node) => node.range(),
            AnyNodeRef::PatternMatchStar(node) => node.range(),
            AnyNodeRef::PatternMatchAs(node) => node.range(),
            AnyNodeRef::PatternMatchOr(node) => node.range(),
            AnyNodeRef::CTypeName(node) => node.range(),
            AnyNodeRef::CTypeQualified(node) => node.range(),
            AnyNodeRef::CTypeGrouped(node) => node.range(),
            AnyNodeRef::CTypeTuple(node) => node.range(),
            AnyNodeRef::CTypeTemplated(node) => node.range(),
            AnyNodeRef::CTypeMemoryView(node) => node.range(),
            AnyNodeRef::CTypeNested(node) => node.range(),
            AnyNodeRef::CDeclaratorName(node) => node.range(),
            AnyNodeRef::CDeclaratorOperator(node) => node.range(),
            AnyNodeRef::CDeclaratorPointer(node) => node.range(),
            AnyNodeRef::CDeclaratorQualified(node) => node.range(),
            AnyNodeRef::CDeclaratorReference(node) => node.range(),
            AnyNodeRef::CDeclaratorArray(node) => node.range(),
            AnyNodeRef::CDeclaratorFunction(node) => node.range(),
            AnyNodeRef::CDeclaratorGrouped(node) => node.range(),
            AnyNodeRef::ExceptHandler(node) => node.range(),
            AnyNodeRef::InterpolatedStringFormatSpec(node) => node.range(),
            AnyNodeRef::CTypeId(node) => node.range(),
            AnyNodeRef::CTypeKeyword(node) => node.range(),
            AnyNodeRef::CParameter(node) => node.range(),
            AnyNodeRef::CParameterType(node) => node.range(),
            AnyNodeRef::CExceptionSpec(node) => node.range(),
            AnyNodeRef::CEnumItem(node) => node.range(),
            AnyNodeRef::CTemplateParam(node) => node.range(),
            AnyNodeRef::CClassOptions(node) => node.range(),
            AnyNodeRef::PatternArguments(node) => node.range(),
            AnyNodeRef::PatternKeyword(node) => node.range(),
            AnyNodeRef::Comprehension(node) => node.range(),
            AnyNodeRef::Arguments(node) => node.range(),
            AnyNodeRef::Parameters(node) => node.range(),
            AnyNodeRef::Parameter(node) => node.range(),
            AnyNodeRef::Keyword(node) => node.range(),
            AnyNodeRef::Alias(node) => node.range(),
            AnyNodeRef::WithItem(node) => node.range(),
            AnyNodeRef::MatchCase(node) => node.range(),
            AnyNodeRef::Decorator(node) => node.range(),
            AnyNodeRef::ElifElseClause(node) => node.range(),
            AnyNodeRef::TypeParams(node) => node.range(),
            AnyNodeRef::TypeParam(node) => node.range(),
            AnyNodeRef::FString(node) => node.range(),
            AnyNodeRef::TString(node) => node.range(),
            AnyNodeRef::StringLiteral(node) => node.range(),
            AnyNodeRef::BytesLiteral(node) => node.range(),
            AnyNodeRef::Identifier(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for AnyNodeRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            AnyNodeRef::ModModule(node) => node.node_index(),
            AnyNodeRef::ModExpression(node) => node.node_index(),
            AnyNodeRef::StmtFunctionDef(node) => node.node_index(),
            AnyNodeRef::StmtClassDef(node) => node.node_index(),
            AnyNodeRef::StmtReturn(node) => node.node_index(),
            AnyNodeRef::StmtDelete(node) => node.node_index(),
            AnyNodeRef::StmtTypeAlias(node) => node.node_index(),
            AnyNodeRef::StmtAssign(node) => node.node_index(),
            AnyNodeRef::StmtAugAssign(node) => node.node_index(),
            AnyNodeRef::StmtAnnAssign(node) => node.node_index(),
            AnyNodeRef::StmtFor(node) => node.node_index(),
            AnyNodeRef::StmtWhile(node) => node.node_index(),
            AnyNodeRef::StmtIf(node) => node.node_index(),
            AnyNodeRef::StmtWith(node) => node.node_index(),
            AnyNodeRef::StmtMatch(node) => node.node_index(),
            AnyNodeRef::StmtRaise(node) => node.node_index(),
            AnyNodeRef::StmtTry(node) => node.node_index(),
            AnyNodeRef::StmtAssert(node) => node.node_index(),
            AnyNodeRef::StmtImport(node) => node.node_index(),
            AnyNodeRef::StmtImportFrom(node) => node.node_index(),
            AnyNodeRef::StmtCImport(node) => node.node_index(),
            AnyNodeRef::StmtCImportFrom(node) => node.node_index(),
            AnyNodeRef::StmtCDecl(node) => node.node_index(),
            AnyNodeRef::StmtCFunctionDef(node) => node.node_index(),
            AnyNodeRef::StmtCDefBlock(node) => node.node_index(),
            AnyNodeRef::StmtCExtern(node) => node.node_index(),
            AnyNodeRef::StmtCTypedef(node) => node.node_index(),
            AnyNodeRef::StmtCStruct(node) => node.node_index(),
            AnyNodeRef::StmtCEnum(node) => node.node_index(),
            AnyNodeRef::StmtCFused(node) => node.node_index(),
            AnyNodeRef::StmtCppClass(node) => node.node_index(),
            AnyNodeRef::StmtCClassDef(node) => node.node_index(),
            AnyNodeRef::StmtCProperty(node) => node.node_index(),
            AnyNodeRef::StmtCInclude(node) => node.node_index(),
            AnyNodeRef::StmtCompileTimeDef(node) => node.node_index(),
            AnyNodeRef::StmtCompileTimeIf(node) => node.node_index(),
            AnyNodeRef::StmtCForFrom(node) => node.node_index(),
            AnyNodeRef::StmtCWithTemplate(node) => node.node_index(),
            AnyNodeRef::StmtCOpaque(node) => node.node_index(),
            AnyNodeRef::StmtGlobal(node) => node.node_index(),
            AnyNodeRef::StmtNonlocal(node) => node.node_index(),
            AnyNodeRef::StmtExpr(node) => node.node_index(),
            AnyNodeRef::StmtPass(node) => node.node_index(),
            AnyNodeRef::StmtBreak(node) => node.node_index(),
            AnyNodeRef::StmtContinue(node) => node.node_index(),
            AnyNodeRef::StmtIpyEscapeCommand(node) => node.node_index(),
            AnyNodeRef::ExprBoolOp(node) => node.node_index(),
            AnyNodeRef::ExprNamed(node) => node.node_index(),
            AnyNodeRef::ExprBinOp(node) => node.node_index(),
            AnyNodeRef::ExprUnaryOp(node) => node.node_index(),
            AnyNodeRef::ExprLambda(node) => node.node_index(),
            AnyNodeRef::ExprIf(node) => node.node_index(),
            AnyNodeRef::ExprDict(node) => node.node_index(),
            AnyNodeRef::ExprSet(node) => node.node_index(),
            AnyNodeRef::ExprListComp(node) => node.node_index(),
            AnyNodeRef::ExprSetComp(node) => node.node_index(),
            AnyNodeRef::ExprDictComp(node) => node.node_index(),
            AnyNodeRef::ExprGenerator(node) => node.node_index(),
            AnyNodeRef::ExprAwait(node) => node.node_index(),
            AnyNodeRef::ExprYield(node) => node.node_index(),
            AnyNodeRef::ExprYieldFrom(node) => node.node_index(),
            AnyNodeRef::ExprCompare(node) => node.node_index(),
            AnyNodeRef::ExprCall(node) => node.node_index(),
            AnyNodeRef::ExprFString(node) => node.node_index(),
            AnyNodeRef::ExprTString(node) => node.node_index(),
            AnyNodeRef::ExprStringLiteral(node) => node.node_index(),
            AnyNodeRef::ExprBytesLiteral(node) => node.node_index(),
            AnyNodeRef::ExprNumberLiteral(node) => node.node_index(),
            AnyNodeRef::ExprBooleanLiteral(node) => node.node_index(),
            AnyNodeRef::ExprNoneLiteral(node) => node.node_index(),
            AnyNodeRef::ExprEllipsisLiteral(node) => node.node_index(),
            AnyNodeRef::ExprAttribute(node) => node.node_index(),
            AnyNodeRef::ExprSubscript(node) => node.node_index(),
            AnyNodeRef::ExprStarred(node) => node.node_index(),
            AnyNodeRef::ExprName(node) => node.node_index(),
            AnyNodeRef::ExprList(node) => node.node_index(),
            AnyNodeRef::ExprTuple(node) => node.node_index(),
            AnyNodeRef::ExprSlice(node) => node.node_index(),
            AnyNodeRef::ExprIpyEscapeCommand(node) => node.node_index(),
            AnyNodeRef::ExprCCast(node) => node.node_index(),
            AnyNodeRef::ExprCSizeof(node) => node.node_index(),
            AnyNodeRef::ExprCAddressOf(node) => node.node_index(),
            AnyNodeRef::ExprCNew(node) => node.node_index(),
            AnyNodeRef::ExprCNull(node) => node.node_index(),
            AnyNodeRef::ExprCGil(node) => node.node_index(),
            AnyNodeRef::ExprCForFromBounds(node) => node.node_index(),
            AnyNodeRef::ExprCCharLiteral(node) => node.node_index(),
            AnyNodeRef::ExprCBackquote(node) => node.node_index(),
            AnyNodeRef::InterpolatedElement(node) => node.node_index(),
            AnyNodeRef::InterpolatedStringLiteralElement(node) => node.node_index(),
            AnyNodeRef::PatternMatchValue(node) => node.node_index(),
            AnyNodeRef::PatternMatchSingleton(node) => node.node_index(),
            AnyNodeRef::PatternMatchSequence(node) => node.node_index(),
            AnyNodeRef::PatternMatchMapping(node) => node.node_index(),
            AnyNodeRef::PatternMatchClass(node) => node.node_index(),
            AnyNodeRef::PatternMatchStar(node) => node.node_index(),
            AnyNodeRef::PatternMatchAs(node) => node.node_index(),
            AnyNodeRef::PatternMatchOr(node) => node.node_index(),
            AnyNodeRef::CTypeName(node) => node.node_index(),
            AnyNodeRef::CTypeQualified(node) => node.node_index(),
            AnyNodeRef::CTypeGrouped(node) => node.node_index(),
            AnyNodeRef::CTypeTuple(node) => node.node_index(),
            AnyNodeRef::CTypeTemplated(node) => node.node_index(),
            AnyNodeRef::CTypeMemoryView(node) => node.node_index(),
            AnyNodeRef::CTypeNested(node) => node.node_index(),
            AnyNodeRef::CDeclaratorName(node) => node.node_index(),
            AnyNodeRef::CDeclaratorOperator(node) => node.node_index(),
            AnyNodeRef::CDeclaratorPointer(node) => node.node_index(),
            AnyNodeRef::CDeclaratorQualified(node) => node.node_index(),
            AnyNodeRef::CDeclaratorReference(node) => node.node_index(),
            AnyNodeRef::CDeclaratorArray(node) => node.node_index(),
            AnyNodeRef::CDeclaratorFunction(node) => node.node_index(),
            AnyNodeRef::CDeclaratorGrouped(node) => node.node_index(),
            AnyNodeRef::ExceptHandler(node) => node.node_index(),
            AnyNodeRef::InterpolatedStringFormatSpec(node) => node.node_index(),
            AnyNodeRef::CTypeId(node) => node.node_index(),
            AnyNodeRef::CTypeKeyword(node) => node.node_index(),
            AnyNodeRef::CParameter(node) => node.node_index(),
            AnyNodeRef::CParameterType(node) => node.node_index(),
            AnyNodeRef::CExceptionSpec(node) => node.node_index(),
            AnyNodeRef::CEnumItem(node) => node.node_index(),
            AnyNodeRef::CTemplateParam(node) => node.node_index(),
            AnyNodeRef::CClassOptions(node) => node.node_index(),
            AnyNodeRef::PatternArguments(node) => node.node_index(),
            AnyNodeRef::PatternKeyword(node) => node.node_index(),
            AnyNodeRef::Comprehension(node) => node.node_index(),
            AnyNodeRef::Arguments(node) => node.node_index(),
            AnyNodeRef::Parameters(node) => node.node_index(),
            AnyNodeRef::Parameter(node) => node.node_index(),
            AnyNodeRef::Keyword(node) => node.node_index(),
            AnyNodeRef::Alias(node) => node.node_index(),
            AnyNodeRef::WithItem(node) => node.node_index(),
            AnyNodeRef::MatchCase(node) => node.node_index(),
            AnyNodeRef::Decorator(node) => node.node_index(),
            AnyNodeRef::ElifElseClause(node) => node.node_index(),
            AnyNodeRef::TypeParams(node) => node.node_index(),
            AnyNodeRef::TypeParam(node) => node.node_index(),
            AnyNodeRef::FString(node) => node.node_index(),
            AnyNodeRef::TString(node) => node.node_index(),
            AnyNodeRef::StringLiteral(node) => node.node_index(),
            AnyNodeRef::BytesLiteral(node) => node.node_index(),
            AnyNodeRef::Identifier(node) => node.node_index(),
        }
    }
}

impl AnyNodeRef<'_> {
    pub fn as_ptr(&self) -> std::ptr::NonNull<()> {
        match self {
            AnyNodeRef::ModModule(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ModExpression(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtFunctionDef(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtClassDef(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtReturn(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtDelete(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtTypeAlias(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtAssign(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtAugAssign(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtAnnAssign(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtFor(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtWhile(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtIf(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtWith(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtMatch(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtRaise(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtTry(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtAssert(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtImport(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtImportFrom(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCImport(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCImportFrom(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCDecl(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCFunctionDef(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCDefBlock(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCExtern(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCTypedef(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCStruct(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCEnum(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCFused(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCppClass(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCClassDef(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCProperty(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCInclude(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCompileTimeDef(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCompileTimeIf(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCForFrom(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCWithTemplate(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtCOpaque(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtGlobal(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtNonlocal(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtExpr(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtPass(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtBreak(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtContinue(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StmtIpyEscapeCommand(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprBoolOp(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprNamed(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprBinOp(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprUnaryOp(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprLambda(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprIf(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprDict(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprSet(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprListComp(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprSetComp(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprDictComp(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprGenerator(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprAwait(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprYield(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprYieldFrom(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCompare(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCall(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprFString(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprTString(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprStringLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprBytesLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprNumberLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprBooleanLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprNoneLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprEllipsisLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprAttribute(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprSubscript(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprStarred(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprName(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprList(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprTuple(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprSlice(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprIpyEscapeCommand(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCCast(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCSizeof(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCAddressOf(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCNew(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCNull(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCGil(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCForFromBounds(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCCharLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExprCBackquote(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::InterpolatedElement(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::InterpolatedStringLiteralElement(node) => {
                std::ptr::NonNull::from(*node).cast()
            }
            AnyNodeRef::PatternMatchValue(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternMatchSingleton(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternMatchSequence(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternMatchMapping(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternMatchClass(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternMatchStar(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternMatchAs(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternMatchOr(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeName(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeQualified(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeGrouped(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeTuple(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeTemplated(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeMemoryView(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeNested(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorName(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorOperator(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorPointer(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorQualified(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorReference(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorArray(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorFunction(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CDeclaratorGrouped(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ExceptHandler(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::InterpolatedStringFormatSpec(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeId(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTypeKeyword(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CParameter(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CParameterType(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CExceptionSpec(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CEnumItem(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CTemplateParam(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::CClassOptions(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternArguments(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::PatternKeyword(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Comprehension(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Arguments(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Parameters(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Parameter(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Keyword(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Alias(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::WithItem(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::MatchCase(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Decorator(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::ElifElseClause(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::TypeParams(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::TypeParam(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::FString(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::TString(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::StringLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::BytesLiteral(node) => std::ptr::NonNull::from(*node).cast(),
            AnyNodeRef::Identifier(node) => std::ptr::NonNull::from(*node).cast(),
        }
    }
}

impl<'a> AnyNodeRef<'a> {
    pub fn visit_source_order<'b, V>(self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'b> + ?Sized,
        'a: 'b,
    {
        match self {
            AnyNodeRef::ModModule(node) => node.visit_source_order(visitor),
            AnyNodeRef::ModExpression(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtFunctionDef(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtClassDef(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtReturn(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtDelete(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtTypeAlias(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtAssign(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtAugAssign(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtAnnAssign(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtFor(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtWhile(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtIf(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtWith(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtMatch(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtRaise(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtTry(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtAssert(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtImport(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtImportFrom(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCImport(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCImportFrom(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCDecl(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCFunctionDef(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCDefBlock(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCExtern(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCTypedef(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCStruct(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCEnum(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCFused(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCppClass(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCClassDef(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCProperty(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCInclude(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCompileTimeDef(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCompileTimeIf(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCForFrom(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCWithTemplate(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtCOpaque(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtGlobal(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtNonlocal(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtExpr(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtPass(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtBreak(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtContinue(node) => node.visit_source_order(visitor),
            AnyNodeRef::StmtIpyEscapeCommand(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprBoolOp(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprNamed(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprBinOp(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprUnaryOp(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprLambda(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprIf(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprDict(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprSet(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprListComp(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprSetComp(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprDictComp(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprGenerator(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprAwait(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprYield(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprYieldFrom(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCompare(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCall(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprFString(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprTString(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprStringLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprBytesLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprNumberLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprBooleanLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprNoneLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprEllipsisLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprAttribute(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprSubscript(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprStarred(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprName(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprList(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprTuple(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprSlice(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprIpyEscapeCommand(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCCast(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCSizeof(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCAddressOf(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCNew(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCNull(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCGil(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCForFromBounds(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCCharLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExprCBackquote(node) => node.visit_source_order(visitor),
            AnyNodeRef::InterpolatedElement(node) => node.visit_source_order(visitor),
            AnyNodeRef::InterpolatedStringLiteralElement(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchValue(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchSingleton(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchSequence(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchMapping(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchClass(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchStar(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchAs(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternMatchOr(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeName(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeQualified(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeGrouped(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeTuple(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeTemplated(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeMemoryView(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeNested(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorName(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorOperator(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorPointer(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorQualified(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorReference(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorArray(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorFunction(node) => node.visit_source_order(visitor),
            AnyNodeRef::CDeclaratorGrouped(node) => node.visit_source_order(visitor),
            AnyNodeRef::ExceptHandler(node) => node.visit_source_order(visitor),
            AnyNodeRef::InterpolatedStringFormatSpec(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeId(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTypeKeyword(node) => node.visit_source_order(visitor),
            AnyNodeRef::CParameter(node) => node.visit_source_order(visitor),
            AnyNodeRef::CParameterType(node) => node.visit_source_order(visitor),
            AnyNodeRef::CExceptionSpec(node) => node.visit_source_order(visitor),
            AnyNodeRef::CEnumItem(node) => node.visit_source_order(visitor),
            AnyNodeRef::CTemplateParam(node) => node.visit_source_order(visitor),
            AnyNodeRef::CClassOptions(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternArguments(node) => node.visit_source_order(visitor),
            AnyNodeRef::PatternKeyword(node) => node.visit_source_order(visitor),
            AnyNodeRef::Comprehension(node) => node.visit_source_order(visitor),
            AnyNodeRef::Arguments(node) => node.visit_source_order(visitor),
            AnyNodeRef::Parameters(node) => node.visit_source_order(visitor),
            AnyNodeRef::Parameter(node) => node.visit_source_order(visitor),
            AnyNodeRef::Keyword(node) => node.visit_source_order(visitor),
            AnyNodeRef::Alias(node) => node.visit_source_order(visitor),
            AnyNodeRef::WithItem(node) => node.visit_source_order(visitor),
            AnyNodeRef::MatchCase(node) => node.visit_source_order(visitor),
            AnyNodeRef::Decorator(node) => node.visit_source_order(visitor),
            AnyNodeRef::ElifElseClause(node) => node.visit_source_order(visitor),
            AnyNodeRef::TypeParams(node) => node.visit_source_order(visitor),
            AnyNodeRef::TypeParam(node) => node.visit_source_order(visitor),
            AnyNodeRef::FString(node) => node.visit_source_order(visitor),
            AnyNodeRef::TString(node) => node.visit_source_order(visitor),
            AnyNodeRef::StringLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::BytesLiteral(node) => node.visit_source_order(visitor),
            AnyNodeRef::Identifier(node) => node.visit_source_order(visitor),
        }
    }
}

impl AnyNodeRef<'_> {
    pub const fn is_module(self) -> bool {
        matches!(
            self,
            AnyNodeRef::ModModule(_) | AnyNodeRef::ModExpression(_)
        )
    }
}

impl AnyNodeRef<'_> {
    pub const fn is_statement(self) -> bool {
        matches!(
            self,
            AnyNodeRef::StmtFunctionDef(_)
                | AnyNodeRef::StmtClassDef(_)
                | AnyNodeRef::StmtReturn(_)
                | AnyNodeRef::StmtDelete(_)
                | AnyNodeRef::StmtTypeAlias(_)
                | AnyNodeRef::StmtAssign(_)
                | AnyNodeRef::StmtAugAssign(_)
                | AnyNodeRef::StmtAnnAssign(_)
                | AnyNodeRef::StmtFor(_)
                | AnyNodeRef::StmtWhile(_)
                | AnyNodeRef::StmtIf(_)
                | AnyNodeRef::StmtWith(_)
                | AnyNodeRef::StmtMatch(_)
                | AnyNodeRef::StmtRaise(_)
                | AnyNodeRef::StmtTry(_)
                | AnyNodeRef::StmtAssert(_)
                | AnyNodeRef::StmtImport(_)
                | AnyNodeRef::StmtImportFrom(_)
                | AnyNodeRef::StmtCImport(_)
                | AnyNodeRef::StmtCImportFrom(_)
                | AnyNodeRef::StmtCDecl(_)
                | AnyNodeRef::StmtCFunctionDef(_)
                | AnyNodeRef::StmtCDefBlock(_)
                | AnyNodeRef::StmtCExtern(_)
                | AnyNodeRef::StmtCTypedef(_)
                | AnyNodeRef::StmtCStruct(_)
                | AnyNodeRef::StmtCEnum(_)
                | AnyNodeRef::StmtCFused(_)
                | AnyNodeRef::StmtCppClass(_)
                | AnyNodeRef::StmtCClassDef(_)
                | AnyNodeRef::StmtCProperty(_)
                | AnyNodeRef::StmtCInclude(_)
                | AnyNodeRef::StmtCompileTimeDef(_)
                | AnyNodeRef::StmtCompileTimeIf(_)
                | AnyNodeRef::StmtCForFrom(_)
                | AnyNodeRef::StmtCWithTemplate(_)
                | AnyNodeRef::StmtCOpaque(_)
                | AnyNodeRef::StmtGlobal(_)
                | AnyNodeRef::StmtNonlocal(_)
                | AnyNodeRef::StmtExpr(_)
                | AnyNodeRef::StmtPass(_)
                | AnyNodeRef::StmtBreak(_)
                | AnyNodeRef::StmtContinue(_)
                | AnyNodeRef::StmtIpyEscapeCommand(_)
        )
    }
}

impl AnyNodeRef<'_> {
    pub const fn is_expression(self) -> bool {
        matches!(
            self,
            AnyNodeRef::ExprBoolOp(_)
                | AnyNodeRef::ExprNamed(_)
                | AnyNodeRef::ExprBinOp(_)
                | AnyNodeRef::ExprUnaryOp(_)
                | AnyNodeRef::ExprLambda(_)
                | AnyNodeRef::ExprIf(_)
                | AnyNodeRef::ExprDict(_)
                | AnyNodeRef::ExprSet(_)
                | AnyNodeRef::ExprListComp(_)
                | AnyNodeRef::ExprSetComp(_)
                | AnyNodeRef::ExprDictComp(_)
                | AnyNodeRef::ExprGenerator(_)
                | AnyNodeRef::ExprAwait(_)
                | AnyNodeRef::ExprYield(_)
                | AnyNodeRef::ExprYieldFrom(_)
                | AnyNodeRef::ExprCompare(_)
                | AnyNodeRef::ExprCall(_)
                | AnyNodeRef::ExprFString(_)
                | AnyNodeRef::ExprTString(_)
                | AnyNodeRef::ExprStringLiteral(_)
                | AnyNodeRef::ExprBytesLiteral(_)
                | AnyNodeRef::ExprNumberLiteral(_)
                | AnyNodeRef::ExprBooleanLiteral(_)
                | AnyNodeRef::ExprNoneLiteral(_)
                | AnyNodeRef::ExprEllipsisLiteral(_)
                | AnyNodeRef::ExprAttribute(_)
                | AnyNodeRef::ExprSubscript(_)
                | AnyNodeRef::ExprStarred(_)
                | AnyNodeRef::ExprName(_)
                | AnyNodeRef::ExprList(_)
                | AnyNodeRef::ExprTuple(_)
                | AnyNodeRef::ExprSlice(_)
                | AnyNodeRef::ExprIpyEscapeCommand(_)
                | AnyNodeRef::ExprCCast(_)
                | AnyNodeRef::ExprCSizeof(_)
                | AnyNodeRef::ExprCAddressOf(_)
                | AnyNodeRef::ExprCNew(_)
                | AnyNodeRef::ExprCNull(_)
                | AnyNodeRef::ExprCGil(_)
                | AnyNodeRef::ExprCForFromBounds(_)
                | AnyNodeRef::ExprCCharLiteral(_)
                | AnyNodeRef::ExprCBackquote(_)
        )
    }
}

impl AnyNodeRef<'_> {
    pub const fn is_interpolated_string_element(self) -> bool {
        matches!(
            self,
            AnyNodeRef::InterpolatedElement(_) | AnyNodeRef::InterpolatedStringLiteralElement(_)
        )
    }
}

impl AnyNodeRef<'_> {
    pub const fn is_pattern(self) -> bool {
        matches!(
            self,
            AnyNodeRef::PatternMatchValue(_)
                | AnyNodeRef::PatternMatchSingleton(_)
                | AnyNodeRef::PatternMatchSequence(_)
                | AnyNodeRef::PatternMatchMapping(_)
                | AnyNodeRef::PatternMatchClass(_)
                | AnyNodeRef::PatternMatchStar(_)
                | AnyNodeRef::PatternMatchAs(_)
                | AnyNodeRef::PatternMatchOr(_)
        )
    }
}

impl AnyNodeRef<'_> {
    pub const fn is_c_type(self) -> bool {
        matches!(
            self,
            AnyNodeRef::CTypeName(_)
                | AnyNodeRef::CTypeQualified(_)
                | AnyNodeRef::CTypeGrouped(_)
                | AnyNodeRef::CTypeTuple(_)
                | AnyNodeRef::CTypeTemplated(_)
                | AnyNodeRef::CTypeMemoryView(_)
                | AnyNodeRef::CTypeNested(_)
        )
    }
}

impl AnyNodeRef<'_> {
    pub const fn is_c_declarator(self) -> bool {
        matches!(
            self,
            AnyNodeRef::CDeclaratorName(_)
                | AnyNodeRef::CDeclaratorOperator(_)
                | AnyNodeRef::CDeclaratorPointer(_)
                | AnyNodeRef::CDeclaratorQualified(_)
                | AnyNodeRef::CDeclaratorReference(_)
                | AnyNodeRef::CDeclaratorArray(_)
                | AnyNodeRef::CDeclaratorFunction(_)
                | AnyNodeRef::CDeclaratorGrouped(_)
        )
    }
}

/// An enumeration of all AST nodes.
///
/// Unlike `AnyNodeRef`, this type does not flatten nested enums, so its variants only
/// consist of the "root" AST node types. This is useful as it exposes references to the
/// original enums, not just references to their inner values.
///
/// For example, `AnyRootNodeRef::Mod` contains a reference to the `Mod` enum, while
/// `AnyNodeRef` has top-level `AnyNodeRef::ModModule` and `AnyNodeRef::ModExpression`
/// variants.
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum AnyRootNodeRef<'a> {
    Mod(&'a Mod),
    Stmt(&'a Stmt),
    Expr(&'a Expr),
    InterpolatedStringElement(&'a InterpolatedStringElement),
    Pattern(&'a Pattern),
    CType(&'a CType),
    CDeclarator(&'a CDeclarator),
    ExceptHandler(&'a crate::ExceptHandler),
    InterpolatedStringFormatSpec(&'a crate::InterpolatedStringFormatSpec),
    CTypeId(&'a crate::CTypeId),
    CTypeKeyword(&'a crate::CTypeKeyword),
    CParameter(&'a crate::CParameter),
    CParameterType(&'a crate::CParameterType),
    CExceptionSpec(&'a crate::CExceptionSpec),
    CEnumItem(&'a crate::CEnumItem),
    CTemplateParam(&'a crate::CTemplateParam),
    CClassOptions(&'a crate::CClassOptions),
    PatternArguments(&'a crate::PatternArguments),
    PatternKeyword(&'a crate::PatternKeyword),
    Comprehension(&'a crate::Comprehension),
    Arguments(&'a crate::Arguments),
    Parameters(&'a crate::Parameters),
    Parameter(&'a crate::Parameter),
    Keyword(&'a crate::Keyword),
    Alias(&'a crate::Alias),
    WithItem(&'a crate::WithItem),
    MatchCase(&'a crate::MatchCase),
    Decorator(&'a crate::Decorator),
    ElifElseClause(&'a crate::ElifElseClause),
    TypeParams(&'a crate::TypeParams),
    TypeParam(&'a crate::TypeParam),
    FString(&'a crate::FString),
    TString(&'a crate::TString),
    StringLiteral(&'a crate::StringLiteral),
    BytesLiteral(&'a crate::BytesLiteral),
    Identifier(&'a crate::Identifier),
}

/// The unflattened enum or struct type stored by an [`AnyRootNodeRef`].
///
/// Unlike [`NodeKind`], this does not distinguish variants of root enums such as [`Stmt`]
/// and [`Expr`].
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
#[repr(u8)]
pub enum RootNodeKind {
    Mod,
    Stmt,
    Expr,
    InterpolatedStringElement,
    Pattern,
    CType,
    CDeclarator,
    ExceptHandler,
    InterpolatedStringFormatSpec,
    CTypeId,
    CTypeKeyword,
    CParameter,
    CParameterType,
    CExceptionSpec,
    CEnumItem,
    CTemplateParam,
    CClassOptions,
    PatternArguments,
    PatternKeyword,
    Comprehension,
    Arguments,
    Parameters,
    Parameter,
    Keyword,
    Alias,
    WithItem,
    MatchCase,
    Decorator,
    ElifElseClause,
    TypeParams,
    TypeParam,
    FString,
    TString,
    StringLiteral,
    BytesLiteral,
    Identifier,
}

impl RootNodeKind {
    /// All root node kinds in discriminant order.
    pub const ALL: &'static [Self] = &[
        Self::Mod,
        Self::Stmt,
        Self::Expr,
        Self::InterpolatedStringElement,
        Self::Pattern,
        Self::CType,
        Self::CDeclarator,
        Self::ExceptHandler,
        Self::InterpolatedStringFormatSpec,
        Self::CTypeId,
        Self::CTypeKeyword,
        Self::CParameter,
        Self::CParameterType,
        Self::CExceptionSpec,
        Self::CEnumItem,
        Self::CTemplateParam,
        Self::CClassOptions,
        Self::PatternArguments,
        Self::PatternKeyword,
        Self::Comprehension,
        Self::Arguments,
        Self::Parameters,
        Self::Parameter,
        Self::Keyword,
        Self::Alias,
        Self::WithItem,
        Self::MatchCase,
        Self::Decorator,
        Self::ElifElseClause,
        Self::TypeParams,
        Self::TypeParam,
        Self::FString,
        Self::TString,
        Self::StringLiteral,
        Self::BytesLiteral,
        Self::Identifier,
    ];

    /// Returns the root node kind with the given discriminant.
    #[inline]
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Mod),
            1 => Some(Self::Stmt),
            2 => Some(Self::Expr),
            3 => Some(Self::InterpolatedStringElement),
            4 => Some(Self::Pattern),
            5 => Some(Self::CType),
            6 => Some(Self::CDeclarator),
            7 => Some(Self::ExceptHandler),
            8 => Some(Self::InterpolatedStringFormatSpec),
            9 => Some(Self::CTypeId),
            10 => Some(Self::CTypeKeyword),
            11 => Some(Self::CParameter),
            12 => Some(Self::CParameterType),
            13 => Some(Self::CExceptionSpec),
            14 => Some(Self::CEnumItem),
            15 => Some(Self::CTemplateParam),
            16 => Some(Self::CClassOptions),
            17 => Some(Self::PatternArguments),
            18 => Some(Self::PatternKeyword),
            19 => Some(Self::Comprehension),
            20 => Some(Self::Arguments),
            21 => Some(Self::Parameters),
            22 => Some(Self::Parameter),
            23 => Some(Self::Keyword),
            24 => Some(Self::Alias),
            25 => Some(Self::WithItem),
            26 => Some(Self::MatchCase),
            27 => Some(Self::Decorator),
            28 => Some(Self::ElifElseClause),
            29 => Some(Self::TypeParams),
            30 => Some(Self::TypeParam),
            31 => Some(Self::FString),
            32 => Some(Self::TString),
            33 => Some(Self::StringLiteral),
            34 => Some(Self::BytesLiteral),
            35 => Some(Self::Identifier),

            _ => None,
        }
    }
}

impl<'a> From<&'a Mod> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a Mod) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Mod(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a Mod {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a Mod, ()> {
        match node {
            AnyRootNodeRef::Mod(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ModModule {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ModModule, ()> {
        match node {
            AnyRootNodeRef::Mod(Mod::Module(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ModExpression {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ModExpression, ()> {
        match node {
            AnyRootNodeRef::Mod(Mod::Expression(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a Stmt> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a Stmt) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Stmt(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a Stmt {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a Stmt, ()> {
        match node {
            AnyRootNodeRef::Stmt(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtFunctionDef {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtFunctionDef, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::FunctionDef(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtClassDef {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtClassDef, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::ClassDef(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtReturn {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtReturn, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Return(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtDelete {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtDelete, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Delete(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtTypeAlias {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtTypeAlias, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::TypeAlias(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtAssign {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtAssign, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Assign(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtAugAssign {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtAugAssign, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::AugAssign(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtAnnAssign {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtAnnAssign, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::AnnAssign(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtFor {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtFor, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::For(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtWhile {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtWhile, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::While(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtIf {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtIf, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::If(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtWith {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtWith, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::With(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtMatch {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtMatch, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Match(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtRaise {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtRaise, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Raise(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtTry {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtTry, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Try(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtAssert {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtAssert, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Assert(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtImport {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtImport, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Import(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtImportFrom {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtImportFrom, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::ImportFrom(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCImport {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCImport, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CImport(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCImportFrom {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCImportFrom, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CImportFrom(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCDecl {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCDecl, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CDecl(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCFunctionDef {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCFunctionDef, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CFunctionDef(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCDefBlock {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCDefBlock, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CDefBlock(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCExtern {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCExtern, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CExtern(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCTypedef {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCTypedef, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CTypedef(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCStruct {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCStruct, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CStruct(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCEnum {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCEnum, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CEnum(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCFused {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCFused, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CFused(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCppClass {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCppClass, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CppClass(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCClassDef {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCClassDef, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CClassDef(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCProperty {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCProperty, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CProperty(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCInclude {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCInclude, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CInclude(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCompileTimeDef {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCompileTimeDef, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CompileTimeDef(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCompileTimeIf {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCompileTimeIf, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CompileTimeIf(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCForFrom {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCForFrom, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CForFrom(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCWithTemplate {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCWithTemplate, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::CWithTemplate(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtCOpaque {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtCOpaque, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::COpaque(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtGlobal {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtGlobal, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Global(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtNonlocal {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtNonlocal, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Nonlocal(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtExpr {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtExpr, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Expr(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtPass {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtPass, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Pass(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtBreak {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtBreak, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Break(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtContinue {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtContinue, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::Continue(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StmtIpyEscapeCommand {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StmtIpyEscapeCommand, ()> {
        match node {
            AnyRootNodeRef::Stmt(Stmt::IpyEscapeCommand(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a Expr> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a Expr) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Expr(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a Expr {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a Expr, ()> {
        match node {
            AnyRootNodeRef::Expr(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprBoolOp {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprBoolOp, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::BoolOp(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprNamed {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprNamed, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Named(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprBinOp {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprBinOp, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::BinOp(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprUnaryOp {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprUnaryOp, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::UnaryOp(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprLambda {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprLambda, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Lambda(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprIf {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprIf, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::If(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprDict {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprDict, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Dict(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprSet {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprSet, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Set(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprListComp {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprListComp, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::ListComp(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprSetComp {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprSetComp, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::SetComp(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprDictComp {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprDictComp, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::DictComp(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprGenerator {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprGenerator, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Generator(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprAwait {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprAwait, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Await(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprYield {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprYield, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Yield(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprYieldFrom {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprYieldFrom, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::YieldFrom(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCompare {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCompare, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Compare(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCall {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCall, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Call(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprFString {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprFString, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::FString(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprTString {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprTString, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::TString(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprStringLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprStringLiteral, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::StringLiteral(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprBytesLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprBytesLiteral, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::BytesLiteral(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprNumberLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprNumberLiteral, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::NumberLiteral(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprBooleanLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprBooleanLiteral, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::BooleanLiteral(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprNoneLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprNoneLiteral, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::NoneLiteral(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprEllipsisLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprEllipsisLiteral, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::EllipsisLiteral(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprAttribute {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprAttribute, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Attribute(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprSubscript {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprSubscript, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Subscript(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprStarred {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprStarred, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Starred(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprName {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprName, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Name(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprList {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprList, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::List(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprTuple {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprTuple, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Tuple(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprSlice {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprSlice, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::Slice(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprIpyEscapeCommand {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprIpyEscapeCommand, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::IpyEscapeCommand(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCCast {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCCast, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CCast(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCSizeof {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCSizeof, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CSizeof(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCAddressOf {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCAddressOf, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CAddressOf(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCNew {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCNew, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CNew(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCNull {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCNull, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CNull(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCGil {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCGil, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CGil(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCForFromBounds {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCForFromBounds, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CForFromBounds(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCCharLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCCharLiteral, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CCharLiteral(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExprCBackquote {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExprCBackquote, ()> {
        match node {
            AnyRootNodeRef::Expr(Expr::CBackquote(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a InterpolatedStringElement> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a InterpolatedStringElement) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::InterpolatedStringElement(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a InterpolatedStringElement {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a InterpolatedStringElement, ()> {
        match node {
            AnyRootNodeRef::InterpolatedStringElement(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::InterpolatedElement {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::InterpolatedElement, ()> {
        match node {
            AnyRootNodeRef::InterpolatedStringElement(
                InterpolatedStringElement::Interpolation(node),
            ) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::InterpolatedStringLiteralElement {
    type Error = ();
    fn try_from(
        node: AnyRootNodeRef<'a>,
    ) -> Result<&'a crate::InterpolatedStringLiteralElement, ()> {
        match node {
            AnyRootNodeRef::InterpolatedStringElement(InterpolatedStringElement::Literal(node)) => {
                Ok(node)
            }
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a Pattern> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a Pattern) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Pattern(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a Pattern {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a Pattern, ()> {
        match node {
            AnyRootNodeRef::Pattern(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchValue {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchValue, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchValue(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchSingleton {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchSingleton, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchSingleton(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchSequence {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchSequence, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchSequence(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchMapping {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchMapping, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchMapping(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchClass {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchClass, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchClass(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchStar {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchStar, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchStar(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchAs {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchAs, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchAs(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternMatchOr {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternMatchOr, ()> {
        match node {
            AnyRootNodeRef::Pattern(Pattern::MatchOr(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a CType> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a CType) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CType(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a CType {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a CType, ()> {
        match node {
            AnyRootNodeRef::CType(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeName {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeName, ()> {
        match node {
            AnyRootNodeRef::CType(CType::Name(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeQualified {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeQualified, ()> {
        match node {
            AnyRootNodeRef::CType(CType::Qualified(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeGrouped {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeGrouped, ()> {
        match node {
            AnyRootNodeRef::CType(CType::Grouped(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeTuple {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeTuple, ()> {
        match node {
            AnyRootNodeRef::CType(CType::Tuple(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeTemplated {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeTemplated, ()> {
        match node {
            AnyRootNodeRef::CType(CType::Templated(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeMemoryView {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeMemoryView, ()> {
        match node {
            AnyRootNodeRef::CType(CType::MemoryView(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeNested {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeNested, ()> {
        match node {
            AnyRootNodeRef::CType(CType::Nested(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a CDeclarator> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a CDeclarator) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CDeclarator(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a CDeclarator {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a CDeclarator, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorName {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorName, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Name(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorOperator {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorOperator, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Operator(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorPointer {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorPointer, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Pointer(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorQualified {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorQualified, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Qualified(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorReference {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorReference, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Reference(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorArray {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorArray, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Array(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorFunction {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorFunction, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Function(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CDeclaratorGrouped {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CDeclaratorGrouped, ()> {
        match node {
            AnyRootNodeRef::CDeclarator(CDeclarator::Grouped(node)) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::ExceptHandler> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::ExceptHandler) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::ExceptHandler(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ExceptHandler {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ExceptHandler, ()> {
        match node {
            AnyRootNodeRef::ExceptHandler(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::InterpolatedStringFormatSpec> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::InterpolatedStringFormatSpec) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::InterpolatedStringFormatSpec(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::InterpolatedStringFormatSpec {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::InterpolatedStringFormatSpec, ()> {
        match node {
            AnyRootNodeRef::InterpolatedStringFormatSpec(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CTypeId> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CTypeId) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CTypeId(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeId {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeId, ()> {
        match node {
            AnyRootNodeRef::CTypeId(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CTypeKeyword> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CTypeKeyword) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CTypeKeyword(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTypeKeyword {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTypeKeyword, ()> {
        match node {
            AnyRootNodeRef::CTypeKeyword(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CParameter> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CParameter) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CParameter(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CParameter {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CParameter, ()> {
        match node {
            AnyRootNodeRef::CParameter(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CParameterType> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CParameterType) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CParameterType(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CParameterType {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CParameterType, ()> {
        match node {
            AnyRootNodeRef::CParameterType(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CExceptionSpec> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CExceptionSpec) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CExceptionSpec(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CExceptionSpec {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CExceptionSpec, ()> {
        match node {
            AnyRootNodeRef::CExceptionSpec(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CEnumItem> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CEnumItem) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CEnumItem(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CEnumItem {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CEnumItem, ()> {
        match node {
            AnyRootNodeRef::CEnumItem(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CTemplateParam> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CTemplateParam) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CTemplateParam(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CTemplateParam {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CTemplateParam, ()> {
        match node {
            AnyRootNodeRef::CTemplateParam(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::CClassOptions> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::CClassOptions) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::CClassOptions(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::CClassOptions {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::CClassOptions, ()> {
        match node {
            AnyRootNodeRef::CClassOptions(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::PatternArguments> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::PatternArguments) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::PatternArguments(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternArguments {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternArguments, ()> {
        match node {
            AnyRootNodeRef::PatternArguments(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::PatternKeyword> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::PatternKeyword) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::PatternKeyword(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::PatternKeyword {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::PatternKeyword, ()> {
        match node {
            AnyRootNodeRef::PatternKeyword(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Comprehension> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Comprehension) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Comprehension(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Comprehension {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Comprehension, ()> {
        match node {
            AnyRootNodeRef::Comprehension(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Arguments> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Arguments) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Arguments(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Arguments {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Arguments, ()> {
        match node {
            AnyRootNodeRef::Arguments(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Parameters> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Parameters) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Parameters(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Parameters {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Parameters, ()> {
        match node {
            AnyRootNodeRef::Parameters(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Parameter> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Parameter) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Parameter(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Parameter {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Parameter, ()> {
        match node {
            AnyRootNodeRef::Parameter(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Keyword> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Keyword) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Keyword(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Keyword {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Keyword, ()> {
        match node {
            AnyRootNodeRef::Keyword(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Alias> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Alias) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Alias(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Alias {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Alias, ()> {
        match node {
            AnyRootNodeRef::Alias(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::WithItem> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::WithItem) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::WithItem(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::WithItem {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::WithItem, ()> {
        match node {
            AnyRootNodeRef::WithItem(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::MatchCase> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::MatchCase) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::MatchCase(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::MatchCase {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::MatchCase, ()> {
        match node {
            AnyRootNodeRef::MatchCase(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Decorator> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Decorator) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Decorator(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Decorator {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Decorator, ()> {
        match node {
            AnyRootNodeRef::Decorator(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::ElifElseClause> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::ElifElseClause) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::ElifElseClause(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::ElifElseClause {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::ElifElseClause, ()> {
        match node {
            AnyRootNodeRef::ElifElseClause(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::TypeParams> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::TypeParams) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::TypeParams(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::TypeParams {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::TypeParams, ()> {
        match node {
            AnyRootNodeRef::TypeParams(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::TypeParam> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::TypeParam) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::TypeParam(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::TypeParam {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::TypeParam, ()> {
        match node {
            AnyRootNodeRef::TypeParam(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::FString> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::FString) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::FString(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::FString {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::FString, ()> {
        match node {
            AnyRootNodeRef::FString(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::TString> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::TString) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::TString(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::TString {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::TString, ()> {
        match node {
            AnyRootNodeRef::TString(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::StringLiteral> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::StringLiteral) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::StringLiteral(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::StringLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::StringLiteral, ()> {
        match node {
            AnyRootNodeRef::StringLiteral(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::BytesLiteral> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::BytesLiteral) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::BytesLiteral(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::BytesLiteral {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::BytesLiteral, ()> {
        match node {
            AnyRootNodeRef::BytesLiteral(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl<'a> From<&'a crate::Identifier> for AnyRootNodeRef<'a> {
    #[inline]
    fn from(node: &'a crate::Identifier) -> AnyRootNodeRef<'a> {
        AnyRootNodeRef::Identifier(node)
    }
}

impl<'a> TryFrom<AnyRootNodeRef<'a>> for &'a crate::Identifier {
    type Error = ();
    fn try_from(node: AnyRootNodeRef<'a>) -> Result<&'a crate::Identifier, ()> {
        match node {
            AnyRootNodeRef::Identifier(node) => Ok(node),
            _ => Err(()),
        }
    }
}

impl ruff_text_size::Ranged for AnyRootNodeRef<'_> {
    fn range(&self) -> ruff_text_size::TextRange {
        match self {
            AnyRootNodeRef::Mod(node) => node.range(),
            AnyRootNodeRef::Stmt(node) => node.range(),
            AnyRootNodeRef::Expr(node) => node.range(),
            AnyRootNodeRef::InterpolatedStringElement(node) => node.range(),
            AnyRootNodeRef::Pattern(node) => node.range(),
            AnyRootNodeRef::CType(node) => node.range(),
            AnyRootNodeRef::CDeclarator(node) => node.range(),
            AnyRootNodeRef::ExceptHandler(node) => node.range(),
            AnyRootNodeRef::InterpolatedStringFormatSpec(node) => node.range(),
            AnyRootNodeRef::CTypeId(node) => node.range(),
            AnyRootNodeRef::CTypeKeyword(node) => node.range(),
            AnyRootNodeRef::CParameter(node) => node.range(),
            AnyRootNodeRef::CParameterType(node) => node.range(),
            AnyRootNodeRef::CExceptionSpec(node) => node.range(),
            AnyRootNodeRef::CEnumItem(node) => node.range(),
            AnyRootNodeRef::CTemplateParam(node) => node.range(),
            AnyRootNodeRef::CClassOptions(node) => node.range(),
            AnyRootNodeRef::PatternArguments(node) => node.range(),
            AnyRootNodeRef::PatternKeyword(node) => node.range(),
            AnyRootNodeRef::Comprehension(node) => node.range(),
            AnyRootNodeRef::Arguments(node) => node.range(),
            AnyRootNodeRef::Parameters(node) => node.range(),
            AnyRootNodeRef::Parameter(node) => node.range(),
            AnyRootNodeRef::Keyword(node) => node.range(),
            AnyRootNodeRef::Alias(node) => node.range(),
            AnyRootNodeRef::WithItem(node) => node.range(),
            AnyRootNodeRef::MatchCase(node) => node.range(),
            AnyRootNodeRef::Decorator(node) => node.range(),
            AnyRootNodeRef::ElifElseClause(node) => node.range(),
            AnyRootNodeRef::TypeParams(node) => node.range(),
            AnyRootNodeRef::TypeParam(node) => node.range(),
            AnyRootNodeRef::FString(node) => node.range(),
            AnyRootNodeRef::TString(node) => node.range(),
            AnyRootNodeRef::StringLiteral(node) => node.range(),
            AnyRootNodeRef::BytesLiteral(node) => node.range(),
            AnyRootNodeRef::Identifier(node) => node.range(),
        }
    }
}

impl crate::HasNodeIndex for AnyRootNodeRef<'_> {
    fn node_index(&self) -> &crate::AtomicNodeIndex {
        match self {
            AnyRootNodeRef::Mod(node) => node.node_index(),
            AnyRootNodeRef::Stmt(node) => node.node_index(),
            AnyRootNodeRef::Expr(node) => node.node_index(),
            AnyRootNodeRef::InterpolatedStringElement(node) => node.node_index(),
            AnyRootNodeRef::Pattern(node) => node.node_index(),
            AnyRootNodeRef::CType(node) => node.node_index(),
            AnyRootNodeRef::CDeclarator(node) => node.node_index(),
            AnyRootNodeRef::ExceptHandler(node) => node.node_index(),
            AnyRootNodeRef::InterpolatedStringFormatSpec(node) => node.node_index(),
            AnyRootNodeRef::CTypeId(node) => node.node_index(),
            AnyRootNodeRef::CTypeKeyword(node) => node.node_index(),
            AnyRootNodeRef::CParameter(node) => node.node_index(),
            AnyRootNodeRef::CParameterType(node) => node.node_index(),
            AnyRootNodeRef::CExceptionSpec(node) => node.node_index(),
            AnyRootNodeRef::CEnumItem(node) => node.node_index(),
            AnyRootNodeRef::CTemplateParam(node) => node.node_index(),
            AnyRootNodeRef::CClassOptions(node) => node.node_index(),
            AnyRootNodeRef::PatternArguments(node) => node.node_index(),
            AnyRootNodeRef::PatternKeyword(node) => node.node_index(),
            AnyRootNodeRef::Comprehension(node) => node.node_index(),
            AnyRootNodeRef::Arguments(node) => node.node_index(),
            AnyRootNodeRef::Parameters(node) => node.node_index(),
            AnyRootNodeRef::Parameter(node) => node.node_index(),
            AnyRootNodeRef::Keyword(node) => node.node_index(),
            AnyRootNodeRef::Alias(node) => node.node_index(),
            AnyRootNodeRef::WithItem(node) => node.node_index(),
            AnyRootNodeRef::MatchCase(node) => node.node_index(),
            AnyRootNodeRef::Decorator(node) => node.node_index(),
            AnyRootNodeRef::ElifElseClause(node) => node.node_index(),
            AnyRootNodeRef::TypeParams(node) => node.node_index(),
            AnyRootNodeRef::TypeParam(node) => node.node_index(),
            AnyRootNodeRef::FString(node) => node.node_index(),
            AnyRootNodeRef::TString(node) => node.node_index(),
            AnyRootNodeRef::StringLiteral(node) => node.node_index(),
            AnyRootNodeRef::BytesLiteral(node) => node.node_index(),
            AnyRootNodeRef::Identifier(node) => node.node_index(),
        }
    }
}

impl<'a> AnyRootNodeRef<'a> {
    /// Decomposes this reference into its root node kind and a type-erased pointer.
    ///
    /// The kind identifies the exact type of the borrowed node. The pointer retains
    /// the node's address and the provenance of the shared reference. It does not
    /// extend the lifetime of the borrow.
    #[inline]
    pub fn into_raw_parts(self) -> (RootNodeKind, std::ptr::NonNull<()>) {
        match self {
            AnyRootNodeRef::Mod(node) => (RootNodeKind::Mod, std::ptr::NonNull::from(node).cast()),
            AnyRootNodeRef::Stmt(node) => {
                (RootNodeKind::Stmt, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::Expr(node) => {
                (RootNodeKind::Expr, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::InterpolatedStringElement(node) => (
                RootNodeKind::InterpolatedStringElement,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Pattern(node) => {
                (RootNodeKind::Pattern, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::CType(node) => {
                (RootNodeKind::CType, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::CDeclarator(node) => (
                RootNodeKind::CDeclarator,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::ExceptHandler(node) => (
                RootNodeKind::ExceptHandler,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::InterpolatedStringFormatSpec(node) => (
                RootNodeKind::InterpolatedStringFormatSpec,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::CTypeId(node) => {
                (RootNodeKind::CTypeId, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::CTypeKeyword(node) => (
                RootNodeKind::CTypeKeyword,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::CParameter(node) => (
                RootNodeKind::CParameter,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::CParameterType(node) => (
                RootNodeKind::CParameterType,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::CExceptionSpec(node) => (
                RootNodeKind::CExceptionSpec,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::CEnumItem(node) => (
                RootNodeKind::CEnumItem,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::CTemplateParam(node) => (
                RootNodeKind::CTemplateParam,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::CClassOptions(node) => (
                RootNodeKind::CClassOptions,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::PatternArguments(node) => (
                RootNodeKind::PatternArguments,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::PatternKeyword(node) => (
                RootNodeKind::PatternKeyword,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Comprehension(node) => (
                RootNodeKind::Comprehension,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Arguments(node) => (
                RootNodeKind::Arguments,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Parameters(node) => (
                RootNodeKind::Parameters,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Parameter(node) => (
                RootNodeKind::Parameter,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Keyword(node) => {
                (RootNodeKind::Keyword, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::Alias(node) => {
                (RootNodeKind::Alias, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::WithItem(node) => {
                (RootNodeKind::WithItem, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::MatchCase(node) => (
                RootNodeKind::MatchCase,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Decorator(node) => (
                RootNodeKind::Decorator,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::ElifElseClause(node) => (
                RootNodeKind::ElifElseClause,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::TypeParams(node) => (
                RootNodeKind::TypeParams,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::TypeParam(node) => (
                RootNodeKind::TypeParam,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::FString(node) => {
                (RootNodeKind::FString, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::TString(node) => {
                (RootNodeKind::TString, std::ptr::NonNull::from(node).cast())
            }
            AnyRootNodeRef::StringLiteral(node) => (
                RootNodeKind::StringLiteral,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::BytesLiteral(node) => (
                RootNodeKind::BytesLiteral,
                std::ptr::NonNull::from(node).cast(),
            ),
            AnyRootNodeRef::Identifier(node) => (
                RootNodeKind::Identifier,
                std::ptr::NonNull::from(node).cast(),
            ),
        }
    }

    /// Reconstructs an AST reference from its root node kind and type-erased pointer.
    ///
    /// # Safety
    ///
    /// - `pointer` must be properly aligned for and point to the exact root node type
    ///   represented by `kind`.
    /// - The pointer's provenance must permit reads of a complete, initialized, and valid
    ///   value of that type.
    /// - The caller must be able to hold a shared reference to that node for all of
    ///   `'a`. The node must stay live at the same address. Interior mutation through
    ///   a shared reference, such as updating its atomic node index, is permitted.
    #[inline]
    #[expect(unsafe_code, reason = "reconstructs a type-erased AST reference")]
    pub unsafe fn from_raw_parts(kind: RootNodeKind, pointer: std::ptr::NonNull<()>) -> Self {
        let pointer = pointer.as_ptr();
        // SAFETY: The caller guarantees that `pointer` is valid for a shared reference
        // to the exact type selected by `kind` for the lifetime `'a`.
        unsafe {
            match kind {
                RootNodeKind::Mod => AnyRootNodeRef::Mod(&*pointer.cast::<Mod>()),
                RootNodeKind::Stmt => AnyRootNodeRef::Stmt(&*pointer.cast::<Stmt>()),
                RootNodeKind::Expr => AnyRootNodeRef::Expr(&*pointer.cast::<Expr>()),
                RootNodeKind::InterpolatedStringElement => {
                    AnyRootNodeRef::InterpolatedStringElement(
                        &*pointer.cast::<InterpolatedStringElement>(),
                    )
                }
                RootNodeKind::Pattern => AnyRootNodeRef::Pattern(&*pointer.cast::<Pattern>()),
                RootNodeKind::CType => AnyRootNodeRef::CType(&*pointer.cast::<CType>()),
                RootNodeKind::CDeclarator => {
                    AnyRootNodeRef::CDeclarator(&*pointer.cast::<CDeclarator>())
                }
                RootNodeKind::ExceptHandler => {
                    AnyRootNodeRef::ExceptHandler(&*pointer.cast::<crate::ExceptHandler>())
                }
                RootNodeKind::InterpolatedStringFormatSpec => {
                    AnyRootNodeRef::InterpolatedStringFormatSpec(
                        &*pointer.cast::<crate::InterpolatedStringFormatSpec>(),
                    )
                }
                RootNodeKind::CTypeId => {
                    AnyRootNodeRef::CTypeId(&*pointer.cast::<crate::CTypeId>())
                }
                RootNodeKind::CTypeKeyword => {
                    AnyRootNodeRef::CTypeKeyword(&*pointer.cast::<crate::CTypeKeyword>())
                }
                RootNodeKind::CParameter => {
                    AnyRootNodeRef::CParameter(&*pointer.cast::<crate::CParameter>())
                }
                RootNodeKind::CParameterType => {
                    AnyRootNodeRef::CParameterType(&*pointer.cast::<crate::CParameterType>())
                }
                RootNodeKind::CExceptionSpec => {
                    AnyRootNodeRef::CExceptionSpec(&*pointer.cast::<crate::CExceptionSpec>())
                }
                RootNodeKind::CEnumItem => {
                    AnyRootNodeRef::CEnumItem(&*pointer.cast::<crate::CEnumItem>())
                }
                RootNodeKind::CTemplateParam => {
                    AnyRootNodeRef::CTemplateParam(&*pointer.cast::<crate::CTemplateParam>())
                }
                RootNodeKind::CClassOptions => {
                    AnyRootNodeRef::CClassOptions(&*pointer.cast::<crate::CClassOptions>())
                }
                RootNodeKind::PatternArguments => {
                    AnyRootNodeRef::PatternArguments(&*pointer.cast::<crate::PatternArguments>())
                }
                RootNodeKind::PatternKeyword => {
                    AnyRootNodeRef::PatternKeyword(&*pointer.cast::<crate::PatternKeyword>())
                }
                RootNodeKind::Comprehension => {
                    AnyRootNodeRef::Comprehension(&*pointer.cast::<crate::Comprehension>())
                }
                RootNodeKind::Arguments => {
                    AnyRootNodeRef::Arguments(&*pointer.cast::<crate::Arguments>())
                }
                RootNodeKind::Parameters => {
                    AnyRootNodeRef::Parameters(&*pointer.cast::<crate::Parameters>())
                }
                RootNodeKind::Parameter => {
                    AnyRootNodeRef::Parameter(&*pointer.cast::<crate::Parameter>())
                }
                RootNodeKind::Keyword => {
                    AnyRootNodeRef::Keyword(&*pointer.cast::<crate::Keyword>())
                }
                RootNodeKind::Alias => AnyRootNodeRef::Alias(&*pointer.cast::<crate::Alias>()),
                RootNodeKind::WithItem => {
                    AnyRootNodeRef::WithItem(&*pointer.cast::<crate::WithItem>())
                }
                RootNodeKind::MatchCase => {
                    AnyRootNodeRef::MatchCase(&*pointer.cast::<crate::MatchCase>())
                }
                RootNodeKind::Decorator => {
                    AnyRootNodeRef::Decorator(&*pointer.cast::<crate::Decorator>())
                }
                RootNodeKind::ElifElseClause => {
                    AnyRootNodeRef::ElifElseClause(&*pointer.cast::<crate::ElifElseClause>())
                }
                RootNodeKind::TypeParams => {
                    AnyRootNodeRef::TypeParams(&*pointer.cast::<crate::TypeParams>())
                }
                RootNodeKind::TypeParam => {
                    AnyRootNodeRef::TypeParam(&*pointer.cast::<crate::TypeParam>())
                }
                RootNodeKind::FString => {
                    AnyRootNodeRef::FString(&*pointer.cast::<crate::FString>())
                }
                RootNodeKind::TString => {
                    AnyRootNodeRef::TString(&*pointer.cast::<crate::TString>())
                }
                RootNodeKind::StringLiteral => {
                    AnyRootNodeRef::StringLiteral(&*pointer.cast::<crate::StringLiteral>())
                }
                RootNodeKind::BytesLiteral => {
                    AnyRootNodeRef::BytesLiteral(&*pointer.cast::<crate::BytesLiteral>())
                }
                RootNodeKind::Identifier => {
                    AnyRootNodeRef::Identifier(&*pointer.cast::<crate::Identifier>())
                }
            }
        }
    }

    pub fn visit_source_order<'b, V>(self, visitor: &mut V)
    where
        V: crate::visitor::source_order::SourceOrderVisitor<'b> + ?Sized,
        'a: 'b,
    {
        match self {
            AnyRootNodeRef::Mod(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Stmt(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Expr(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::InterpolatedStringElement(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Pattern(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CType(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CDeclarator(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::ExceptHandler(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::InterpolatedStringFormatSpec(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CTypeId(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CTypeKeyword(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CParameter(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CParameterType(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CExceptionSpec(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CEnumItem(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CTemplateParam(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::CClassOptions(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::PatternArguments(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::PatternKeyword(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Comprehension(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Arguments(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Parameters(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Parameter(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Keyword(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Alias(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::WithItem(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::MatchCase(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Decorator(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::ElifElseClause(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::TypeParams(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::TypeParam(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::FString(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::TString(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::StringLiteral(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::BytesLiteral(node) => node.visit_source_order(visitor),
            AnyRootNodeRef::Identifier(node) => node.visit_source_order(visitor),
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum NodeKind {
    ModModule,
    ModExpression,
    StmtFunctionDef,
    StmtClassDef,
    StmtReturn,
    StmtDelete,
    StmtTypeAlias,
    StmtAssign,
    StmtAugAssign,
    StmtAnnAssign,
    StmtFor,
    StmtWhile,
    StmtIf,
    StmtWith,
    StmtMatch,
    StmtRaise,
    StmtTry,
    StmtAssert,
    StmtImport,
    StmtImportFrom,
    StmtCImport,
    StmtCImportFrom,
    StmtCDecl,
    StmtCFunctionDef,
    StmtCDefBlock,
    StmtCExtern,
    StmtCTypedef,
    StmtCStruct,
    StmtCEnum,
    StmtCFused,
    StmtCppClass,
    StmtCClassDef,
    StmtCProperty,
    StmtCInclude,
    StmtCompileTimeDef,
    StmtCompileTimeIf,
    StmtCForFrom,
    StmtCWithTemplate,
    StmtCOpaque,
    StmtGlobal,
    StmtNonlocal,
    StmtExpr,
    StmtPass,
    StmtBreak,
    StmtContinue,
    StmtIpyEscapeCommand,
    ExprBoolOp,
    ExprNamed,
    ExprBinOp,
    ExprUnaryOp,
    ExprLambda,
    ExprIf,
    ExprDict,
    ExprSet,
    ExprListComp,
    ExprSetComp,
    ExprDictComp,
    ExprGenerator,
    ExprAwait,
    ExprYield,
    ExprYieldFrom,
    ExprCompare,
    ExprCall,
    ExprFString,
    ExprTString,
    ExprStringLiteral,
    ExprBytesLiteral,
    ExprNumberLiteral,
    ExprBooleanLiteral,
    ExprNoneLiteral,
    ExprEllipsisLiteral,
    ExprAttribute,
    ExprSubscript,
    ExprStarred,
    ExprName,
    ExprList,
    ExprTuple,
    ExprSlice,
    ExprIpyEscapeCommand,
    ExprCCast,
    ExprCSizeof,
    ExprCAddressOf,
    ExprCNew,
    ExprCNull,
    ExprCGil,
    ExprCForFromBounds,
    ExprCCharLiteral,
    ExprCBackquote,
    InterpolatedElement,
    InterpolatedStringLiteralElement,
    PatternMatchValue,
    PatternMatchSingleton,
    PatternMatchSequence,
    PatternMatchMapping,
    PatternMatchClass,
    PatternMatchStar,
    PatternMatchAs,
    PatternMatchOr,
    CTypeName,
    CTypeQualified,
    CTypeGrouped,
    CTypeTuple,
    CTypeTemplated,
    CTypeMemoryView,
    CTypeNested,
    CDeclaratorName,
    CDeclaratorOperator,
    CDeclaratorPointer,
    CDeclaratorQualified,
    CDeclaratorReference,
    CDeclaratorArray,
    CDeclaratorFunction,
    CDeclaratorGrouped,
    ExceptHandler,
    InterpolatedStringFormatSpec,
    CTypeId,
    CTypeKeyword,
    CParameter,
    CParameterType,
    CExceptionSpec,
    CEnumItem,
    CTemplateParam,
    CClassOptions,
    PatternArguments,
    PatternKeyword,
    Comprehension,
    Arguments,
    Parameters,
    Parameter,
    Keyword,
    Alias,
    WithItem,
    MatchCase,
    Decorator,
    ElifElseClause,
    TypeParams,
    TypeParam,
    FString,
    TString,
    StringLiteral,
    BytesLiteral,
    Identifier,
}

impl AnyNodeRef<'_> {
    pub const fn kind(self) -> NodeKind {
        match self {
            AnyNodeRef::ModModule(_) => NodeKind::ModModule,
            AnyNodeRef::ModExpression(_) => NodeKind::ModExpression,
            AnyNodeRef::StmtFunctionDef(_) => NodeKind::StmtFunctionDef,
            AnyNodeRef::StmtClassDef(_) => NodeKind::StmtClassDef,
            AnyNodeRef::StmtReturn(_) => NodeKind::StmtReturn,
            AnyNodeRef::StmtDelete(_) => NodeKind::StmtDelete,
            AnyNodeRef::StmtTypeAlias(_) => NodeKind::StmtTypeAlias,
            AnyNodeRef::StmtAssign(_) => NodeKind::StmtAssign,
            AnyNodeRef::StmtAugAssign(_) => NodeKind::StmtAugAssign,
            AnyNodeRef::StmtAnnAssign(_) => NodeKind::StmtAnnAssign,
            AnyNodeRef::StmtFor(_) => NodeKind::StmtFor,
            AnyNodeRef::StmtWhile(_) => NodeKind::StmtWhile,
            AnyNodeRef::StmtIf(_) => NodeKind::StmtIf,
            AnyNodeRef::StmtWith(_) => NodeKind::StmtWith,
            AnyNodeRef::StmtMatch(_) => NodeKind::StmtMatch,
            AnyNodeRef::StmtRaise(_) => NodeKind::StmtRaise,
            AnyNodeRef::StmtTry(_) => NodeKind::StmtTry,
            AnyNodeRef::StmtAssert(_) => NodeKind::StmtAssert,
            AnyNodeRef::StmtImport(_) => NodeKind::StmtImport,
            AnyNodeRef::StmtImportFrom(_) => NodeKind::StmtImportFrom,
            AnyNodeRef::StmtCImport(_) => NodeKind::StmtCImport,
            AnyNodeRef::StmtCImportFrom(_) => NodeKind::StmtCImportFrom,
            AnyNodeRef::StmtCDecl(_) => NodeKind::StmtCDecl,
            AnyNodeRef::StmtCFunctionDef(_) => NodeKind::StmtCFunctionDef,
            AnyNodeRef::StmtCDefBlock(_) => NodeKind::StmtCDefBlock,
            AnyNodeRef::StmtCExtern(_) => NodeKind::StmtCExtern,
            AnyNodeRef::StmtCTypedef(_) => NodeKind::StmtCTypedef,
            AnyNodeRef::StmtCStruct(_) => NodeKind::StmtCStruct,
            AnyNodeRef::StmtCEnum(_) => NodeKind::StmtCEnum,
            AnyNodeRef::StmtCFused(_) => NodeKind::StmtCFused,
            AnyNodeRef::StmtCppClass(_) => NodeKind::StmtCppClass,
            AnyNodeRef::StmtCClassDef(_) => NodeKind::StmtCClassDef,
            AnyNodeRef::StmtCProperty(_) => NodeKind::StmtCProperty,
            AnyNodeRef::StmtCInclude(_) => NodeKind::StmtCInclude,
            AnyNodeRef::StmtCompileTimeDef(_) => NodeKind::StmtCompileTimeDef,
            AnyNodeRef::StmtCompileTimeIf(_) => NodeKind::StmtCompileTimeIf,
            AnyNodeRef::StmtCForFrom(_) => NodeKind::StmtCForFrom,
            AnyNodeRef::StmtCWithTemplate(_) => NodeKind::StmtCWithTemplate,
            AnyNodeRef::StmtCOpaque(_) => NodeKind::StmtCOpaque,
            AnyNodeRef::StmtGlobal(_) => NodeKind::StmtGlobal,
            AnyNodeRef::StmtNonlocal(_) => NodeKind::StmtNonlocal,
            AnyNodeRef::StmtExpr(_) => NodeKind::StmtExpr,
            AnyNodeRef::StmtPass(_) => NodeKind::StmtPass,
            AnyNodeRef::StmtBreak(_) => NodeKind::StmtBreak,
            AnyNodeRef::StmtContinue(_) => NodeKind::StmtContinue,
            AnyNodeRef::StmtIpyEscapeCommand(_) => NodeKind::StmtIpyEscapeCommand,
            AnyNodeRef::ExprBoolOp(_) => NodeKind::ExprBoolOp,
            AnyNodeRef::ExprNamed(_) => NodeKind::ExprNamed,
            AnyNodeRef::ExprBinOp(_) => NodeKind::ExprBinOp,
            AnyNodeRef::ExprUnaryOp(_) => NodeKind::ExprUnaryOp,
            AnyNodeRef::ExprLambda(_) => NodeKind::ExprLambda,
            AnyNodeRef::ExprIf(_) => NodeKind::ExprIf,
            AnyNodeRef::ExprDict(_) => NodeKind::ExprDict,
            AnyNodeRef::ExprSet(_) => NodeKind::ExprSet,
            AnyNodeRef::ExprListComp(_) => NodeKind::ExprListComp,
            AnyNodeRef::ExprSetComp(_) => NodeKind::ExprSetComp,
            AnyNodeRef::ExprDictComp(_) => NodeKind::ExprDictComp,
            AnyNodeRef::ExprGenerator(_) => NodeKind::ExprGenerator,
            AnyNodeRef::ExprAwait(_) => NodeKind::ExprAwait,
            AnyNodeRef::ExprYield(_) => NodeKind::ExprYield,
            AnyNodeRef::ExprYieldFrom(_) => NodeKind::ExprYieldFrom,
            AnyNodeRef::ExprCompare(_) => NodeKind::ExprCompare,
            AnyNodeRef::ExprCall(_) => NodeKind::ExprCall,
            AnyNodeRef::ExprFString(_) => NodeKind::ExprFString,
            AnyNodeRef::ExprTString(_) => NodeKind::ExprTString,
            AnyNodeRef::ExprStringLiteral(_) => NodeKind::ExprStringLiteral,
            AnyNodeRef::ExprBytesLiteral(_) => NodeKind::ExprBytesLiteral,
            AnyNodeRef::ExprNumberLiteral(_) => NodeKind::ExprNumberLiteral,
            AnyNodeRef::ExprBooleanLiteral(_) => NodeKind::ExprBooleanLiteral,
            AnyNodeRef::ExprNoneLiteral(_) => NodeKind::ExprNoneLiteral,
            AnyNodeRef::ExprEllipsisLiteral(_) => NodeKind::ExprEllipsisLiteral,
            AnyNodeRef::ExprAttribute(_) => NodeKind::ExprAttribute,
            AnyNodeRef::ExprSubscript(_) => NodeKind::ExprSubscript,
            AnyNodeRef::ExprStarred(_) => NodeKind::ExprStarred,
            AnyNodeRef::ExprName(_) => NodeKind::ExprName,
            AnyNodeRef::ExprList(_) => NodeKind::ExprList,
            AnyNodeRef::ExprTuple(_) => NodeKind::ExprTuple,
            AnyNodeRef::ExprSlice(_) => NodeKind::ExprSlice,
            AnyNodeRef::ExprIpyEscapeCommand(_) => NodeKind::ExprIpyEscapeCommand,
            AnyNodeRef::ExprCCast(_) => NodeKind::ExprCCast,
            AnyNodeRef::ExprCSizeof(_) => NodeKind::ExprCSizeof,
            AnyNodeRef::ExprCAddressOf(_) => NodeKind::ExprCAddressOf,
            AnyNodeRef::ExprCNew(_) => NodeKind::ExprCNew,
            AnyNodeRef::ExprCNull(_) => NodeKind::ExprCNull,
            AnyNodeRef::ExprCGil(_) => NodeKind::ExprCGil,
            AnyNodeRef::ExprCForFromBounds(_) => NodeKind::ExprCForFromBounds,
            AnyNodeRef::ExprCCharLiteral(_) => NodeKind::ExprCCharLiteral,
            AnyNodeRef::ExprCBackquote(_) => NodeKind::ExprCBackquote,
            AnyNodeRef::InterpolatedElement(_) => NodeKind::InterpolatedElement,
            AnyNodeRef::InterpolatedStringLiteralElement(_) => {
                NodeKind::InterpolatedStringLiteralElement
            }
            AnyNodeRef::PatternMatchValue(_) => NodeKind::PatternMatchValue,
            AnyNodeRef::PatternMatchSingleton(_) => NodeKind::PatternMatchSingleton,
            AnyNodeRef::PatternMatchSequence(_) => NodeKind::PatternMatchSequence,
            AnyNodeRef::PatternMatchMapping(_) => NodeKind::PatternMatchMapping,
            AnyNodeRef::PatternMatchClass(_) => NodeKind::PatternMatchClass,
            AnyNodeRef::PatternMatchStar(_) => NodeKind::PatternMatchStar,
            AnyNodeRef::PatternMatchAs(_) => NodeKind::PatternMatchAs,
            AnyNodeRef::PatternMatchOr(_) => NodeKind::PatternMatchOr,
            AnyNodeRef::CTypeName(_) => NodeKind::CTypeName,
            AnyNodeRef::CTypeQualified(_) => NodeKind::CTypeQualified,
            AnyNodeRef::CTypeGrouped(_) => NodeKind::CTypeGrouped,
            AnyNodeRef::CTypeTuple(_) => NodeKind::CTypeTuple,
            AnyNodeRef::CTypeTemplated(_) => NodeKind::CTypeTemplated,
            AnyNodeRef::CTypeMemoryView(_) => NodeKind::CTypeMemoryView,
            AnyNodeRef::CTypeNested(_) => NodeKind::CTypeNested,
            AnyNodeRef::CDeclaratorName(_) => NodeKind::CDeclaratorName,
            AnyNodeRef::CDeclaratorOperator(_) => NodeKind::CDeclaratorOperator,
            AnyNodeRef::CDeclaratorPointer(_) => NodeKind::CDeclaratorPointer,
            AnyNodeRef::CDeclaratorQualified(_) => NodeKind::CDeclaratorQualified,
            AnyNodeRef::CDeclaratorReference(_) => NodeKind::CDeclaratorReference,
            AnyNodeRef::CDeclaratorArray(_) => NodeKind::CDeclaratorArray,
            AnyNodeRef::CDeclaratorFunction(_) => NodeKind::CDeclaratorFunction,
            AnyNodeRef::CDeclaratorGrouped(_) => NodeKind::CDeclaratorGrouped,
            AnyNodeRef::ExceptHandler(_) => NodeKind::ExceptHandler,
            AnyNodeRef::InterpolatedStringFormatSpec(_) => NodeKind::InterpolatedStringFormatSpec,
            AnyNodeRef::CTypeId(_) => NodeKind::CTypeId,
            AnyNodeRef::CTypeKeyword(_) => NodeKind::CTypeKeyword,
            AnyNodeRef::CParameter(_) => NodeKind::CParameter,
            AnyNodeRef::CParameterType(_) => NodeKind::CParameterType,
            AnyNodeRef::CExceptionSpec(_) => NodeKind::CExceptionSpec,
            AnyNodeRef::CEnumItem(_) => NodeKind::CEnumItem,
            AnyNodeRef::CTemplateParam(_) => NodeKind::CTemplateParam,
            AnyNodeRef::CClassOptions(_) => NodeKind::CClassOptions,
            AnyNodeRef::PatternArguments(_) => NodeKind::PatternArguments,
            AnyNodeRef::PatternKeyword(_) => NodeKind::PatternKeyword,
            AnyNodeRef::Comprehension(_) => NodeKind::Comprehension,
            AnyNodeRef::Arguments(_) => NodeKind::Arguments,
            AnyNodeRef::Parameters(_) => NodeKind::Parameters,
            AnyNodeRef::Parameter(_) => NodeKind::Parameter,
            AnyNodeRef::Keyword(_) => NodeKind::Keyword,
            AnyNodeRef::Alias(_) => NodeKind::Alias,
            AnyNodeRef::WithItem(_) => NodeKind::WithItem,
            AnyNodeRef::MatchCase(_) => NodeKind::MatchCase,
            AnyNodeRef::Decorator(_) => NodeKind::Decorator,
            AnyNodeRef::ElifElseClause(_) => NodeKind::ElifElseClause,
            AnyNodeRef::TypeParams(_) => NodeKind::TypeParams,
            AnyNodeRef::TypeParam(_) => NodeKind::TypeParam,
            AnyNodeRef::FString(_) => NodeKind::FString,
            AnyNodeRef::TString(_) => NodeKind::TString,
            AnyNodeRef::StringLiteral(_) => NodeKind::StringLiteral,
            AnyNodeRef::BytesLiteral(_) => NodeKind::BytesLiteral,
            AnyNodeRef::Identifier(_) => NodeKind::Identifier,
        }
    }
}

/// See also [Module](https://docs.python.org/3/library/ast.html#ast.Module)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ModModule {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// See also [Module](https://docs.python.org/3/library/ast.html#ast.Module)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ModExpression {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub body: Box<Expr>,
}

/// See also [FunctionDef](https://docs.python.org/3/library/ast.html#ast.FunctionDef)
/// and [AsyncFunctionDef](https://docs.python.org/3/library/ast.html#ast.AsyncFunctionDef).
///
/// This type differs from the original Python AST, as it collapses the synchronous and asynchronous variants into a single type.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtFunctionDef {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub is_async: bool,
    pub decorator_list: thin_vec::ThinVec<crate::Decorator>,
    pub name: crate::Identifier,
    pub type_params: Option<Box<crate::TypeParams>>,
    pub parameters: Box<crate::Parameters>,
    pub returns: Option<Box<Expr>>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// See also [ClassDef](https://docs.python.org/3/library/ast.html#ast.ClassDef)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtClassDef {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub decorator_list: thin_vec::ThinVec<crate::Decorator>,
    pub name: crate::Identifier,
    pub type_params: Option<Box<crate::TypeParams>>,
    pub arguments: Option<Box<crate::Arguments>>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// See also [Return](https://docs.python.org/3/library/ast.html#ast.Return)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtReturn {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Option<Box<Expr>>,
}

/// See also [Delete](https://docs.python.org/3/library/ast.html#ast.Delete)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtDelete {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub targets: Vec<Expr>,
}

/// See also [TypeAlias](https://docs.python.org/3/library/ast.html#ast.TypeAlias)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtTypeAlias {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub name: Box<Expr>,
    pub type_params: Option<Box<crate::TypeParams>>,
    pub value: Box<Expr>,
}

/// See also [Assign](https://docs.python.org/3/library/ast.html#ast.Assign)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtAssign {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub targets: Vec<Expr>,
    pub value: Box<Expr>,
}

/// See also [AugAssign](https://docs.python.org/3/library/ast.html#ast.AugAssign)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtAugAssign {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub target: Box<Expr>,
    pub op: crate::Operator,
    pub value: Box<Expr>,
}

/// See also [AnnAssign](https://docs.python.org/3/library/ast.html#ast.AnnAssign)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtAnnAssign {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub target: Box<Expr>,
    pub annotation: Box<Expr>,
    pub value: Option<Box<Expr>>,
    pub simple: bool,
}

/// See also [For](https://docs.python.org/3/library/ast.html#ast.For)
/// and [AsyncFor](https://docs.python.org/3/library/ast.html#ast.AsyncFor).
///
/// This type differs from the original Python AST, as it collapses the synchronous and asynchronous variants into a single type.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtFor {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub is_async: bool,
    pub target: Box<Expr>,
    pub iter: Box<Expr>,
    pub body: thin_vec::ThinVec<Stmt>,
    pub orelse: thin_vec::ThinVec<Stmt>,
}

/// See also [While](https://docs.python.org/3/library/ast.html#ast.While)
/// and [AsyncWhile](https://docs.python.org/3/library/ast.html#ast.AsyncWhile).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtWhile {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub test: Box<Expr>,
    pub body: thin_vec::ThinVec<Stmt>,
    pub orelse: thin_vec::ThinVec<Stmt>,
}

/// See also [If](https://docs.python.org/3/library/ast.html#ast.If)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtIf {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub test: Box<Expr>,
    pub body: thin_vec::ThinVec<Stmt>,
    pub elif_else_clauses: Vec<crate::ElifElseClause>,
}

/// See also [With](https://docs.python.org/3/library/ast.html#ast.With)
/// and [AsyncWith](https://docs.python.org/3/library/ast.html#ast.AsyncWith).
///
/// This type differs from the original Python AST, as it collapses the synchronous and asynchronous variants into a single type.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtWith {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub is_async: bool,
    pub items: Vec<crate::WithItem>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// See also [Match](https://docs.python.org/3/library/ast.html#ast.Match)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtMatch {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub subject: Box<Expr>,
    pub cases: Vec<crate::MatchCase>,
}

/// See also [Raise](https://docs.python.org/3/library/ast.html#ast.Raise)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtRaise {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub exc: Option<Box<Expr>>,
    pub cause: Option<Box<Expr>>,
}

/// See also [Try](https://docs.python.org/3/library/ast.html#ast.Try)
/// and [TryStar](https://docs.python.org/3/library/ast.html#ast.TryStar)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtTry {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub body: thin_vec::ThinVec<Stmt>,
    pub handlers: Vec<crate::ExceptHandler>,
    pub orelse: thin_vec::ThinVec<Stmt>,
    pub finalbody: thin_vec::ThinVec<Stmt>,
}

/// See also [Assert](https://docs.python.org/3/library/ast.html#ast.Assert)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtAssert {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub test: Box<Expr>,
    pub msg: Option<Box<Expr>>,
}

/// See also [Import](https://docs.python.org/3/library/ast.html#ast.Import)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtImport {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub names: Vec<crate::Alias>,
    pub is_lazy: bool,
}

/// See also [ImportFrom](https://docs.python.org/3/library/ast.html#ast.ImportFrom)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtImportFrom {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub module: Option<crate::Identifier>,
    pub names: Vec<crate::Alias>,
    pub level: u32,
    pub is_lazy: bool,
}

/// A Cython `cimport` statement.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCImport {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub names: Vec<crate::Alias>,
}

/// A Cython `from ... cimport` statement.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCImportFrom {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub module: Option<crate::Identifier>,
    pub names: Vec<crate::Alias>,
    pub level: u32,
}

/// A C variable or function declaration without a body.
///
/// ```cython
/// cdef int x, *p, buf[10]
/// cdef readonly double ratio
/// cdef extern from "x.h":
///     int printf(const char *fmt, ...)
/// ```
///
/// See [cdef statement](https://docs.cython.org/en/stable/userguide/language_basics.html#the-cdef-statement)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCDecl {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CDeclPayload>,
}

/// A `cdef` or `cpdef` function definition with a body.
///
/// ```cython
/// cdef inline int clamp(int v, int lo, int hi) except? -1 nogil:
///     return v
/// cpdef double area(double r):
///     return 3.14 * r * r
/// ```
///
/// See [cdef statement](https://docs.cython.org/en/stable/userguide/language_basics.html#the-cdef-statement)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCFunctionDef {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CFunctionDefPayload>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// A `cdef` block that applies modifiers to every declaration in its suite.
///
/// ```cython
/// cdef:
///     int a
///     double b
///
/// cdef nogil:
///     void helper()
/// ```
///
/// See [cdef statement](https://docs.cython.org/en/stable/userguide/language_basics.html#the-cdef-statement)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCDefBlock {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub decorator_list: thin_vec::ThinVec<crate::Decorator>,
    pub visibility: crate::CVisibility,
    pub api: bool,
    pub nogil: bool,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// A block of declarations taken from a C or C++ header.
///
/// ```cython
/// cdef extern from "stdlib.h" nogil:
///     void *malloc(size_t)
///
/// cdef extern from "<vector>" namespace "std":
///     cdef cppclass vector[T]:
///         pass
/// ```
///
/// See [cdef extern](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCExtern {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CExternPayload>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// A `ctypedef` that gives a new name to an existing type.
///
/// ```cython
/// ctypedef unsigned long ulong
/// ctypedef int (*callback)(void *, int) except -1 nogil
/// ctypedef public api double real_t
/// ```
///
/// See [ctypedef](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCTypedef {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub decorator_list: thin_vec::ThinVec<crate::Decorator>,
    pub base_type: Box<CType>,
    pub declarators: thin_vec::ThinVec<CDeclarator>,
    pub visibility: crate::CVisibility,
    pub api: bool,
}

/// A C `struct` or `union`, including packed and forward-declaration forms.
///
/// ```cython
/// cdef struct Point:
///     int x
///     int y
///
/// cdef packed struct Header:
///     char tag
///     int len
///
/// cdef union Value "value_t":
///     int i
///     double d
/// ```
///
/// See [struct](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCStruct {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CStructPayload>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// A C or C++ enum.
///
/// ```cython
/// cdef enum Color:
///     RED
///     GREEN = 2
///
/// cdef enum: ANON_A, ANON_B          # anonymous, and written on one line
///
/// cpdef enum class Flavour(unsigned int):
///     """Exposed to Python as an IntEnum."""
///     SWEET = 1
/// ```
///
/// See [enum](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCEnum {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CEnumPayload>,
}

/// A fused type: a compile-time set of types that Cython specializes a function over.
///
/// ```cython
/// ctypedef fused number:
///     int
///     double
///     float complex
/// ```
///
/// See [fused types](https://docs.cython.org/en/stable/userguide/fusedtypes.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCFused {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub name: crate::Identifier,
    pub types: thin_vec::ThinVec<crate::CTypeId>,
    pub is_ctypedef: bool,
}

/// A C++ class declaration.
///
/// ```cython
/// cdef extern from "<vector>" namespace "std":
///     cdef cppclass vector[T, Alloc=*](Base) nogil:
///         ctypedef T value_type
///         T& operator[](size_t)
///         void push_back(T&)
/// ```
///
/// See [C++ classes](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCppClass {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CppClassPayload>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// An extension type: a class implemented as a C struct.
///
/// ```cython
/// cdef class Vector:
///     cdef double x, y
///
/// cdef class Sub(Vector):
///     pass
/// ```
///
/// See [extension types](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCClassDef {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CClassDefPayload>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// A legacy property block inside an extension type.
///
/// ```cython
/// cdef class Shape:
///     property area:
///         def __get__(self):
///             return self._area
///         def __set__(self, v):
///             self._area = v
/// ```
///
/// See [properties](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCProperty {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub name: crate::Identifier,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// `include` textually splices another file at parse time.
///
/// ```cython
/// include "shared_declarations.pxi"
/// ```
///
/// See [include](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCInclude {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub path: Box<crate::CPathLiteral>,
}

/// A `DEF` constant, which Cython evaluates while parsing.
///
/// ```cython
/// DEF BUFFER_SIZE = 1024
/// ```
///
/// See [DEF statements](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCompileTimeDef {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub name: crate::Identifier,
    pub value: Box<Expr>,
}

/// A compile-time conditional, which selects one branch during parsing.
///
/// ```cython
/// IF UNAME_SYSNAME == "Windows":
///     cdef extern from "windows.h":
///         pass
/// ELIF HAVE_POSIX:
///     cdef extern from "unistd.h":
///         pass
/// ELSE:
///     pass
/// ```
///
/// See [IF statements](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCompileTimeIf {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub test: Box<Expr>,
    pub body: thin_vec::ThinVec<Stmt>,
    pub elif_else_clauses: thin_vec::ThinVec<crate::ElifElseClause>,
}

/// A Pyrex-era counted loop with explicit numeric bounds.
///
/// ```cython
/// for i from 0 <= i < n:
///     work(i)
/// for i from n > i >= 0 by 2:
///     work(i)
/// for 0 <= i < n:
///     work(i)
/// ```
///
/// See [for loops](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCForFrom {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CForFromPayload>,
    pub body: thin_vec::ThinVec<Stmt>,
    pub orelse: thin_vec::ThinVec<Stmt>,
}

/// A `with template` wrapper around a C declaration.
///
/// ```cython
/// with template[T]:
///     cdef void swap(T&, T&)
/// ```
///
/// See [templates](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCWithTemplate {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub templates: thin_vec::ThinVec<crate::Identifier>,
    pub body: thin_vec::ThinVec<Stmt>,
}

/// Python 2 syntax that Cython accepts at `language_level=2`, kept as its source text.
///
/// ```cython
/// print "hello"
/// ```
///
/// See [Cython language levels](https://cython.readthedocs.io/en/stable/src/userguide/source_files_and_compilation.html#compiler-directives)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtCOpaque {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<str>,
    pub operands: thin_vec::ThinVec<Expr>,
}

/// See also [Global](https://docs.python.org/3/library/ast.html#ast.Global)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtGlobal {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub names: Vec<crate::Identifier>,
}

/// See also [Nonlocal](https://docs.python.org/3/library/ast.html#ast.Nonlocal)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtNonlocal {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub names: Vec<crate::Identifier>,
}

/// See also [Expr](https://docs.python.org/3/library/ast.html#ast.Expr)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtExpr {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<Expr>,
}

/// See also [Pass](https://docs.python.org/3/library/ast.html#ast.Pass)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtPass {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
}

/// See also [Break](https://docs.python.org/3/library/ast.html#ast.Break)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtBreak {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
}

/// See also [Continue](https://docs.python.org/3/library/ast.html#ast.Continue)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtContinue {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
}

/// An AST node used to represent a IPython escape command at the statement level.
///
/// For example,
/// ```python
/// %matplotlib inline
/// ```
///
/// ## Terminology
///
/// Escape commands are special IPython syntax which starts with a token to identify
/// the escape kind followed by the command value itself. [Escape kind] are the kind
/// of escape commands that are recognized by the token: `%`, `%%`, `!`, `!!`,
/// `?`, `??`, `/`, `;`, and `,`.
///
/// Help command (or Dynamic Object Introspection as it's called) are the escape commands
/// of the kind `?` and `??`. For example, `?str.replace`. Help end command are a subset
/// of Help command where the token can be at the end of the line i.e., after the value.
/// For example, `str.replace?`.
///
/// Here's where things get tricky. I'll divide the help end command into two types for
/// better understanding:
/// 1. Strict version: The token is _only_ at the end of the line. For example,
///    `str.replace?` or `str.replace??`.
/// 2. Combined version: Along with the `?` or `??` token, which are at the end of the
///    line, there are other escape kind tokens that are present at the start as well.
///    For example, `%matplotlib?` or `%%timeit?`.
///
/// Priority comes into picture for the "Combined version" mentioned above. How do
/// we determine the escape kind if there are tokens on both side of the value, i.e., which
/// token to choose? The Help end command always takes priority over any other token which
/// means that if there is `?`/`??` at the end then that is used to determine the kind.
/// For example, in `%matplotlib?` the escape kind is determined using the `?` token
/// instead of `%` token.
///
/// ## Syntax
///
/// `<IpyEscapeKind><Command value>`
///
/// The simplest form is an escape kind token followed by the command value. For example,
/// `%matplotlib inline`, `/foo`, `!pwd`, etc.
///
/// `<Command value><IpyEscapeKind ("?" or "??")>`
///
/// The help end escape command would be the reverse of the above syntax. Here, the
/// escape kind token can only be either `?` or `??` and it is at the end of the line.
/// For example, `str.replace?`, `math.pi??`, etc.
///
/// `<IpyEscapeKind><Command value><EscapeKind ("?" or "??")>`
///
/// The final syntax is the combined version of the above two. For example, `%matplotlib?`,
/// `%%timeit??`, etc.
///
/// [Escape kind]: crate::IpyEscapeKind
///
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct StmtIpyEscapeCommand {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub kind: crate::IpyEscapeKind,
    pub value: Box<str>,
}

/// See also [BoolOp](https://docs.python.org/3/library/ast.html#ast.BoolOp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprBoolOp {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub op: crate::BoolOp,
    pub values: Vec<Expr>,
}

/// See also [NamedExpr](https://docs.python.org/3/library/ast.html#ast.NamedExpr)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprNamed {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub target: Box<Expr>,
    pub value: Box<Expr>,
}

/// See also [BinOp](https://docs.python.org/3/library/ast.html#ast.BinOp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprBinOp {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub left: Box<Expr>,
    pub op: crate::Operator,
    pub right: Box<Expr>,
}

/// See also [UnaryOp](https://docs.python.org/3/library/ast.html#ast.UnaryOp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprUnaryOp {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub op: crate::UnaryOp,
    pub operand: Box<Expr>,
}

/// See also [Lambda](https://docs.python.org/3/library/ast.html#ast.Lambda)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprLambda {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub parameters: Option<Box<crate::Parameters>>,
    pub body: Box<Expr>,
}

/// See also [IfExp](https://docs.python.org/3/library/ast.html#ast.IfExp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprIf {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub test: Box<Expr>,
    pub body: Box<Expr>,
    pub orelse: Box<Expr>,
}

/// See also [Dict](https://docs.python.org/3/library/ast.html#ast.Dict)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprDict {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub items: Vec<crate::DictItem>,
}

/// See also [Set](https://docs.python.org/3/library/ast.html#ast.Set)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprSet {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub elts: Vec<Expr>,
}

/// See also [ListComp](https://docs.python.org/3/library/ast.html#ast.ListComp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprListComp {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub elt: Box<Expr>,
    pub generators: Vec<crate::Comprehension>,
}

/// See also [SetComp](https://docs.python.org/3/library/ast.html#ast.SetComp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprSetComp {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub elt: Box<Expr>,
    pub generators: Vec<crate::Comprehension>,
}

/// See also [DictComp](https://docs.python.org/3/library/ast.html#ast.DictComp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprDictComp {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub key: Option<Box<Expr>>,
    pub value: Box<Expr>,
    pub generators: Box<[crate::Comprehension]>,
}

/// See also [GeneratorExp](https://docs.python.org/3/library/ast.html#ast.GeneratorExp)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprGenerator {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub elt: Box<Expr>,
    pub generators: Vec<crate::Comprehension>,
    pub parenthesized: bool,
}

/// See also [Await](https://docs.python.org/3/library/ast.html#ast.Await)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprAwait {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<Expr>,
}

/// See also [Yield](https://docs.python.org/3/library/ast.html#ast.Yield)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprYield {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Option<Box<Expr>>,
}

/// See also [YieldFrom](https://docs.python.org/3/library/ast.html#ast.YieldFrom)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprYieldFrom {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<Expr>,
}

/// A comparison or chain of comparisons.
///
/// `operands` contains all operands in source order, including the leftmost operand.
/// For example, `a < b <= c` has operands `[a, b, c]` and operators `[Lt, LtE]`.
/// There is at least one operator, and `operands.len() == ops.len() + 1`.
///
/// See also [Compare](https://docs.python.org/3/library/ast.html#ast.Compare).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCompare {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub ops: Box<[crate::CmpOp]>,
    pub operands: Box<[Expr]>,
}

/// A call expression whose end offset is derived from its arguments.
///
/// The parser and error-recovery code must ensure that the call and its arguments
/// end at the same offset.
///
/// See also [Call](https://docs.python.org/3/library/ast.html#ast.Call)
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCall {
    pub node_index: crate::AtomicNodeIndex,
    pub range_start: ruff_text_size::TextSize,
    pub func: Box<Expr>,
    pub arguments: crate::Arguments,
}

/// An AST node that represents either a single-part f-string literal
/// or an implicitly concatenated f-string literal.
///
/// This type differs from the original Python AST `JoinedStr` in that it
/// doesn't join the implicitly concatenated parts into a single string. Instead,
/// it keeps them separate and provide various methods to access the parts.
///
/// See also [JoinedStr](https://docs.python.org/3/library/ast.html#ast.JoinedStr)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprFString {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: crate::FStringValue,
}

/// An AST node that represents either a single-part t-string literal
/// or an implicitly concatenated t-string literal.
///
/// This type differs from the original Python AST `TemplateStr` in that it
/// doesn't join the implicitly concatenated parts into a single string. Instead,
/// it keeps them separate and provide various methods to access the parts.
///
/// See also [TemplateStr](https://docs.python.org/3/library/ast.html#ast.TemplateStr)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprTString {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: crate::TStringValue,
}

/// An AST node that represents either a single-part string literal
/// or an implicitly concatenated string literal.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprStringLiteral {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: crate::StringLiteralValue,
}

/// An AST node that represents either a single-part bytestring literal
/// or an implicitly concatenated bytestring literal.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprBytesLiteral {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: crate::BytesLiteralValue,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprNumberLiteral {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: crate::Number,
    pub suffix: crate::CIntSuffix,
}

#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprBooleanLiteral {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprNoneLiteral {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
}

#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprEllipsisLiteral {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
}

/// See also [Attribute](https://docs.python.org/3/library/ast.html#ast.Attribute)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprAttribute {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<Expr>,
    pub attr: crate::Identifier,
    pub ctx: crate::ExprContext,
}

/// See also [Subscript](https://docs.python.org/3/library/ast.html#ast.Subscript)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprSubscript {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<Expr>,
    pub slice: Box<Expr>,
    pub ctx: crate::ExprContext,
}

/// See also [Starred](https://docs.python.org/3/library/ast.html#ast.Starred)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprStarred {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<Expr>,
    pub ctx: crate::ExprContext,
}

/// See also [Name](https://docs.python.org/3/library/ast.html#ast.Name)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprName {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub id: Name,
    pub ctx: crate::ExprContext,
}

/// See also [List](https://docs.python.org/3/library/ast.html#ast.List)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprList {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub elts: Vec<Expr>,
    pub ctx: crate::ExprContext,
}

/// See also [Tuple](https://docs.python.org/3/library/ast.html#ast.Tuple)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprTuple {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub elts: Vec<Expr>,
    pub ctx: crate::ExprContext,
    pub parenthesized: bool,
}

/// See also [Slice](https://docs.python.org/3/library/ast.html#ast.Slice)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprSlice {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub lower: Option<Box<Expr>>,
    pub upper: Option<Box<Expr>>,
    pub step: Option<Box<Expr>>,
}

/// An AST node used to represent a IPython escape command at the expression level.
///
/// For example,
/// ```python
/// dir = !pwd
/// ```
///
/// Here, the escape kind can only be `!` or `%` otherwise it is a syntax error.
///
/// For more information related to terminology and syntax of escape commands,
/// see [`StmtIpyEscapeCommand`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprIpyEscapeCommand {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub kind: crate::IpyEscapeKind,
    pub value: Box<str>,
}

/// A Cython cast expression.
///
/// ```cython
/// x = <int>y
/// p = <void*>obj
/// s = <object?>ptr
/// ```
///
/// See [casting](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCCast {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base_type: Box<CType>,
    pub declarator: Box<CDeclarator>,
    pub value: Box<Expr>,
    pub typecheck: bool,
}

/// `sizeof` applied to a type or expression.
///
/// ```cython
/// n = sizeof(int)
/// m = sizeof(x)
/// k = sizeof(int*)
/// ```
///
/// See [sizeof](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCSizeof {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub operand: Box<crate::CSizeofOperand>,
}

/// The address-of operator `&`.
///
/// ```cython
/// p = &x
/// q = &arr[0]
/// ```
///
/// See [operators](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCAddressOf {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub operand: Box<Expr>,
}

/// C++ `new` allocation.
///
/// ```cython
/// v = new vector[int]()
/// p = new Point(1, 2)
/// ```
///
/// See [C++ language](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCNew {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base_type: Box<CType>,
    pub arguments: Box<crate::Arguments>,
}

/// The C null pointer literal `NULL`.
///
/// ```cython
/// cdef void *p = NULL
/// ```
///
/// See [literals](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCNull {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
}

/// `nogil` or `gil` as a context manager.
///
/// ```cython
/// with nogil:
///     compute()
/// with gil:
///     callback()
/// with nogil(condition):
///     compute()
/// ```
///
/// See [context managers](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCGil {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub state: crate::CGilState,
    pub condition: Option<Box<Expr>>,
}

/// The bounds of a Cython counted comprehension.
///
/// ```cython
/// [i for i from 0 <= i < n]
/// [i for 0 <= i < n]
/// ```
///
/// See [counted loops](https://docs.cython.org/en/stable/src/userguide/language_basics.html#loops)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCForFromBounds {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub payload: Box<crate::CForFromBounds>,
}

/// A C character literal with `c` prefix.
///
/// ```cython
/// cdef char newline = c'\n'
/// ```
///
/// See [literals](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCCharLiteral {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<str>,
}

/// A Cython backquote expression, which calls the operand's `__repr__` without
/// looking up the name `repr`. Comma-separated operands form a tuple.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct ExprCBackquote {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub operand: Box<Expr>,
}

/// See also [MatchValue](https://docs.python.org/3/library/ast.html#ast.MatchValue)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchValue {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: Box<Expr>,
}

/// See also [MatchSingleton](https://docs.python.org/3/library/ast.html#ast.MatchSingleton)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchSingleton {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub value: crate::Singleton,
}

/// See also [MatchSequence](https://docs.python.org/3/library/ast.html#ast.MatchSequence)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchSequence {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub patterns: Vec<Pattern>,
}

/// See also [MatchMapping](https://docs.python.org/3/library/ast.html#ast.MatchMapping)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchMapping {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub items: Vec<crate::MappingPatternItem>,
}

/// See also [MatchClass](https://docs.python.org/3/library/ast.html#ast.MatchClass)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchClass {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub cls: Box<Expr>,
    pub arguments: crate::PatternArguments,
}

/// See also [MatchStar](https://docs.python.org/3/library/ast.html#ast.MatchStar)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchStar {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub name: Option<crate::Identifier>,
}

/// See also [MatchAs](https://docs.python.org/3/library/ast.html#ast.MatchAs)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchAs {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub pattern: Option<Box<Pattern>>,
    pub name: Option<crate::Identifier>,
}

/// See also [MatchOr](https://docs.python.org/3/library/ast.html#ast.MatchOr)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct PatternMatchOr {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub patterns: Vec<Pattern>,
}

/// A named base type, optionally qualified by signedness and length keywords.
///
/// ```cython
/// cdef unsigned long long n
/// cdef np.ndarray arr
/// cdef double complex z
/// ```
///
/// See [type keywords](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeName {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub path: Box<[crate::Identifier]>,
    pub name: Option<crate::Identifier>,
    pub signedness: crate::CSignedness,
    pub longness: crate::cython::CLongness,
    pub is_complex: bool,
    pub is_basic: bool,
}

/// `const` and/or `volatile` qualifiers applied to a base type.
///
/// ```cython
/// cdef const char *s
/// cdef volatile int v
/// ```
///
/// See [type qualifiers](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeQualified {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base_type: Box<CType>,
    pub is_const: bool,
    pub is_volatile: bool,
}

/// A parenthesised base type with abstract declarator.
///
/// ```cython
/// cdef (int*) p
/// ctypedef (double) real
/// ```
///
/// See [declarators](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeGrouped {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base_type: Option<Box<CType>>,
    pub declarator: Box<CDeclarator>,
}

/// A C tuple type.
///
/// ```cython
/// cdef (int, double) point = (1, 2.0)
/// ```
///
/// See [tuple types](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeTuple {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub components: Box<[crate::CTypeId]>,
}

/// C++ template type arguments.
///
/// ```cython
/// cdef vector[int] v
/// cdef map[string, vector[int]] m
/// cdef np.ndarray[double, ndim=2] a
/// ```
///
/// See [templates](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeTemplated {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base_type: Box<CType>,
    pub arguments: Box<[crate::CTypeArgument]>,
    pub keywords: Box<[crate::CTypeKeyword]>,
}

/// A typed memoryview slice.
///
/// ```cython
/// cdef int[:, ::1] view
/// cdef double[::1] row
/// ```
///
/// See [memoryviews](https://docs.cython.org/en/stable/userguide/memoryviews.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeMemoryView {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base_type: Box<CType>,
    pub axes: Box<[Expr]>,
}

/// A type named inside another type.
///
/// ```cython
/// cdef vector[int].iterator it
/// ```
///
/// See [nested types](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeNested {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base_type: Box<CType>,
    pub name: crate::Identifier,
}

/// The leaf of a declarator: a name with optional C name and default value.
///
/// ```cython
/// cdef int x
/// cdef int y "actual_c_name"
/// cdef void f(int a=1)
/// ```
///
/// See [declarators](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorName {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub name: Option<crate::Identifier>,
    pub cname: Option<Box<crate::StringLiteral>>,
    pub default: Option<Box<Expr>>,
    pub calling_convention: crate::CCallingConvention,
}

/// A C++ operator overload name.
///
/// ```cython
/// cdef extern from "<vector>" namespace "std":
///     cdef cppclass vector[T]:
///         bint operator==(vector[T]&)
///         T& operator[](size_t)
///         bint operator bool()
/// ```
///
/// See [operators](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorOperator {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub op: Box<str>,
}

/// A pointer declarator.
///
/// ```cython
/// cdef int *a
/// cdef int* b
/// cdef char **argv
/// ```
///
/// See [pointers](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorPointer {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base: Box<CDeclarator>,
    pub written_as_double: bool,
    pub calling_convention: crate::CCallingConvention,
}

/// `const` and/or `restrict` qualifiers on a pointer.
///
/// ```cython
/// cdef int * const p
/// cdef char * restrict buf
/// ```
///
/// See [qualifiers](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorQualified {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base: Box<CDeclarator>,
    pub is_const: bool,
    pub is_restrict: bool,
}

/// A C++ lvalue or rvalue reference.
///
/// ```cython
/// cdef extern from "x.h":
///     void take(int& x)
///     void consume(vector[int]&& v)
/// ```
///
/// See [references](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorReference {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base: Box<CDeclarator>,
    pub is_rvalue: bool,
    pub calling_convention: crate::CCallingConvention,
}

/// An array declarator.
///
/// ```cython
/// cdef int buf[10]
/// cdef int grid[N][M]
/// cdef int unsized[]
/// ```
///
/// See [arrays](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorArray {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base: Box<CDeclarator>,
    pub dimension: Option<Box<Expr>>,
}

/// A function declarator with parameter list and exception/GIL modifiers.
///
/// ```cython
/// cdef int divide(int a, int b) except? -1 nogil
/// ctypedef void (*callback)(void*) noexcept nogil
/// cdef extern from "x.h":
///     int printf(const char *fmt, ...)
/// ```
///
/// See [function declarations](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[expect(
    clippy::struct_excessive_bools,
    reason = "these flags are independent pieces of syntax"
)]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorFunction {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub base: Box<CDeclarator>,
    pub parameters: Box<[crate::CParameter]>,
    pub has_varargs: bool,
    pub exception: Option<Box<crate::CExceptionSpec>>,
    pub nogil: bool,
    pub with_gil: bool,
    pub is_const_method: bool,
}

/// A parenthesised declarator.
///
/// ```cython
/// cdef int (*fp)(int)      # pointer to a function returning int
/// cdef int *fp2(int)       # function returning a pointer to int
/// ```
///
/// See [declarators](https://docs.cython.org/en/stable/userguide/language_basics.html)
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclaratorGrouped {
    pub node_index: crate::AtomicNodeIndex,
    pub range: ruff_text_size::TextRange,
    pub inner: Box<CDeclarator>,
}

impl ModModule {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ModModule {
            body,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_body(body);
    }
}

impl ModExpression {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ModExpression {
            body,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(body);
    }
}

impl StmtFunctionDef {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtFunctionDef {
            is_async: _,
            decorator_list,
            name,
            type_params,
            parameters,
            returns,
            body,
            range: _,
            node_index: _,
        } = self;

        for elm in decorator_list {
            visitor.visit_decorator(elm);
        }
        visitor.visit_identifier(name);

        if let Some(type_params) = type_params {
            visitor.visit_type_params(type_params);
        }

        visitor.visit_parameters(parameters);

        if let Some(returns) = returns {
            visitor.visit_annotation(returns);
        }

        visitor.visit_body(body);
    }
}

impl StmtClassDef {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtClassDef {
            decorator_list,
            name,
            type_params,
            arguments,
            body,
            range: _,
            node_index: _,
        } = self;

        for elm in decorator_list {
            visitor.visit_decorator(elm);
        }
        visitor.visit_identifier(name);

        if let Some(type_params) = type_params {
            visitor.visit_type_params(type_params);
        }

        if let Some(arguments) = arguments {
            visitor.visit_arguments(arguments);
        }

        visitor.visit_body(body);
    }
}

impl StmtReturn {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtReturn {
            value,
            range: _,
            node_index: _,
        } = self;

        if let Some(value) = value {
            visitor.visit_expr(value);
        }
    }
}

impl StmtDelete {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtDelete {
            targets,
            range: _,
            node_index: _,
        } = self;

        for elm in targets {
            visitor.visit_expr(elm);
        }
    }
}

impl StmtTypeAlias {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtTypeAlias {
            name,
            type_params,
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(name);

        if let Some(type_params) = type_params {
            visitor.visit_type_params(type_params);
        }

        visitor.visit_expr(value);
    }
}

impl StmtAssign {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtAssign {
            targets,
            value,
            range: _,
            node_index: _,
        } = self;

        for elm in targets {
            visitor.visit_expr(elm);
        }
        visitor.visit_expr(value);
    }
}

impl StmtAugAssign {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtAugAssign {
            target,
            op,
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(target);
        visitor.visit_operator(op);
        visitor.visit_expr(value);
    }
}

impl StmtAnnAssign {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtAnnAssign {
            target,
            annotation,
            value,
            simple: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(target);
        visitor.visit_annotation(annotation);

        if let Some(value) = value {
            visitor.visit_expr(value);
        }
    }
}

impl StmtFor {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtFor {
            is_async: _,
            target,
            iter,
            body,
            orelse,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(target);
        visitor.visit_expr(iter);
        visitor.visit_body(body);
        visitor.visit_body(orelse);
    }
}

impl StmtWhile {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtWhile {
            test,
            body,
            orelse,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(test);
        visitor.visit_body(body);
        visitor.visit_body(orelse);
    }
}

impl StmtIf {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtIf {
            test,
            body,
            elif_else_clauses,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(test);
        visitor.visit_body(body);

        for elm in elif_else_clauses {
            visitor.visit_elif_else_clause(elm);
        }
    }
}

impl StmtWith {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtWith {
            is_async: _,
            items,
            body,
            range: _,
            node_index: _,
        } = self;

        for elm in items {
            visitor.visit_with_item(elm);
        }
        visitor.visit_body(body);
    }
}

impl StmtMatch {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtMatch {
            subject,
            cases,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(subject);

        for elm in cases {
            visitor.visit_match_case(elm);
        }
    }
}

impl StmtRaise {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtRaise {
            exc,
            cause,
            range: _,
            node_index: _,
        } = self;

        if let Some(exc) = exc {
            visitor.visit_expr(exc);
        }

        if let Some(cause) = cause {
            visitor.visit_expr(cause);
        }
    }
}

impl StmtTry {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtTry {
            body,
            handlers,
            orelse,
            finalbody,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_body(body);

        for elm in handlers {
            visitor.visit_except_handler(elm);
        }
        visitor.visit_body(orelse);
        visitor.visit_body(finalbody);
    }
}

impl StmtAssert {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtAssert {
            test,
            msg,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(test);

        if let Some(msg) = msg {
            visitor.visit_expr(msg);
        }
    }
}

impl StmtImport {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtImport {
            names,
            is_lazy: _,
            range: _,
            node_index: _,
        } = self;

        for elm in names {
            visitor.visit_alias(elm);
        }
    }
}

impl StmtImportFrom {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtImportFrom {
            module,
            names,
            level: _,
            is_lazy: _,
            range: _,
            node_index: _,
        } = self;

        if let Some(module) = module {
            visitor.visit_identifier(module);
        }

        for elm in names {
            visitor.visit_alias(elm);
        }
    }
}

impl StmtCImport {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCImport {
            names,
            range: _,
            node_index: _,
        } = self;

        for elm in names {
            visitor.visit_alias(elm);
        }
    }
}

impl StmtCImportFrom {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCImportFrom {
            module,
            names,
            level: _,
            range: _,
            node_index: _,
        } = self;

        if let Some(module) = module {
            visitor.visit_identifier(module);
        }

        for elm in names {
            visitor.visit_alias(elm);
        }
    }
}

impl StmtCDefBlock {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCDefBlock {
            decorator_list,
            visibility: _,
            api: _,
            nogil: _,
            body,
            range: _,
            node_index: _,
        } = self;

        for elm in decorator_list {
            visitor.visit_decorator(elm);
        }
        visitor.visit_body(body);
    }
}

impl StmtCTypedef {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCTypedef {
            decorator_list,
            base_type,
            declarators,
            visibility: _,
            api: _,
            range: _,
            node_index: _,
        } = self;

        for elm in decorator_list {
            visitor.visit_decorator(elm);
        }
        visitor.visit_c_type(base_type);

        for elm in declarators {
            visitor.visit_c_declarator(elm);
        }
    }
}

impl StmtCFused {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCFused {
            name,
            types,
            is_ctypedef: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_identifier(name);

        for elm in types {
            visitor.visit_c_type_id(elm);
        }
    }
}

impl StmtCProperty {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCProperty {
            name,
            body,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_identifier(name);
        visitor.visit_body(body);
    }
}

impl StmtCInclude {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCInclude {
            path,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_path_literal(path);
    }
}

impl StmtCompileTimeDef {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCompileTimeDef {
            name,
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_identifier(name);
        visitor.visit_expr(value);
    }
}

impl StmtCompileTimeIf {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCompileTimeIf {
            test,
            body,
            elif_else_clauses,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(test);
        visitor.visit_body(body);

        for elm in elif_else_clauses {
            visitor.visit_elif_else_clause(elm);
        }
    }
}

impl StmtCWithTemplate {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCWithTemplate {
            templates,
            body,
            range: _,
            node_index: _,
        } = self;

        for elm in templates {
            visitor.visit_identifier(elm);
        }
        visitor.visit_body(body);
    }
}

impl StmtCOpaque {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtCOpaque {
            value: _,
            operands: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl StmtGlobal {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtGlobal {
            names,
            range: _,
            node_index: _,
        } = self;

        for elm in names {
            visitor.visit_identifier(elm);
        }
    }
}

impl StmtNonlocal {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtNonlocal {
            names,
            range: _,
            node_index: _,
        } = self;

        for elm in names {
            visitor.visit_identifier(elm);
        }
    }
}

impl StmtExpr {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtExpr {
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(value);
    }
}

impl StmtPass {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtPass {
            range: _,
            node_index: _,
        } = self;
    }
}

impl StmtBreak {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtBreak {
            range: _,
            node_index: _,
        } = self;
    }
}

impl StmtContinue {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtContinue {
            range: _,
            node_index: _,
        } = self;
    }
}

impl StmtIpyEscapeCommand {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let StmtIpyEscapeCommand {
            kind: _,
            value: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprNamed {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprNamed {
            target,
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(target);
        visitor.visit_expr(value);
    }
}

impl ExprBinOp {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprBinOp {
            left,
            op,
            right,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(left);
        visitor.visit_operator(op);
        visitor.visit_expr(right);
    }
}

impl ExprUnaryOp {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprUnaryOp {
            op,
            operand,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_unary_op(op);
        visitor.visit_expr(operand);
    }
}

impl ExprLambda {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprLambda {
            parameters,
            body,
            range: _,
            node_index: _,
        } = self;

        if let Some(parameters) = parameters {
            visitor.visit_parameters(parameters);
        }

        visitor.visit_expr(body);
    }
}

impl ExprIf {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprIf {
            test,
            body,
            orelse,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(body);
        visitor.visit_expr(test);
        visitor.visit_expr(orelse);
    }
}

impl ExprSet {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprSet {
            elts,
            range: _,
            node_index: _,
        } = self;

        for elm in elts {
            visitor.visit_expr(elm);
        }
    }
}

impl ExprListComp {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprListComp {
            elt,
            generators,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(elt);

        for elm in generators {
            visitor.visit_comprehension(elm);
        }
    }
}

impl ExprSetComp {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprSetComp {
            elt,
            generators,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(elt);

        for elm in generators {
            visitor.visit_comprehension(elm);
        }
    }
}

impl ExprDictComp {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprDictComp {
            key,
            value,
            generators,
            range: _,
            node_index: _,
        } = self;

        if let Some(key) = key {
            visitor.visit_expr(key);
        }

        visitor.visit_expr(value);

        for elm in generators {
            visitor.visit_comprehension(elm);
        }
    }
}

impl ExprGenerator {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprGenerator {
            elt,
            generators,
            parenthesized: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(elt);

        for elm in generators {
            visitor.visit_comprehension(elm);
        }
    }
}

impl ExprAwait {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprAwait {
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(value);
    }
}

impl ExprYield {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprYield {
            value,
            range: _,
            node_index: _,
        } = self;

        if let Some(value) = value {
            visitor.visit_expr(value);
        }
    }
}

impl ExprYieldFrom {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprYieldFrom {
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(value);
    }
}

impl ExprCall {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCall {
            range_start: _,
            func,
            arguments,
            node_index: _,
        } = self;
        visitor.visit_expr(func);
        visitor.visit_arguments(arguments);
    }
}

impl ExprNumberLiteral {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprNumberLiteral {
            value: _,
            suffix: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprBooleanLiteral {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprBooleanLiteral {
            value: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprNoneLiteral {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprNoneLiteral {
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprEllipsisLiteral {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprEllipsisLiteral {
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprAttribute {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprAttribute {
            value,
            attr,
            ctx: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(value);
        visitor.visit_identifier(attr);
    }
}

impl ExprSubscript {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprSubscript {
            value,
            slice,
            ctx: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(value);
        visitor.visit_expr(slice);
    }
}

impl ExprStarred {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprStarred {
            value,
            ctx: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(value);
    }
}

impl ExprName {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprName {
            id: _,
            ctx: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprList {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprList {
            elts,
            ctx: _,
            range: _,
            node_index: _,
        } = self;

        for elm in elts {
            visitor.visit_expr(elm);
        }
    }
}

impl ExprTuple {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprTuple {
            elts,
            ctx: _,
            parenthesized: _,
            range: _,
            node_index: _,
        } = self;

        for elm in elts {
            visitor.visit_expr(elm);
        }
    }
}

impl ExprSlice {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprSlice {
            lower,
            upper,
            step,
            range: _,
            node_index: _,
        } = self;

        if let Some(lower) = lower {
            visitor.visit_expr(lower);
        }

        if let Some(upper) = upper {
            visitor.visit_expr(upper);
        }

        if let Some(step) = step {
            visitor.visit_expr(step);
        }
    }
}

impl ExprIpyEscapeCommand {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprIpyEscapeCommand {
            kind: _,
            value: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprCCast {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCCast {
            base_type,
            declarator,
            value,
            typecheck: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_type(base_type);
        visitor.visit_c_declarator(declarator);
        visitor.visit_expr(value);
    }
}

impl ExprCSizeof {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCSizeof {
            operand,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_sizeof_operand(operand);
    }
}

impl ExprCAddressOf {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCAddressOf {
            operand,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(operand);
    }
}

impl ExprCNew {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCNew {
            base_type,
            arguments,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_type(base_type);
        visitor.visit_arguments(arguments);
    }
}

impl ExprCNull {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCNull {
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprCGil {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCGil {
            state: _,
            condition,
            range: _,
            node_index: _,
        } = self;

        if let Some(condition) = condition {
            visitor.visit_expr(condition);
        }
    }
}

impl ExprCCharLiteral {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCCharLiteral {
            value: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl ExprCBackquote {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ExprCBackquote {
            operand,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(operand);
    }
}

impl PatternMatchValue {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternMatchValue {
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(value);
    }
}

impl PatternMatchSingleton {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternMatchSingleton {
            value,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_singleton(value);
    }
}

impl PatternMatchSequence {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternMatchSequence {
            patterns,
            range: _,
            node_index: _,
        } = self;

        for elm in patterns {
            visitor.visit_pattern(elm);
        }
    }
}

impl PatternMatchClass {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternMatchClass {
            cls,
            arguments,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_expr(cls);
        visitor.visit_pattern_arguments(arguments);
    }
}

impl PatternMatchStar {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternMatchStar {
            name,
            range: _,
            node_index: _,
        } = self;

        if let Some(name) = name {
            visitor.visit_identifier(name);
        }
    }
}

impl PatternMatchAs {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternMatchAs {
            pattern,
            name,
            range: _,
            node_index: _,
        } = self;

        if let Some(pattern) = pattern {
            visitor.visit_pattern(pattern);
        }

        if let Some(name) = name {
            visitor.visit_identifier(name);
        }
    }
}

impl PatternMatchOr {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternMatchOr {
            patterns,
            range: _,
            node_index: _,
        } = self;

        for elm in patterns {
            visitor.visit_pattern(elm);
        }
    }
}

impl CTypeName {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeName {
            path,
            name,
            signedness: _,
            longness: _,
            is_complex: _,
            is_basic: _,
            range: _,
            node_index: _,
        } = self;

        for elm in path {
            visitor.visit_identifier(elm);
        }

        if let Some(name) = name {
            visitor.visit_identifier(name);
        }
    }
}

impl CTypeQualified {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeQualified {
            base_type,
            is_const: _,
            is_volatile: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_type(base_type);
    }
}

impl CTypeGrouped {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeGrouped {
            base_type,
            declarator,
            range: _,
            node_index: _,
        } = self;

        if let Some(base_type) = base_type {
            visitor.visit_c_type(base_type);
        }

        visitor.visit_c_declarator(declarator);
    }
}

impl CTypeTuple {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeTuple {
            components,
            range: _,
            node_index: _,
        } = self;

        for elm in components {
            visitor.visit_c_type_id(elm);
        }
    }
}

impl CTypeTemplated {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeTemplated {
            base_type,
            arguments,
            keywords,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_type(base_type);

        for elm in arguments {
            visitor.visit_c_type_argument(elm);
        }

        for elm in keywords {
            visitor.visit_c_type_keyword(elm);
        }
    }
}

impl CTypeMemoryView {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeMemoryView {
            base_type,
            axes,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_type(base_type);

        for elm in axes {
            visitor.visit_expr(elm);
        }
    }
}

impl CTypeNested {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeNested {
            base_type,
            name,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_type(base_type);
        visitor.visit_identifier(name);
    }
}

impl CDeclaratorName {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorName {
            name,
            cname,
            default,
            calling_convention: _,
            range: _,
            node_index: _,
        } = self;

        if let Some(name) = name {
            visitor.visit_identifier(name);
        }

        if let Some(cname) = cname {
            visitor.visit_string_literal(cname);
        }

        if let Some(default) = default {
            visitor.visit_expr(default);
        }
    }
}

impl CDeclaratorOperator {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorOperator {
            op: _,
            range: _,
            node_index: _,
        } = self;
    }
}

impl CDeclaratorPointer {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorPointer {
            base,
            written_as_double: _,
            calling_convention: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_declarator(base);
    }
}

impl CDeclaratorQualified {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorQualified {
            base,
            is_const: _,
            is_restrict: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_declarator(base);
    }
}

impl CDeclaratorReference {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorReference {
            base,
            is_rvalue: _,
            calling_convention: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_declarator(base);
    }
}

impl CDeclaratorArray {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorArray {
            base,
            dimension,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_declarator(base);

        if let Some(dimension) = dimension {
            visitor.visit_expr(dimension);
        }
    }
}

impl CDeclaratorFunction {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorFunction {
            base,
            parameters,
            has_varargs: _,
            exception,
            nogil: _,
            with_gil: _,
            is_const_method: _,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_declarator(base);

        for elm in parameters {
            visitor.visit_c_parameter(elm);
        }

        if let Some(exception) = exception {
            visitor.visit_c_exception_spec(exception);
        }
    }
}

impl CDeclaratorGrouped {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CDeclaratorGrouped {
            inner,
            range: _,
            node_index: _,
        } = self;
        visitor.visit_c_declarator(inner);
    }
}
