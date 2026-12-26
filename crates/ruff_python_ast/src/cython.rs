//! Supporting types for Cython extensions to the Python AST.
//!
//! A C declaration splits into a **base type** (shared by all names) and **declarators**
//! (per-name wrappers). For example, in `cdef int *a, b[10]`, the base type is `int` and
//! the declarators are `*a` and `b[10]`.

use ruff_text_size::{Ranged, TextRange};
use thin_vec::ThinVec;

use crate::visitor::source_order::SourceOrderVisitor;
use crate::{
    AtomicNodeIndex, BytesLiteral, CDeclarator, CDeclaratorArray, CDeclaratorFunction,
    CDeclaratorGrouped, CDeclaratorName, CDeclaratorPointer, CDeclaratorQualified,
    CDeclaratorReference, CType, CmpOp, Decorator, Expr, ExprName, ExprStringLiteral, Identifier,
    StringLiteral,
};

/// How a C declaration is exposed outside the generated module.
///
/// Written as the soft keywords `extern`, `public` and `readonly` after `cdef`, as in
/// `cdef public double ratio`. A declaration with no such keyword is [`CVisibility::Private`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CVisibility {
    #[default]
    Private,
    Extern,
    Public,
    Readonly,
}

impl CVisibility {
    pub const fn as_str(self) -> &'static str {
        match self {
            CVisibility::Private => "",
            CVisibility::Extern => "extern",
            CVisibility::Public => "public",
            CVisibility::Readonly => "readonly",
        }
    }
}

/// The `signed` / `unsigned` prefix of a C base type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CSignedness {
    #[default]
    Unspecified,
    Signed,
    Unsigned,
}

impl CSignedness {
    pub const fn as_str(self) -> &'static str {
        match self {
            CSignedness::Unspecified => "",
            CSignedness::Signed => "signed",
            CSignedness::Unsigned => "unsigned",
        }
    }
}

/// A platform calling convention attached to a function declarator.
///
/// These are the Windows spellings `__stdcall`, `__cdecl` and `__fastcall`. Cython parses them
/// wherever a declarator name may appear but only accepts them on functions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CCallingConvention {
    #[default]
    Unspecified,
    Cdecl,
    Stdcall,
    Fastcall,
}

impl CCallingConvention {
    pub const fn as_str(self) -> &'static str {
        match self {
            CCallingConvention::Unspecified => "",
            CCallingConvention::Cdecl => "__cdecl",
            CCallingConvention::Stdcall => "__stdcall",
            CCallingConvention::Fastcall => "__fastcall",
        }
    }
}

/// Which keyword introduced a C declaration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CDefKind {
    /// `cdef`: visible only to C.
    #[default]
    Cdef,
    /// `cpdef`: a C declaration that also gets a Python-visible wrapper.
    Cpdef,
    /// No keyword of its own, because an enclosing block such as `cdef:` or `cdef extern from`
    /// already supplied one.
    Implicit,
}

impl CDefKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            CDefKind::Cdef => "cdef",
            CDefKind::Cpdef => "cpdef",
            CDefKind::Implicit => "",
        }
    }
}

/// Whether an aggregate definition is a `struct` or a `union`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CStructKind {
    #[default]
    Struct,
    Union,
}

/// Whether an enum is a plain C enum or one of the C++ scoped forms.
///
/// Only the scoped forms may declare an underlying type, as in `cpdef enum class Flavour(int):`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CEnumScope {
    #[default]
    Unscoped,
    /// `enum class`
    Class,
    /// `enum struct`
    Struct,
}

/// The placeholder default value a `.pxd` file may give a parameter.
///
/// A `.pxd` declares a signature without its body, so it cannot repeat the real default. `=*` means
/// "this parameter has some default"; `=?` additionally means the default may be absent in a
/// specialization.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CPxdDefault {
    #[default]
    Unspecified,
    /// `=*`
    Star,
    /// `=?`
    Question,
}

/// The `not None` / `or None` suffix on a Python-object parameter.
///
/// `def f(dict d not None)` makes Cython emit a type check that rejects `None`; `or None` opts back
/// into accepting it when a compiler directive made the check the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CNoneCheck {
    #[default]
    Unspecified,
    /// `not None`
    NotNone,
    /// `or None`
    OrNone,
}

/// The C length specifier for integer types.
///
/// - `Short` represents `short`, as in `short int`.
/// - `Unspecified` (default) is for neither `short`, `long`, nor `long long`.
/// - `Long` represents `long`, as in `long int`.
/// - `LongLong` represents `long long`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CLongness {
    /// `short` keyword, e.g. `short int`.
    Short,
    /// Neither `short`, `long`, nor `long long`.
    #[default]
    Unspecified,
    /// `long` keyword, e.g. `long int`.
    Long,
    /// `long long` keywords, e.g. `long long int`.
    LongLong,
}

impl CLongness {
    pub const fn as_str(self) -> &'static str {
        match self {
            CLongness::Short => "short",
            CLongness::Unspecified => "",
            CLongness::Long => "long",
            CLongness::LongLong => "long long",
        }
    }
}

/// Whether a `with` item asks for the GIL or gives it up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CGilState {
    #[default]
    Gil,
    NoGil,
}

/// The C integer suffix written on a numeric literal, as in `10UL` or `1LL`.
///
/// The suffix does not change the literal's value, so
/// [`ExprNumberLiteral::value`](crate::ExprNumberLiteral::value) holds the number with the suffix
/// already removed and this field records what was dropped. Only the meaning of the suffix is
/// recorded, so `10ul`, `10lu` and `10UL` are all [`CIntSuffix::UnsignedLong`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CIntSuffix {
    /// No suffix, which is the only possibility in Python code.
    #[default]
    None,
    /// `U`: unsigned
    Unsigned,
    /// `L`: one long
    Long,
    /// `LL`: two longs
    LongLong,
    /// `UL`: unsigned with one long
    UnsignedLong,
    /// `ULL`: unsigned with two longs
    UnsignedLongLong,
}

impl CIntSuffix {
    pub const fn as_str(self) -> &'static str {
        match self {
            CIntSuffix::None => "",
            CIntSuffix::Unsigned => "U",
            CIntSuffix::Long => "L",
            CIntSuffix::LongLong => "LL",
            CIntSuffix::UnsignedLong => "UL",
            CIntSuffix::UnsignedLongLong => "ULL",
        }
    }
}

/// An argument inside the brackets of a templated or buffer type, such as `vector[int]` or
/// `np.ndarray[double, ndim=2]`.
///
/// Cython decides per argument whether it is a type or an ordinary expression, so this is a sum
/// rather than one or the other.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CTypeArgument {
    Type(Box<CTypeId>),
    Value(Box<Expr>),
}

impl Ranged for CTypeArgument {
    fn range(&self) -> TextRange {
        match self {
            CTypeArgument::Type(type_id) => type_id.range(),
            CTypeArgument::Value(expr) => expr.range(),
        }
    }
}

impl CTypeArgument {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            CTypeArgument::Type(type_id) => visitor.visit_c_type_id(type_id),
            CTypeArgument::Value(expr) => visitor.visit_expr(expr),
        }
    }
}

/// The operand of `sizeof(...)`, which may name a type or evaluate an expression.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CSizeofOperand {
    Type(Box<CTypeId>),
    Value(Box<Expr>),
}

impl Ranged for CSizeofOperand {
    fn range(&self) -> TextRange {
        match self {
            CSizeofOperand::Type(type_id) => type_id.range(),
            CSizeofOperand::Value(expr) => expr.range(),
        }
    }
}

impl CSizeofOperand {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        match self {
            CSizeofOperand::Type(type_id) => visitor.visit_c_type_id(type_id),
            CSizeofOperand::Value(expr) => visitor.visit_expr(expr),
        }
    }
}

/// The C++ exception-handling function named after `except +`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CPlusHandler {
    /// `except +*`: let Cython pick the mapping.
    Star,
    /// `except +MyError`: call `MyError()` to raise.
    Name(Identifier),
}

/// How a C function signals that it raised a Python exception.
///
/// C has no exceptions, so a `cdef` function that may raise has to report it through its return
/// value. These are the forms Cython accepts for saying how.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CExceptionKind {
    /// `noexcept`: the function never propagates an exception.
    NoExcept,
    /// `except *`: always check for an exception after the call.
    Star,
    /// `except -1` and `except? -1`.
    ///
    /// `check` is true for the `?` spelling, which means the value is also a legitimate result, so
    /// an extra `PyErr_Occurred` check is needed to tell the two apart.
    Value { value: Box<Expr>, check: bool },
    /// `except +`, `except +*` and `except +MyError`: translate a C++ exception into a Python one.
    Plus { handler: Option<CPlusHandler> },
}

/// An exception specification on a C function signature, such as `except? -1` or `noexcept`.
///
/// This is a node of its own rather than a bare enum so that it carries a range: `except` and the
/// value may be separated by comments, and the formatter needs to know where the clause starts and
/// ends.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CExceptionSpec {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    pub kind: CExceptionKind,
}

impl CExceptionSpec {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CExceptionSpec {
            range: _,
            node_index: _,
            kind,
        } = self;
        match kind {
            CExceptionKind::NoExcept | CExceptionKind::Star => {}
            CExceptionKind::Value { value, check: _ } => visitor.visit_expr(value),
            CExceptionKind::Plus { handler } => match handler {
                None | Some(CPlusHandler::Star) => {}
                Some(CPlusHandler::Name(name)) => visitor.visit_identifier(name),
            },
        }
    }
}

/// A base type paired with an abstract or concrete declarator: C's notion of a *type-id*.
///
/// This is the form a type takes when it is written on its own rather than as part of a
/// declaration, as in a cast (`<int*>p`), a `sizeof` operand, a C tuple component or a template
/// argument. The declarator is usually nameless (see [`CDeclaratorName`](crate::CDeclaratorName)),
/// but it still has to be there so that the `*` in `int*` has somewhere to live.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeId {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    /// The base type. `None` when no type was written.
    pub base_type: Option<Box<CType>>,
    pub declarator: CDeclarator,
}

impl CTypeId {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeId {
            range: _,
            node_index: _,
            base_type,
            declarator,
        } = self;
        if let Some(base_type) = base_type {
            visitor.visit_c_type(base_type);
        }
        visitor.visit_c_declarator(declarator);
    }
}

/// A keyword argument inside the brackets of a buffer type, as in the `ndim=2` of
/// `np.ndarray[double, ndim=2]`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTypeKeyword {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    pub name: Identifier,
    pub value: CTypeArgument,
}

impl CTypeKeyword {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTypeKeyword {
            range: _,
            node_index: _,
            name,
            value,
        } = self;
        visitor.visit_identifier(name);
        visitor.visit_c_type_argument(value);
    }
}

/// One parameter of a C signature: a `cdef` function, a function pointer, a `ctypedef` or a
/// `cppclass` method.
///
/// This is separate from the Python [`Parameter`](crate::Parameter) because a C parameter may be
/// *nameless* (`cdef void g(int*)` declares a parameter with no name at all), and because its type
/// is a base type plus a declarator rather than an annotation expression. A `def` function written
/// in a `.pyx` file keeps using `Parameter`, which carries its C type in
/// [`Parameter::cython`](crate::Parameter::cython).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CParameter {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    /// `None` when the same production is reused for a parameter written without a C type.
    pub base_type: Option<Box<CType>>,
    pub declarator: Box<CDeclarator>,
    /// A PEP 484 style `: T` annotation, which Cython accepts alongside the C type.
    pub annotation: Option<Box<Expr>>,
    pub default: Option<Box<Expr>>,
    pub pxd_default: CPxdDefault,
    pub none_check: CNoneCheck,
    pub kw_only: bool,
    pub pos_only: bool,
}

impl CParameter {
    /// Returns the parameter's name, including an untyped parameter whose name the parser stores
    /// as its base type, or `None` for an abstract declarator.
    pub fn name(&self) -> Option<&Identifier> {
        if let Some(name) = self.declarator.name() {
            return Some(name);
        }
        self.implicit_name()
    }

    /// Returns the name of an untyped parameter whose name the parser stores as its base type.
    pub fn implicit_name(&self) -> Option<&Identifier> {
        let CDeclarator::Name(CDeclaratorName { name: None, .. }) = self.declarator.as_ref() else {
            return None;
        };
        let Some(CType::Name(base_type)) = self.base_type.as_deref() else {
            return None;
        };
        if !base_type.path.is_empty()
            || base_type.is_basic
            || base_type.is_complex
            || base_type.signedness != CSignedness::Unspecified
            || base_type.longness != CLongness::Unspecified
        {
            return None;
        }
        base_type.name.as_ref()
    }

    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CParameter {
            range: _,
            node_index: _,
            base_type,
            declarator,
            annotation,
            default,
            pxd_default: _,
            none_check: _,
            kw_only: _,
            pos_only: _,
        } = self;
        if let Some(base_type) = base_type {
            visitor.visit_c_type(base_type);
        }
        visitor.visit_c_declarator(declarator);
        if let Some(annotation) = annotation {
            visitor.visit_annotation(annotation);
        }
        if let Some(default) = default {
            visitor.visit_expr(default);
        }
    }
}

/// The Cython half of a parameter in a `def` signature.
///
/// A `def` function in a `.pyx` file may give its parameters C types, as in
/// `def encode(char *s, int n, object obj not None)`. The name and default stay on the Python
/// [`Parameter`](crate::Parameter); everything Cython-specific lives here and is reached through a
/// single `Option<Box<_>>`, so Python code pays one null pointer and no allocation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CParameterType {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    pub base_type: Option<Box<CType>>,
    /// Carries the pointer, array and reference structure that wraps the parameter's name. `None`
    /// when the parameter is a plain name with only a base type in front of it.
    pub declarator: Option<Box<CDeclarator>>,
    pub none_check: CNoneCheck,
}

impl CParameterType {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CParameterType {
            range: _,
            node_index: _,
            base_type,
            declarator,
            none_check: _,
        } = self;
        if let Some(base_type) = base_type {
            visitor.visit_c_type(base_type);
        }
        if let Some(declarator) = declarator {
            visitor.visit_c_declarator(declarator);
        }
    }
}

/// One `NAME ["cname"] [= value]` entry in a C enum body.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CEnumItem {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    pub name: Identifier,
    /// The `"..."` spelling to use in the generated C, as in `SOUR "SOUR_C" = 2`.
    pub cname: Option<Box<StringLiteral>>,
    pub value: Option<Expr>,
}

impl CEnumItem {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CEnumItem {
            range: _,
            node_index: _,
            name,
            cname,
            value,
        } = self;
        visitor.visit_identifier(name);
        if let Some(cname) = cname {
            visitor.visit_string_literal(cname);
        }
        if let Some(value) = value {
            visitor.visit_expr(value);
        }
    }
}

/// One template parameter of a `cppclass`, as in the `T` and `Alloc=*` of
/// `cppclass vector[T, Alloc=*]`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CTemplateParam {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    pub name: Identifier,
    /// False for the `T=*` spelling, which marks the parameter as having a default.
    pub required: bool,
}

impl CTemplateParam {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CTemplateParam {
            range: _,
            node_index: _,
            name,
            required: _,
        } = self;
        visitor.visit_identifier(name);
    }
}

/// The bracketed options of an extension type, as in
/// `[object PyListObject, type PyList_Type, check_size ignore]`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CClassOptions {
    pub range: TextRange,
    pub node_index: AtomicNodeIndex,
    /// The C struct that holds instances, introduced by `object`.
    pub objstruct_name: Option<Identifier>,
    /// The C variable holding the type object, introduced by `type`.
    pub typeobj_name: Option<Identifier>,
    /// Cython only accepts `ignore`, `warn` or `error` here, but the parser stores whatever was
    /// written and leaves rejecting the rest to a lint rule, so that a typo still produces a
    /// well-formed tree.
    pub check_size: Option<Identifier>,
}

impl CClassOptions {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let CClassOptions {
            range: _,
            node_index: _,
            objstruct_name,
            typeobj_name,
            check_size,
        } = self;
        // Cython accepts the options in any order, so `[type PyFoo_Type, object PyFooObject]` is
        // as valid as the reverse. Visiting the fields in declaration order would therefore not
        // always be source order, which would misattach comments; sort by position instead.
        let mut options = [
            objstruct_name.as_ref(),
            typeobj_name.as_ref(),
            check_size.as_ref(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        options.sort_by_key(|option| Ranged::start(*option));
        for option in options {
            visitor.visit_identifier(option);
        }
    }
}

/// The payload of [`StmtCDecl`](crate::StmtCDecl).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CDeclPayload {
    /// The base type written before the declarators. `None` when no type was written.
    pub base_type: Option<Box<CType>>,
    /// One declarator per name introduced by this declaration. `cdef int *a, b[10]` has two.
    pub declarators: ThinVec<CDeclarator>,
    pub decorator_list: ThinVec<Decorator>,
    pub kind: CDefKind,
    pub visibility: CVisibility,
    pub api: bool,
    /// How many times `inline` was written. Cython accepts a repeated `inline` and keeps each
    /// occurrence in its parse tree, so the count is preserved. Every `inline` takes at least
    /// six bytes of source and Ruff rejects sources of 4 GiB or more, so a `u32` cannot saturate.
    pub inline_count: u32,
}

/// The payload of [`StmtCFunctionDef`](crate::StmtCFunctionDef).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CFunctionDefPayload {
    /// The base type written before the declarator, which is the function's return type.
    /// `None` when no return type was written.
    pub return_type: Option<Box<CType>>,
    /// Holds the function's name, its parameters, its exception specification and its GIL
    /// modifiers. A C function has no `->` return annotation; Cython reports one as an error and
    /// then ignores it, so there is nothing else to store.
    pub declarator: CDeclarator,
    pub decorator_list: ThinVec<Decorator>,
    pub kind: CDefKind,
    pub visibility: CVisibility,
    pub api: bool,
    /// How many times `inline` was written; see [`CDeclPayload::inline_count`].
    pub inline_count: u32,
}

/// The file name of an `include`, or the header of a `cdef extern from` block.
///
/// Cython reads it as text even when it is written as a byte string (`p_string_literal(s, 'u')`),
/// so `include b"helpers.pxi"` names the same file as `include "helpers.pxi"`. The literal is kept
/// as written so that formatting does not change it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub enum CPathLiteral {
    String(StringLiteral),
    Bytes(BytesLiteral),
}

impl CPathLiteral {
    /// Returns the name as Cython reads it: the bytes of a byte string become the code points with
    /// the same numbers.
    pub fn to_str(&self) -> std::borrow::Cow<'_, str> {
        match self {
            CPathLiteral::String(string) => std::borrow::Cow::Borrowed(&string.value),
            CPathLiteral::Bytes(bytes) => {
                std::borrow::Cow::Owned(bytes.value.iter().copied().map(char::from).collect())
            }
        }
    }
}

impl Ranged for CPathLiteral {
    fn range(&self) -> TextRange {
        match self {
            CPathLiteral::String(string) => string.range(),
            CPathLiteral::Bytes(bytes) => bytes.range(),
        }
    }
}

/// The payload of [`StmtCExtern`](crate::StmtCExtern).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CExternPayload {
    /// The header to include. `None` for `cdef extern from *:`, which declares things that have no
    /// header.
    pub include_file: Option<Box<CPathLiteral>>,
    /// The C++ namespace the declarations live in, from `namespace "std"`.
    pub namespace: Option<Box<StringLiteral>>,
    /// A leading string in the body of a `cdef extern from` block is *not* a docstring: Cython
    /// copies it into the generated C file unchanged. Reformatting, re-indenting or re-quoting it
    /// would change the C that gets compiled.
    pub verbatim: Option<Box<ExprStringLiteral>>,
    pub nogil: bool,
    /// True for the Pyrex-era spelling `cdef import from "x.h":`, which means the same thing as
    /// `cdef extern from`.
    pub is_legacy_import: bool,
}

/// The payload of [`StmtCStruct`](crate::StmtCStruct).
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "these flags are independent pieces of syntax"
)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CStructPayload {
    /// Decorators written above it. Cython accepts them on a member of a `cppclass` body but
    /// ignores them; they are kept so that formatting does not drop source.
    pub decorator_list: ThinVec<Decorator>,
    pub name: Identifier,
    pub cname: Option<Box<StringLiteral>>,
    pub kind: CStructKind,
    /// `cdef packed struct Header:`. Only `struct` may be packed.
    pub packed: bool,
    pub visibility: CVisibility,
    pub api: bool,
    pub is_ctypedef: bool,
    /// False for a forward declaration such as `ctypedef struct Opaque`, which has no `:` at all.
    /// This is not the same as an empty body: `cdef struct S: pass` has a body.
    pub has_body: bool,
}

/// The payload of [`StmtCEnum`](crate::StmtCEnum).
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "these flags are independent pieces of syntax"
)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CEnumPayload {
    /// Decorators written above it. Cython accepts them on a member of a `cppclass` body but
    /// ignores them; they are kept so that formatting does not drop source.
    pub decorator_list: ThinVec<Decorator>,
    /// `None` for an anonymous enum, which exists only to introduce its constants.
    pub name: Option<Identifier>,
    pub cname: Option<Box<StringLiteral>>,
    /// The parenthesised underlying type, which only a scoped enum may declare.
    pub underlying_type: Option<CType>,
    pub items: ThinVec<CEnumItem>,
    pub doc: Option<Box<ExprStringLiteral>>,
    pub scoped_kind: CEnumScope,
    /// `cpdef enum`, which additionally generates a Python-visible enum.
    pub create_wrapper: bool,
    /// True for the one-line spelling `cdef enum: A, B`, which cannot carry a docstring.
    pub single_line: bool,
    pub visibility: CVisibility,
    pub api: bool,
    pub is_ctypedef: bool,
}

/// The payload of [`StmtCppClass`](crate::StmtCppClass).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CppClassPayload {
    /// Decorators written above it. Cython accepts them on a member of a `cppclass` body but
    /// ignores them; they are kept so that formatting does not drop source.
    pub decorator_list: ThinVec<Decorator>,
    pub name: Identifier,
    pub cname: Option<Box<StringLiteral>>,
    /// `None` when no bracket was written at all, which is different from an empty bracket.
    pub templates: Option<ThinVec<CTemplateParam>>,
    /// Base classes are base types, not Python expressions, and may not be keyword arguments.
    pub bases: ThinVec<CTypeId>,
    pub nogil: bool,
    pub has_body: bool,
}

/// The payload of [`StmtCClassDef`](crate::StmtCClassDef).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CClassDefPayload {
    /// The dotted prefix of the class name, as in the `__builtin__` of
    /// `ctypedef class __builtin__.list:`. Empty for an ordinary `cdef class C:`.
    pub module_path: Box<[Identifier]>,
    pub name: Identifier,
    /// The `as` alias, as in `cdef extern class builtins.Exception [...] as Exc`.
    pub as_name: Option<Identifier>,
    /// The base classes, as in `cdef class Derived(Base):`.
    ///
    /// Cython parses these as a positional argument list, so more than one is accepted
    /// syntactically even though an extension type may ultimately have only one base. Empty when
    /// the class names no bases; whether that was written as `cdef class C:` or as the redundant
    /// `cdef class C():` is recoverable only from the source text, like the other collapsed
    /// spellings described in the qualifier-order invariant.
    pub bases: ThinVec<CTypeId>,
    pub options: Option<CClassOptions>,
    pub decorator_list: ThinVec<Decorator>,
    pub visibility: CVisibility,
    pub api: bool,
    pub is_ctypedef: bool,
    pub has_body: bool,
}

/// The payload of [`StmtCForFrom`](crate::StmtCForFrom).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CForFromPayload {
    pub target: Expr,
    pub bound1: Expr,
    pub relation1: CmpOp,
    pub bound2: Expr,
    pub relation2: CmpOp,
    /// The `by` clause, as in `for i from n > i >= 0 by 2:`.
    pub step: Option<Expr>,
    /// True for `for i from 0 <= i < n:`, false for the shorter `for 0 <= i < n:` which omits both
    /// `from` and the leading target.
    pub has_from: bool,
}

/// The bounds and step of a counted Cython comprehension.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
pub struct CForFromBounds {
    pub bound1: Box<Expr>,
    pub relation1: CmpOp,
    pub name: Identifier,
    pub relation2: CmpOp,
    pub bound2: Box<Expr>,
    pub step: Option<Box<Expr>>,
    pub has_from: bool,
}

impl crate::StmtCOpaque {
    /// Returns `true` if this is a Python 2 `print`, `exec` or `raise E, value` statement.
    ///
    /// These span a single logical line and bind no name, unlike the other opaque form, a `def`
    /// with a Python 2 tuple parameter, which hides the function's name and has an indented body.
    pub fn is_simple_statement(&self) -> bool {
        self.value
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next()
            .is_some_and(|keyword| matches!(keyword, "print" | "exec" | "raise"))
    }
}

impl CDeclarator {
    /// Returns the name at the leaf of this declarator, or `None` for an abstract declarator.
    pub fn name(&self) -> Option<&Identifier> {
        match self {
            CDeclarator::Name(node) => node.name.as_ref(),
            CDeclarator::Pointer(node) => node.base.name(),
            CDeclarator::Qualified(node) => node.base.name(),
            CDeclarator::Reference(node) => node.base.name(),
            CDeclarator::Array(node) => node.base.name(),
            CDeclarator::Function(node) => node.base.name(),
            CDeclarator::Grouped(node) => node.inner.name(),
            CDeclarator::Operator(_) => None,
        }
    }

    /// Returns the outermost function declarator, which holds the parameters, exception
    /// specification and GIL modifiers of a function or function pointer.
    pub fn function(&self) -> Option<&CDeclaratorFunction> {
        match self {
            CDeclarator::Function(function) => Some(function),
            CDeclarator::Name(_) | CDeclarator::Operator(_) => None,
            CDeclarator::Pointer(CDeclaratorPointer { base, .. })
            | CDeclarator::Qualified(CDeclaratorQualified { base, .. })
            | CDeclarator::Reference(CDeclaratorReference { base, .. })
            | CDeclarator::Array(CDeclaratorArray { base, .. }) => base.function(),
            CDeclarator::Grouped(CDeclaratorGrouped { inner, .. }) => inner.function(),
        }
    }

    /// Returns `true` if this declarator declares a function rather than a function pointer.
    ///
    /// The function suffix can wrap a grouped pointer declarator, as in `(*callback)(int)`. In
    /// that case the declared entity is a pointer, not a function. Walking from the leaf toward
    /// the root, and ignoring grouping nodes, the first pointer, qualifier, reference, array, or
    /// function wrapper determines the entity's kind. A function's template-parameter array is
    /// syntax rather than an array type, so it does not determine the entity's kind.
    pub fn is_function_declaration(&self) -> bool {
        self.function_declaration_wrapper().unwrap_or(false)
    }

    fn function_declaration_wrapper(&self) -> Option<bool> {
        match self {
            CDeclarator::Name(_) | CDeclarator::Operator(_) => None,
            CDeclarator::Pointer(CDeclaratorPointer { base, .. })
            | CDeclarator::Qualified(CDeclaratorQualified { base, .. })
            | CDeclarator::Reference(CDeclaratorReference { base, .. })
            | CDeclarator::Array(CDeclaratorArray { base, .. }) => {
                base.function_declaration_wrapper().or(Some(false))
            }
            CDeclarator::Function(function) => {
                let base = if self.function_template_parameters().is_some() {
                    match function.base.as_ref() {
                        CDeclarator::Array(array) => array.base.as_ref(),
                        base => base,
                    }
                } else {
                    function.base.as_ref()
                };
                base.function_declaration_wrapper().or(Some(true))
            }
            CDeclarator::Grouped(CDeclaratorGrouped { inner, .. }) => {
                inner.function_declaration_wrapper()
            }
        }
    }

    /// Returns the parameter list of the outermost function declarator.
    ///
    /// A function declarator may be wrapped, as in `cdef int (*f)(int a)`, so this descends
    /// through the wrappers rather than only matching at the top.
    pub fn parameters(&self) -> Option<&[CParameter]> {
        match self {
            CDeclarator::Function(CDeclaratorFunction { parameters, .. }) => Some(parameters),
            CDeclarator::Name(_) | CDeclarator::Operator(_) => None,
            CDeclarator::Pointer(CDeclaratorPointer { base, .. })
            | CDeclarator::Qualified(CDeclaratorQualified { base, .. })
            | CDeclarator::Reference(CDeclaratorReference { base, .. })
            | CDeclarator::Array(CDeclaratorArray { base, .. }) => base.parameters(),
            CDeclarator::Grouped(CDeclaratorGrouped { inner, .. }) => inner.parameters(),
        }
    }

    /// Returns the exception specification of the outermost function declarator.
    ///
    /// A function declarator may be wrapped, as in `cdef int (*f)(int) except? -1`, so this
    /// descends through the wrappers rather than only matching at the top.
    pub fn exception_spec(&self) -> Option<&CExceptionSpec> {
        match self {
            CDeclarator::Function(CDeclaratorFunction { exception, .. }) => exception.as_deref(),
            CDeclarator::Name(_) | CDeclarator::Operator(_) => None,
            CDeclarator::Pointer(CDeclaratorPointer { base, .. })
            | CDeclarator::Qualified(CDeclaratorQualified { base, .. })
            | CDeclarator::Reference(CDeclaratorReference { base, .. })
            | CDeclarator::Array(CDeclaratorArray { base, .. }) => base.exception_spec(),
            CDeclarator::Grouped(CDeclaratorGrouped { inner, .. }) => inner.exception_spec(),
        }
    }

    /// Returns every template parameter declared anywhere in this declarator.
    ///
    /// Cython spells a function template by putting the parameter list in brackets after the
    /// function's name, as in `cdef bint all_of[Iter](Iter a, Iter b)`. The brackets parse as an
    /// array declarator wrapped in a function declarator; C has no array of functions, so that
    /// shape is always a template. The templated declarator is often not the outermost one, as in
    /// `const T& clamp[T](const T&, const T&)`.
    pub fn template_parameters(&self) -> Vec<&ExprName> {
        let mut parameters = self.function_template_parameters().unwrap_or_default();
        match self {
            CDeclarator::Pointer(CDeclaratorPointer { base, .. })
            | CDeclarator::Qualified(CDeclaratorQualified { base, .. })
            | CDeclarator::Reference(CDeclaratorReference { base, .. })
            | CDeclarator::Array(CDeclaratorArray { base, .. })
            | CDeclarator::Function(CDeclaratorFunction { base, .. }) => {
                parameters.extend(base.template_parameters());
            }
            CDeclarator::Grouped(CDeclaratorGrouped { inner, .. }) => {
                parameters.extend(inner.template_parameters());
            }
            CDeclarator::Name(_) | CDeclarator::Operator(_) => {}
        }
        parameters
    }

    /// Returns the template parameters of this declarator if it is a function template, or `None`
    /// if it is not one. Brackets holding anything other than plain names are an array dimension.
    pub fn function_template_parameters(&self) -> Option<Vec<&ExprName>> {
        let CDeclarator::Function(function) = self else {
            return None;
        };
        let CDeclarator::Array(array) = function.base.as_ref() else {
            return None;
        };
        match array.dimension.as_deref()? {
            Expr::Name(name) => Some(vec![name]),
            Expr::Tuple(tuple) => tuple
                .elts
                .iter()
                .map(|element| element.as_name_expr())
                .collect(),
            _ => None,
        }
    }

    /// Returns `true` if this declarator contributes no text.
    ///
    /// Abstract declarators (e.g., the declarator of a cast's type, or a nameless parameter)
    /// are empty when they have no name, no C name, no default value, and no calling convention.
    pub fn is_empty(&self) -> bool {
        match self {
            CDeclarator::Name(name) => {
                name.name.is_none()
                    && name.cname.is_none()
                    && name.default.is_none()
                    && name.calling_convention == CCallingConvention::Unspecified
            }
            CDeclarator::Operator(_)
            | CDeclarator::Pointer(_)
            | CDeclarator::Qualified(_)
            | CDeclarator::Reference(_)
            | CDeclarator::Array(_)
            | CDeclarator::Function(_)
            | CDeclarator::Grouped(_) => false,
        }
    }
}
