//! Analysis that is specific to Cython sources and shared between rule families.

use std::path::Path;

use ruff_python_ast::token::{TokenKind, Tokens};
use ruff_python_ast::visitor::source_order::{self, SourceOrderVisitor, TraversalSignal};
use ruff_python_ast::{
    Alias, AnyNodeRef, CDefKind, CExceptionSpec, CParameter, ExprCAddressOf, ExprCCast, Identifier,
    ModModule, Parameter, PySourceType, Stmt, StmtCFunctionDef,
};
use ruff_text_size::{Ranged, TextRange};

/// Whether a lint rule runs on Cython sources.
///
/// A rule runs on a `.pyx`, `.pxd` or `.pxi` file only if its `#[violation_metadata(..)]`
/// attribute declares a `cython` support level:
///
/// ```ignore
/// #[violation_metadata(
///     stable_since = "0.0.0",
///     category = Category::Style,
///     cython = CythonSupport::Supported
/// )]
/// struct BareExcept;
/// ```
///
/// Rules without a `cython` key default to [`CythonSupport::Unsupported`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CythonSupport {
    /// The rule does not run on Cython sources.
    Unsupported,
    /// The rule, including any fix it offers, is correct on Cython.
    Supported,
    /// The rule reports true positives on Cython, but its fix would rewrite the source into
    /// invalid Cython, so the fix is withheld there.
    SupportedWithoutFix,
}

impl CythonSupport {
    /// Returns `true` if the rule may run on a Cython source.
    pub const fn is_enabled(self) -> bool {
        matches!(self, Self::Supported | Self::SupportedWithoutFix)
    }

    /// Returns `true` if a diagnostic this rule reports on a Cython source must not carry a fix.
    pub(crate) const fn suppresses_fix(self) -> bool {
        matches!(self, Self::SupportedWithoutFix)
    }
}

/// Returns the directory of a `.pyx` or `.pxd` file if it has a Cython package marker.
pub(crate) fn cython_package_path(path: &Path) -> Option<&Path> {
    if !matches!(
        PySourceType::try_from_path(path),
        Some(PySourceType::Cython | PySourceType::CythonDefinition)
    ) {
        return None;
    }
    let directory = path.parent()?;
    ["__init__.pyx", "__init__.pxd"]
        .iter()
        .any(|initializer| directory.join(initializer).is_file())
        .then_some(directory)
}

/// Returns whether a top-level Cython statement only declares names or types.
///
/// These declarations are processed before module execution, so an import can follow them
/// without changing the order of executable statements.
pub(crate) fn is_non_executable_declaration(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::CDecl(decl) => decl
            .payload
            .declarators
            .iter()
            // Parameter defaults are part of the signature, not module execution.
            .all(|declarator| {
                declarator
                    .name_declarator()
                    .is_none_or(|leaf| leaf.default.is_none())
                    || declarator.function().is_some()
            }),
        Stmt::CDefBlock(block) => block.body.iter().all(is_non_executable_declaration),
        Stmt::CExtern(_)
        | Stmt::CTypedef(_)
        | Stmt::CStruct(_)
        | Stmt::CFused(_)
        | Stmt::CppClass(_) => true,
        Stmt::CEnum(enum_stmt) => !enum_stmt.payload.create_wrapper,
        Stmt::CClassDef(class_def) => class_def.body.is_empty(),
        _ => false,
    }
}

impl std::fmt::Display for CythonSupport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CythonSupport::Supported => {
                write!(f, "This rule runs on [Cython](../cython.md) files.")
            }
            CythonSupport::SupportedWithoutFix => write!(
                f,
                "This rule runs on [Cython](../cython.md) files, but its fix is not offered."
            ),
            CythonSupport::Unsupported => {
                write!(f, "This rule does not run on [Cython](../cython.md) files.")
            }
        }
    }
}

/// Which language a token of a Cython file belongs to.
///
/// Cython spells its C declarations with the same punctuation Python uses for operators, so the
/// same character means different things in neighbouring lines:
///
/// ```cython
/// cdef int *p          # `*` introduces a pointer declarator
/// cdef int n = a * b   # `*` is multiplication
/// ```
///
/// Rules that reason about operator spacing have to tell those apart, and the token stream alone
/// cannot: whether a `*` is a declarator depends on the enclosing grammar production. The parser
/// has already made that decision, so [`CTokenRoles`] reads it back off the AST.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TokenRole {
    /// The token spells ordinary Python, including an expression nested inside a C declaration
    /// such as the array length in `cdef int buf[N * 2]`.
    Python,
    /// The token is part of a C type, declarator, cast, exception specification or `&` operand
    /// marker, where Python's punctuation conventions do not apply.
    CSyntax,
}

/// The role of every token of a parsed Cython file, indexed by the token's position in
/// [`Tokens`].
///
/// Only build this for Cython sources. In Python sources every token is [`TokenRole::Python`] and
/// the lookup is pure overhead.
#[derive(Debug)]
pub(crate) struct CTokenRoles {
    roles: Box<[TokenRole]>,
}

impl CTokenRoles {
    pub(crate) fn from_module(module: &ModModule, tokens: &Tokens) -> Self {
        let mut painter = Painter {
            tokens,
            roles: vec![TokenRole::Python; tokens.len()],
        };

        source_order::walk_body(&mut painter, &module.body);

        Self {
            roles: painter.roles.into_boxed_slice(),
        }
    }

    /// Returns `true` if the token at `index` spells C declaration syntax rather than Python.
    ///
    /// `index` is the token's index in the [`Tokens`] this was built from.
    pub(crate) fn is_c_syntax(&self, index: usize) -> bool {
        self.roles
            .get(index)
            .is_some_and(|role| *role == TokenRole::CSyntax)
    }
}

/// Assigns a [`TokenRole`] to every token by painting node ranges in source order.
///
/// The source-order visitor enters a node before its children, so painting a node's whole range
/// and then letting the children repaint their own sub-ranges yields the role of the innermost
/// node covering each token. That is what makes `cdef int buf[N * 2]` work: the declarator paints
/// the brackets as C syntax and the length expression paints `N * 2` back to Python.
struct Painter<'a> {
    tokens: &'a Tokens,
    roles: Vec<TokenRole>,
}

impl Painter<'_> {
    /// Returns the half-open index range of the tokens that start inside `range`.
    fn token_indices(&self, range: TextRange) -> std::ops::Range<usize> {
        let start = self
            .tokens
            .partition_point(|token| token.start() < range.start());
        let end = self
            .tokens
            .partition_point(|token| token.start() < range.end());
        start..end.max(start)
    }

    fn paint(&mut self, range: TextRange, role: TokenRole) {
        let indices = self.token_indices(range);
        self.roles[indices].fill(role);
    }

    /// Paints `<int>` in `x = <int>y` as C syntax.
    ///
    /// The cast has no node of its own for the angle brackets, and its range extends over the
    /// operand, so the painted range stops at the closing `>` (or at the `?` of `<int?>`). Were it
    /// to run all the way to the operand it would also swallow a parenthesis that belongs to the
    /// operand, as in `<int>(a + b)`, because a parenthesised expression's range starts inside its
    /// parentheses.
    fn paint_cast_prefix(&mut self, cast: &ExprCCast) {
        let indices = self.token_indices(TextRange::new(cast.start(), cast.value.start()));
        let Some(closing) = self.tokens[indices.clone()]
            .iter()
            .rposition(|token| matches!(token.kind(), TokenKind::Greater | TokenKind::Question))
        else {
            return;
        };

        self.roles[indices.start..=indices.start + closing].fill(TokenRole::CSyntax);
    }

    /// Paints `except? -1` as C syntax, except for the `except` keyword itself.
    ///
    /// The keyword has to keep its Python role so that the rules which distinguish unary from
    /// binary operators still see a keyword before the `-`, and read `-1` as the negative literal
    /// it is rather than as a subtraction with a missing space.
    fn paint_exception_spec(&mut self, spec: &CExceptionSpec) {
        let indices = self.token_indices(spec.range());
        self.roles[indices.clone()].fill(TokenRole::CSyntax);

        if self
            .tokens
            .get(indices.start)
            .is_some_and(|token| token.kind() == TokenKind::Except)
        {
            self.roles[indices.start] = TokenRole::Python;
        }
    }

    /// Paints the `cdef` or `cpdef` that opens a C function definition as C syntax.
    ///
    /// Both are soft keywords, so the lexer emits plain name tokens for them. Painting them lets
    /// the logical-line rules recognise `cdef int f(x: int = 1):` as a function definition, which
    /// they otherwise take for an expression that merely contains parentheses.
    fn paint_c_function_keyword(&mut self, function: &StmtCFunctionDef) {
        if function.payload.kind == CDefKind::Implicit {
            return;
        }
        let start = function
            .payload
            .decorator_list
            .last()
            .map_or(function.start(), Ranged::end);
        let indices = self.token_indices(TextRange::new(start, function.end()));

        if let Some(offset) = self.tokens[indices.clone()]
            .iter()
            .position(|token| token.kind() == TokenKind::Identifier)
        {
            self.roles[indices.start + offset] = TokenRole::CSyntax;
        }
    }

    /// Paints the `cimport` of `from libc.time cimport (clock_t, time_t)` as C syntax.
    ///
    /// `cimport` is a soft keyword, so the lexer emits a plain name token for it. Rules that key
    /// off an identifier would otherwise misread the statement: `E211` sees `cimport (` as a call
    /// with a stray space before its argument list.
    fn paint_c_import_keyword(
        &mut self,
        module: Option<&Identifier>,
        names: &[Alias],
        statement: TextRange,
    ) {
        let start = module.map_or(statement.start(), Ranged::end);
        let end = names.first().map_or(statement.end(), Ranged::start);
        let indices = self.token_indices(TextRange::new(start, end));

        if let Some(offset) = self.tokens[indices.clone()]
            .iter()
            .position(|token| token.kind() == TokenKind::Identifier)
        {
            self.roles[indices.start + offset] = TokenRole::CSyntax;
        }
    }
}

impl<'a> SourceOrderVisitor<'a> for Painter<'_> {
    fn enter_node(&mut self, node: AnyNodeRef<'a>) -> TraversalSignal {
        if let Some(role) = node_role(node) {
            self.paint(node.range(), role);
        }

        match node {
            AnyNodeRef::ExprCCast(cast) => self.paint_cast_prefix(cast),
            AnyNodeRef::StmtCFunctionDef(function) => self.paint_c_function_keyword(function),
            // `cdef int f(x: int=1)`: a parameter with a Python annotation spells its default the
            // Python way, so E251/E252 must see that `=`. `int x=1` has no annotation and stays C.
            AnyNodeRef::CParameter(CParameter {
                annotation: Some(annotation),
                default: Some(default),
                ..
            }) => self.paint(
                TextRange::new(annotation.end(), default.start()),
                TokenRole::Python,
            ),
            AnyNodeRef::CExceptionSpec(spec) => self.paint_exception_spec(spec),
            AnyNodeRef::StmtCImport(import) => {
                self.paint_c_import_keyword(None, &import.names, import.range);
            }
            AnyNodeRef::StmtCImportFrom(import) => {
                self.paint_c_import_keyword(import.module.as_ref(), &import.names, import.range);
            }
            // `cdef int *p = &value`: the `&` is address-of, not bitwise and.
            AnyNodeRef::ExprCAddressOf(ExprCAddressOf { operand, .. }) => self.paint(
                TextRange::new(node.start(), operand.start()),
                TokenRole::CSyntax,
            ),
            // `def f(int x=1)`: a C-typed parameter writes its default the C way, without spaces
            // around the `=`, so E251/E252 must not see that `=`.
            AnyNodeRef::Parameter(Parameter {
                cython: Some(_),
                default: Some(default),
                ..
            }) => self.paint(
                TextRange::new(node.start(), default.start()),
                TokenRole::CSyntax,
            ),
            _ => {}
        }

        TraversalSignal::Traverse
    }
}

/// Returns the role every token of `node` takes unless a nested node repaints it, or `None` for
/// nodes that leave the role of the tokens they cover unchanged.
fn node_role(node: AnyNodeRef) -> Option<TokenRole> {
    // An expression nested in a C declaration is still Python, so expressions repaint even when
    // the declaration painted them first. `ExprCCast` and `ExprCAddressOf` additionally paint
    // their own C-syntax prefix back over this, in `enter_node`.
    if node.is_expression() {
        return Some(TokenRole::Python);
    }

    if node.is_c_type() || node.is_c_declarator() {
        return Some(TokenRole::CSyntax);
    }

    match node {
        AnyNodeRef::CTypeId(_)
        | AnyNodeRef::CTypeKeyword(_)
        | AnyNodeRef::CParameter(_)
        | AnyNodeRef::CParameterType(_)
        | AnyNodeRef::CEnumItem(_)
        | AnyNodeRef::CTemplateParam(_)
        | AnyNodeRef::CClassOptions(_) => Some(TokenRole::CSyntax),
        // A statement Cython support cannot yet model hides its real structure, so treat all of
        // it as C syntax rather than report spacing diagnostics about tokens we cannot explain.
        AnyNodeRef::StmtCOpaque(_) => Some(TokenRole::CSyntax),
        _ => None,
    }
}
