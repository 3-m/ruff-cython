//! Structural equality and hashing for borrowed Python AST nodes.
//!
//! Two [`ComparableExpr`]s are considered equal if the underlying AST nodes have the
//! same shape, ignoring trivia (e.g., parentheses, comments, and whitespace), the
//! location in the source code, and other contextual information (e.g., whether they
//! represent reads or writes, which is typically encoded in the Python AST).
//!
//! For example, in `[(a, b) for a, b in c]`, the `(a, b)` and `a, b` expressions are
//! considered equal, despite the former being parenthesized, and despite the former
//! being a write ([`ast::ExprContext::Store`]) and the latter being a read
//! ([`ast::ExprContext::Load`]).
//!
//! Similarly, `"a" "b"` and `"ab"` would be considered equal, despite the former being
//! an implicit concatenation of string literals, as these expressions are considered to
//! have the same shape in that they evaluate to the same value.

use crate as ast;
use crate::{Expr, Number};
use std::borrow::Cow;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// Use `compare_enum!(Wrapper(AstEnum) { ... })` to compare borrowed AST nodes
/// by their structural fields. Listing the fields once keeps the wrapper's
/// `PartialEq`, `Hash`, and `Debug` implementations in sync. Equality checks
/// the variants before reading either node's fields.
///
/// List every variant of `AstEnum`. For example, `ComparableStmt` uses both
/// forms of entry.
///
/// - `Return => stmt_return_fields` delegates to a function taking
///   `&ast::StmtReturn` and returning `Option<ComparableExpr<'_>>`. Only the
///   return value participates in comparison.
/// - `Pass(ast::StmtPass { range: _, node_index: _ })` compares just the
///   variant. Any two `pass` statements are structurally equal.
///
/// Destructure the node exhaustively in the helper or the inline pattern so
/// that adding an AST field forces a decision about whether to compare it.
macro_rules! compare_enum {
    ($key:ident($ast:ident) {
        $($variant:ident $(($ignored:pat))? $(=> $fields:ident)?,)*
    }) => {
        impl PartialEq for $key<'_> {
            fn eq(&self, other: &Self) -> bool {
                match self.0 {
                    $(
                        $(ast::$ast::$variant(left) => match other.0 {
                            ast::$ast::$variant(right) => $fields(left) == $fields(right),
                            _ => false,
                        },)?
                        $(ast::$ast::$variant($ignored) => matches!(other.0, ast::$ast::$variant(_)),)?
                    )*
                }
            }
        }

        impl Eq for $key<'_> {}

        impl Hash for $key<'_> {
            fn hash<H: Hasher>(&self, state: &mut H) {
                std::mem::discriminant::<ast::$ast>(&self.0).hash(state);
                match self.0 {
                    $(
                        $(ast::$ast::$variant(node) => $fields(node).hash(state),)?
                        $(ast::$ast::$variant($ignored) => {},)?
                    )*
                }
            }
        }

        impl fmt::Debug for $key<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self.0 {
                    $(
                        $(ast::$ast::$variant(node) => f
                            .debug_tuple(stringify!($variant))
                            .field(&$fields(node))
                            .finish(),)?
                        $(ast::$ast::$variant($ignored) => f.write_str(stringify!($variant)),)?
                    )*
                }
            }
        }
    };
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableAlias<'a> {
    name: &'a str,
    asname: Option<&'a str>,
}

impl<'a> From<&'a ast::Alias> for ComparableAlias<'a> {
    fn from(alias: &'a ast::Alias) -> Self {
        let ast::Alias {
            name,
            asname,
            range: _,
            node_index: _,
        } = alias;
        Self {
            name: name.as_str(),
            asname: asname.as_deref(),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableWithItem<'a> {
    context_expr: ComparableExpr<'a>,
    optional_vars: Option<ComparableExpr<'a>>,
}

impl<'a> From<&'a ast::WithItem> for ComparableWithItem<'a> {
    fn from(with_item: &'a ast::WithItem) -> Self {
        let ast::WithItem {
            context_expr,
            optional_vars,
            range: _,
            node_index: _,
        } = with_item;
        Self {
            context_expr: context_expr.into(),
            optional_vars: optional_vars.as_ref().map(Into::into),
        }
    }
}

/// A borrowed structural comparison key for a match pattern.
#[derive(Clone, Copy)]
pub struct ComparablePattern<'a>(&'a ast::Pattern);

impl<'a> From<&'a ast::Pattern> for ComparablePattern<'a> {
    fn from(node: &'a ast::Pattern) -> Self {
        Self(node)
    }
}

compare_enum!(ComparablePattern(Pattern) {
    MatchValue => match_value_fields,
    MatchSingleton => match_singleton_fields,
    MatchSequence => match_sequence_fields,
    MatchMapping => match_mapping_fields,
    MatchClass => match_class_fields,
    MatchStar => match_star_fields,
    MatchAs => match_as_fields,
    MatchOr => match_or_fields,
});

fn match_value_fields(node: &ast::PatternMatchValue) -> ComparableExpr<'_> {
    let ast::PatternMatchValue {
        value,
        range: _,
        node_index: _,
    } = node;
    value.into()
}

fn match_singleton_fields(node: &ast::PatternMatchSingleton) -> ast::Singleton {
    let ast::PatternMatchSingleton {
        value,
        range: _,
        node_index: _,
    } = node;
    *value
}

fn match_sequence_fields(node: &ast::PatternMatchSequence) -> ComparablePatternSlice<'_> {
    let ast::PatternMatchSequence {
        patterns,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(patterns)
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparableMappingPatternItem<'a> {
    KeyPatternPair(ComparableExpr<'a>, ComparablePattern<'a>),
    Rest(&'a str),
}

impl<'a> From<&'a ast::MappingPatternItem> for ComparableMappingPatternItem<'a> {
    fn from(item: &'a ast::MappingPatternItem) -> Self {
        match item {
            ast::MappingPatternItem::KeyPatternPair { key, pattern } => {
                Self::KeyPatternPair(key.into(), pattern.into())
            }
            ast::MappingPatternItem::Rest(identifier) => Self::Rest(identifier.as_str()),
        }
    }
}

fn match_mapping_fields(
    node: &ast::PatternMatchMapping,
) -> ComparableSlice<'_, ast::MappingPatternItem, ComparableMappingPatternItem<'_>> {
    let ast::PatternMatchMapping {
        items,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(items)
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparablePatternOrKeyword<'a> {
    Pattern(ComparablePattern<'a>),
    Keyword {
        attr: &'a str,
        pattern: ComparablePattern<'a>,
    },
}

impl<'a> From<&'a ast::PatternOrKeyword> for ComparablePatternOrKeyword<'a> {
    fn from(item: &'a ast::PatternOrKeyword) -> Self {
        match item {
            ast::PatternOrKeyword::Pattern(pattern) => Self::Pattern(pattern.into()),
            ast::PatternOrKeyword::Keyword(ast::PatternKeyword {
                attr,
                pattern,
                range: _,
                node_index: _,
            }) => Self::Keyword {
                attr: attr.as_str(),
                pattern: pattern.into(),
            },
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct MatchClassFields<'a> {
    cls: ComparableExpr<'a>,
    items: ComparableSlice<'a, ast::PatternOrKeyword, ComparablePatternOrKeyword<'a>>,
}

fn match_class_fields(node: &ast::PatternMatchClass) -> MatchClassFields<'_> {
    let ast::PatternMatchClass {
        cls,
        arguments:
            ast::PatternArguments {
                items,
                range: _,
                node_index: _,
            },
        range: _,
        node_index: _,
    } = node;
    MatchClassFields {
        cls: cls.into(),
        items: ComparableSlice::new(items),
    }
}

fn match_star_fields(node: &ast::PatternMatchStar) -> Option<&str> {
    let ast::PatternMatchStar {
        name,
        range: _,
        node_index: _,
    } = node;
    name.as_deref()
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct MatchAsFields<'a> {
    pattern: Option<ComparablePattern<'a>>,
    name: Option<&'a str>,
}

fn match_as_fields(node: &ast::PatternMatchAs) -> MatchAsFields<'_> {
    let ast::PatternMatchAs {
        pattern,
        name,
        range: _,
        node_index: _,
    } = node;
    MatchAsFields {
        pattern: pattern.as_deref().map(Into::into),
        name: name.as_deref(),
    }
}

fn match_or_fields(node: &ast::PatternMatchOr) -> ComparablePatternSlice<'_> {
    let ast::PatternMatchOr {
        patterns,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(patterns)
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableMatchCase<'a> {
    pattern: ComparablePattern<'a>,
    guard: Option<ComparableExpr<'a>>,
    body: ComparableStmtSlice<'a>,
}

impl<'a> From<&'a ast::MatchCase> for ComparableMatchCase<'a> {
    fn from(match_case: &'a ast::MatchCase) -> Self {
        let ast::MatchCase {
            pattern,
            guard,
            body,
            range: _,
            node_index: _,
        } = match_case;
        Self {
            pattern: pattern.into(),
            guard: guard.as_ref().map(Into::into),
            body: ComparableSlice::new(body),
        }
    }
}

impl<'a> From<&'a ast::Decorator> for ComparableExpr<'a> {
    fn from(decorator: &'a ast::Decorator) -> Self {
        let ast::Decorator {
            expression,
            range: _,
            node_index: _,
        } = decorator;
        expression.into()
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableText<'a>(&'a str);
impl<'a> From<&'a ast::Identifier> for ComparableText<'a> {
    fn from(identifier: &'a ast::Identifier) -> Self {
        let ast::Identifier {
            id,
            range: _,
            node_index: _,
        } = identifier;
        Self(id.as_str())
    }
}

struct ComparableNumber<'a>(&'a ast::Number);

impl fmt::Debug for ComparableNumber<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl PartialEq for ComparableNumber<'_> {
    fn eq(&self, other: &Self) -> bool {
        match self.0 {
            ast::Number::Int(left) => matches!(other.0, ast::Number::Int(right) if left == right),
            ast::Number::Float(left) => {
                matches!(other.0, ast::Number::Float(right) if left.to_bits() == right.to_bits())
            }
            ast::Number::Complex { real, imag } => match other.0 {
                ast::Number::Complex {
                    real: other_real,
                    imag: other_imag,
                } => {
                    real.to_bits() == other_real.to_bits() && imag.to_bits() == other_imag.to_bits()
                }
                _ => false,
            },
        }
    }
}

impl Eq for ComparableNumber<'_> {}

impl Hash for ComparableNumber<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self.0).hash(state);
        match self.0 {
            ast::Number::Int(value) => value.hash(state),
            ast::Number::Float(value) => value.to_bits().hash(state),
            ast::Number::Complex { real, imag } => (real.to_bits(), imag.to_bits()).hash(state),
        }
    }
}

/// Borrows a sequence and converts each element as it is visited.
struct ComparableSlice<'a, T, C> {
    items: &'a [T],
    comparable: PhantomData<fn() -> C>,
}

impl<'a, T, C> ComparableSlice<'a, T, C> {
    fn new(items: &'a [T]) -> Self {
        Self {
            items,
            comparable: PhantomData,
        }
    }

    fn iter(&self) -> impl Iterator<Item = C>
    where
        C: From<&'a T>,
    {
        self.items.iter().map(C::from)
    }
}

impl<'a, T, C: From<&'a T> + fmt::Debug> fmt::Debug for ComparableSlice<'a, T, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T, C> Default for ComparableSlice<'_, T, C> {
    fn default() -> Self {
        Self::new(&[])
    }
}

impl<'a, T, C: From<&'a T> + PartialEq> PartialEq for ComparableSlice<'a, T, C> {
    fn eq(&self, other: &Self) -> bool {
        self.items.len() == other.items.len() && self.iter().eq(other.iter())
    }
}

impl<'a, T, C: From<&'a T> + Eq> Eq for ComparableSlice<'a, T, C> {}

impl<'a, T, C: From<&'a T> + Hash> Hash for ComparableSlice<'a, T, C> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.items.len().hash(state);
        for item in self.iter() {
            item.hash(state);
        }
    }
}

type ComparableStmtSlice<'a> = ComparableSlice<'a, ast::Stmt, ComparableStmt<'a>>;
type ComparablePatternSlice<'a> = ComparableSlice<'a, ast::Pattern, ComparablePattern<'a>>;
type ComparableComprehensionSlice<'a> =
    ComparableSlice<'a, ast::Comprehension, ComparableComprehension<'a>>;
type ComparableExprSlice<'a> = ComparableSlice<'a, Expr, ComparableExpr<'a>>;

#[derive(Debug, Default, PartialEq, Eq, Hash)]
struct ComparableArguments<'a> {
    args: ComparableExprSlice<'a>,
    keywords: ComparableSlice<'a, ast::Keyword, ComparableKeyword<'a>>,
}

impl<'a> From<&'a ast::Arguments> for ComparableArguments<'a> {
    fn from(arguments: &'a ast::Arguments) -> Self {
        let ast::Arguments {
            args,
            keywords,
            range: _,
            node_index: _,
        } = arguments;
        Self {
            args: ComparableSlice::new(args),
            keywords: ComparableSlice::new(keywords),
        }
    }
}

#[derive(Clone, Copy)]
struct ComparableParameters<'a>(&'a ast::Parameters);

impl fmt::Debug for ComparableParameters<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ComparableParametersFields::from(self.0).fmt(f)
    }
}

impl PartialEq for ComparableParameters<'_> {
    fn eq(&self, other: &Self) -> bool {
        ComparableParametersFields::from(self.0) == ComparableParametersFields::from(other.0)
    }
}

impl Eq for ComparableParameters<'_> {}

impl Hash for ComparableParameters<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        ComparableParametersFields::from(self.0).hash(state);
    }
}

type ComparableParametersFields<'a> = ComparableSlice<'a, ast::Parameter, ComparableParameter<'a>>;

impl<'a> From<&'a ast::Parameters> for ComparableParametersFields<'a> {
    fn from(parameters: &'a ast::Parameters) -> Self {
        let ast::Parameters {
            items,
            range: _,
            node_index: _,
        } = parameters;
        ComparableSlice::new(items)
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableParameter<'a> {
    kind: ast::ParameterKind,
    name: &'a str,
    annotation: Option<ComparableExpr<'a>>,
    /// The C type a Cython `def` signature may give the parameter, as in `def f(int x)`.
    ///
    /// Always `None` in Python source, so a Python parameter compares exactly as it did before
    /// Cython support existed.
    cython: Option<Box<ComparableCParameterType<'a>>>,
    default: Option<ComparableExpr<'a>>,
}

impl<'a> From<&'a ast::Parameter> for ComparableParameter<'a> {
    fn from(parameter: &'a ast::Parameter) -> Self {
        let ast::Parameter {
            kind,
            name,
            annotation,
            cython,
            default,
            range: _,
            node_index: _,
        } = parameter;
        Self {
            kind: *kind,
            name: name.as_str(),
            annotation: annotation.as_ref().map(Into::into),
            cython: cython.as_deref().map(|cython| Box::new(cython.into())),
            default: default.as_ref().map(Into::into),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct ComparableKeyword<'a> {
    arg: Option<&'a str>,
    value: ComparableExpr<'a>,
}

impl<'a> From<&'a ast::Keyword> for ComparableKeyword<'a> {
    fn from(keyword: &'a ast::Keyword) -> Self {
        let ast::Keyword {
            arg,
            value,
            range: _,
            node_index: _,
        } = keyword;
        Self {
            arg: arg.as_ref().map(ast::Identifier::as_str),
            value: value.into(),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableComprehension<'a> {
    target: ComparableExpr<'a>,
    iter: ComparableExpr<'a>,
    ifs: ComparableExprSlice<'a>,
    is_async: bool,
}

impl<'a> From<&'a ast::Comprehension> for ComparableComprehension<'a> {
    fn from(comprehension: &'a ast::Comprehension) -> Self {
        let ast::Comprehension {
            target,
            iter,
            ifs,
            is_async,
            range: _,
            node_index: _,
        } = comprehension;
        Self {
            target: target.into(),
            iter: iter.into(),
            ifs: ComparableSlice::new(ifs),
            is_async: *is_async,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableExceptHandler<'a> {
    is_star: bool,
    type_: Option<ComparableExpr<'a>>,
    name: Option<&'a str>,
    name_after_comma: bool,
    cython_target: Option<ComparableExpr<'a>>,
    body: ComparableStmtSlice<'a>,
}

impl<'a> From<&'a ast::ExceptHandler> for ComparableExceptHandler<'a> {
    fn from(except_handler: &'a ast::ExceptHandler) -> Self {
        let ast::ExceptHandler {
            is_star,
            type_,
            name,
            name_after_comma,
            cython_target,
            body,
            range: _,
            node_index: _,
        } = except_handler;
        Self {
            is_star: *is_star,
            type_: type_.as_ref().map(Into::into),
            name: name.as_deref(),
            name_after_comma: *name_after_comma,
            cython_target: cython_target.as_deref().map(Into::into),
            body: ComparableSlice::new(body),
        }
    }
}

/// Compares normalized elements. The enclosing expression distinguishes f-strings from t-strings.
#[derive(Clone, Copy)]
enum ComparableInterpolatedString<'a> {
    FString(&'a ast::FStringValue),
    TString(&'a ast::TStringValue),
}

impl<'a> ComparableInterpolatedString<'a> {
    /// Coalesce adjacent literals so that part boundaries do not affect comparison.
    /// For example, `f"{foo!r} one" " and two " f" and three {bar!s}"` decomposes into
    ///
    /// - An f-string part with the interpolation `{foo!r}` and the literal `" one"`.
    /// - A plain string literal part containing `" and two "`.
    /// - An f-string part with the literal `" and three "` and the interpolation `{bar!s}`.
    ///
    /// All three pieces of literal text form one comparable element between the
    /// two interpolations. Equality compares these elements in order, and hashing
    /// visits the same sequence.
    ///
    /// [CPython's `string.templatelib.Template`] has one more string than interpolation.
    /// Interleaving the two sequences, starting with a string, recovers the reading
    /// order. For example, `t"{foo}bar"` has string slots `("", "bar")`, while
    /// `t"bar{foo}"` has `("bar", "")`. Here the interpolations already delimit
    /// the slots, so we can omit empty t-string text. For f-strings, an explicit
    /// empty literal part still participates in comparison, as in `f"{foo}" ""`.
    ///
    /// [CPython's `string.templatelib.Template`]: https://github.com/python/cpython/blob/c91ad5da9d92eac4718e4da8d53689c3cc24535e/Python/codegen.c#L4052-L4103
    fn normalized_elements(self) -> impl Iterator<Item = ComparableStringElement<'a>> {
        let mut raw = self.raw_elements().peekable();
        std::iter::from_fn(move || {
            loop {
                match raw.next()? {
                    element @ ComparableStringElement::Interpolation(_) => {
                        return Some(element);
                    }
                    ComparableStringElement::Literal(mut text) => {
                        // In `f"{x}a" "b"`, after the interpolation, `raw.next()`
                        // returns `Literal(Cow::Borrowed("a"))` by value. The pattern
                        // moves the `Cow` into the mutable local variable `text`.
                        // Its `&str` points into the AST. `text += next` appends "b" by
                        // replacing the local `Cow` with an owned `String` containing "ab".
                        // In `f"{x}ab"`, "ab" stays borrowed and compares equal by content.
                        while let Some(ComparableStringElement::Literal(next)) =
                            raw.next_if(|next| matches!(next, ComparableStringElement::Literal(_)))
                        {
                            text += next;
                        }
                        if !text.is_empty() || matches!(self, Self::FString(_)) {
                            return Some(ComparableStringElement::Literal(text));
                        }
                    }
                }
            }
        })
    }

    /// Flatten the parts in source order. Each element borrows from the AST,
    /// and adjacent literal pieces are still separate at this point.
    fn raw_elements(self) -> impl Iterator<Item = ComparableStringElement<'a>> {
        enum Parts<'a> {
            FString(ast::FStringParts<'a>),
            TString(std::slice::Iter<'a, ast::TString>),
        }

        let mut parts = match self {
            Self::FString(value) => Parts::FString(value.iter()),
            Self::TString(value) => Parts::TString(value.as_slice().iter()),
        };
        let mut elements = [].iter();
        std::iter::from_fn(move || {
            loop {
                if let Some(element) = elements.next() {
                    return Some(ComparableStringElement::from(element));
                }
                elements = match &mut parts {
                    Parts::FString(parts) => match parts.next()? {
                        ast::FStringPartRef::FString(ast::FString {
                            elements,
                            range: _,
                            node_index: _,
                            flags: _,
                        }) => elements.iter(),
                        ast::FStringPartRef::Literal(part) => {
                            return Some(ComparableStringElement::Literal(Cow::Borrowed(
                                ComparableText::from(part).0,
                            )));
                        }
                    },
                    Parts::TString(parts) => {
                        let ast::TString {
                            elements,
                            range: _,
                            node_index: _,
                            flags: _,
                        } = parts.next()?;
                        elements.iter()
                    }
                };
            }
        })
    }
}

impl PartialEq for ComparableInterpolatedString<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
            && self.normalized_elements().eq(other.normalized_elements())
    }
}

impl fmt::Debug for ComparableInterpolatedString<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.normalized_elements()).finish()
    }
}

impl Eq for ComparableInterpolatedString<'_> {}

impl Hash for ComparableInterpolatedString<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for element in self.normalized_elements() {
            Some(element).hash(state);
        }
        Option::<ComparableStringElement>::None.hash(state);
    }
}

enum ComparableStringElement<'a> {
    Literal(Cow<'a, str>),
    Interpolation(&'a ast::InterpolatedElement),
}

impl<'a> From<&'a ast::InterpolatedStringElement> for ComparableStringElement<'a> {
    fn from(element: &'a ast::InterpolatedStringElement) -> Self {
        match element {
            ast::InterpolatedStringElement::Literal(ast::InterpolatedStringLiteralElement {
                value,
                range: _,
                node_index: _,
            }) => Self::Literal(Cow::Borrowed(value)),
            ast::InterpolatedStringElement::Interpolation(interpolation) => {
                Self::Interpolation(interpolation)
            }
        }
    }
}

impl PartialEq for ComparableStringElement<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Literal(left), Self::Literal(right)) => left == right,
            (Self::Interpolation(left), Self::Interpolation(right)) => {
                interpolation_fields(left) == interpolation_fields(right)
            }
            (Self::Literal(_), Self::Interpolation(_))
            | (Self::Interpolation(_), Self::Literal(_)) => false,
        }
    }
}

impl fmt::Debug for ComparableStringElement<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Literal(text) => text.fmt(f),
            Self::Interpolation(element) => interpolation_fields(element).fmt(f),
        }
    }
}

impl Eq for ComparableStringElement<'_> {}

impl Hash for ComparableStringElement<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Literal(text) => text.hash(state),
            Self::Interpolation(interpolation) => interpolation_fields(interpolation).hash(state),
        }
    }
}

/// The full debug text, including leading and trailing whitespace, appears in
/// the runtime value. If `x` is 1, `f"{x =}"` produces `"x =1"` and `f"{x=}"`
/// produces `"x=1"`. Python normalizes CR and CRLF to LF at compile time, so
/// these newline spellings produce identical text.
fn comparable_debug_text(text: &ast::DebugText) -> Cow<'_, str> {
    normalize_newlines(text.as_str())
}

fn normalize_newlines(contents: &str) -> Cow<'_, str> {
    if contents.contains('\r') {
        Cow::Owned(contents.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(contents)
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct InterpolationFields<'a> {
    expression: ComparableExpr<'a>,
    debug_text: Option<Cow<'a, str>>,
    conversion: ast::ConversionFlag,
    format_spec:
        Option<ComparableSlice<'a, ast::InterpolatedStringElement, ComparableStringElement<'a>>>,
}

fn interpolation_fields(node: &ast::InterpolatedElement) -> InterpolationFields<'_> {
    let ast::InterpolatedElement {
        expression,
        debug_text,
        conversion,
        format_spec,
        range: _,
        node_index: _,
    } = node;

    InterpolationFields {
        expression: expression.into(),
        debug_text: debug_text.as_ref().map(comparable_debug_text),
        conversion: *conversion,
        format_spec: format_spec.as_deref().map(
            |ast::InterpolatedStringFormatSpec {
                 elements,
                 range: _,
                 node_index: _,
             }| ComparableSlice::new(elements),
        ),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableElifElseClause<'a> {
    test: Option<ComparableExpr<'a>>,
    body: ComparableStmtSlice<'a>,
}

impl<'a> From<&'a ast::ElifElseClause> for ComparableElifElseClause<'a> {
    fn from(elif_else_clause: &'a ast::ElifElseClause) -> Self {
        let ast::ElifElseClause {
            range: _,
            node_index: _,
            test,
            body,
        } = elif_else_clause;
        Self {
            test: test.as_ref().map(Into::into),
            body: ComparableSlice::new(body),
        }
    }
}

/// A structural key for literal expressions that compares each string or bytes part separately.
#[derive(Clone, Copy)]
pub struct ComparableLiteral<'a>(ast::LiteralExpressionRef<'a>);

impl<'a> From<ast::LiteralExpressionRef<'a>> for ComparableLiteral<'a> {
    fn from(literal: ast::LiteralExpressionRef<'a>) -> Self {
        Self(literal)
    }
}

compare_enum!(ComparableLiteral(LiteralExpressionRef) {
    StringLiteral => string_literal_parts,
    BytesLiteral => bytes_literal_parts,
    NumberLiteral => number_literal_fields,
    BooleanLiteral => boolean_literal_fields,
    NoneLiteral(ast::ExprNoneLiteral { range: _, node_index: _ }),
    EllipsisLiteral(ast::ExprEllipsisLiteral { range: _, node_index: _ }),
});

fn string_literal_parts(
    node: &ast::ExprStringLiteral,
) -> ComparableSlice<'_, ast::StringLiteral, ComparableText<'_>> {
    let ast::ExprStringLiteral {
        value,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(value.as_slice())
}

fn bytes_literal_parts(
    node: &ast::ExprBytesLiteral,
) -> ComparableSlice<'_, ast::BytesLiteral, ComparableBytesLiteral<'_>> {
    let ast::ExprBytesLiteral {
        value,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(value.as_slice())
}

impl<'a> From<&'a ast::StringLiteral> for ComparableText<'a> {
    fn from(literal: &'a ast::StringLiteral) -> Self {
        let ast::StringLiteral {
            value,
            range: _,
            node_index: _,
            flags: _,
        } = literal;
        Self(value)
    }
}

impl<'a> From<&'a ast::ExprStringLiteral> for ComparableText<'a> {
    fn from(literal: &'a ast::ExprStringLiteral) -> Self {
        Self(string_literal_fields(literal))
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableBytesLiteral<'a>(&'a [u8]);
impl<'a> From<&'a ast::BytesLiteral> for ComparableBytesLiteral<'a> {
    fn from(literal: &'a ast::BytesLiteral) -> Self {
        let ast::BytesLiteral {
            value,
            range: _,
            node_index: _,
            flags: _,
        } = literal;
        Self(value)
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableDictItem<'a> {
    key: Option<ComparableExpr<'a>>,
    value: ComparableExpr<'a>,
}

impl<'a> From<&'a ast::DictItem> for ComparableDictItem<'a> {
    fn from(ast::DictItem { key, value }: &'a ast::DictItem) -> Self {
        Self {
            key: key.as_ref().map(ComparableExpr::from),
            value: value.into(),
        }
    }
}

// The Cython C type and declarator grammar.
//
// A C declaration splits into a *base type* shared by every name it introduces and a per-name
// *declarator* that wraps it, so `cdef int *a, b[10]` is one `int` with the two declarators `*a`
// and `b[10]`. Neither half is an expression, so each gets its own comparable hierarchy here,
// mirroring [`ast::CType`] and [`ast::CDeclarator`].
//
// Two spellings that Cython's AST already collapses also collapse here, because the comparable
// form can only see what the tree stores. `const volatile char *a` and `volatile const char *b`
// agree on their qualifiers, and `unsigned long x` and `long unsigned y` agree on signedness and
// longness, so neither pair can be told apart by comparison. A formatter that reorders qualifiers
// therefore needs token-level tests of its own. Fields that do preserve a spelling, such as
// [`ast::CDeclaratorPointer::written_as_double`], take part in the comparison like any other.

#[derive(Debug, PartialEq, Eq, Hash)]
struct CTypeName<'a> {
    path: Vec<&'a str>,
    name: Option<&'a str>,
    signedness: ast::CSignedness,
    longness: ast::CLongness,
    is_complex: bool,
    is_basic: bool,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CTypeQualified<'a> {
    base_type: Box<ComparableCType<'a>>,
    is_const: bool,
    is_volatile: bool,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CTypeGrouped<'a> {
    base_type: Option<Box<ComparableCType<'a>>>,
    declarator: Box<ComparableCDeclarator<'a>>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CTypeTuple<'a> {
    components: Vec<ComparableCTypeId<'a>>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CTypeTemplated<'a> {
    base_type: Box<ComparableCType<'a>>,
    arguments: Vec<ComparableCTypeArgument<'a>>,
    keywords: Vec<ComparableCTypeKeyword<'a>>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CTypeMemoryView<'a> {
    base_type: Box<ComparableCType<'a>>,
    axes: ComparableExprSlice<'a>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CTypeNested<'a> {
    base_type: Box<ComparableCType<'a>>,
    name: &'a str,
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparableCType<'a> {
    Name(CTypeName<'a>),
    Qualified(CTypeQualified<'a>),
    Grouped(CTypeGrouped<'a>),
    Tuple(CTypeTuple<'a>),
    Templated(CTypeTemplated<'a>),
    MemoryView(CTypeMemoryView<'a>),
    Nested(CTypeNested<'a>),
}

impl<'a> From<&'a ast::CType> for ComparableCType<'a> {
    fn from(c_type: &'a ast::CType) -> Self {
        match c_type {
            ast::CType::Name(ast::CTypeName {
                path,
                name,
                signedness,
                longness,
                is_complex,
                is_basic,
                range: _,
                node_index: _,
            }) => Self::Name(CTypeName {
                path: path.iter().map(ast::Identifier::as_str).collect(),
                name: name.as_deref(),
                signedness: *signedness,
                longness: *longness,
                is_complex: *is_complex,
                is_basic: *is_basic,
            }),
            ast::CType::Qualified(ast::CTypeQualified {
                base_type,
                is_const,
                is_volatile,
                range: _,
                node_index: _,
            }) => Self::Qualified(CTypeQualified {
                base_type: base_type.into(),
                is_const: *is_const,
                is_volatile: *is_volatile,
            }),
            ast::CType::Grouped(ast::CTypeGrouped {
                base_type,
                declarator,
                range: _,
                node_index: _,
            }) => Self::Grouped(CTypeGrouped {
                base_type: base_type.as_ref().map(|bt| Box::new(bt.as_ref().into())),
                declarator: declarator.into(),
            }),
            ast::CType::Tuple(ast::CTypeTuple {
                components,
                range: _,
                node_index: _,
            }) => Self::Tuple(CTypeTuple {
                components: components.iter().map(Into::into).collect(),
            }),
            ast::CType::Templated(ast::CTypeTemplated {
                base_type,
                arguments,
                keywords,
                range: _,
                node_index: _,
            }) => Self::Templated(CTypeTemplated {
                base_type: base_type.into(),
                arguments: arguments.iter().map(Into::into).collect(),
                keywords: keywords.iter().map(Into::into).collect(),
            }),
            ast::CType::MemoryView(ast::CTypeMemoryView {
                base_type,
                axes,
                range: _,
                node_index: _,
            }) => Self::MemoryView(CTypeMemoryView {
                base_type: base_type.into(),
                axes: ComparableSlice::new(axes),
            }),
            ast::CType::Nested(ast::CTypeNested {
                base_type,
                name,
                range: _,
                node_index: _,
            }) => Self::Nested(CTypeNested {
                base_type: base_type.into(),
                name: name.as_str(),
            }),
        }
    }
}

impl<'a> From<&'a Box<ast::CType>> for ComparableCType<'a> {
    fn from(c_type: &'a Box<ast::CType>) -> Self {
        (c_type.as_ref()).into()
    }
}

impl<'a> From<&'a Box<ast::CType>> for Box<ComparableCType<'a>> {
    fn from(c_type: &'a Box<ast::CType>) -> Self {
        Box::new((c_type.as_ref()).into())
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CDeclaratorName<'a> {
    name: Option<&'a str>,
    cname: Option<ComparableText<'a>>,
    default: Option<ComparableExpr<'a>>,
    calling_convention: ast::CCallingConvention,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CDeclaratorOperator<'a> {
    op: &'a str,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CDeclaratorPointer<'a> {
    base: Box<ComparableCDeclarator<'a>>,
    /// `**p` is one node with this flag set rather than two pointer nodes, so the flag has to take
    /// part in the comparison for `**p` and `*(*p)` to stay distinguishable.
    written_as_double: bool,
    calling_convention: ast::CCallingConvention,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CDeclaratorQualified<'a> {
    base: Box<ComparableCDeclarator<'a>>,
    is_const: bool,
    is_restrict: bool,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CDeclaratorReference<'a> {
    base: Box<ComparableCDeclarator<'a>>,
    is_rvalue: bool,
    calling_convention: ast::CCallingConvention,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CDeclaratorArray<'a> {
    base: Box<ComparableCDeclarator<'a>>,
    dimension: Option<ComparableExpr<'a>>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "these flags are independent pieces of syntax"
)]
struct CDeclaratorFunction<'a> {
    base: Box<ComparableCDeclarator<'a>>,
    parameters: Vec<ComparableCParameter<'a>>,
    has_varargs: bool,
    exception: Option<ComparableCExceptionSpec<'a>>,
    nogil: bool,
    with_gil: bool,
    is_const_method: bool,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CDeclaratorGrouped<'a> {
    inner: Box<ComparableCDeclarator<'a>>,
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparableCDeclarator<'a> {
    Name(CDeclaratorName<'a>),
    Operator(CDeclaratorOperator<'a>),
    Pointer(CDeclaratorPointer<'a>),
    Qualified(CDeclaratorQualified<'a>),
    Reference(CDeclaratorReference<'a>),
    Array(CDeclaratorArray<'a>),
    Function(CDeclaratorFunction<'a>),
    Grouped(CDeclaratorGrouped<'a>),
}

impl<'a> From<&'a ast::CDeclarator> for ComparableCDeclarator<'a> {
    fn from(declarator: &'a ast::CDeclarator) -> Self {
        match declarator {
            ast::CDeclarator::Name(ast::CDeclaratorName {
                name,
                cname,
                default,
                calling_convention,
                range: _,
                node_index: _,
            }) => Self::Name(CDeclaratorName {
                name: name.as_deref(),
                cname: cname.as_deref().map(Into::into),
                default: default.as_ref().map(Into::into),
                calling_convention: *calling_convention,
            }),
            ast::CDeclarator::Operator(ast::CDeclaratorOperator {
                op,
                range: _,
                node_index: _,
            }) => Self::Operator(CDeclaratorOperator { op }),
            ast::CDeclarator::Pointer(ast::CDeclaratorPointer {
                base,
                written_as_double,
                calling_convention,
                range: _,
                node_index: _,
            }) => Self::Pointer(CDeclaratorPointer {
                base: base.into(),
                written_as_double: *written_as_double,
                calling_convention: *calling_convention,
            }),
            ast::CDeclarator::Qualified(ast::CDeclaratorQualified {
                base,
                is_const,
                is_restrict,
                range: _,
                node_index: _,
            }) => Self::Qualified(CDeclaratorQualified {
                base: base.into(),
                is_const: *is_const,
                is_restrict: *is_restrict,
            }),
            ast::CDeclarator::Reference(ast::CDeclaratorReference {
                base,
                is_rvalue,
                calling_convention,
                range: _,
                node_index: _,
            }) => Self::Reference(CDeclaratorReference {
                base: base.into(),
                is_rvalue: *is_rvalue,
                calling_convention: *calling_convention,
            }),
            ast::CDeclarator::Array(ast::CDeclaratorArray {
                base,
                dimension,
                range: _,
                node_index: _,
            }) => Self::Array(CDeclaratorArray {
                base: base.into(),
                dimension: dimension.as_ref().map(Into::into),
            }),
            ast::CDeclarator::Function(ast::CDeclaratorFunction {
                base,
                parameters,
                has_varargs,
                exception,
                nogil,
                with_gil,
                is_const_method,
                range: _,
                node_index: _,
            }) => Self::Function(CDeclaratorFunction {
                base: base.into(),
                parameters: parameters.iter().map(Into::into).collect(),
                has_varargs: *has_varargs,
                exception: exception.as_deref().map(Into::into),
                nogil: *nogil,
                with_gil: *with_gil,
                is_const_method: *is_const_method,
            }),
            ast::CDeclarator::Grouped(ast::CDeclaratorGrouped {
                inner,
                range: _,
                node_index: _,
            }) => Self::Grouped(CDeclaratorGrouped {
                inner: inner.into(),
            }),
        }
    }
}

impl<'a> From<&'a Box<ast::CDeclarator>> for ComparableCDeclarator<'a> {
    fn from(declarator: &'a Box<ast::CDeclarator>) -> Self {
        (declarator.as_ref()).into()
    }
}

impl<'a> From<&'a Box<ast::CDeclarator>> for Box<ComparableCDeclarator<'a>> {
    fn from(declarator: &'a Box<ast::CDeclarator>) -> Self {
        Box::new((declarator.as_ref()).into())
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCTypeId<'a> {
    base_type: Option<ComparableCType<'a>>,
    declarator: ComparableCDeclarator<'a>,
}

impl<'a> From<&'a ast::CTypeId> for ComparableCTypeId<'a> {
    fn from(type_id: &'a ast::CTypeId) -> Self {
        let ast::CTypeId {
            base_type,
            declarator,
            range: _,
            node_index: _,
        } = type_id;
        Self {
            base_type: base_type.as_ref().map(Into::into),
            declarator: declarator.into(),
        }
    }
}

impl<'a> From<&'a Box<ast::CTypeId>> for Box<ComparableCTypeId<'a>> {
    fn from(type_id: &'a Box<ast::CTypeId>) -> Self {
        Box::new((type_id.as_ref()).into())
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparableCTypeArgument<'a> {
    Type(Box<ComparableCTypeId<'a>>),
    Value(ComparableExpr<'a>),
}

impl<'a> From<&'a ast::CTypeArgument> for ComparableCTypeArgument<'a> {
    fn from(argument: &'a ast::CTypeArgument) -> Self {
        match argument {
            ast::CTypeArgument::Type(type_id) => Self::Type(type_id.into()),
            ast::CTypeArgument::Value(value) => Self::Value(value.into()),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCTypeKeyword<'a> {
    name: &'a str,
    value: ComparableCTypeArgument<'a>,
}

impl<'a> From<&'a ast::CTypeKeyword> for ComparableCTypeKeyword<'a> {
    fn from(keyword: &'a ast::CTypeKeyword) -> Self {
        let ast::CTypeKeyword {
            name,
            value,
            range: _,
            node_index: _,
        } = keyword;
        Self {
            name: name.as_str(),
            value: value.into(),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparableCSizeofOperand<'a> {
    Type(Box<ComparableCTypeId<'a>>),
    Value(ComparableExpr<'a>),
}

impl<'a> From<&'a ast::CSizeofOperand> for ComparableCSizeofOperand<'a> {
    fn from(operand: &'a ast::CSizeofOperand) -> Self {
        match operand {
            ast::CSizeofOperand::Type(type_id) => Self::Type(type_id.into()),
            ast::CSizeofOperand::Value(value) => Self::Value(value.into()),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparableCPlusHandler<'a> {
    Star,
    Name(&'a str),
}

impl<'a> From<&'a ast::CPlusHandler> for ComparableCPlusHandler<'a> {
    fn from(handler: &'a ast::CPlusHandler) -> Self {
        match handler {
            ast::CPlusHandler::Star => Self::Star,
            ast::CPlusHandler::Name(name) => Self::Name(name.as_str()),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ComparableCExceptionKind<'a> {
    NoExcept,
    Star,
    Value {
        value: ComparableExpr<'a>,
        check: bool,
    },
    Plus {
        handler: Option<ComparableCPlusHandler<'a>>,
    },
}

impl<'a> From<&'a ast::CExceptionKind> for ComparableCExceptionKind<'a> {
    fn from(kind: &'a ast::CExceptionKind) -> Self {
        match kind {
            ast::CExceptionKind::NoExcept => Self::NoExcept,
            ast::CExceptionKind::Star => Self::Star,
            ast::CExceptionKind::Value { value, check } => Self::Value {
                value: value.into(),
                check: *check,
            },
            ast::CExceptionKind::Plus { handler } => Self::Plus {
                handler: handler.as_ref().map(Into::into),
            },
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCExceptionSpec<'a> {
    kind: ComparableCExceptionKind<'a>,
}

impl<'a> From<&'a ast::CExceptionSpec> for ComparableCExceptionSpec<'a> {
    fn from(spec: &'a ast::CExceptionSpec) -> Self {
        let ast::CExceptionSpec {
            kind,
            range: _,
            node_index: _,
        } = spec;
        Self { kind: kind.into() }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCParameter<'a> {
    base_type: Option<ComparableCType<'a>>,
    declarator: Box<ComparableCDeclarator<'a>>,
    annotation: Option<ComparableExpr<'a>>,
    default: Option<ComparableExpr<'a>>,
    pxd_default: ast::CPxdDefault,
    none_check: ast::CNoneCheck,
    kw_only: bool,
    pos_only: bool,
}

impl<'a> From<&'a ast::CParameter> for ComparableCParameter<'a> {
    fn from(parameter: &'a ast::CParameter) -> Self {
        let ast::CParameter {
            base_type,
            declarator,
            annotation,
            default,
            pxd_default,
            none_check,
            kw_only,
            pos_only,
            range: _,
            node_index: _,
        } = parameter;
        Self {
            base_type: base_type.as_ref().map(Into::into),
            declarator: declarator.into(),
            annotation: annotation.as_ref().map(Into::into),
            default: default.as_ref().map(Into::into),
            pxd_default: *pxd_default,
            none_check: *none_check,
            kw_only: *kw_only,
            pos_only: *pos_only,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCParameterType<'a> {
    base_type: Option<ComparableCType<'a>>,
    declarator: Option<ComparableCDeclarator<'a>>,
    none_check: ast::CNoneCheck,
}

impl<'a> From<&'a ast::CParameterType> for ComparableCParameterType<'a> {
    fn from(parameter_type: &'a ast::CParameterType) -> Self {
        let ast::CParameterType {
            base_type,
            declarator,
            none_check,
            range: _,
            node_index: _,
        } = parameter_type;
        Self {
            base_type: base_type.as_ref().map(Into::into),
            declarator: declarator.as_ref().map(Into::into),
            none_check: *none_check,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCEnumItem<'a> {
    name: &'a str,
    cname: Option<ComparableText<'a>>,
    value: Option<ComparableExpr<'a>>,
}

impl<'a> From<&'a ast::CEnumItem> for ComparableCEnumItem<'a> {
    fn from(item: &'a ast::CEnumItem) -> Self {
        let ast::CEnumItem {
            name,
            cname,
            value,
            range: _,
            node_index: _,
        } = item;
        Self {
            name: name.as_str(),
            cname: cname.as_deref().map(Into::into),
            value: value.as_ref().map(Into::into),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCTemplateParam<'a> {
    name: &'a str,
    required: bool,
}

impl<'a> From<&'a ast::CTemplateParam> for ComparableCTemplateParam<'a> {
    fn from(param: &'a ast::CTemplateParam) -> Self {
        let ast::CTemplateParam {
            name,
            required,
            range: _,
            node_index: _,
        } = param;
        Self {
            name: name.as_str(),
            required: *required,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCClassOptions<'a> {
    objstruct_name: Option<&'a str>,
    typeobj_name: Option<&'a str>,
    check_size: Option<&'a str>,
}

impl<'a> From<&'a ast::CClassOptions> for ComparableCClassOptions<'a> {
    fn from(options: &'a ast::CClassOptions) -> Self {
        let ast::CClassOptions {
            objstruct_name,
            typeobj_name,
            check_size,
            range: _,
            node_index: _,
        } = options;
        // Cython accepts the three options in any order, and the AST stores each under its own
        // field, so `[object S, type T]` and `[type T, object S]` already compare equal.
        Self {
            objstruct_name: objstruct_name.as_deref(),
            typeobj_name: typeobj_name.as_deref(),
            check_size: check_size.as_deref(),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CCastFields<'a> {
    base_type: ComparableCType<'a>,
    declarator: ComparableCDeclarator<'a>,
    value: ComparableExpr<'a>,
    /// True for the checked `<int?>x` spelling, which means something different from `<int>x`.
    typecheck: bool,
}

fn c_cast_fields(node: &ast::ExprCCast) -> CCastFields<'_> {
    let ast::ExprCCast {
        base_type,
        declarator,
        value,
        typecheck,
        range: _,
        node_index: _,
    } = node;
    CCastFields {
        base_type: base_type.into(),
        declarator: declarator.into(),
        value: value.into(),
        typecheck: *typecheck,
    }
}

fn c_sizeof_fields(node: &ast::ExprCSizeof) -> ComparableCSizeofOperand<'_> {
    let ast::ExprCSizeof {
        operand,
        range: _,
        node_index: _,
    } = node;
    operand.as_ref().into()
}

fn c_backquote_fields(node: &ast::ExprCBackquote) -> ComparableExpr<'_> {
    let ast::ExprCBackquote {
        operand,
        range: _,
        node_index: _,
    } = node;
    operand.into()
}

fn c_address_of_fields(node: &ast::ExprCAddressOf) -> ComparableExpr<'_> {
    let ast::ExprCAddressOf {
        operand,
        range: _,
        node_index: _,
    } = node;
    operand.into()
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CNewFields<'a> {
    base_type: ComparableCType<'a>,
    arguments: ComparableArguments<'a>,
}

fn c_new_fields(node: &ast::ExprCNew) -> CNewFields<'_> {
    let ast::ExprCNew {
        base_type,
        arguments,
        range: _,
        node_index: _,
    } = node;
    CNewFields {
        base_type: base_type.into(),
        arguments: arguments.as_ref().into(),
    }
}

fn c_gil_fields(node: &ast::ExprCGil) -> (ast::CGilState, Option<ComparableExpr<'_>>) {
    let ast::ExprCGil {
        state,
        condition,
        range: _,
        node_index: _,
    } = node;
    (*state, condition.as_ref().map(Into::into))
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CForFromBoundsFields<'a> {
    bound1: ComparableExpr<'a>,
    relation1: ast::CmpOp,
    name: &'a str,
    relation2: ast::CmpOp,
    bound2: ComparableExpr<'a>,
    step: Option<ComparableExpr<'a>>,
    has_from: bool,
}

fn c_for_from_bounds_fields(node: &ast::ExprCForFromBounds) -> CForFromBoundsFields<'_> {
    let ast::ExprCForFromBounds {
        payload,
        range: _,
        node_index: _,
    } = node;
    CForFromBoundsFields {
        bound1: payload.bound1.as_ref().into(),
        relation1: payload.relation1,
        name: payload.name.as_str(),
        relation2: payload.relation2,
        bound2: payload.bound2.as_ref().into(),
        step: payload.step.as_deref().map(Into::into),
        has_from: payload.has_from,
    }
}

fn c_char_literal_fields(node: &ast::ExprCCharLiteral) -> &str {
    let ast::ExprCCharLiteral {
        value,
        range: _,
        node_index: _,
    } = node;
    value
}

/// A borrowed expression key that ignores source locations and expression context.
#[derive(Clone, Copy)]
pub struct ComparableExpr<'a>(ast::ExprRef<'a>);

compare_enum!(ComparableExpr(ExprRef) {
    BoolOp => bool_op_fields,
    Named => named_fields,
    BinOp => bin_op_fields,
    UnaryOp => unary_op_fields,
    Lambda => lambda_fields,
    If => if_fields,
    Dict => dict_fields,
    Set => set_fields,
    ListComp => list_comp_fields,
    SetComp => set_comp_fields,
    DictComp => dict_comp_fields,
    Generator => generator_fields,
    Await => await_fields,
    Yield => yield_fields,
    YieldFrom => yield_from_fields,
    Compare => compare_fields,
    Call => call_fields,
    FString => f_string_fields,
    TString => t_string_fields,
    StringLiteral => string_literal_fields,
    BytesLiteral => bytes_literal_fields,
    NumberLiteral => number_literal_fields,
    BooleanLiteral => boolean_literal_fields,
    NoneLiteral(ast::ExprNoneLiteral { range: _, node_index: _ }),
    EllipsisLiteral(ast::ExprEllipsisLiteral { range: _, node_index: _ }),
    Attribute => attribute_fields,
    Subscript => subscript_fields,
    Starred => starred_fields,
    Name => name_fields,
    List => list_fields,
    Tuple => tuple_fields,
    Slice => slice_fields,
    IpyEscapeCommand => ipy_escape_command_fields,
    CCast => c_cast_fields,
    CSizeof => c_sizeof_fields,
    CAddressOf => c_address_of_fields,
    CBackquote => c_backquote_fields,
    CNew => c_new_fields,
    CNull(ast::ExprCNull { range: _, node_index: _ }),
    CGil => c_gil_fields,
    CCharLiteral => c_char_literal_fields,
    CForFromBounds => c_for_from_bounds_fields,
});

impl<'a> From<&'a ast::Expr> for ComparableExpr<'a> {
    fn from(expr: &'a ast::Expr) -> Self {
        Self(expr.into())
    }
}

impl<'a> From<&'a ast::ExprName> for ComparableExpr<'a> {
    fn from(name: &'a ast::ExprName) -> Self {
        Self(name.into())
    }
}

impl<'a> From<&'a Box<ast::Expr>> for ComparableExpr<'a> {
    fn from(expr: &'a Box<ast::Expr>) -> Self {
        (expr.as_ref()).into()
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct BoolOpFields<'a> {
    op: ast::BoolOp,
    values: ComparableExprSlice<'a>,
}

fn bool_op_fields(node: &ast::ExprBoolOp) -> BoolOpFields<'_> {
    let ast::ExprBoolOp {
        op,
        values,
        range: _,
        node_index: _,
    } = node;
    BoolOpFields {
        op: *op,
        values: ComparableSlice::new(values),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct NamedFields<'a> {
    target: ComparableExpr<'a>,
    value: ComparableExpr<'a>,
}

fn named_fields(node: &ast::ExprNamed) -> NamedFields<'_> {
    let ast::ExprNamed {
        target,
        value,
        range: _,
        node_index: _,
    } = node;
    NamedFields {
        target: target.into(),
        value: value.into(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct BinOpFields<'a> {
    left: ComparableExpr<'a>,
    op: ast::Operator,
    right: ComparableExpr<'a>,
}

fn bin_op_fields(node: &ast::ExprBinOp) -> BinOpFields<'_> {
    let ast::ExprBinOp {
        left,
        op,
        right,
        range: _,
        node_index: _,
    } = node;
    BinOpFields {
        left: left.into(),
        op: *op,
        right: right.into(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct UnaryOpFields<'a> {
    op: ast::UnaryOp,
    operand: ComparableExpr<'a>,
}

fn unary_op_fields(node: &ast::ExprUnaryOp) -> UnaryOpFields<'_> {
    let ast::ExprUnaryOp {
        op,
        operand,
        range: _,
        node_index: _,
    } = node;
    UnaryOpFields {
        op: *op,
        operand: operand.into(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct LambdaFields<'a> {
    parameters: Option<ComparableParameters<'a>>,
    body: ComparableExpr<'a>,
}

fn lambda_fields(node: &ast::ExprLambda) -> LambdaFields<'_> {
    let ast::ExprLambda {
        parameters,
        body,
        range: _,
        node_index: _,
    } = node;
    LambdaFields {
        parameters: parameters.as_deref().map(ComparableParameters),
        body: body.into(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct IfFields<'a> {
    test: ComparableExpr<'a>,
    body: ComparableExpr<'a>,
    orelse: ComparableExpr<'a>,
}

fn if_fields(node: &ast::ExprIf) -> IfFields<'_> {
    let ast::ExprIf {
        test,
        body,
        orelse,
        range: _,
        node_index: _,
    } = node;
    IfFields {
        test: test.into(),
        body: body.into(),
        orelse: orelse.into(),
    }
}

fn dict_fields(node: &ast::ExprDict) -> ComparableSlice<'_, ast::DictItem, ComparableDictItem<'_>> {
    let ast::ExprDict {
        items,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(items)
}

fn set_fields(node: &ast::ExprSet) -> ComparableExprSlice<'_> {
    let ast::ExprSet {
        elts,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(elts)
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComprehensionExprFields<'a> {
    elt: ComparableExpr<'a>,
    generators: ComparableComprehensionSlice<'a>,
}

impl<'a> ComprehensionExprFields<'a> {
    fn new(elt: &'a Expr, generators: &'a [ast::Comprehension]) -> Self {
        Self {
            elt: elt.into(),
            generators: ComparableSlice::new(generators),
        }
    }
}

fn list_comp_fields(node: &ast::ExprListComp) -> ComprehensionExprFields<'_> {
    let ast::ExprListComp {
        elt,
        generators,
        range: _,
        node_index: _,
    } = node;
    ComprehensionExprFields::new(elt, generators)
}

fn set_comp_fields(node: &ast::ExprSetComp) -> ComprehensionExprFields<'_> {
    let ast::ExprSetComp {
        elt,
        generators,
        range: _,
        node_index: _,
    } = node;
    ComprehensionExprFields::new(elt, generators)
}

fn dict_comp_fields(
    node: &ast::ExprDictComp,
) -> (
    Option<ComparableExpr<'_>>,
    ComparableExpr<'_>,
    ComparableComprehensionSlice<'_>,
) {
    let ast::ExprDictComp {
        key,
        value,
        generators,
        range: _,
        node_index: _,
    } = node;
    (
        key.as_ref().map(Into::into),
        value.into(),
        ComparableSlice::new(generators),
    )
}

fn generator_fields(node: &ast::ExprGenerator) -> ComprehensionExprFields<'_> {
    let ast::ExprGenerator {
        elt,
        generators,
        range: _,
        node_index: _,
        parenthesized: _,
    } = node;
    ComprehensionExprFields::new(elt, generators)
}

fn await_fields(node: &ast::ExprAwait) -> ComparableExpr<'_> {
    let ast::ExprAwait {
        value,
        range: _,
        node_index: _,
    } = node;
    value.into()
}

fn yield_fields(node: &ast::ExprYield) -> Option<ComparableExpr<'_>> {
    let ast::ExprYield {
        value,
        range: _,
        node_index: _,
    } = node;
    value.as_ref().map(Into::into)
}

fn yield_from_fields(node: &ast::ExprYieldFrom) -> ComparableExpr<'_> {
    let ast::ExprYieldFrom {
        value,
        range: _,
        node_index: _,
    } = node;
    value.into()
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CompareFields<'a> {
    ops: &'a [ast::CmpOp],
    operands: ComparableExprSlice<'a>,
}

fn compare_fields(node: &ast::ExprCompare) -> CompareFields<'_> {
    let ast::ExprCompare {
        ops,
        operands,
        range: _,
        node_index: _,
    } = node;
    CompareFields {
        ops,
        operands: ComparableSlice::new(operands),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct CallFields<'a> {
    func: ComparableExpr<'a>,
    arguments: ComparableArguments<'a>,
}

fn call_fields(node: &ast::ExprCall) -> CallFields<'_> {
    let ast::ExprCall {
        func,
        arguments,
        range_start: _,
        node_index: _,
    } = node;
    CallFields {
        func: func.into(),
        arguments: arguments.into(),
    }
}

fn f_string_fields(node: &ast::ExprFString) -> ComparableInterpolatedString<'_> {
    let ast::ExprFString {
        value,
        range: _,
        node_index: _,
    } = node;
    ComparableInterpolatedString::FString(value)
}

fn t_string_fields(node: &ast::ExprTString) -> ComparableInterpolatedString<'_> {
    let ast::ExprTString {
        value,
        range: _,
        node_index: _,
    } = node;
    ComparableInterpolatedString::TString(value)
}

fn string_literal_fields(node: &ast::ExprStringLiteral) -> &str {
    let ast::ExprStringLiteral {
        value,
        range: _,
        node_index: _,
    } = node;
    // `"a" "b"` and `"ab"` both yield "ab". The AST caches the joined text
    // for the first spelling and lends the single literal's text for the second.
    value.to_str()
}

fn bytes_literal_fields(node: &ast::ExprBytesLiteral) -> ComparableBytes<'_> {
    let ast::ExprBytesLiteral {
        value,
        range: _,
        node_index: _,
    } = node;
    ComparableBytes(value)
}

/// Two literals with the same value but different C integer suffixes, such as `1` and `1UL`,
/// are not interchangeable in Cython, so the suffix takes part in the comparison.
fn number_literal_fields(node: &ast::ExprNumberLiteral) -> (ComparableNumber<'_>, ast::CIntSuffix) {
    let ast::ExprNumberLiteral {
        value,
        suffix,
        range: _,
        node_index: _,
    } = node;
    (ComparableNumber(value), *suffix)
}

fn boolean_literal_fields(node: &ast::ExprBooleanLiteral) -> bool {
    let ast::ExprBooleanLiteral {
        value,
        range: _,
        node_index: _,
    } = node;
    *value
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct AttributeFields<'a> {
    value: ComparableExpr<'a>,
    attr: &'a str,
}

fn attribute_fields(node: &ast::ExprAttribute) -> AttributeFields<'_> {
    let ast::ExprAttribute {
        value,
        attr,
        ctx: _,
        range: _,
        node_index: _,
    } = node;
    AttributeFields {
        value: value.into(),
        attr: attr.as_str(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct SubscriptFields<'a> {
    value: ComparableExpr<'a>,
    slice: ComparableExpr<'a>,
}

fn subscript_fields(node: &ast::ExprSubscript) -> SubscriptFields<'_> {
    let ast::ExprSubscript {
        value,
        slice,
        ctx: _,
        range: _,
        node_index: _,
    } = node;
    SubscriptFields {
        value: value.into(),
        slice: slice.into(),
    }
}

fn starred_fields(node: &ast::ExprStarred) -> ComparableExpr<'_> {
    let ast::ExprStarred {
        value,
        ctx: _,
        range: _,
        node_index: _,
    } = node;
    value.into()
}

fn name_fields(node: &ast::ExprName) -> &str {
    let ast::ExprName {
        id,
        ctx: _,
        range: _,
        node_index: _,
    } = node;
    id.as_str()
}

fn list_fields(node: &ast::ExprList) -> ComparableExprSlice<'_> {
    let ast::ExprList {
        elts,
        ctx: _,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(elts)
}

fn tuple_fields(node: &ast::ExprTuple) -> ComparableExprSlice<'_> {
    let ast::ExprTuple {
        elts,
        ctx: _,
        range: _,
        node_index: _,
        parenthesized: _,
    } = node;
    ComparableSlice::new(elts)
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct SliceFields<'a> {
    lower: Option<ComparableExpr<'a>>,
    upper: Option<ComparableExpr<'a>>,
    step: Option<ComparableExpr<'a>>,
}

fn slice_fields(node: &ast::ExprSlice) -> SliceFields<'_> {
    let ast::ExprSlice {
        lower,
        upper,
        step,
        range: _,
        node_index: _,
    } = node;
    SliceFields {
        lower: lower.as_ref().map(Into::into),
        upper: upper.as_ref().map(Into::into),
        step: step.as_ref().map(Into::into),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct IpyEscapeCommandFields<'a> {
    kind: ast::IpyEscapeKind,
    value: &'a str,
}

fn ipy_escape_command_fields(node: &ast::ExprIpyEscapeCommand) -> IpyEscapeCommandFields<'_> {
    let ast::ExprIpyEscapeCommand {
        kind,
        value,
        range: _,
        node_index: _,
    } = node;
    IpyEscapeCommandFields { kind: *kind, value }
}

struct ComparableBytes<'a>(&'a ast::BytesLiteralValue);

impl PartialEq for ComparableBytes<'_> {
    fn eq(&self, other: &Self) -> bool {
        if let ([left], [right]) = (self.0.as_slice(), other.0.as_slice()) {
            return left.as_slice() == right.as_slice();
        }

        // Implicit concatenation makes `b'ab' b'c'` equal to `b'a' b'bc'`.
        // Compare slices up to the next part boundary on either side so we can
        // compare the full byte sequences without allocating a joined buffer.
        // In this example, matching `a` exhausts the first right part. Matching
        // `b` then exhausts the first left part, leaving `c` in `right` for
        // the next left part.
        let mut right_parts = other
            .0
            .iter()
            .map(ast::BytesLiteral::as_slice)
            .filter(|part| !part.is_empty());
        let mut right: &[u8] = &[];
        for part in self.0 {
            let mut left = part.as_slice();
            while !left.is_empty() {
                if right.is_empty() {
                    let Some(next) = right_parts.next() else {
                        return false;
                    };
                    right = next;
                }
                let len = left.len().min(right.len());
                if left[..len] != right[..len] {
                    return false;
                }
                left = &left[len..];
                right = &right[len..];
            }
        }
        // All left bytes matched. Extra right bytes can be in the current
        // slice or in a later part. The iterator skips empty parts.
        right.is_empty() && right_parts.next().is_none()
    }
}

impl fmt::Debug for ComparableBytes<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_list();
        for part in self.0 {
            list.entries(part.as_slice());
        }
        list.finish()
    }
}

impl Eq for ComparableBytes<'_> {}

impl Hash for ComparableBytes<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // `b'a' b'b'` and `b'ab'` compare equal, so hash both as the slice `b"ab"`.
        // A hasher can give two one-byte writes a different result from one two-byte write.
        Cow::from(self.0).hash(state);
    }
}

type ComparableTypeParams<'a> = ComparableSlice<'a, ast::TypeParam, ComparableTypeParam<'a>>;
impl<'a> From<&'a ast::TypeParams> for ComparableTypeParams<'a> {
    fn from(params: &'a ast::TypeParams) -> Self {
        let ast::TypeParams {
            type_params,
            range: _,
            node_index: _,
        } = params;
        Self::new(type_params)
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableTypeParam<'a> {
    kind: ast::TypeParamKind,
    name: &'a str,
    bound: Option<ComparableExpr<'a>>,
    default: Option<ComparableExpr<'a>>,
}

impl<'a> From<&'a ast::TypeParam> for ComparableTypeParam<'a> {
    fn from(node: &'a ast::TypeParam) -> Self {
        let ast::TypeParam {
            kind,
            name,
            bound,
            default,
            range: _,
            node_index: _,
        } = node;
        Self {
            kind: *kind,
            name: name.as_str(),
            bound: bound.as_ref().map(Into::into),
            default: default.as_ref().map(Into::into),
        }
    }
}

/// A borrowed structural comparison key for a statement.
#[derive(Clone, Copy)]
pub struct ComparableStmt<'a>(&'a ast::Stmt);

impl<'a> From<&'a ast::Stmt> for ComparableStmt<'a> {
    fn from(node: &'a ast::Stmt) -> Self {
        Self(node)
    }
}

compare_enum!(ComparableStmt(Stmt) {
    FunctionDef => stmt_function_def_fields,
    ClassDef => stmt_class_def_fields,
    Return => stmt_return_fields,
    Delete => stmt_delete_fields,
    TypeAlias => stmt_type_alias_fields,
    Assign => stmt_assign_fields,
    AugAssign => stmt_aug_assign_fields,
    AnnAssign => stmt_ann_assign_fields,
    For => stmt_for_fields,
    While => stmt_while_fields,
    If => stmt_if_fields,
    With => stmt_with_fields,
    Match => stmt_match_fields,
    Raise => stmt_raise_fields,
    Try => stmt_try_fields,
    Assert => stmt_assert_fields,
    Import => stmt_import_fields,
    ImportFrom => stmt_import_from_fields,
    CImport => stmt_cimport_fields,
    CImportFrom => stmt_cimport_from_fields,
    COpaque => stmt_c_opaque_fields,
    CDecl => stmt_c_decl_fields,
    CFunctionDef => stmt_c_function_def_fields,
    CDefBlock => stmt_c_def_block_fields,
    CExtern => stmt_c_extern_fields,
    CTypedef => stmt_c_typedef_fields,
    CStruct => stmt_c_struct_fields,
    CEnum => stmt_c_enum_fields,
    CFused => stmt_c_fused_fields,
    CppClass => stmt_cpp_class_fields,
    CClassDef => stmt_c_class_def_fields,
    CProperty => stmt_c_property_fields,
    CInclude => stmt_c_include_fields,
    CompileTimeDef => stmt_compile_time_def_fields,
    CompileTimeIf => stmt_compile_time_if_fields,
    CForFrom => stmt_c_for_from_fields,
    CWithTemplate => stmt_c_with_template_fields,
    Global => stmt_global_fields,
    Nonlocal => stmt_nonlocal_fields,
    IpyEscapeCommand => stmt_ipy_escape_command_fields,
    Expr => stmt_expr_fields,
    Pass(ast::StmtPass { range: _, node_index: _ }),
    Break(ast::StmtBreak { range: _, node_index: _ }),
    Continue(ast::StmtContinue { range: _, node_index: _ }),
});

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtFunctionDefFields<'a> {
    is_async: bool,
    decorator_list: ComparableSlice<'a, ast::Decorator, ComparableExpr<'a>>,
    name: &'a str,
    type_params: Option<ComparableTypeParams<'a>>,
    parameters: ComparableParameters<'a>,
    returns: Option<ComparableExpr<'a>>,
    body: ComparableStmtSlice<'a>,
}

fn stmt_function_def_fields(node: &ast::StmtFunctionDef) -> StmtFunctionDefFields<'_> {
    let ast::StmtFunctionDef {
        is_async,
        name,
        parameters,
        body,
        decorator_list,
        returns,
        type_params,
        range: _,
        node_index: _,
    } = node;
    StmtFunctionDefFields {
        is_async: *is_async,
        name: name.as_str(),
        parameters: ComparableParameters(parameters),
        body: ComparableSlice::new(body),
        decorator_list: ComparableSlice::new(decorator_list),
        returns: returns.as_ref().map(Into::into),
        type_params: type_params.as_deref().map(Into::into),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtClassDefFields<'a> {
    decorator_list: ComparableSlice<'a, ast::Decorator, ComparableExpr<'a>>,
    name: &'a str,
    type_params: Option<ComparableTypeParams<'a>>,
    arguments: ComparableArguments<'a>,
    body: ComparableStmtSlice<'a>,
}

fn stmt_class_def_fields(node: &ast::StmtClassDef) -> StmtClassDefFields<'_> {
    let ast::StmtClassDef {
        name,
        arguments,
        body,
        decorator_list,
        type_params,
        range: _,
        node_index: _,
    } = node;
    StmtClassDefFields {
        name: name.as_str(),
        arguments: arguments.as_deref().map_or_default(Into::into),
        body: ComparableSlice::new(body),
        decorator_list: ComparableSlice::new(decorator_list),
        type_params: type_params.as_deref().map(Into::into),
    }
}

fn stmt_return_fields(node: &ast::StmtReturn) -> Option<ComparableExpr<'_>> {
    let ast::StmtReturn {
        value,
        range: _,
        node_index: _,
    } = node;
    value.as_ref().map(Into::into)
}

fn stmt_delete_fields(node: &ast::StmtDelete) -> ComparableExprSlice<'_> {
    let ast::StmtDelete {
        targets,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(targets)
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtTypeAliasFields<'a> {
    name: ComparableExpr<'a>,
    type_params: Option<ComparableTypeParams<'a>>,
    value: ComparableExpr<'a>,
}

fn stmt_type_alias_fields(node: &ast::StmtTypeAlias) -> StmtTypeAliasFields<'_> {
    let ast::StmtTypeAlias {
        range: _,
        node_index: _,
        name,
        type_params,
        value,
    } = node;
    StmtTypeAliasFields {
        name: name.into(),
        type_params: type_params.as_deref().map(Into::into),
        value: value.into(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtAssignFields<'a> {
    targets: ComparableExprSlice<'a>,
    value: ComparableExpr<'a>,
}

fn stmt_assign_fields(node: &ast::StmtAssign) -> StmtAssignFields<'_> {
    let ast::StmtAssign {
        targets,
        value,
        range: _,
        node_index: _,
    } = node;
    StmtAssignFields {
        targets: ComparableSlice::new(targets),
        value: value.into(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtAugAssignFields<'a> {
    target: ComparableExpr<'a>,
    op: ast::Operator,
    value: ComparableExpr<'a>,
}

fn stmt_aug_assign_fields(node: &ast::StmtAugAssign) -> StmtAugAssignFields<'_> {
    let ast::StmtAugAssign {
        target,
        op,
        value,
        range: _,
        node_index: _,
    } = node;
    StmtAugAssignFields {
        target: target.into(),
        op: *op,
        value: value.into(),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtAnnAssignFields<'a> {
    target: ComparableExpr<'a>,
    annotation: ComparableExpr<'a>,
    value: Option<ComparableExpr<'a>>,
    simple: bool,
}

fn stmt_ann_assign_fields(node: &ast::StmtAnnAssign) -> StmtAnnAssignFields<'_> {
    let ast::StmtAnnAssign {
        target,
        annotation,
        value,
        simple,
        range: _,
        node_index: _,
    } = node;
    StmtAnnAssignFields {
        target: target.into(),
        annotation: annotation.into(),
        value: value.as_ref().map(Into::into),
        simple: *simple,
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtForFields<'a> {
    is_async: bool,
    target: ComparableExpr<'a>,
    iter: ComparableExpr<'a>,
    body: ComparableStmtSlice<'a>,
    orelse: ComparableStmtSlice<'a>,
}

fn stmt_for_fields(node: &ast::StmtFor) -> StmtForFields<'_> {
    let ast::StmtFor {
        is_async,
        target,
        iter,
        body,
        orelse,
        range: _,
        node_index: _,
    } = node;
    StmtForFields {
        is_async: *is_async,
        target: target.into(),
        iter: iter.into(),
        body: ComparableSlice::new(body),
        orelse: ComparableSlice::new(orelse),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtWhileFields<'a> {
    test: ComparableExpr<'a>,
    body: ComparableStmtSlice<'a>,
    orelse: ComparableStmtSlice<'a>,
}

fn stmt_while_fields(node: &ast::StmtWhile) -> StmtWhileFields<'_> {
    let ast::StmtWhile {
        test,
        body,
        orelse,
        range: _,
        node_index: _,
    } = node;
    StmtWhileFields {
        test: test.into(),
        body: ComparableSlice::new(body),
        orelse: ComparableSlice::new(orelse),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtIfFields<'a> {
    test: ComparableExpr<'a>,
    body: ComparableStmtSlice<'a>,
    elif_else_clauses: ComparableSlice<'a, ast::ElifElseClause, ComparableElifElseClause<'a>>,
}

fn stmt_if_fields(node: &ast::StmtIf) -> StmtIfFields<'_> {
    let ast::StmtIf {
        test,
        body,
        elif_else_clauses,
        range: _,
        node_index: _,
    } = node;
    StmtIfFields {
        test: test.into(),
        body: ComparableSlice::new(body),
        elif_else_clauses: ComparableSlice::new(elif_else_clauses),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtWithFields<'a> {
    is_async: bool,
    items: ComparableSlice<'a, ast::WithItem, ComparableWithItem<'a>>,
    body: ComparableStmtSlice<'a>,
}

fn stmt_with_fields(node: &ast::StmtWith) -> StmtWithFields<'_> {
    let ast::StmtWith {
        is_async,
        items,
        body,
        range: _,
        node_index: _,
    } = node;
    StmtWithFields {
        is_async: *is_async,
        items: ComparableSlice::new(items),
        body: ComparableSlice::new(body),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtMatchFields<'a> {
    subject: ComparableExpr<'a>,
    cases: ComparableSlice<'a, ast::MatchCase, ComparableMatchCase<'a>>,
}

fn stmt_match_fields(node: &ast::StmtMatch) -> StmtMatchFields<'_> {
    let ast::StmtMatch {
        subject,
        cases,
        range: _,
        node_index: _,
    } = node;
    StmtMatchFields {
        subject: subject.into(),
        cases: ComparableSlice::new(cases),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtRaiseFields<'a> {
    exc: Option<ComparableExpr<'a>>,
    cause: Option<ComparableExpr<'a>>,
}

fn stmt_raise_fields(node: &ast::StmtRaise) -> StmtRaiseFields<'_> {
    let ast::StmtRaise {
        exc,
        cause,
        range: _,
        node_index: _,
    } = node;
    StmtRaiseFields {
        exc: exc.as_ref().map(Into::into),
        cause: cause.as_ref().map(Into::into),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtTryFields<'a> {
    body: ComparableStmtSlice<'a>,
    handlers: ComparableSlice<'a, ast::ExceptHandler, ComparableExceptHandler<'a>>,
    orelse: ComparableStmtSlice<'a>,
    finalbody: ComparableStmtSlice<'a>,
}

fn stmt_try_fields(node: &ast::StmtTry) -> StmtTryFields<'_> {
    let ast::StmtTry {
        body,
        handlers,
        orelse,
        finalbody,
        range: _,
        node_index: _,
    } = node;
    StmtTryFields {
        body: ComparableSlice::new(body),
        handlers: ComparableSlice::new(handlers),
        orelse: ComparableSlice::new(orelse),
        finalbody: ComparableSlice::new(finalbody),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtAssertFields<'a> {
    test: ComparableExpr<'a>,
    msg: Option<ComparableExpr<'a>>,
}

fn stmt_assert_fields(node: &ast::StmtAssert) -> StmtAssertFields<'_> {
    let ast::StmtAssert {
        test,
        msg,
        range: _,
        node_index: _,
    } = node;
    StmtAssertFields {
        test: test.into(),
        msg: msg.as_ref().map(Into::into),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtImportFields<'a> {
    names: ComparableSlice<'a, ast::Alias, ComparableAlias<'a>>,
    is_lazy: bool,
}

fn stmt_import_fields(node: &ast::StmtImport) -> StmtImportFields<'_> {
    let ast::StmtImport {
        names,
        is_lazy,
        range: _,
        node_index: _,
    } = node;
    StmtImportFields {
        names: ComparableSlice::new(names),
        is_lazy: *is_lazy,
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtImportFromFields<'a> {
    module: Option<&'a str>,
    names: ComparableSlice<'a, ast::Alias, ComparableAlias<'a>>,
    level: u32,
    is_lazy: bool,
}

fn stmt_import_from_fields(node: &ast::StmtImportFrom) -> StmtImportFromFields<'_> {
    let ast::StmtImportFrom {
        module,
        names,
        level,
        is_lazy,
        range: _,
        node_index: _,
    } = node;
    StmtImportFromFields {
        module: module.as_deref(),
        names: ComparableSlice::new(names),
        level: *level,
        is_lazy: *is_lazy,
    }
}

fn stmt_cimport_fields(
    node: &ast::StmtCImport,
) -> ComparableSlice<'_, ast::Alias, ComparableAlias<'_>> {
    let ast::StmtCImport {
        names,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(names)
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCImportFromFields<'a> {
    module: Option<&'a str>,
    names: ComparableSlice<'a, ast::Alias, ComparableAlias<'a>>,
    level: u32,
}

fn stmt_cimport_from_fields(node: &ast::StmtCImportFrom) -> StmtCImportFromFields<'_> {
    let ast::StmtCImportFrom {
        module,
        names,
        level,
        range: _,
        node_index: _,
    } = node;
    StmtCImportFromFields {
        module: module.as_deref(),
        names: ComparableSlice::new(names),
        level: *level,
    }
}

type ComparableDecoratorSlice<'a> = ComparableSlice<'a, ast::Decorator, ComparableExpr<'a>>;

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCDeclFields<'a> {
    base_type: Option<ComparableCType<'a>>,
    declarators: Vec<ComparableCDeclarator<'a>>,
    decorator_list: ComparableDecoratorSlice<'a>,
    kind: ast::CDefKind,
    visibility: ast::CVisibility,
    api: bool,
    inline_count: u32,
}

fn stmt_c_decl_fields(node: &ast::StmtCDecl) -> StmtCDeclFields<'_> {
    let ast::StmtCDecl {
        payload,
        range: _,
        node_index: _,
    } = node;
    let ast::CDeclPayload {
        base_type,
        declarators,
        decorator_list,
        kind,
        visibility,
        api,
        inline_count,
    } = &**payload;
    StmtCDeclFields {
        base_type: base_type.as_ref().map(Into::into),
        declarators: declarators.iter().map(Into::into).collect(),
        decorator_list: ComparableSlice::new(decorator_list),
        kind: *kind,
        visibility: *visibility,
        api: *api,
        inline_count: *inline_count,
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCFunctionDefFields<'a> {
    return_type: Option<ComparableCType<'a>>,
    declarator: ComparableCDeclarator<'a>,
    decorator_list: ComparableDecoratorSlice<'a>,
    kind: ast::CDefKind,
    visibility: ast::CVisibility,
    api: bool,
    inline_count: u32,
    body: ComparableStmtSlice<'a>,
}

fn stmt_c_function_def_fields(node: &ast::StmtCFunctionDef) -> StmtCFunctionDefFields<'_> {
    let ast::StmtCFunctionDef {
        payload,
        body,
        range: _,
        node_index: _,
    } = node;
    let ast::CFunctionDefPayload {
        return_type,
        declarator,
        decorator_list,
        kind,
        visibility,
        api,
        inline_count,
    } = &**payload;
    StmtCFunctionDefFields {
        return_type: return_type.as_ref().map(Into::into),
        declarator: declarator.into(),
        decorator_list: ComparableSlice::new(decorator_list),
        kind: *kind,
        visibility: *visibility,
        api: *api,
        inline_count: *inline_count,
        body: ComparableSlice::new(body),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCDefBlockFields<'a> {
    decorator_list: ComparableDecoratorSlice<'a>,
    visibility: ast::CVisibility,
    api: bool,
    nogil: bool,
    body: ComparableStmtSlice<'a>,
}

fn stmt_c_def_block_fields(node: &ast::StmtCDefBlock) -> StmtCDefBlockFields<'_> {
    let ast::StmtCDefBlock {
        decorator_list,
        visibility,
        api,
        nogil,
        body,
        range: _,
        node_index: _,
    } = node;
    StmtCDefBlockFields {
        decorator_list: ComparableSlice::new(decorator_list),
        visibility: *visibility,
        api: *api,
        nogil: *nogil,
        body: ComparableSlice::new(body),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCExternFields<'a> {
    include_file: Option<ComparableCPathLiteral<'a>>,
    namespace: Option<ComparableText<'a>>,
    verbatim: Option<ComparableText<'a>>,
    nogil: bool,
    is_legacy_import: bool,
    body: ComparableStmtSlice<'a>,
}

fn stmt_c_extern_fields(node: &ast::StmtCExtern) -> StmtCExternFields<'_> {
    let ast::StmtCExtern {
        payload,
        body,
        range: _,
        node_index: _,
    } = node;
    let ast::CExternPayload {
        include_file,
        namespace,
        verbatim,
        nogil,
        is_legacy_import,
    } = &**payload;
    StmtCExternFields {
        include_file: include_file.as_deref().map(Into::into),
        namespace: namespace.as_deref().map(Into::into),
        verbatim: verbatim.as_deref().map(Into::into),
        nogil: *nogil,
        is_legacy_import: *is_legacy_import,
        body: ComparableSlice::new(body),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCTypedefFields<'a> {
    decorator_list: ComparableDecoratorSlice<'a>,
    base_type: ComparableCType<'a>,
    declarators: Vec<ComparableCDeclarator<'a>>,
    visibility: ast::CVisibility,
    api: bool,
}

fn stmt_c_typedef_fields(node: &ast::StmtCTypedef) -> StmtCTypedefFields<'_> {
    let ast::StmtCTypedef {
        decorator_list,
        base_type,
        declarators,
        visibility,
        api,
        range: _,
        node_index: _,
    } = node;
    StmtCTypedefFields {
        decorator_list: ComparableSlice::new(decorator_list),
        base_type: base_type.into(),
        declarators: declarators.iter().map(Into::into).collect(),
        visibility: *visibility,
        api: *api,
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "these flags are independent pieces of syntax"
)]
struct StmtCStructFields<'a> {
    decorator_list: ComparableDecoratorSlice<'a>,
    name: &'a str,
    cname: Option<ComparableText<'a>>,
    kind: ast::CStructKind,
    packed: bool,
    visibility: ast::CVisibility,
    api: bool,
    is_ctypedef: bool,
    /// A forward declaration such as `ctypedef struct Opaque` has no body at all, which is not the
    /// same as the empty body of `cdef struct S: pass`.
    has_body: bool,
    body: ComparableStmtSlice<'a>,
}

fn stmt_c_struct_fields(node: &ast::StmtCStruct) -> StmtCStructFields<'_> {
    let ast::StmtCStruct {
        payload,
        body,
        range: _,
        node_index: _,
    } = node;
    let ast::CStructPayload {
        decorator_list,
        name,
        cname,
        kind,
        packed,
        visibility,
        api,
        is_ctypedef,
        has_body,
    } = &**payload;
    StmtCStructFields {
        decorator_list: ComparableSlice::new(decorator_list),
        name: name.as_str(),
        cname: cname.as_deref().map(Into::into),
        kind: *kind,
        packed: *packed,
        visibility: *visibility,
        api: *api,
        is_ctypedef: *is_ctypedef,
        has_body: *has_body,
        body: ComparableSlice::new(body),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "these flags are independent pieces of syntax"
)]
struct StmtCEnumFields<'a> {
    decorator_list: ComparableDecoratorSlice<'a>,
    name: Option<&'a str>,
    cname: Option<ComparableText<'a>>,
    underlying_type: Option<ComparableCType<'a>>,
    items: Vec<ComparableCEnumItem<'a>>,
    doc: Option<ComparableText<'a>>,
    scoped_kind: ast::CEnumScope,
    create_wrapper: bool,
    single_line: bool,
    visibility: ast::CVisibility,
    api: bool,
    is_ctypedef: bool,
}

fn stmt_c_enum_fields(node: &ast::StmtCEnum) -> StmtCEnumFields<'_> {
    let ast::StmtCEnum {
        payload,
        range: _,
        node_index: _,
    } = node;
    let ast::CEnumPayload {
        decorator_list,
        name,
        cname,
        underlying_type,
        items,
        doc,
        scoped_kind,
        create_wrapper,
        single_line,
        visibility,
        api,
        is_ctypedef,
    } = &**payload;
    StmtCEnumFields {
        decorator_list: ComparableSlice::new(decorator_list),
        name: name.as_deref(),
        cname: cname.as_deref().map(Into::into),
        underlying_type: underlying_type.as_ref().map(Into::into),
        items: items.iter().map(Into::into).collect(),
        doc: doc.as_deref().map(Into::into),
        scoped_kind: *scoped_kind,
        create_wrapper: *create_wrapper,
        single_line: *single_line,
        visibility: *visibility,
        api: *api,
        is_ctypedef: *is_ctypedef,
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCFusedFields<'a> {
    name: &'a str,
    types: Vec<ComparableCTypeId<'a>>,
    is_ctypedef: bool,
}

fn stmt_c_fused_fields(node: &ast::StmtCFused) -> StmtCFusedFields<'_> {
    let ast::StmtCFused {
        name,
        types,
        is_ctypedef,
        range: _,
        node_index: _,
    } = node;
    StmtCFusedFields {
        name: name.as_str(),
        types: types.iter().map(Into::into).collect(),
        is_ctypedef: *is_ctypedef,
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCppClassFields<'a> {
    decorator_list: ComparableDecoratorSlice<'a>,
    name: &'a str,
    cname: Option<ComparableText<'a>>,
    /// `None` means no bracket was written, which differs from an empty bracket.
    templates: Option<Vec<ComparableCTemplateParam<'a>>>,
    bases: Vec<ComparableCTypeId<'a>>,
    nogil: bool,
    has_body: bool,
    body: ComparableStmtSlice<'a>,
}

fn stmt_cpp_class_fields(node: &ast::StmtCppClass) -> StmtCppClassFields<'_> {
    let ast::StmtCppClass {
        payload,
        body,
        range: _,
        node_index: _,
    } = node;
    let ast::CppClassPayload {
        decorator_list,
        name,
        cname,
        templates,
        bases,
        nogil,
        has_body,
    } = &**payload;
    StmtCppClassFields {
        decorator_list: ComparableSlice::new(decorator_list),
        name: name.as_str(),
        cname: cname.as_deref().map(Into::into),
        templates: templates
            .as_ref()
            .map(|templates| templates.iter().map(Into::into).collect()),
        bases: bases.iter().map(Into::into).collect(),
        nogil: *nogil,
        has_body: *has_body,
        body: ComparableSlice::new(body),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCClassDefFields<'a> {
    module_path: Vec<&'a str>,
    name: &'a str,
    as_name: Option<&'a str>,
    bases: Vec<ComparableCTypeId<'a>>,
    options: Option<ComparableCClassOptions<'a>>,
    decorator_list: ComparableDecoratorSlice<'a>,
    visibility: ast::CVisibility,
    api: bool,
    is_ctypedef: bool,
    has_body: bool,
    body: ComparableStmtSlice<'a>,
}

fn stmt_c_class_def_fields(node: &ast::StmtCClassDef) -> StmtCClassDefFields<'_> {
    let ast::StmtCClassDef {
        payload,
        body,
        range: _,
        node_index: _,
    } = node;
    let ast::CClassDefPayload {
        module_path,
        name,
        as_name,
        bases,
        options,
        decorator_list,
        visibility,
        api,
        is_ctypedef,
        has_body,
    } = &**payload;
    StmtCClassDefFields {
        module_path: module_path.iter().map(ast::Identifier::as_str).collect(),
        name: name.as_str(),
        as_name: as_name.as_deref(),
        bases: bases.iter().map(Into::into).collect(),
        options: options.as_ref().map(Into::into),
        decorator_list: ComparableSlice::new(decorator_list),
        visibility: *visibility,
        api: *api,
        is_ctypedef: *is_ctypedef,
        has_body: *has_body,
        body: ComparableSlice::new(body),
    }
}

fn stmt_c_property_fields(node: &ast::StmtCProperty) -> (&str, ComparableStmtSlice<'_>) {
    let ast::StmtCProperty {
        name,
        body,
        range: _,
        node_index: _,
    } = node;
    (name.as_str(), ComparableSlice::new(body))
}

/// Compares a path by the name Cython reads, so `include b"x.pxi"` equals `include "x.pxi"`.
#[derive(Debug, PartialEq, Eq, Hash)]
struct ComparableCPathLiteral<'a>(Cow<'a, str>);

impl<'a> From<&'a ast::CPathLiteral> for ComparableCPathLiteral<'a> {
    fn from(path: &'a ast::CPathLiteral) -> Self {
        Self(path.to_str())
    }
}

fn stmt_c_include_fields(node: &ast::StmtCInclude) -> ComparableCPathLiteral<'_> {
    let ast::StmtCInclude {
        path,
        range: _,
        node_index: _,
    } = node;
    path.as_ref().into()
}

fn stmt_compile_time_def_fields(node: &ast::StmtCompileTimeDef) -> (&str, ComparableExpr<'_>) {
    let ast::StmtCompileTimeDef {
        name,
        value,
        range: _,
        node_index: _,
    } = node;
    (name.as_str(), value.into())
}

fn stmt_compile_time_if_fields(node: &ast::StmtCompileTimeIf) -> StmtIfFields<'_> {
    let ast::StmtCompileTimeIf {
        test,
        body,
        elif_else_clauses,
        range: _,
        node_index: _,
    } = node;
    StmtIfFields {
        test: test.into(),
        body: ComparableSlice::new(body),
        elif_else_clauses: ComparableSlice::new(elif_else_clauses),
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct StmtCForFromFields<'a> {
    target: ComparableExpr<'a>,
    bound1: ComparableExpr<'a>,
    relation1: ast::CmpOp,
    bound2: ComparableExpr<'a>,
    relation2: ast::CmpOp,
    step: Option<ComparableExpr<'a>>,
    /// `for i from 0 <= i < n:` and the shorter `for 0 <= i < n:` build the same bounds, so the
    /// flag is what keeps the two spellings apart.
    has_from: bool,
    body: ComparableStmtSlice<'a>,
    orelse: ComparableStmtSlice<'a>,
}

fn stmt_c_for_from_fields(node: &ast::StmtCForFrom) -> StmtCForFromFields<'_> {
    let ast::StmtCForFrom {
        payload,
        body,
        orelse,
        range: _,
        node_index: _,
    } = node;
    let ast::CForFromPayload {
        target,
        bound1,
        relation1,
        bound2,
        relation2,
        step,
        has_from,
    } = &**payload;
    StmtCForFromFields {
        target: target.into(),
        bound1: bound1.into(),
        relation1: *relation1,
        bound2: bound2.into(),
        relation2: *relation2,
        step: step.as_ref().map(Into::into),
        has_from: *has_from,
        body: ComparableSlice::new(body),
        orelse: ComparableSlice::new(orelse),
    }
}

fn stmt_c_with_template_fields(
    node: &ast::StmtCWithTemplate,
) -> (
    ComparableSlice<'_, ast::Identifier, ComparableText<'_>>,
    ComparableStmtSlice<'_>,
) {
    let ast::StmtCWithTemplate {
        templates,
        body,
        range: _,
        node_index: _,
    } = node;
    (ComparableSlice::new(templates), ComparableSlice::new(body))
}

/// The Cython fallback node, compared by its source text.
fn stmt_c_opaque_fields(node: &ast::StmtCOpaque) -> &str {
    let ast::StmtCOpaque {
        value,
        operands: _,
        range: _,
        node_index: _,
    } = node;
    value
}

fn stmt_global_fields(
    node: &ast::StmtGlobal,
) -> ComparableSlice<'_, ast::Identifier, ComparableText<'_>> {
    let ast::StmtGlobal {
        names,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(names)
}

fn stmt_nonlocal_fields(
    node: &ast::StmtNonlocal,
) -> ComparableSlice<'_, ast::Identifier, ComparableText<'_>> {
    let ast::StmtNonlocal {
        names,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(names)
}

fn stmt_ipy_escape_command_fields(node: &ast::StmtIpyEscapeCommand) -> IpyEscapeCommandFields<'_> {
    let ast::StmtIpyEscapeCommand {
        kind,
        value,
        range: _,
        node_index: _,
    } = node;
    IpyEscapeCommandFields { kind: *kind, value }
}

fn stmt_expr_fields(node: &ast::StmtExpr) -> ComparableExpr<'_> {
    let ast::StmtExpr {
        value,
        range: _,
        node_index: _,
    } = node;
    value.into()
}

#[derive(Clone, Copy)]
pub struct ComparableMod<'a>(&'a ast::Mod);

impl<'a> From<&'a ast::Mod> for ComparableMod<'a> {
    fn from(node: &'a ast::Mod) -> Self {
        Self(node)
    }
}

compare_enum!(ComparableMod(Mod) {
    Module => mod_module_fields,
    Expression => mod_expression_fields,
});

fn mod_module_fields(node: &ast::ModModule) -> ComparableStmtSlice<'_> {
    let ast::ModModule {
        body,
        range: _,
        node_index: _,
    } = node;
    ComparableSlice::new(body)
}

fn mod_expression_fields(node: &ast::ModExpression) -> ComparableExpr<'_> {
    let ast::ModExpression {
        body,
        range: _,
        node_index: _,
    } = node;
    body.into()
}

/// Wrapper around [`Expr`] that implements [`Hash`] and [`PartialEq`] according to Python
/// semantics:
///
/// > Values that compare equal (such as 1, 1.0, and True) can be used interchangeably to index the
/// > same dictionary entry.
///
/// For example, considers `True`, `1`, and `1.0` to be equal, as they hash to the same value
/// in Python, along with `False`, `0`, and `0.0`.
///
/// See: <https://docs.python.org/3/library/stdtypes.html#mapping-types-dict>
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct HashableExpr<'a>(HashableExprKind<'a>);

#[derive(Debug, PartialEq, Eq, Hash)]
enum HashableExprKind<'a> {
    Comparable(ComparableExpr<'a>),
    Number(HashableNumber),
    NamedExpr {
        target: ComparableExpr<'a>,
        value: Box<HashableExprKind<'a>>,
    },
    Tuple(Vec<HashableExprKind<'a>>),
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct HashableNumber {
    real: HashableReal,
    imag: HashableReal,
}

impl HashableNumber {
    fn real(real: HashableReal) -> Self {
        Self {
            real,
            imag: HashableReal::Integer(0),
        }
    }

    fn complex(real: HashableReal, imag: HashableReal) -> Self {
        Self { real, imag }
    }

    fn negate(mut self) -> Self {
        self.real.negate();
        self.imag.negate();
        self
    }

    fn into_real(self) -> Option<HashableReal> {
        self.imag.is_zero().then_some(self.real)
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum HashableReal {
    Integer(i128),
    Float(u64),
}

impl HashableReal {
    fn from_int(value: &ast::Int) -> Option<Self> {
        value.as_u64().map(i128::from).map(Self::Integer)
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::float_cmp,
        reason = "the round-trip check guarantees that the float is exactly representable as an integer"
    )]
    fn from_float(value: f64) -> Self {
        if value.is_finite() && value.abs() < U64_EXCLUSIVE_UPPER_BOUND {
            let integer = value as i128;
            if integer as f64 == value {
                return Self::Integer(integer);
            }
        }
        Self::Float(value.to_bits())
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "Python converts real components to floats before complex arithmetic"
    )]
    fn into_float(self) -> Self {
        match self {
            Self::Integer(integer) => Self::from_float(integer as f64),
            Self::Float(_) => self,
        }
    }

    fn is_zero(&self) -> bool {
        matches!(self, Self::Integer(0))
    }

    fn negate(&mut self) {
        match self {
            Self::Integer(integer) => *integer = -*integer,
            Self::Float(bits) => *bits ^= 1 << 63,
        }
    }
}

// `2^64`, the exclusive upper bound for values representable as a `u64`.
const U64_EXCLUSIVE_UPPER_BOUND: f64 = 18_446_744_073_709_551_616.0;

impl<'a> From<&'a Expr> for HashableExpr<'a> {
    fn from(expr: &'a Expr) -> Self {
        /// Returns a version of the given expression that can be hashed and compared according to
        /// Python  semantics.
        fn as_hashable(expr: &Expr) -> HashableExprKind<'_> {
            if let Some(constant) = as_hashable_constant(expr) {
                return constant;
            }

            match expr {
                Expr::Named(named) => HashableExprKind::NamedExpr {
                    target: ComparableExpr::from(&named.target),
                    value: Box::new(as_hashable(&named.value)),
                },
                _ => HashableExprKind::Comparable(ComparableExpr::from(expr)),
            }
        }

        /// Returns a hashable representation if the expression's value is statically known.
        fn as_hashable_constant(expr: &Expr) -> Option<HashableExprKind<'_>> {
            if let Some(number) = as_number(expr) {
                return Some(HashableExprKind::Number(number));
            }

            let kind = match expr {
                Expr::Tuple(tuple) => HashableExprKind::Tuple(
                    tuple
                        .iter()
                        .map(as_hashable_constant)
                        .collect::<Option<_>>()?,
                ),
                _ if expr.is_literal_expr() => {
                    HashableExprKind::Comparable(ComparableExpr::from(expr))
                }
                _ => return None,
            };

            Some(kind)
        }

        fn as_number(expr: &Expr) -> Option<HashableNumber> {
            match expr {
                Expr::BooleanLiteral(boolean) => Some(HashableNumber::real(HashableReal::Integer(
                    i128::from(u8::from(boolean.value)),
                ))),
                Expr::NumberLiteral(number) => match &number.value {
                    Number::Int(int) => HashableReal::from_int(int).map(HashableNumber::real),
                    Number::Float(float) => {
                        Some(HashableNumber::real(HashableReal::from_float(*float)))
                    }
                    Number::Complex { real, imag } => Some(HashableNumber::complex(
                        HashableReal::from_float(*real),
                        HashableReal::from_float(*imag),
                    )),
                },
                Expr::UnaryOp(ast::ExprUnaryOp { op, operand, .. }) => match op {
                    ast::UnaryOp::UAdd => as_number(operand),
                    ast::UnaryOp::USub => as_number(operand).map(HashableNumber::negate),
                    ast::UnaryOp::Invert | ast::UnaryOp::Not => None,
                },
                Expr::BinOp(ast::ExprBinOp {
                    left,
                    op: op @ (ast::Operator::Add | ast::Operator::Sub),
                    right,
                    ..
                }) => {
                    let real = as_number(left)?.into_real()?.into_float();
                    let Expr::NumberLiteral(ast::ExprNumberLiteral {
                        value:
                            Number::Complex {
                                real: complex_real,
                                imag,
                            },
                        ..
                    }) = right.as_ref()
                    else {
                        return None;
                    };
                    let complex_real = HashableReal::from_float(*complex_real);
                    if !complex_real.is_zero() {
                        return None;
                    }
                    let mut imag = HashableReal::from_float(*imag);
                    if op.is_sub() {
                        imag.negate();
                    }
                    Some(HashableNumber::complex(real, imag))
                }
                _ => None,
            }
        }

        Self(as_hashable(expr))
    }
}
