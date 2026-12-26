//! Parsing for C declarations: a base type shared by one or more declarators, as in
//! `cdef int *a, b[10]`. Cython's grammar is permissive, so `int *a`, `int* a` and `int * a` all
//! produce the same tree.

use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{
    self as ast, AtomicNodeIndex, CCallingConvention, CDeclarator, CDefKind, CExceptionKind,
    CExceptionSpec, CLongness, CNoneCheck, CParameter, CPlusHandler, CPxdDefault, CSignedness,
    CType, CTypeArgument, CTypeId, CTypeKeyword, CVisibility, Stmt,
};
use ruff_text_size::{Ranged, TextRange, TextSize};
use thin_vec::ThinVec;

use crate::ParseErrorType;
use crate::parser::cython::{CYTHON_DECLARATION_KEYWORDS, func::c_type_is_present};
use crate::parser::expression::ExpressionContext;
use crate::parser::progress::ParserProgress;
use crate::parser::{Parser, RecoveryContextKind};
use crate::token_set::TokenSet;

/// C's own type keywords. A name from this list sets `is_basic` on [`ast::CTypeName`].
/// These keywords are parser-level constructs, separate from `ruff_python_stdlib` builtins,
/// since the parser must recognize them before any semantic analysis.
const BASIC_C_TYPE_NAMES: &[&str] = &["void", "char", "int", "float", "double", "bint"];

/// The keywords that describe a C integer's sign and width. They may appear on their own, in which
/// case C implies `int`: `cdef unsigned long n` and `cdef unsigned long int n` declare the same
/// type.
const SIGN_AND_LONGNESS_WORDS: &[&str] = &["short", "long", "signed", "unsigned"];

/// Typedefs that Cython knows about without a declaration, so that `cdef Py_ssize_t n` needs no
/// `cimport`. They behave like the basic type keywords.
///
/// Cython also hard-codes each one's sign and width, for example that `size_t` is unsigned. That
/// is not copied into [`ast::CTypeName::signedness`], which records only the sign keyword the
/// source wrote.
const SPECIAL_BASIC_C_TYPE_NAMES: &[&str] = &[
    "Py_UNICODE",
    "Py_UCS4",
    "Py_hash_t",
    "Py_ssize_t",
    "ssize_t",
    "size_t",
    "ptrdiff_t",
    "Py_tss_t",
];

/// The platform-specific calling conventions Cython understands. They are written in front of the
/// declarator they apply to, as in `cdef void __stdcall callback(int code)`.
const CALLING_CONVENTION_WORDS: &[&str] = &["__stdcall", "__cdecl", "__fastcall"];

/// The tokens that end a C parameter list.
///
/// `*`, `**` and `/` are Python's parameter markers, which a C signature cannot use but the
/// Python-visible half of a `cpdef` signature can, so they are left for the caller. `:` and
/// `Newline` guard against running off the end of a malformed signature.
const PARAMETER_LIST_END: TokenSet = TokenSet::new([
    TokenKind::Star,
    TokenKind::DoubleStar,
    TokenKind::Ellipsis,
    TokenKind::Rpar,
    TokenKind::Colon,
    TokenKind::Slash,
    TokenKind::Newline,
    TokenKind::EndOfFile,
]);

/// The symbols that may be bumped as a single token when they name an overloaded C++ operator.
///
/// Cython does not keep a list of operator spellings at this point in its grammar. It accepts the
/// token after the word `operator` whenever that token's text contains at least one of the
/// characters `+ - * / < = > ! % & | ( [ ^ ~ ,`, and only afterwards warns about the handful of
/// operators its code generator cannot emit. That warning is not fatal, so `X* operator->()`
/// parses even though Cython refuses to compile it. This set is the same rule written out for
/// Ruff's token kinds, so that declarations which merely mention an exotic operator still parse.
/// `(`, `[`, `+`, `-`, `|` and `&` are absent because they need the extra lookahead that
/// [`Parser::parse_c_operator_symbol`] gives them.
const OVERLOADABLE_OPERATOR_SYMBOLS: TokenSet = TokenSet::new([
    TokenKind::Exclamation,
    TokenKind::Star,
    TokenKind::DoubleStar,
    TokenKind::Slash,
    TokenKind::DoubleSlash,
    TokenKind::Percent,
    TokenKind::Tilde,
    TokenKind::CircumFlex,
    TokenKind::LeftShift,
    TokenKind::RightShift,
    TokenKind::EqEqual,
    TokenKind::NotEqual,
    TokenKind::Less,
    TokenKind::LessEqual,
    TokenKind::Greater,
    TokenKind::GreaterEqual,
    TokenKind::Rarrow,
    TokenKind::Equal,
    TokenKind::ColonEqual,
    TokenKind::PlusEqual,
    TokenKind::MinusEqual,
    TokenKind::StarEqual,
    TokenKind::DoubleStarEqual,
    TokenKind::SlashEqual,
    TokenKind::DoubleSlashEqual,
    TokenKind::PercentEqual,
    TokenKind::AmperEqual,
    TokenKind::VbarEqual,
    TokenKind::CircumflexEqual,
    TokenKind::LeftShiftEqual,
    TokenKind::RightShiftEqual,
    TokenKind::AtEqual,
    TokenKind::Comma,
]);

/// Whether a base type is being parsed immediately before a declarator.
///
/// This decides what happens to a lone identifier. In `cdef spam` there is no type at all: `spam`
/// is the name being declared. In `cdef spam ham`, `spam` is the type of `ham`. The parser cannot
/// tell the two apart until it has looked past the identifier, so
/// [`CTypePosition::BeforeDeclarator`] enables that lookahead, and [`CTypePosition::Standalone`]
/// disables it for the positions where no declarator can follow and an identifier is therefore
/// always a type name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum CTypePosition {
    /// No declarator follows.
    Standalone,
    /// A declarator follows and may claim the identifier as the declared name.
    BeforeDeclarator,
}

/// Where a declarator appears, which decides what may follow its name.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::parser) struct CDeclaratorContext {
    /// Whether `= value` after the name is an initializer, as in `cdef int x = 1`.
    ///
    /// It is not in a parameter list, where the caller handles the default itself, because a
    /// `.pxd` file writes the placeholders `=*` and `=?` there instead of a value.
    assignable: bool,

    /// Whether a name of `operator` may be followed by the symbol of an overloaded C++ operator,
    /// as in `bint operator==(Point other)`. Cython allows this only in `extern` contexts, where
    /// the declaration describes C++ that already exists.
    allow_operator: bool,
    /// Whether a calling convention written on this declarator may stand on its own, which Cython
    /// allows only directly inside parentheses, as in the `(__cdecl *f)` of a function pointer.
    /// Anywhere else it has to be followed by a parameter list.
    calling_convention_allowed: bool,
}

impl CDeclaratorContext {
    /// The same context for the declarator inside a pair of parentheses.
    fn in_parentheses(self) -> Self {
        Self {
            calling_convention_allowed: true,
            ..self
        }
    }

    /// The same context for the base of a pointer or reference, which is no longer directly
    /// inside the parentheses.
    fn nested(self) -> Self {
        Self {
            calling_convention_allowed: false,
            ..self
        }
    }

    /// The declarator of a `cdef`/`cpdef` declaration, which may be initialized.
    pub(in crate::parser) fn declaration(visibility: CVisibility) -> Self {
        Self {
            assignable: true,
            allow_operator: visibility == CVisibility::Extern,
            calling_convention_allowed: false,
        }
    }

    /// The declarator of a parameter. Its default, if any, is parsed by the caller.
    pub(in crate::parser) fn parameter() -> Self {
        Self::default()
    }

    /// A declarator with no name, as in the `int*` of `cdef void g(int*)` or of `<int*>p`.
    ///
    /// Nothing here enforces the absence of a name: Cython reuses the same production and only
    /// complains afterwards, so an abstract declarator that does carry a name still parses.
    pub(in crate::parser) fn abstract_declarator() -> Self {
        Self::default()
    }
}

impl Parser<'_> {
    /// Parses a `cdef` or `cpdef` statement that declares variables, or a `cdef:` block.
    ///
    /// Returns `None`, leaving the parser exactly where it started, when the statement turns out
    /// to be one of the other things `cdef` can introduce, such as a class, a struct, an `extern`
    /// block, or a function *with* a body. Those forms are parsed elsewhere.
    pub(in crate::parser) fn try_parse_c_declaration(&mut self) -> Option<Stmt> {
        // test_ok cython_cdef_variable
        // # parse_options: {"mode": "cython"}
        // cdef int x
        // cdef int x = 1
        // cdef int a, b = 2, c
        // cdef unsigned long long big
        // cdef Py_ssize_t n = 0
        // cdef double complex z
        // cdef object o = None
        // cdef type t
        // cdef spam
        // cdef public int visible
        // cdef readonly double ratio
        // cdef extern int external
        // cdef api int exported
        // cdef inline int fast
        // cpdef int both = 3
        // cdef int renamed "c_name" = 4
        let kind = match self.current_token_text() {
            "cdef" => CDefKind::Cdef,
            "cpdef" => CDefKind::Cpdef,
            _ => return None,
        };

        let checkpoint = self.checkpoint();
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        // Anything this module cannot represent has to leave the token stream untouched so that
        // the caller can fall back to another representation. Rewinding also discards the errors
        // reported along the way, which keeps the attempt silent.
        match self.parse_c_def_statement(start, kind) {
            Some(statement) => Some(statement),
            _ => {
                self.rewind(checkpoint);
                None
            }
        }
    }

    /// Parses whatever follows the `cdef`/`cpdef` keyword that starts at `start`.
    fn parse_c_def_statement(&mut self, start: TextSize, kind: CDefKind) -> Option<Stmt> {
        let visibility = self.parse_c_definition_visibility();
        let api = self.eat_cython_keyword("api");

        // `cdef extern from "header.h":`, `cdef import ...`, `cdef class Foo:` and the
        // struct/union/enum/cppclass/fused family are definitions rather than declarations.
        if (self.at(TokenKind::From) && visibility == CVisibility::Extern)
            || self.at(TokenKind::Import)
            || self.at(TokenKind::Class)
        {
            return None;
        }
        if self.at(TokenKind::Identifier)
            && CYTHON_DECLARATION_KEYWORDS.contains(&self.current_token_text())
        {
            return None;
        }

        let nogil = self.eat_cython_keyword("nogil");
        if nogil || self.at(TokenKind::Colon) {
            if matches!(kind, CDefKind::Cpdef) {
                // test_err cython_cpdef_block
                // # parse_options: {"mode": "cython"}
                // cpdef:
                //     int x
                // cpdef public:
                //     int y
                // cpdef nogil:
                //     int z
                self.add_error(
                    ParseErrorType::OtherError(
                        "`cdef` blocks cannot be declared `cpdef`".to_string(),
                    ),
                    TextRange::at(start, TextSize::of("cpdef")),
                );
            }
            let block = self.parse_c_def_block(start, visibility, api, nogil)?;
            return Some(Stmt::CDefBlock(block));
        }

        self.parse_c_var_declaration(start, kind, visibility, api)
    }

    /// Parses a `cdef:` or `cdef public:` block that starts at `start`.
    ///
    /// ```cython
    /// cdef:
    ///     int width
    ///     int height
    /// ```
    ///
    /// Only declarations and `pass` may appear inside, and the declarations carry no `cdef`
    /// keyword of their own because the block already supplied one.
    fn parse_c_def_block(
        &mut self,
        start: TextSize,
        visibility: CVisibility,
        api: bool,
        nogil: bool,
    ) -> Option<ast::StmtCDefBlock> {
        // test_ok cython_cdef_block
        // # parse_options: {"mode": "cython"}
        // cdef:
        //     int x
        //     double y = 1.5
        // cdef public:
        //     int visible
        // cdef readonly:
        //     int frozen
        // cdef nogil:
        //     pass
        if !self.eat(TokenKind::Colon) {
            return None;
        }

        let mut body = ThinVec::new();

        if self.eat(TokenKind::Newline) {
            if !self.eat(TokenKind::Indent) {
                return None;
            }

            let mut progress = ParserProgress::default();
            while !self.at(TokenKind::Dedent) && !self.at(TokenKind::EndOfFile) {
                progress.assert_progressing(self);
                body.push(self.parse_c_block_statement()?);
            }

            if !self.eat(TokenKind::Dedent) {
                return None;
            }
        } else {
            // `cdef: int x` puts the single declaration on the same line as the colon.
            body.push(self.parse_c_block_statement()?);
        }

        Some(ast::StmtCDefBlock {
            decorator_list: ThinVec::new(),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            visibility,
            api,
            nogil,
            body,
        })
    }

    /// Parses one statement inside a `cdef:` block.
    ///
    /// Cython parses the body of a `cdef` block with the same dispatch it uses after a bare `cdef`
    /// keyword, so a statement here is not restricted to declarations: an extension type, a
    /// struct, an enum and a C function with a body are all allowed, each written without a
    /// keyword of its own because the block already supplied one.
    pub(in crate::parser) fn parse_c_block_statement(&mut self) -> Option<Stmt> {
        let start = self.node_start();

        if self.at_c_block_legacy_statement() {
            return self.try_parse_c_block_compile_time_def();
        }

        if self.at_cython_keyword("IF") {
            return Some(Stmt::CompileTimeIf(
                self.parse_c_compile_time_if_statement_in_def_block()?,
            ));
        }

        if self.at(TokenKind::Pass) {
            self.bump(TokenKind::Pass);
            self.eat(TokenKind::Semi);
            if !self.eat(TokenKind::Newline) && !self.at(TokenKind::EndOfFile) {
                return None;
            }
            return Some(Stmt::Pass(ast::StmtPass {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
            }));
        }

        // A statement in the body may repeat the keyword, which is redundant but accepted, as in
        // `cdef:\n    cdef int x`; a `ctypedef` always writes its own. Either way the statement is
        // dispatched exactly as it would be outside the block.
        if self.at(TokenKind::Identifier)
            && matches!(self.current_token_text(), "cdef" | "cpdef" | "ctypedef")
        {
            if let Some(definition) = self.try_parse_cython_definition() {
                return Some(definition);
            }
            return self.try_parse_c_type_definition();
        }

        // The enclosing block supplied the keyword, so this statement has none. Declarations are
        // tried first because that path also recognizes a nested block such as `cdef:\n    nogil:`,
        // which would otherwise look like a definition whose type is missing.
        let checkpoint = self.checkpoint();

        match self.parse_c_def_statement(start, CDefKind::Implicit) {
            Some(statement) => Some(statement),
            _ => {
                self.rewind(checkpoint);
                self.try_parse_c_block_definition(start)
            }
        }
    }

    /// Parses a declaration: one base type followed by a comma-separated list of declarators.
    ///
    /// Returns `None` when a `:` follows the first declarator, because that makes the statement a
    /// function *definition*, which carries a body and is parsed elsewhere. A `cdef` function
    /// without a body, which is how `.pxd` files declare C functions, stays here and becomes a
    /// declaration whose single declarator is an [`ast::CDeclaratorFunction`].
    fn parse_c_var_declaration(
        &mut self,
        start: TextSize,
        kind: CDefKind,
        visibility: CVisibility,
        api: bool,
    ) -> Option<Stmt> {
        let mut inline_count = 0u32;
        let mut progress = ParserProgress::default();
        while self.eat_cython_keyword("inline") {
            progress.assert_progressing(self);
            inline_count = inline_count.saturating_add(1);
        }

        let base_type = self.parse_c_base_type(CTypePosition::BeforeDeclarator);
        let has_base_type = c_type_is_present(&base_type);
        let context = CDeclaratorContext::declaration(visibility);
        let mut declarators = ThinVec::new();
        declarators.push(self.parse_c_declarator(context));

        // `:` opens a function body, and `->` a return annotation that Cython rejects but only
        // once it has decided it is looking at a function definition.
        if self.at(TokenKind::Colon) || self.at(TokenKind::Rarrow) {
            return None;
        }

        let mut progress = ParserProgress::default();
        while self.eat(TokenKind::Comma) {
            progress.assert_progressing(self);
            // A trailing comma before the end of the line is allowed.
            if self.at(TokenKind::Newline) || self.at(TokenKind::EndOfFile) {
                break;
            }
            declarators.push(self.parse_c_declarator(context));
        }

        self.eat(TokenKind::Semi);
        if !self.eat(TokenKind::Newline) && !self.at(TokenKind::EndOfFile) {
            return None;
        }

        Some(Stmt::CDecl(ast::StmtCDecl {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CDeclPayload {
                base_type: has_base_type.then(|| Box::new(base_type)),
                declarators,
                decorator_list: ThinVec::new(),
                kind,
                visibility,
                api,
                inline_count,
            }),
        }))
    }

    /// Parses the visibility keyword of a declaration, if it has one.
    pub(in crate::parser) fn parse_c_definition_visibility(&mut self) -> CVisibility {
        if !self.at(TokenKind::Identifier) {
            return CVisibility::Private;
        }

        let visibility = match self.current_token_text() {
            "extern" => CVisibility::Extern,
            "public" => CVisibility::Public,
            "readonly" => CVisibility::Readonly,
            _ => return CVisibility::Private,
        };

        self.bump(TokenKind::Identifier);
        visibility
    }

    /// Parses a C base type: the part of a declaration that every name it introduces shares.
    ///
    /// `position` decides whether a lone identifier may belong to the declarator instead; see
    /// [`CTypePosition`].
    pub(in crate::parser) fn parse_c_base_type(&mut self, position: CTypePosition) -> CType {
        // test_ok cython_c_type
        // # parse_options: {"mode": "cython"}
        // cdef const char *text
        // cdef volatile int flag
        // cdef const int[:] frozen_view
        // cdef int[:, ::1] contiguous
        // cdef double[::1] row
        // cdef vector[int] numbers
        // cdef vector[int][4] grid
        // cdef map[string, vector[int]] index
        // cdef np.ndarray[double, ndim=2] matrix
        // cdef object[long double, ndim=3, mode='fortran'] buffer
        // cdef vector[int].iterator it
        // cdef (int, double) pair
        // cdef (int*) grouped
        self.with_recursion(|parser| {
            if parser.at(TokenKind::Lpar) {
                parser.parse_c_grouped_base_type()
            } else {
                parser.parse_c_simple_base_type(position)
            }
        })
    }

    /// Parses a base type followed by an abstract declarator, as in the `int*` of `<int*>p`.
    pub(in crate::parser) fn parse_c_type_id(&mut self) -> CTypeId {
        let start = self.node_start();
        let base_type = self.parse_c_base_type(CTypePosition::Standalone);
        let declarator = self.parse_c_declarator(CDeclaratorContext::abstract_declarator());

        let base_type = if c_type_is_present(&base_type) {
            Some(Box::new(base_type))
        } else {
            None
        };

        CTypeId {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            base_type,
            declarator,
        }
    }

    // test_err cython_c_class_invalid_base
    // # parse_options: {"mode": "cython"}
    // cdef class A(1):
    //     pass
    // cdef cppclass B(<int>x):
    //     pass
    /// Parses the parenthesized bases of an extension type or a `cppclass`, as in
    /// `cdef class Derived(Base, Mixin):`, if there are any.
    ///
    /// The bases are C types rather than Python expressions, so `vector[T]` here is a template
    /// instantiation and not a subscript. Cython reads them as a positional argument list, so it
    /// accepts any number of bases and a trailing comma; rejecting a second base belongs to
    /// semantic analysis.
    pub(in crate::parser) fn parse_c_bases(&mut self) -> ThinVec<CTypeId> {
        let mut bases = ThinVec::new();
        if !self.eat(TokenKind::Lpar) {
            return bases;
        }

        self.parse_comma_separated_list(RecoveryContextKind::Arguments, |parser| {
            let start = parser.current_token_id();
            let base = parser.parse_c_type_id();
            // Any token that can start an argument starts an element, but only a type is a base,
            // so step over anything else to keep the list making progress.
            if parser.current_token_id() == start {
                parser.add_error(ParseErrorType::ExpectedCType, parser.current_token_range());
                parser.bump_any();
            } else {
                bases.push(base);
            }
        });
        self.expect(TokenKind::Rpar);

        bases
    }

    /// Parses a parenthesised base type, which is either a grouping or a C tuple type.
    ///
    /// ```cython
    /// cdef (int*) p
    /// cdef (int, double) point
    /// ```
    fn parse_c_grouped_base_type(&mut self) -> CType {
        let start = self.node_start();
        self.bump(TokenKind::Lpar);

        let first = self.parse_c_type_id();

        let base_type = if self.at(TokenKind::Comma) {
            let mut components = vec![first];

            let mut progress = ParserProgress::default();
            while self.eat(TokenKind::Comma) {
                progress.assert_progressing(self);
                // `(int,)` is a one-element tuple type, so the comma may be the last thing before
                // the closing parenthesis.
                if self.at(TokenKind::Rpar) {
                    break;
                }
                components.push(self.parse_c_type_id());
            }

            self.expect(TokenKind::Rpar);

            CType::Tuple(ast::CTypeTuple {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                components: components.into_boxed_slice(),
            })
        } else {
            self.expect(TokenKind::Rpar);

            CType::Grouped(ast::CTypeGrouped {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                base_type: first.base_type,
                declarator: Box::new(first.declarator),
            })
        };

        self.parse_c_type_brackets(start, base_type)
    }

    /// Parses an unparenthesised base type.
    fn parse_c_simple_base_type(&mut self, position: CTypePosition) -> CType {
        // test_err cython_duplicate_c_qualifier
        // # parse_options: {"mode": "cython"}
        // cdef const const int a = 1
        // cdef volatile volatile int b = 1
        // cdef int * const const c = NULL
        // cdef int * restrict restrict d = NULL
        let start = self.node_start();

        // `const` and `volatile` may be written in either order and apply to all of the type that
        // follows, so the rest is parsed recursively and wrapped. The two booleans on
        // `CTypeQualified` do not record which came first; see the note on orderings in the
        // module documentation. Cython rewrites `const int[:]` so that the qualifier sits inside
        // the memoryview; the source order is kept here instead, because the original spelling
        // cannot be recovered from the rewritten form.
        let mut is_const = false;
        let mut is_volatile = false;
        let mut progress = ParserProgress::default();
        while self.at(TokenKind::Identifier) {
            progress.assert_progressing(self);
            let repeated = match self.current_token_text() {
                "const" => std::mem::replace(&mut is_const, true),
                "volatile" => std::mem::replace(&mut is_volatile, true),
                _ => break,
            };
            self.report_repeated_qualifier(repeated);
            self.bump(TokenKind::Identifier);
        }

        if is_const || is_volatile {
            let base_type = self.parse_c_base_type(position);
            return CType::Qualified(ast::CTypeQualified {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                base_type: Box::new(base_type),
                is_const,
                is_volatile,
            });
        }

        let mut path = Vec::new();
        let mut name = None;
        let mut signedness = CSignedness::Unspecified;
        let mut longness = CLongness::Unspecified;
        let mut is_complex = false;
        let mut is_basic = false;

        if self.at_c_base_type_word() {
            is_basic = true;

            if SPECIAL_BASIC_C_TYPE_NAMES.contains(&self.current_token_text()) {
                name = Some(self.parse_identifier());
            } else {
                (signedness, longness) = self.parse_c_sign_and_longness();

                // `unsigned long x` names no type of its own, because C implies `int`. Leaving
                // the name empty records that nothing was written rather than inventing an `int`
                // that is not in the source.
                if self.at(TokenKind::Identifier)
                    && BASIC_C_TYPE_NAMES.contains(&self.current_token_text())
                {
                    name = Some(self.parse_identifier());
                }
            }

            if self.at_cython_keyword("complex") {
                is_complex = true;
                self.bump(TokenKind::Identifier);
            }
        } else if self.at_c_name() && self.peek() == TokenKind::Dot {
            // A dotted name, such as the `np.ndarray` of `cdef np.ndarray arr`.
            let mut current = self.parse_identifier();
            let mut progress = ParserProgress::default();
            while self.eat(TokenKind::Dot) {
                progress.assert_progressing(self);
                path.push(current);
                current = self.parse_identifier();
            }
            name = Some(current);
        } else if self.at_c_name() {
            let checkpoint = self.checkpoint();
            let identifier = self.parse_identifier();

            if position == CTypePosition::Standalone || self.at_declarator_after_type_name() {
                name = Some(identifier);
            } else {
                // The identifier is the declared name rather than a type: `cdef spam` declares
                // `spam` with no type at all. Hand it back for the declarator to read, leaving an
                // empty base type behind.
                self.rewind(checkpoint);
            }
        } else {
            self.add_error(ParseErrorType::ExpectedCType, self.current_token_range());
        }

        let base_type = CType::Name(ast::CTypeName {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            path: path.into_boxed_slice(),
            name,
            signedness,
            longness,
            is_complex,
            is_basic,
        });

        let base_type = self.parse_c_type_brackets(start, base_type);

        // A type may be named inside another type, as in `cdef vector[int].iterator it`.
        if self.at(TokenKind::Dot) {
            self.bump(TokenKind::Dot);
            let name = self.parse_identifier();
            return CType::Nested(ast::CTypeNested {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                base_type: Box::new(base_type),
                name,
            });
        }

        base_type
    }

    /// Parses the `[...]` that may follow a base type, which is either a memoryview slice or a
    /// list of template arguments.
    fn parse_c_type_brackets(&mut self, start: TextSize, base_type: CType) -> CType {
        if !self.at(TokenKind::Lsqb) {
            return base_type;
        }

        if self.at_c_memory_view() {
            self.parse_c_memory_view(start, base_type)
        } else {
            self.parse_c_template_arguments(start, base_type)
        }
    }

    /// Returns `true` if the `[` the parser is positioned at opens a memoryview slice.
    ///
    /// A memoryview's first axis always contains a colon, which is what tells `int[:, ::1]` apart
    /// from the template `vector[int]` and from the buffer `ndarray[double]`.
    fn at_c_memory_view(&mut self) -> bool {
        matches!(
            self.peek2(),
            (TokenKind::Colon, _) | (TokenKind::Int, TokenKind::Colon)
        )
    }

    /// Parses a memoryview slice type, such as the `int[:, ::1]` of `cdef int[:, ::1] view`.
    fn parse_c_memory_view(&mut self, start: TextSize, base_type: CType) -> CType {
        self.bump(TokenKind::Lsqb);

        let axes = self
            .parse_comma_separated_list_into_vec(RecoveryContextKind::Slices, Parser::parse_slice);
        self.expect(TokenKind::Rsqb);

        CType::MemoryView(ast::CTypeMemoryView {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            base_type: Box::new(base_type),
            axes: axes.into_boxed_slice(),
        })
    }

    /// Parses one or more bracketed argument lists, as in `vector[int]` or `vector[int][4]`.
    ///
    /// The same production covers C++ template arguments and the older buffer syntax
    /// `np.ndarray[double, ndim=2]`, which is why an argument may be either a type or an
    /// expression and why keyword arguments are accepted.
    fn parse_c_template_arguments(&mut self, start: TextSize, base_type: CType) -> CType {
        let mut base_type = base_type;

        // Brackets chain, and each pair wraps everything to its left, so `vector[int][4]` is a
        // `[4]` of a `vector[int]`.
        let mut outer_progress = ParserProgress::default();
        while self.at(TokenKind::Lsqb) {
            outer_progress.assert_progressing(self);
            self.bump(TokenKind::Lsqb);

            let mut arguments = Vec::new();
            let mut keywords = Vec::new();

            self.parse_comma_separated_list(RecoveryContextKind::ListElements, |parser| {
                if parser.at(TokenKind::Identifier) && parser.peek() == TokenKind::Equal {
                    let keyword_start = parser.node_start();
                    let name = parser.parse_identifier();
                    parser.bump(TokenKind::Equal);
                    let value = parser.parse_c_type_argument();
                    keywords.push(CTypeKeyword {
                        range: parser.node_range(keyword_start),
                        node_index: AtomicNodeIndex::NONE,
                        name,
                        value,
                    });
                } else {
                    arguments.push(parser.parse_c_type_argument());
                }
            });

            self.expect(TokenKind::Rsqb);

            base_type = CType::Templated(ast::CTypeTemplated {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                base_type: Box::new(base_type),
                arguments: arguments.into_boxed_slice(),
                keywords: keywords.into_boxed_slice(),
            });
        }

        base_type
    }

    /// Parses one bracketed argument, which may be a type or an expression.
    ///
    /// `vector[int]` passes a type, while `array[int, 3]` passes a type and a value.
    fn parse_c_type_argument(&mut self) -> CTypeArgument {
        if self.at_c_expression() {
            CTypeArgument::Value(Box::new(self.parse_conditional_expression_or_higher().expr))
        } else {
            CTypeArgument::Type(Box::new(self.parse_c_type_id()))
        }
    }

    /// Returns `true` if what follows is an expression rather than a C type.
    ///
    /// Telling the two apart needs lookahead, because `vector[int]` and `vector[n]` differ only in
    /// what the bracketed name turns out to mean. A name followed by another name, by a pointer
    /// marker that something closes immediately, or by brackets that cannot be a subscript, is a
    /// type; anything else is taken to be an expression. The parser is left where it started
    /// either way.
    pub(in crate::parser) fn at_c_expression(&mut self) -> bool {
        if !self.at_c_name() {
            return true;
        }
        if self.at_c_base_type_word() {
            return false;
        }

        let checkpoint = self.checkpoint();
        self.bump_any();

        let mut progress = ParserProgress::default();
        while self.eat(TokenKind::Dot) {
            progress.assert_progressing(self);
            if !self.at_c_name() {
                break;
            }
            self.bump_any();
        }

        let is_type = match self.current_token_kind() {
            // `Foo bar`
            kind if kind == TokenKind::Identifier || kind.is_soft_keyword() => true,
            // `Foo*` ending the argument is a pointer type, while `a * b` is a multiplication.
            TokenKind::Star | TokenKind::DoubleStar => {
                self.bump_any();
                matches!(self.current_token_kind(), TokenKind::Rpar | TokenKind::Rsqb)
            }
            // `Foo (*p)(int)` is a function pointer type, while `f(x)` is a call.
            TokenKind::Lpar => {
                self.bump_any();
                self.at(TokenKind::Star)
            }
            // `Foo[]` is an array type and `Foo[Bar]` a template, while `a[i]` is a subscript.
            TokenKind::Lsqb => {
                self.bump_any();
                self.at(TokenKind::Rsqb) || !self.at_c_expression()
            }
            _ => false,
        };

        self.rewind(checkpoint);
        !is_type
    }

    /// Parses any run of `signed`, `unsigned`, `short` and `long` keywords.
    ///
    /// The keywords may appear in any order, so `unsigned long` and `long unsigned` both give an
    /// unsigned type one `long` wide. The result is normalized and so does not record the order
    /// they were written in; see the note on orderings in the module documentation.
    ///
    /// Returns the sign and the width, where the width is `-1` for `short`, `0` when nothing was
    /// written, and the number of `long` keywords otherwise, so `long long` gives `2`.
    fn parse_c_sign_and_longness(&mut self) -> (CSignedness, CLongness) {
        let mut signedness = CSignedness::Unspecified;
        let mut longness = CLongness::Unspecified;

        let mut progress = ParserProgress::default();
        while self.at(TokenKind::Identifier) {
            progress.assert_progressing(self);
            match self.current_token_text() {
                "unsigned" => signedness = CSignedness::Unsigned,
                "signed" => signedness = CSignedness::Signed,
                "short" => longness = CLongness::Short,
                // No real declaration repeats `long` enough times to overflow, but saturating
                // keeps a pathological one from panicking in a debug build.
                "long" => {
                    longness = match longness {
                        CLongness::Unspecified => CLongness::Long,
                        CLongness::Long => CLongness::LongLong,
                        _ => longness,
                    };
                }
                _ => break,
            }
            self.bump(TokenKind::Identifier);
        }

        (signedness, longness)
    }

    /// Returns `true` if the parser is at a keyword that can only start a C base type.
    /// Returns `true` if the parser is at a token that may be used as a name here.
    ///
    /// Python's soft keywords (`match`, `case`, `type`) are ordinary identifiers everywhere except
    /// in the statements that give them meaning. Cython also omits `as` from its reserved-word
    /// list. A declaration such as `cdef type t` therefore names the builtin `type`, while
    /// `cdef int as` declares a field named `as`.
    fn at_c_name(&self) -> bool {
        self.at(TokenKind::Identifier)
            || self.current_token_kind().is_soft_keyword()
            || self.at_cython_identifier_keyword()
            || self.at_async_keyword_used_as_name()
    }

    /// Returns `true` if the parser is at a word that only ever names a basic C type.
    fn at_c_base_type_word(&self) -> bool {
        if !self.at(TokenKind::Identifier) {
            return false;
        }

        let text = self.current_token_text();
        BASIC_C_TYPE_NAMES.contains(&text)
            || SIGN_AND_LONGNESS_WORDS.contains(&text)
            || SPECIAL_BASIC_C_TYPE_NAMES.contains(&text)
    }

    /// Returns `true` if, having just consumed an identifier, what follows can only be a
    /// declarator, which makes that identifier the base type rather than the declared name.
    ///
    /// `cdef Foo spam`, `cdef Foo *spam` and `cdef Foo[int] spam` all declare `spam` to be of type
    /// `Foo`, while in `cdef spam` the identifier is the name. Parentheses are ambiguous: in
    /// `cdef Foo (*f)(int)` they open a declarator, but in `cdef spam(x)` they open the parameter
    /// list of a function named `spam`, so the token after the `(` decides.
    fn at_declarator_after_type_name(&mut self) -> bool {
        match self.current_token_kind() {
            kind if kind.is_soft_keyword() || self.at_cython_identifier_keyword() => true,
            TokenKind::Identifier
            | TokenKind::Star
            | TokenKind::DoubleStar
            | TokenKind::Lsqb
            | TokenKind::Amper => true,
            TokenKind::Lpar => {
                let checkpoint = self.checkpoint();
                self.bump(TokenKind::Lpar);

                let opens_declarator = matches!(
                    self.current_token_kind(),
                    TokenKind::Star | TokenKind::DoubleStar | TokenKind::Amper
                ) || (self.at(TokenKind::Identifier)
                    && CALLING_CONVENTION_WORDS.contains(&self.current_token_text()));

                self.rewind(checkpoint);
                opens_declarator
            }
            _ => false,
        }
    }

    /// Parses a declarator: the per-name half of a C declaration.
    ///
    /// The name sits at the leaf, wrapped by the pointer, array and function structure that
    /// surrounds it, so `(*f)(int)` is a function declarator whose base is a parenthesised
    /// pointer declarator whose base is the name `f`. The name may be absent, which is how a
    /// parameter declares a type without naming it.
    pub(in crate::parser) fn parse_c_declarator(
        &mut self,
        context: CDeclaratorContext,
    ) -> CDeclarator {
        // test_ok cython_c_declarator
        // # parse_options: {"mode": "cython"}
        // cdef int *a
        // cdef int* b
        // cdef int * c
        // cdef int **d
        // cdef int * const e
        // cdef int f[10]
        // cdef int g[3][4]
        // cdef int h[]
        // cdef Foo &i
        // cdef int (*callback)(int, double)
        // cdef int *returns_pointer(int)
        self.with_recursion(|parser| parser.parse_c_declarator_impl(context))
    }

    fn parse_c_declarator_impl(&mut self, context: CDeclaratorContext) -> CDeclarator {
        let start = self.node_start();

        let mut declarator = if self.at(TokenKind::Lpar) {
            self.bump(TokenKind::Lpar);

            if self.at(TokenKind::Rpar) || self.at_declarator_name() {
                // The parenthesis opens a parameter list on a declarator with no name, which is
                // how the bare function pointer type of a cast such as `<int (*)(int)>f` is
                // written. By the same rule `(f)(int)` is a function taking a parameter named
                // `f`, not a parenthesised name applied to `(int)`.
                let base = CDeclarator::Name(ast::CDeclaratorName {
                    range: TextRange::empty(start),
                    node_index: AtomicNodeIndex::NONE,
                    name: None,
                    cname: None,
                    default: None,
                    calling_convention: CCallingConvention::Unspecified,
                });
                self.parse_c_function_declarator(start, base)
            } else {
                let inner = self.parse_c_declarator(context.in_parentheses());
                self.expect(TokenKind::Rpar);
                CDeclarator::Grouped(ast::CDeclaratorGrouped {
                    range: self.node_range(start),
                    node_index: AtomicNodeIndex::NONE,
                    inner: Box::new(inner),
                })
            }
        } else {
            self.parse_c_simple_declarator(context)
        };

        // test_ok cython_calling_convention_placement
        // # parse_options: {"mode": "cython"}
        // cdef extern from *:
        //     int (__cdecl *handler)(int)
        //     ctypedef void (__stdcall *callback)(int)
        //     int __stdcall direct(int)
        //     int ((__cdecl *nested))(int)
        //     int (__cdecl &reference)(int)

        // test_err cython_calling_convention_not_function
        // # parse_options: {"mode": "cython"}
        // cdef extern from *:
        //     int __stdcall *returns_pointer(int)
        //     int __stdcall variable
        //     int (__cdecl *missing_parameters)
        if !context.calling_convention_allowed
            && !self.at(TokenKind::Lpar)
            && let Some((convention, convention_start)) = own_calling_convention(&declarator)
        {
            self.add_error(
                ParseErrorType::OtherError(format!(
                    "`{}` can only be applied to a function or a function pointer",
                    convention.as_str()
                )),
                TextRange::at(convention_start, TextSize::of(convention.as_str())),
            );
        }

        // Array and function suffixes apply left to right, so the `int f(int)[2]` that returns an
        // array is read as `f(int)` first and then `[2]`.
        let mut progress = ParserProgress::default();
        loop {
            progress.assert_progressing(self);
            if self.at(TokenKind::Lsqb) {
                declarator = self.parse_c_array_declarator(start, declarator);
            } else if self.at(TokenKind::Lpar) {
                self.bump(TokenKind::Lpar);
                declarator = self.parse_c_function_declarator(start, declarator);
            } else {
                break;
            }
        }

        declarator
    }

    /// Returns `true` if the parser is at a name that a declarator may declare.
    ///
    /// A calling convention keyword does not count, because `(__stdcall *f)(int)` continues with
    /// a declarator rather than with a parameter list.
    fn at_declarator_name(&self) -> bool {
        self.at_c_name() && !CALLING_CONVENTION_WORDS.contains(&self.current_token_text())
    }

    /// Parses the prefix part of a declarator: a pointer, a reference, or the name at the leaf.
    fn parse_c_simple_declarator(&mut self, context: CDeclaratorContext) -> CDeclarator {
        let start = self.node_start();
        let calling_convention = self.parse_c_calling_convention();
        let nested = context.nested();

        if self.at(TokenKind::Star) || self.at(TokenKind::DoubleStar) {
            let star_range = self.current_token_range();
            let is_double = self.at(TokenKind::DoubleStar);
            self.bump_any();

            // A qualifier written after the `*` applies to the pointer and not to what it points
            // at, so `int * const p` is a constant pointer to an `int`, as opposed to the
            // `const int *p` that points at a constant `int`.
            let qualifier_start = self.node_start();
            let mut is_const = false;
            let mut is_restrict = false;
            let mut progress = ParserProgress::default();
            while self.at(TokenKind::Identifier) {
                progress.assert_progressing(self);
                let repeated = match self.current_token_text() {
                    "const" => std::mem::replace(&mut is_const, true),
                    "restrict" => std::mem::replace(&mut is_restrict, true),
                    _ => break,
                };
                self.report_repeated_qualifier(repeated);
                self.bump(TokenKind::Identifier);
            }

            let mut base = self.parse_c_declarator(nested);

            if is_const || is_restrict {
                base = CDeclarator::Qualified(ast::CDeclaratorQualified {
                    range: self.node_range(qualifier_start),
                    node_index: AtomicNodeIndex::NONE,
                    base: Box::new(base),
                    is_const,
                    is_restrict,
                });
            }

            if is_double {
                // `**` reaches the parser as one token but means two pointers, so `int **p` is a
                // pointer to a pointer to an `int`. Both nodes start at the `**`, because a node
                // may not start in the middle of a token; `written_as_double` on the outer node
                // is what records that a single `**` produced both.
                base = CDeclarator::Pointer(ast::CDeclaratorPointer {
                    range: self.node_range(star_range.start()),
                    node_index: AtomicNodeIndex::NONE,
                    base: Box::new(base),
                    written_as_double: false,
                    calling_convention: CCallingConvention::Unspecified,
                });
            }

            // A convention written before the `*` belongs to the pointer, as in the
            // `(__cdecl *f)(int)` of a function pointer, so it is kept on this node.
            CDeclarator::Pointer(ast::CDeclaratorPointer {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                base: Box::new(base),
                written_as_double: is_double,
                calling_convention,
            })
        } else if self.at(TokenKind::Amper) {
            let first = self.current_token_range();
            self.bump(TokenKind::Amper);

            // C++'s `&&` reaches the parser as two separate `&` tokens, so only an adjacent pair
            // is an rvalue reference.
            let is_rvalue =
                self.at(TokenKind::Amper) && self.current_token_range().start() == first.end();
            if is_rvalue {
                self.bump(TokenKind::Amper);
            }

            let base = self.parse_c_declarator(nested);

            CDeclarator::Reference(ast::CDeclaratorReference {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                base: Box::new(base),
                is_rvalue,
                calling_convention,
            })
        } else {
            let mut declarator = self.parse_c_declarator_name(start, context);
            // An overloaded operator has no name to carry a convention.
            if let CDeclarator::Name(name) = &mut declarator {
                name.calling_convention = calling_convention;
            }
            declarator
        }
    }

    /// Parses the leaf of a declarator: an optional name, its optional C name, and its optional
    /// initializer.
    fn parse_c_declarator_name(
        &mut self,
        start: TextSize,
        context: CDeclaratorContext,
    ) -> CDeclarator {
        let name = if context.allow_operator
            && self.at(TokenKind::Tilde)
            && self.peek() == TokenKind::Identifier
        {
            // A destructor is a declarator name, not an overloaded `operator` name.
            let name_start = self.current_token_range().start();
            self.bump(TokenKind::Tilde);
            let identifier = self.parse_identifier();
            Some(ast::Identifier::new(
                format!("~{}", identifier.as_str()),
                self.node_range(name_start),
            ))
        } else if self.at_c_name() {
            Some(self.parse_identifier())
        } else {
            None
        };

        let is_operator = name
            .as_ref()
            .is_some_and(|name| name.as_str() == "operator");

        if is_operator
            && context.allow_operator
            && let Some(range) = self.parse_c_operator_symbol(start)
        {
            return CDeclarator::Operator(ast::CDeclaratorOperator {
                range,
                node_index: AtomicNodeIndex::NONE,
                op: self.src_text(range).into(),
            });
        }

        let cname = self.parse_c_opt_cname();

        // An `=` after the name `operator` is never an initializer, because it spells the
        // assignment operator `operator=`.
        let default = if context.assignable && !is_operator && self.eat(TokenKind::Equal) {
            Some(Box::new(self.parse_conditional_expression_or_higher().expr))
        } else {
            None
        };

        CDeclarator::Name(ast::CDeclaratorName {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            name,
            cname,
            default,
            calling_convention: CCallingConvention::Unspecified,
        })
    }

    /// Parses the symbol of an overloaded C++ operator, having just consumed the name `operator`.
    ///
    /// Returns the range covering `operator` and the symbol, or `None` if no symbol follows, in
    /// which case nothing was consumed and `operator` is an ordinary name.
    ///
    /// ```cython
    /// cdef extern from "point.h":
    ///     cdef cppclass Point:
    ///         Point operator+(Point other)
    ///         bint operator==(Point other)
    ///         double& operator[](int index)
    ///         bint operator!()
    ///         Point* operator->()
    /// ```
    fn parse_c_operator_symbol(&mut self, start: TextSize) -> Option<TextRange> {
        match self.current_token_kind() {
            // `operator()` and `operator[]` are written with both brackets.
            TokenKind::Lpar => {
                self.bump(TokenKind::Lpar);
                self.expect(TokenKind::Rpar);
            }
            TokenKind::Lsqb => {
                self.bump(TokenKind::Lsqb);
                self.expect(TokenKind::Rsqb);
            }
            // Ruff's lexer has no token for `++`, `--`, `||` or `&&`, so the repeated symbol of
            // `operator++` and friends arrives as two tokens and is consumed here.
            TokenKind::Plus | TokenKind::Minus | TokenKind::Vbar | TokenKind::Amper => {
                let kind = self.current_token_kind();
                let first = self.current_token_range();
                self.bump_any();
                if self.at(kind) && self.current_token_range().start() == first.end() {
                    self.bump_any();
                }
            }
            // A word rather than a symbol names a conversion operator, which turns one object
            // into a value of another type instead of combining two of them. `operator bool` is
            // the only one Cython can generate code for, but it parses any word here, so a
            // declaration that mentions `operator size_t` is still read as a C++ member.
            kind if kind == TokenKind::Identifier || kind.is_soft_keyword() => {
                self.bump_any();
            }
            kind if OVERLOADABLE_OPERATOR_SYMBOLS.contains(kind) => self.bump_any(),
            _ => return None,
        }

        Some(self.node_range(start))
    }

    /// Reports a qualifier such as `const` that was already written on the same type or pointer,
    /// which Cython rejects as "Duplicate 'const'". The parser is at the repeated qualifier.
    fn report_repeated_qualifier(&mut self, repeated: bool) {
        if repeated {
            let message = format!("Duplicate `{}`", self.current_token_text());
            self.add_error(
                ParseErrorType::OtherError(message),
                self.current_token_range(),
            );
        }
    }

    /// Parses the calling convention keyword in front of a declarator, if it has one.
    fn parse_c_calling_convention(&mut self) -> CCallingConvention {
        if !self.at(TokenKind::Identifier) {
            return CCallingConvention::Unspecified;
        }

        let convention = match self.current_token_text() {
            "__stdcall" => CCallingConvention::Stdcall,
            "__cdecl" => CCallingConvention::Cdecl,
            "__fastcall" => CCallingConvention::Fastcall,
            _ => return CCallingConvention::Unspecified,
        };

        self.bump(TokenKind::Identifier);
        convention
    }

    /// Parses the `[...]` of an array declarator, which the parser is positioned at.
    ///
    /// The dimension may be absent, as in the `argv[]` of `cdef int main(char *argv[])`.
    fn parse_c_array_declarator(&mut self, start: TextSize, base: CDeclarator) -> CDeclarator {
        self.bump(TokenKind::Lsqb);

        let dimension = if self.at(TokenKind::Rsqb) {
            None
        } else {
            Some(Box::new(
                self.parse_expression_list(ExpressionContext::default())
                    .expr,
            ))
        };

        // test_err cython_function_template_default
        // # parse_options: {"mode": "cython"}
        // cdef extern from "defaults.hpp":
        //     T function_default[T, U=*](T value)
        //     int after()
        if self.at(TokenKind::Equal) {
            // A function template parameter cannot have a default. Report the `=` and skip to the
            // closing bracket so that the rest of the declaration and block still parse.
            self.expect(TokenKind::Rsqb);
            while !self.at(TokenKind::Rsqb)
                && !self.at(TokenKind::Newline)
                && !self.at(TokenKind::EndOfFile)
            {
                self.bump_any();
            }
        }
        self.expect(TokenKind::Rsqb);

        CDeclarator::Array(ast::CDeclaratorArray {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            base: Box::new(base),
            dimension,
        })
    }

    /// Parses everything that a function declarator adds after its opening `(`, which the caller
    /// must already have consumed, and returns the completed declarator. On return the closing
    /// `)` and all trailing modifiers have been consumed as well.
    ///
    /// `start` is the offset the finished declarator should start at, which is the start of
    /// `base` for a plain `f(int x)` but the start of the parenthesis for a declarator with no
    /// name of its own, as in the `(*)(int)` of a function-pointer cast.
    ///
    /// This is the single implementation of the function suffix, covering the parameter list, a
    /// trailing `...`, the exception clause, `nogil`/`with gil` and a C++ trailing `const`. All
    /// of these may appear wherever a function declarator may, so a function pointer such as
    ///
    /// ```cython
    /// ctypedef int (*callback)(void *, int) except -1 nogil
    /// ```
    ///
    /// reaches the same code as a declaration or a definition does. Callers elsewhere in the
    /// Cython grammar should call this rather than parsing a parameter list themselves.
    ///
    /// The modifiers are accepted in more than one order: both `cdef int f() nogil except -1` and
    /// the preferred `cdef int f() except -1 nogil` parse.
    fn parse_c_function_declarator(&mut self, start: TextSize, base: CDeclarator) -> CDeclarator {
        // test_err cython_duplicate_nogil
        // # parse_options: {"mode": "cython"}
        // cdef extern from *:
        //     void twice() nogil nogil
        //     void around() nogil noexcept nogil

        // test_err cython_const_method_before_nogil
        // # parse_options: {"mode": "cython"}
        // cdef extern from *:
        //     cdef cppclass Box:
        //         int before_nogil() const nogil
        //         int before_except() const except -1
        //         int after_nogil() nogil const

        // test_ok cython_cdef_function_declaration
        // # parse_options: {"mode": "cython"}
        // cdef int takes_nothing()
        // cdef int takes_args(int a, double b)
        // cdef int takes_defaults(int a=1, double b=2.0)
        // cdef int takes_varargs(const char *format, ...)
        // cdef int abstract_parameters(int, double)
        // cdef int raises() except -1
        // cdef int maybe_raises() except? -1
        // cdef void always_checked() except *
        // cdef int translates_cpp() except +
        // cdef int translates_cpp_as() except +MemoryError
        // cdef int never_raises() noexcept
        // cdef void without_gil() nogil
        // cdef void with_the_gil() with gil
        // cdef int released_then_checked() nogil except -1
        // cdef int checked_then_released() except -1 nogil
        let parameters = self.parse_c_parameters();
        let has_varargs = self.eat(TokenKind::Ellipsis);
        self.expect(TokenKind::Rpar);

        // A C++ member function that promises not to modify the object ends with `const`. C++
        // puts it directly after the parameter list, as in `size_t max_size() const`, while
        // Cython looks for it only once the whole declarator has been read, which allows
        // `size_t max_size() nogil const`. Both are accepted.
        let early_const = self
            .at_cython_keyword("const")
            .then(|| self.current_token_range());
        let mut is_const_method = self.eat_cython_keyword("const");

        // Like Cython's `nogil or p_nogil(s)`, the modifier is read once: before the exception
        // clause or after it, but not both.
        let nogil_first = self.eat_cython_keyword("nogil");
        let exception = self.parse_c_exception_spec();
        let nogil_last = if self.at_cython_keyword("nogil") {
            if nogil_first {
                self.add_error(
                    ParseErrorType::OtherError("Duplicate `nogil`".to_string()),
                    self.current_token_range(),
                );
            }
            self.bump(TokenKind::Identifier);
            true
        } else {
            false
        };

        let with_gil = if self.at(TokenKind::With) {
            self.bump(TokenKind::With);
            if !self.eat_cython_keyword("gil") {
                self.add_error(
                    ParseErrorType::OtherError("Expected `gil`".to_string()),
                    self.current_token_range(),
                );
            }
            true
        } else {
            false
        };

        // Cython reads the `const` of a C++ method only after the whole declarator, so
        // `int get() const nogil` is an error there even though C++ writes `const` first.
        if let Some(range) = early_const
            && (nogil_first || exception.is_some() || nogil_last || with_gil)
        {
            self.add_error(
                ParseErrorType::OtherError(
                    "`const` must come after `nogil`, the exception clause and `with gil`"
                        .to_string(),
                ),
                range,
            );
        }

        is_const_method |= self.eat_cython_keyword("const");

        CDeclarator::Function(ast::CDeclaratorFunction {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            base: Box::new(base),
            parameters: parameters.into_boxed_slice(),
            has_varargs,
            exception: exception.map(Box::new),
            nogil: nogil_first || nogil_last,
            with_gil,
            is_const_method,
        })
    }

    /// Parses a comma-separated list of C parameters, stopping before the closing `)` or before
    /// any of Python's parameter markers.
    ///
    /// The markers `*`, `**` and `/` are left for the caller, because a C signature cannot use
    /// them but the Python-visible half of a `cpdef` signature can.
    fn parse_c_parameters(&mut self) -> Vec<CParameter> {
        let mut parameters = Vec::new();

        let mut progress = ParserProgress::default();
        while !self.at_ts(PARAMETER_LIST_END) {
            progress.assert_progressing(self);
            parameters.push(self.parse_c_parameter());

            if !self.eat(TokenKind::Comma) {
                break;
            }
        }

        parameters
    }

    /// Parses one C parameter: a base type, a declarator, and the clauses that may follow.
    ///
    /// ```cython
    /// cdef void f(int x, double *values, list items not None, int n=0)
    /// ```
    ///
    /// A parameter written without a C type, such as the `x` of `cdef f(x)`, goes through this
    /// production too: its name ends up in the base type and its declarator is empty, because
    /// nothing distinguishes a bare type from a bare name at this point.
    fn parse_c_parameter(&mut self) -> CParameter {
        let start = self.node_start();

        let base_type = self.parse_c_base_type(CTypePosition::Standalone);
        let declarator = self.parse_c_declarator(CDeclaratorContext::parameter());

        // `not None` and `or None` say whether `None` may be passed for a parameter whose type is
        // an extension type.
        let none_check = if self.at(TokenKind::Not) || self.at(TokenKind::Or) {
            let kind = if self.at(TokenKind::Not) {
                CNoneCheck::NotNone
            } else {
                CNoneCheck::OrNone
            };
            self.bump_any();

            if self.eat(TokenKind::None) {
                kind
            } else {
                self.add_error(
                    ParseErrorType::OtherError("Expected `None`".to_string()),
                    self.current_token_range(),
                );
                CNoneCheck::Unspecified
            }
        } else {
            CNoneCheck::Unspecified
        };

        let annotation = if self.eat(TokenKind::Colon) {
            Some(Box::new(self.parse_conditional_expression_or_higher().expr))
        } else {
            None
        };

        let (default, pxd_default) = if self.eat(TokenKind::Equal) {
            // A `.pxd` file may not repeat a default value, so it writes `=*` or `=?` to record
            // only that the parameter has one. Neither spelling can start an expression, so they
            // are recognized here without knowing which kind of file is being parsed.
            if self.eat(TokenKind::Star) {
                (None, CPxdDefault::Star)
            } else if self.eat(TokenKind::Question) {
                (None, CPxdDefault::Question)
            } else {
                (
                    Some(Box::new(self.parse_conditional_expression_or_higher().expr)),
                    CPxdDefault::Unspecified,
                )
            }
        } else {
            (None, CPxdDefault::Unspecified)
        };

        CParameter {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            base_type: Some(Box::new(base_type)),
            declarator: Box::new(declarator),
            annotation,
            default,
            pxd_default,
            none_check,
            kw_only: false,
            pos_only: false,
        }
    }

    /// Parses the exception clause that may follow a C function signature.
    ///
    /// ```cython
    /// cdef int f() except -1
    /// cdef int g() except? -1
    /// cdef void h() except *
    /// cdef int k() except +
    /// cdef int m() noexcept
    /// ```
    fn parse_c_exception_spec(&mut self) -> Option<CExceptionSpec> {
        // test_err cython_except_plus_nogil_adjacent
        // # parse_options: {"mode": "cython"}
        // cdef extern from *:
        //     int adjacent() except +nogil
        //     int spaced() except + nogil
        let start = self.node_start();

        if self.eat_cython_keyword("noexcept") {
            return Some(CExceptionSpec {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                kind: CExceptionKind::NoExcept,
            });
        }

        if !self.at(TokenKind::Except) {
            return None;
        }
        self.bump(TokenKind::Except);

        let kind = if self.eat(TokenKind::Star) {
            CExceptionKind::Star
        } else if self.at(TokenKind::Plus) {
            let plus_end = self.current_token_range().end();
            self.bump(TokenKind::Plus);
            // Cython reads `except +nogil` as an exception handler named `nogil`, which it then
            // rejects, while `except + nogil` with a space is the `nogil` modifier.
            if self.at_cython_keyword("nogil") && self.current_token_range().start() == plus_end {
                self.add_error(
                    ParseErrorType::OtherError(
                        "`except +nogil` names an exception handler called `nogil`; write `except + nogil` for the `nogil` modifier"
                            .to_string(),
                    ),
                    self.current_token_range(),
                );
            }
            // `except +` turns a C++ exception into a Python one, optionally through a named
            // function, as in `except +MyError`. The identifier `nogil` is never read as that
            // name, because `except + nogil` is overwhelmingly the `nogil` modifier instead.
            let handler = if self.eat(TokenKind::Star) {
                Some(CPlusHandler::Star)
            } else if self.at(TokenKind::Identifier) && !self.at_cython_keyword("nogil") {
                Some(CPlusHandler::Name(self.parse_identifier()))
            } else {
                None
            };
            CExceptionKind::Plus { handler }
        } else {
            // `except? -1` means `-1` is also a legitimate return value, so the caller has to
            // check the error indicator to tell the two apart.
            let check = self.eat(TokenKind::Question);
            let value = Box::new(self.parse_conditional_expression_or_higher().expr);
            CExceptionKind::Value { value, check }
        };

        Some(CExceptionSpec {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            kind,
        })
    }
}

/// Returns the calling convention written directly on `declarator`, and where the declarator
/// starts, looking through parentheses. Cython checks the convention of the node a simple
/// declarator produces; a convention on a deeper node was already checked where it was parsed.
fn own_calling_convention(declarator: &CDeclarator) -> Option<(CCallingConvention, TextSize)> {
    let (convention, start) = match declarator {
        CDeclarator::Name(node) => (node.calling_convention, node.start()),
        CDeclarator::Pointer(node) => (node.calling_convention, node.start()),
        CDeclarator::Reference(node) => (node.calling_convention, node.start()),
        CDeclarator::Grouped(node) => return own_calling_convention(&node.inner),
        CDeclarator::Operator(_)
        | CDeclarator::Qualified(_)
        | CDeclarator::Array(_)
        | CDeclarator::Function(_) => return None,
    };
    (convention != CCallingConvention::Unspecified).then_some((convention, start))
}
