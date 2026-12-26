//! Parsing for `cdef extern from` blocks and for the C type definitions (`ctypedef`, `struct`,
//! `union`, `enum`, `cppclass` and `fused`) that may appear inside or outside one.

use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{
    self as ast, AtomicNodeIndex, CDefKind, CEnumItem, CEnumScope, CStructKind, CTemplateParam,
    CTypeId, CVisibility, Decorator, Expr, Stmt, StringLiteral,
};
use ruff_text_size::{TextRange, TextSize};
use thin_vec::ThinVec;

use crate::ParseErrorType;
use crate::parser::cython::attach_c_decorators;
use crate::parser::cython::decl::{CDeclaratorContext, CTypePosition};
use crate::parser::cython::func::c_type_is_present;
use crate::parser::expression::ExpressionContext;
use crate::parser::progress::ParserProgress;
use crate::parser::statement::Clause;
use crate::parser::{Parser, RecoveryContextKind};
use crate::string::StringType;

/// Which keyword introduced a definition.
///
/// `cdef` and `cpdef` only differ for an `enum`, where `cpdef` additionally asks for a
/// Python-visible wrapper. [`CDefinitionKeyword::Implicit`] is a member of an `extern` block or a
/// `cppclass` body, which carries no keyword because the enclosing block already supplied one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum CDefinitionKeyword {
    Cdef,
    Cpdef,
    Ctypedef,
    Implicit,
}

impl CDefinitionKeyword {
    const fn is_ctypedef(self) -> bool {
        matches!(self, CDefinitionKeyword::Ctypedef)
    }

    const fn creates_wrapper(self) -> bool {
        matches!(self, CDefinitionKeyword::Cpdef)
    }
}

/// What the members of a block body may be.
///
/// Cython reads the body of a `cdef extern from` block, and the body of a C++ class, as code: a
/// member there may be a complete function *definition* with a suite of its own, which is how the
/// `experimental_cpp_class_def` directive lets a `cdef cppclass` carry its method bodies. The body
/// of a `struct` or a `union` is only ever a list of fields, so a `:` inside one is a syntax error
/// rather than the start of a function body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum CBlockKind {
    Extern,
    CppClass,
    Fields,
}

impl CBlockKind {
    const fn allows_function_bodies(self) -> bool {
        matches!(self, CBlockKind::Extern | CBlockKind::CppClass)
    }

    const fn allows_leading_string(self) -> bool {
        matches!(self, CBlockKind::Extern | CBlockKind::CppClass)
    }
}

impl Parser<'_> {
    /// Parses a `cdef`, `cpdef` or `ctypedef` statement that defines a C or C++ type.
    ///
    /// This covers `cdef extern from` blocks, `ctypedef`, `struct`, `union`, `enum`, `cppclass`
    /// and `fused`. Returns `None`, leaving the parser exactly where it started, for anything
    /// else, including the `cdef class` extension types that are parsed elsewhere.
    ///
    /// Call this only after [`Parser::try_parse_c_declaration`] has declined the statement:
    /// `cdef int x` is a declaration rather than a definition, and the two share a keyword.
    pub(in crate::parser) fn try_parse_c_type_definition(&mut self) -> Option<Stmt> {
        // test_ok cython_cdef_extern_block
        // # parse_options: {"mode": "cython"}
        // cdef extern from "stdlib.h":
        //     void *malloc(size_t size)
        //     void free(void *ptr)
        // cdef extern from "stdio.h" nogil:
        //     int printf(const char *fmt, ...)
        // cdef extern from *:
        //     """
        //     #define MY_MACRO 1
        //     """
        //     int MY_MACRO
        // cdef extern from "<vector>" namespace "std" nogil:
        //     pass
        // cdef extern from * namespace "outer":
        //     pass
        // cdef extern from "empty.h": pass
        // cdef import from "legacy.h":
        //     int old_style
        // cdef extern from "<omp.h>":
        //     extern void omp_set_num_threads(int) nogil
        //     public api int omp_get_num_threads()
        let keyword = match self.current_token_text() {
            "cdef" => CDefinitionKeyword::Cdef,
            "cpdef" => CDefinitionKeyword::Cpdef,
            "ctypedef" => CDefinitionKeyword::Ctypedef,
            _ => return None,
        };

        let checkpoint = self.checkpoint();
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        // Anything this module cannot represent has to leave the token stream untouched so that
        // the caller can fall back to another representation. Rewinding also discards the errors
        // reported along the way, which keeps the attempt silent.
        match self.parse_c_type_definition(start, keyword) {
            Some(statement) => Some(statement),
            _ => {
                self.rewind(checkpoint);
                None
            }
        }
    }

    /// Parses whatever follows the keyword that starts at `start`.
    fn parse_c_type_definition(
        &mut self,
        start: TextSize,
        keyword: CDefinitionKeyword,
    ) -> Option<Stmt> {
        let visibility = self.parse_c_definition_visibility();
        let api = self.eat_cython_keyword("api");

        if matches!(keyword, CDefinitionKeyword::Cpdef)
            && (self.at(TokenKind::Import)
                || (visibility == CVisibility::Extern && self.at(TokenKind::From)))
        {
            // test_err cython_cpdef_extern_block
            // # parse_options: {"mode": "cython"}
            // cpdef extern from "math.h":
            //     double sin(double)
            // cpdef import from "math.h":
            //     double cos(double)
            self.add_error(
                ParseErrorType::OtherError(
                    "`cdef extern` blocks cannot be declared `cpdef`".to_string(),
                ),
                TextRange::at(start, TextSize::of("cpdef")),
            );
        }

        if !keyword.is_ctypedef() {
            // `cdef import from "x.h":` is the Pyrex-era spelling of `cdef extern from "x.h":`
            // and means exactly the same thing. It needs no `extern`, because `import` already
            // says the declarations come from elsewhere.
            if self.at(TokenKind::Import) {
                self.bump(TokenKind::Import);
                return Some(Stmt::CExtern(self.parse_c_extern_block(start, true)?));
            }

            if visibility == CVisibility::Extern && self.at(TokenKind::From) {
                return Some(Stmt::CExtern(self.parse_c_extern_block(start, false)?));
            }
        }

        self.parse_c_definition_body(start, keyword, visibility, api)
    }

    /// Parses the definition that follows any keyword, visibility and `api` prefix.
    ///
    /// `start` is where the whole statement began, which is the keyword for `cdef enum Color:`
    /// but the `enum` itself for a member of an `extern` block.
    pub(in crate::parser) fn parse_c_definition_body(
        &mut self,
        start: TextSize,
        keyword: CDefinitionKeyword,
        visibility: CVisibility,
        api: bool,
    ) -> Option<Stmt> {
        // An extension type is spelled `cdef class` or `ctypedef class` and is parsed elsewhere.
        if self.at(TokenKind::Class) {
            return None;
        }

        if self.at(TokenKind::Identifier) {
            match self.current_token_text() {
                "cppclass" => {
                    return Some(Stmt::CppClass(self.parse_cpp_class_definition(start)?));
                }
                "fused" => {
                    return Some(Stmt::CFused(self.parse_c_fused_definition(start, keyword)?));
                }
                "enum" => {
                    return Some(Stmt::CEnum(
                        self.parse_c_enum_definition(start, keyword, visibility, api)?,
                    ));
                }
                "struct" | "union" | "packed" => {
                    return Some(Stmt::CStruct(
                        self.parse_c_struct_definition(start, keyword, visibility, api)?,
                    ));
                }
                _ => {}
            }
        }

        if keyword.is_ctypedef() {
            return Some(Stmt::CTypedef(
                self.parse_c_typedef(start, visibility, api)?,
            ));
        }

        None
    }

    /// Parses a `cdef extern from` block, with the parser positioned at the `from`.
    ///
    /// ```cython
    /// cdef extern from "<vector>" namespace "std" nogil:
    ///     pass
    /// ```
    ///
    /// `is_legacy_import` records that the block was written as `cdef import from` instead.
    fn parse_c_extern_block(
        &mut self,
        start: TextSize,
        is_legacy_import: bool,
    ) -> Option<ast::StmtCExtern> {
        if !self.eat(TokenKind::From) {
            return None;
        }

        // `cdef extern from *:` declares things that live in no header at all, such as names a
        // verbatim C block in the body has just defined.
        let include_file = if self.eat(TokenKind::Star) {
            None
        } else {
            Some(Box::new(self.parse_c_header_name()?))
        };

        let namespace = if self.at_cython_keyword("namespace") {
            self.bump(TokenKind::Identifier);
            Some(Box::new(self.parse_c_string_literal()?))
        } else {
            None
        };

        let nogil = self.eat_cython_keyword("nogil");

        if !self.eat(TokenKind::Colon) {
            return None;
        }

        let mut body = ThinVec::new();
        let verbatim = if self.eat(TokenKind::Newline) {
            if !self.eat(TokenKind::Indent) {
                return None;
            }
            let verbatim = self.parse_c_leading_string();
            self.parse_c_block_members(&mut body, CBlockKind::Extern)?;
            if !self.eat(TokenKind::Dedent) {
                return None;
            }
            verbatim
        } else {
            // The whole block may sit on the line of the colon, as in
            // `cdef extern from "empty.h": pass`.
            body.push(self.parse_c_block_member(CBlockKind::Extern)?);
            None
        };

        Some(ast::StmtCExtern {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CExternPayload {
                include_file,
                namespace,
                verbatim: verbatim.map(Box::new),
                nogil,
                is_legacy_import,
            }),
            body,
        })
    }

    /// Parses a `ctypedef` that gives a new name to an existing type.
    ///
    /// The right-hand side is an ordinary base type plus declarators, which is why a
    /// function-pointer typedef such as `ctypedef int (*callback)(void *)` needs no special case.
    fn parse_c_typedef(
        &mut self,
        start: TextSize,
        visibility: CVisibility,
        api: bool,
    ) -> Option<ast::StmtCTypedef> {
        // test_ok cython_ctypedef
        // # parse_options: {"mode": "cython"}
        // ctypedef unsigned long ulong
        // ctypedef int (*callback)(void *, int) except -1 nogil
        // ctypedef public api double real_t
        // ctypedef int myint "my_int_t"
        // ctypedef double[:, ::1] matrix_view
        let base_type = self.parse_c_base_type(CTypePosition::BeforeDeclarator);
        let context = CDeclaratorContext::declaration(visibility);

        let mut declarators = ThinVec::new();
        declarators.push(self.parse_c_declarator(context));

        let mut progress = ParserProgress::default();
        while self.eat(TokenKind::Comma) {
            progress.assert_progressing(self);
            if self.at(TokenKind::Newline) || self.at(TokenKind::EndOfFile) {
                break;
            }
            declarators.push(self.parse_c_declarator(context));
        }

        self.expect_end_of_c_line()?;

        Some(ast::StmtCTypedef {
            decorator_list: ThinVec::new(),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            base_type: Box::new(base_type),
            declarators,
            visibility,
            api,
        })
    }

    /// Parses a `struct` or `union` definition, with the parser positioned at `packed`, `struct`
    /// or `union`.
    fn parse_c_struct_definition(
        &mut self,
        start: TextSize,
        keyword: CDefinitionKeyword,
        visibility: CVisibility,
        api: bool,
    ) -> Option<ast::StmtCStruct> {
        // test_ok cython_cdef_struct
        // # parse_options: {"mode": "cython"}
        // cdef struct Point:
        //     int x
        //     int y
        // cdef packed struct Header:
        //     char tag
        //     int length
        // cdef union Value:
        //     int i
        //     double d
        // ctypedef struct Opaque
        // ctypedef struct Named "value_t":
        //     int i
        // cdef public api struct Exported:
        //     int field
        // cdef struct Empty: pass

        // test_err cython_struct_union_docstring
        // # parse_options: {"mode": "cython"}
        // cdef struct S:
        //     """doc"""
        //     int a
        //
        // cdef union U:
        //     """doc"""
        //     int b
        //
        // ctypedef struct T:
        //     """doc"""
        //     int c
        let packed = self.eat_cython_keyword("packed");

        let kind = match self.current_token_text() {
            "struct" => CStructKind::Struct,
            "union" => CStructKind::Union,
            _ => return None,
        };
        self.bump(TokenKind::Identifier);

        let name = self.parse_identifier();
        let cname = self.parse_c_opt_cname();

        let (has_body, body) = self.parse_c_optional_block_body(CBlockKind::Fields)?;

        Some(ast::StmtCStruct {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CStructPayload {
                decorator_list: ThinVec::new(),
                name,
                cname,
                kind,
                packed,
                visibility,
                api,
                is_ctypedef: keyword.is_ctypedef(),
                has_body,
            }),
            body,
        })
    }

    /// Parses an `enum` definition, with the parser positioned at the `enum` keyword.
    ///
    /// The one-line form `cdef enum: A, B` and the indented form behave differently in one
    /// respect: only the indented form may begin with a docstring.
    fn parse_c_enum_definition(
        &mut self,
        start: TextSize,
        keyword: CDefinitionKeyword,
        visibility: CVisibility,
        api: bool,
    ) -> Option<ast::StmtCEnum> {
        // test_ok cython_cdef_enum
        // # parse_options: {"mode": "cython"}
        // cdef enum Color:
        //     RED
        //     GREEN = 2
        //     BLUE "BLUE_C" = 3
        // cdef enum: ANON_A, ANON_B
        // cdef enum Trailing: A, B,
        // cpdef enum class Flavour(unsigned int):
        //     """Exposed to Python as an IntEnum."""
        //     SWEET = 1
        //     SOUR = 2
        // cdef enum struct ParrotState:
        //     RESTING
        // cdef enum class Renamed "sorted":
        //     ASCENDING
        // ctypedef public api enum Exported: EXPORTED_A
        // cdef enum WithPass:
        //     pass
        self.bump(TokenKind::Identifier);

        // `enum class` and `enum struct` are C++'s scoped enums, whose constants do not leak into
        // the surrounding scope.
        let scoped_kind = if self.at(TokenKind::Class) {
            self.bump(TokenKind::Class);
            CEnumScope::Class
        } else if self.at_cython_keyword("struct") {
            self.bump(TokenKind::Identifier);
            CEnumScope::Struct
        } else {
            CEnumScope::Unscoped
        };

        // An anonymous enum exists only to introduce its constants, as in `cdef enum: SEEK_SET`.
        let (name, cname) = if self.at_c_definition_name() {
            let name = self.parse_identifier();
            let cname = self.parse_c_opt_cname();
            (Some(name), cname)
        } else {
            (None, None)
        };

        let underlying_type = if self.at(TokenKind::Lpar) {
            self.bump(TokenKind::Lpar);
            let underlying_type = self.parse_c_base_type(CTypePosition::Standalone);
            if !self.eat(TokenKind::Rpar) {
                return None;
            }
            Some(underlying_type)
        } else {
            None
        };

        if !self.eat(TokenKind::Colon) {
            return None;
        }

        let mut items = ThinVec::new();
        let mut doc = None;

        let single_line = !self.at(TokenKind::Newline);
        if single_line {
            self.parse_c_enum_line(&mut items)?;
        } else {
            self.bump(TokenKind::Newline);
            if !self.eat(TokenKind::Indent) {
                return None;
            }

            doc = self.parse_c_leading_string();

            let mut progress = ParserProgress::default();
            while !self.at(TokenKind::Dedent) && !self.at(TokenKind::EndOfFile) {
                progress.assert_progressing(self);
                self.parse_c_enum_line(&mut items)?;
            }

            if !self.eat(TokenKind::Dedent) {
                return None;
            }
        }

        Some(ast::StmtCEnum {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CEnumPayload {
                decorator_list: ThinVec::new(),
                name,
                cname,
                underlying_type,
                items,
                doc: doc.map(Box::new),
                scoped_kind,
                create_wrapper: keyword.creates_wrapper(),
                single_line,
                visibility,
                api,
                is_ctypedef: keyword.is_ctypedef(),
            }),
        })
    }

    /// Parses one line of an enum body: a comma-separated list of constants, or `pass`.
    fn parse_c_enum_line(&mut self, items: &mut ThinVec<CEnumItem>) -> Option<()> {
        if self.at(TokenKind::Pass) {
            self.bump(TokenKind::Pass);
        } else {
            self.parse_c_enum_item(items)?;

            let mut progress = ParserProgress::default();
            while self.eat(TokenKind::Comma) {
                progress.assert_progressing(self);
                // A trailing comma before the end of the line is allowed.
                if self.at(TokenKind::Newline) || self.at(TokenKind::EndOfFile) {
                    break;
                }
                self.parse_c_enum_item(items)?;
            }
        }

        self.expect_end_of_c_line()
    }

    /// Parses one enum constant: a name, an optional C name, and an optional value.
    fn parse_c_enum_item(&mut self, items: &mut ThinVec<CEnumItem>) -> Option<()> {
        if !self.at_c_definition_name() {
            return None;
        }

        let start = self.node_start();
        let name = self.parse_identifier();
        let cname = self.parse_c_opt_cname();

        let value = if self.eat(TokenKind::Equal) {
            Some(self.parse_conditional_expression_or_higher().expr)
        } else {
            None
        };

        items.push(CEnumItem {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            name,
            cname,
            value,
        });

        Some(())
    }

    /// Parses a `fused` type, with the parser positioned at the `fused` keyword.
    ///
    /// A fused type is a compile-time set of types that Cython specializes a function over, so its
    /// body is a list of types rather than a list of statements.
    fn parse_c_fused_definition(
        &mut self,
        start: TextSize,
        keyword: CDefinitionKeyword,
    ) -> Option<ast::StmtCFused> {
        // test_ok cython_ctypedef_fused
        // # parse_options: {"mode": "cython"}
        // ctypedef fused number:
        //     int
        //     double
        //     float complex
        // ctypedef fused pointer_or_value:
        //     int*
        //     int
        // cdef fused empty:
        //     pass
        self.bump(TokenKind::Identifier);

        let name = self.parse_identifier();

        if !self.eat(TokenKind::Colon) {
            return None;
        }

        let mut types = ThinVec::new();

        if self.eat(TokenKind::Newline) {
            if !self.eat(TokenKind::Indent) {
                return None;
            }

            let mut progress = ParserProgress::default();
            while !self.at(TokenKind::Dedent) && !self.at(TokenKind::EndOfFile) {
                progress.assert_progressing(self);
                self.parse_c_fused_type_line(&mut types)?;
            }

            if !self.eat(TokenKind::Dedent) {
                return None;
            }
        } else {
            self.parse_c_fused_type_line(&mut types)?;
        }

        Some(ast::StmtCFused {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            name,
            types,
            is_ctypedef: keyword.is_ctypedef(),
        })
    }

    /// Parses one line of a fused type's body: a single type, or `pass`.
    fn parse_c_fused_type_line(&mut self, types: &mut ThinVec<CTypeId>) -> Option<()> {
        if self.at(TokenKind::Pass) {
            self.bump(TokenKind::Pass);
        } else {
            types.push(self.parse_c_type_id());
        }

        self.expect_end_of_c_line()
    }

    /// Parses a `cppclass` definition, with the parser positioned at the `cppclass` keyword.
    ///
    /// ```cython
    /// cdef cppclass vector[T, Alloc=*](Base) nogil:
    ///     T& operator[](size_t)
    /// ```
    ///
    /// A `cppclass` with no `:` at all is a forward declaration, which is how
    /// `cppclass const_iterator` introduces a name that a later member refers to before its own
    /// definition appears.
    fn parse_cpp_class_definition(&mut self, start: TextSize) -> Option<ast::StmtCppClass> {
        // test_ok cython_cdef_cppclass
        // # parse_options: {"mode": "cython"}
        // cdef extern from "<vector>" namespace "std" nogil:
        //     cdef cppclass vector[T, Alloc=*]:
        //         """A docstring, which Cython discards."""
        //         ctypedef T value_type
        //         ctypedef size_t size_type
        //         vector() except +
        //         T& operator[](size_type)
        //         bint operator==(const vector&, const vector&)
        //         void push_back(T&)
        //         size_type max_size() const
        //         cppclass const_iterator
        //         cppclass iterator:
        //             T& operator*()
        //             iterator operator++()
        //     cdef cppclass Derived[T](vector[T]) nogil:
        //         pass
        //     cdef cppclass Forward
        //     cdef cppclass numeric_limits[T]:
        //         const bint is_specialized
        //         @staticmethod
        //         T min()
        //         @cython.something(1)
        //         T max()
        //     cdef cppclass unique_ptr[T]:
        //         T* operator->()
        //         bint operator!()
        //         bint operator bool()
        //         void destroy[U](U *)
        self.bump(TokenKind::Identifier);

        let name = self.parse_identifier();
        let cname = self.parse_c_opt_cname();

        let templates = if self.at(TokenKind::Lsqb) {
            Some(self.parse_cpp_template_parameters())
        } else {
            None
        };

        let bases = self.parse_c_bases();

        let nogil = self.eat_cython_keyword("nogil");

        let (has_body, body) = self.parse_c_optional_block_body(CBlockKind::CppClass)?;

        Some(ast::StmtCppClass {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CppClassPayload {
                decorator_list: ThinVec::new(),
                name,
                cname,
                templates,
                bases,
                nogil,
                has_body,
            }),
            body,
        })
    }

    /// Parses the bracketed template parameters of a `cppclass`, which the parser is positioned
    /// at.
    ///
    /// ```cython
    /// cdef cppclass map[Key, Value, Compare=*, Alloc=*]:
    ///     pass
    /// ```
    ///
    /// `Alloc=*` says only that the parameter has a default; a `.pxd` cannot repeat the real one.
    fn parse_cpp_template_parameters(&mut self) -> ThinVec<CTemplateParam> {
        self.bump(TokenKind::Lsqb);

        let mut templates = ThinVec::new();
        self.parse_comma_separated_list(RecoveryContextKind::TypeParams, |parser| {
            let start = parser.node_start();
            let name = parser.parse_identifier();
            if name.is_empty() {
                // `parse_identifier` reports a missing name without consuming anything, such as
                // the `*` of `[*T]`, so step over it to keep the list making progress.
                parser.bump_any();
            }

            let required = !parser.eat(TokenKind::Equal);
            if !required {
                parser.expect(TokenKind::Star);
            }

            templates.push(CTemplateParam {
                range: parser.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                name,
                required,
            });
        });
        self.expect(TokenKind::Rsqb);

        templates
    }

    /// Parses the body of a definition that may be written without one.
    ///
    /// Returns whether a body was present along with its statements. A `struct` or `cppclass`
    /// with no `:` is a forward declaration, which is not the same as an empty body: both
    /// `ctypedef struct Opaque` and `cdef struct Empty: pass` are legal and mean different things.
    ///
    /// A leading string in a code body (`extern`/`cppclass`) is a docstring or verbatim C block
    /// that Cython discards from the Python-level tree. It is kept here as an ordinary expression
    /// statement so that nothing in the source is lost.
    fn parse_c_optional_block_body(&mut self, kind: CBlockKind) -> Option<(bool, ThinVec<Stmt>)> {
        if !self.at(TokenKind::Colon) {
            self.expect_end_of_c_line()?;
            return Some((false, ThinVec::new()));
        }
        self.bump(TokenKind::Colon);

        let mut body = ThinVec::new();

        if self.eat(TokenKind::Newline) {
            if !self.eat(TokenKind::Indent) {
                return None;
            }

            if kind.allows_leading_string()
                && let Some(doc) = self.parse_c_leading_string()
            {
                body.push(string_literal_statement(doc));
            }

            self.parse_c_block_members(&mut body, kind)?;

            if !self.eat(TokenKind::Dedent) {
                return None;
            }
        } else {
            body.push(self.parse_c_block_member(kind)?);
        }

        Some((true, body))
    }

    /// Parses the members of an indented block body up to its `Dedent`, which is left in place.
    fn parse_c_block_members(&mut self, body: &mut ThinVec<Stmt>, kind: CBlockKind) -> Option<()> {
        let mut progress = ParserProgress::default();
        while !self.at(TokenKind::Dedent) && !self.at(TokenKind::EndOfFile) {
            progress.assert_progressing(self);
            body.push(self.parse_c_block_member(kind)?);
        }

        Some(())
    }

    /// Parses one member of an `extern` block, a `struct` body or a `cppclass` body.
    ///
    /// A member may repeat the `cdef`, `cpdef` or `ctypedef` keyword, or leave it out entirely
    /// because the enclosing block already supplied one, so
    ///
    /// ```cython
    /// cdef extern from "stdlib.h":
    ///     void free(void *ptr)
    ///     cdef void *malloc(size_t size)
    /// ```
    ///
    /// declares the same two functions either way.
    pub(in crate::parser) fn parse_c_block_member(&mut self, kind: CBlockKind) -> Option<Stmt> {
        // test_ok cython_extern_block_extension_type
        // # parse_options: {"mode": "cython"}
        // cdef extern from "Python.h":
        //     ctypedef class __builtin__.bool [object PyLongObject]:
        //         pass
        //     ctypedef class array.array [object arrayobject]
        //     cdef class Thing(bool):
        //         cdef int field
        //     class Bare [object BareObject]:
        //         pass
        //     @decorator
        //     cdef class Decorated:
        //         pass
        //     int unaffected(int x)
        let start = self.node_start();

        if self.at_c_block_legacy_statement() {
            return if kind == CBlockKind::Extern {
                self.try_parse_c_block_compile_time_def()
            } else {
                None
            };
        }

        if self.at_cython_keyword("IF") {
            return Some(Stmt::CompileTimeIf(
                self.parse_c_compile_time_if_statement_in_block(kind)?,
            ));
        }

        if self.at(TokenKind::Pass) {
            self.bump(TokenKind::Pass);
            self.expect_end_of_c_line()?;
            return Some(Stmt::Pass(ast::StmtPass {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
            }));
        }

        // test_err cython_with_template_in_extern_block
        // # parse_options: {"mode": "cython"}
        // cdef extern from "x.h":
        //     with template[T]:
        //         void swap(T& a, T& b)

        // Cython only reads `with template[...]:` where a statement may start, never as a member
        // of an `extern` block, so report it and keep the block in the tree.
        if kind == CBlockKind::Extern && self.at(TokenKind::With) && self.at_c_with_template() {
            self.add_error(
                ParseErrorType::OtherError(
                    "`with template[...]` is not allowed in a `cdef extern` block".to_string(),
                ),
                self.current_token_range(),
            );
            return Some(Stmt::CWithTemplate(
                self.parse_c_with_template_statement(start),
            ));
        }

        // A member function may be decorated, most often with `@staticmethod` to declare a C++
        // static member such as the `T min()` of `numeric_limits[T]`.
        let decorators = self.parse_c_block_member_decorators()?;

        // An extension type may be declared inside an `extern` block, which is how the headers
        // shipped with Cython describe the built-in Python types:
        //
        // ```cython
        // cdef extern from "Python.h":
        //     ctypedef class __builtin__.bool [object PyLongObject]:
        //         pass
        // ```
        //
        // The enclosing block already supplies the `cdef`, so the `class` may stand on its own.
        // Like every other keyword-less member, such a line records only what was written on it,
        // which is why its visibility is the default rather than the block's `extern`.
        if self.at(TokenKind::Class) {
            return self.parse_c_class_definition(
                start,
                decorators,
                CVisibility::Private,
                false,
                false,
            );
        }

        if self.at(TokenKind::Identifier) {
            match self.current_token_text() {
                // test_ok cython_extern_block_function_definition
                // # parse_options: {"mode": "cython"}
                // cdef extern from *:
                //     cdef object make():
                //         pass
                //     cdef int declared(int x)
                "cdef" | "cpdef" | "ctypedef" => {
                    if let Some(definition) = self.try_parse_c_definition(start, decorators.clone())
                    {
                        return Some(definition);
                    }

                    let definition = self.try_parse_c_type_definition()?;
                    return attach_c_decorators(
                        definition,
                        decorators,
                        kind == CBlockKind::CppClass,
                    );
                }
                // test_ok cython_decorated_cpp_class_members
                // # parse_options: {"mode": "cython"}
                // cdef extern from *:
                //     cppclass Outer:
                //         @decorator
                //         cppclass Inner:
                //             pass
                //         @decorator
                //         ctypedef int size_type
                //         @decorator
                //         enum Kind:
                //             FIRST

                // test_err cython_decorated_extern_typedef
                // # parse_options: {"mode": "cython"}
                // cdef extern from *:
                //     @decorator
                //     ctypedef int size_type

                // A member written without a keyword may still be a nested definition, as in the
                // `cppclass iterator:` that a `cppclass` body uses for its own iterator type.
                "cppclass" | "fused" | "enum" | "struct" | "union" | "packed" => {
                    let definition = self.parse_c_definition_body(
                        start,
                        CDefinitionKeyword::Implicit,
                        CVisibility::Private,
                        false,
                    )?;
                    return attach_c_decorators(
                        definition,
                        decorators,
                        kind == CBlockKind::CppClass,
                    );
                }
                _ => {}
            }
        }

        let declaration = self.parse_c_block_member_declaration(start, kind)?;
        attach_c_decorators(declaration, decorators, kind == CBlockKind::CppClass)
    }

    /// Parses any decorators written above a block member.
    ///
    /// Returns `None` only if a decorator is left dangling at the end of the block, which means
    /// the block cannot be parsed as a whole.
    fn parse_c_block_member_decorators(&mut self) -> Option<ThinVec<Decorator>> {
        let mut decorators = ThinVec::new();

        let mut progress = ParserProgress::default();
        while self.at(TokenKind::At) {
            progress.assert_progressing(self);
            let start = self.node_start();
            self.bump(TokenKind::At);
            let expression = self
                .parse_named_expression_or_higher(ExpressionContext::default())
                .expr;
            self.expect_end_of_c_line()?;
            decorators.push(Decorator {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                expression,
            });

            // A decorator must be followed by the member it decorates, so a `Dedent` or the end
            // of the file here means the block is incomplete.
            if self.at(TokenKind::Dedent) || self.at(TokenKind::EndOfFile) {
                return None;
            }
        }

        Some(decorators)
    }

    /// Parses a member that declares something: a variable, a field, or a function, which in a
    /// block of code may carry a body.
    pub(in crate::parser) fn parse_c_block_member_declaration(
        &mut self,
        start: TextSize,
        kind: CBlockKind,
    ) -> Option<Stmt> {
        // test_ok cython_cppclass_method_bodies
        // # parse_options: {"mode": "cython"}
        // cdef cppclass RegularPolygon(Shape):
        //     float radius
        //     int n
        //     __init__(int n, float radius):
        //         this.n = n
        //         this.radius = radius
        //     __dealloc__():
        //         pass
        //     float area() noexcept const:
        //         return this.radius
        //     void do_with() except *:
        //         with open("anything") as handle:
        //             return
        // cdef cppclass WithStatic:
        //     @staticmethod
        //     double square(double x):
        //         return x * x
        // cdef cppclass WithTemplate[T]:
        //     T value
        //     void set_value(T value):
        //         this.value = value

        // A member may repeat the visibility of the enclosing block, as `<omp.h>` does with
        // `extern void omp_set_num_threads(int) nogil`.
        let visibility = self.parse_c_definition_visibility();
        let api = self.eat_cython_keyword("api");

        let mut inline_count = 0u32;
        let mut progress = ParserProgress::default();
        while self.eat_cython_keyword("inline") {
            progress.assert_progressing(self);
            inline_count = inline_count.saturating_add(1);
        }

        let mut base_type = self.parse_c_base_type(CTypePosition::BeforeDeclarator);

        // A C++ constructor or destructor has no return type, so `parse_c_base_type` consumes
        // nothing and anchors the empty type it returns at the end of the previous token. For a
        // member such as the `vector() except +` of a `cppclass` body that token is on the line
        // above, which would leave the type outside the declaration it belongs to, so pin it to
        // the start of the member instead.
        if let ast::CType::Name(name) = &mut base_type
            && name.range.start() < start
        {
            name.range = TextRange::empty(start);
        }

        let has_base_type = c_type_is_present(&base_type);

        // Everything inside one of these blocks describes C or C++ that already exists elsewhere,
        // which is the only context in which Cython accepts an overloaded operator name such as
        // the `operator[]` of a `cppclass`.
        let context = CDeclaratorContext::declaration(CVisibility::Extern);

        let mut declarators = ThinVec::new();
        declarators.push(self.parse_c_declarator(context));

        // `->` is Cython's own error: a C function states its return type in front of the
        // declarator, never as an annotation after it.
        if self.at(TokenKind::Rarrow) {
            return None;
        }

        if self.at(TokenKind::Colon)
            && kind.allows_function_bodies()
            && !declarators[0].is_function_declaration()
        {
            return None;
        }

        // A `:` opens a function body. Fields cannot have one, but the method of a C++ class
        // written with the `experimental_cpp_class_def` directive can:
        //
        // ```cython
        // cdef cppclass RegularPolygon(Shape):
        //     float radius
        //     __init__(int n, float radius):
        //         this.radius = radius
        // ```
        if self.at(TokenKind::Colon) {
            if !kind.allows_function_bodies() {
                return None;
            }
            self.bump(TokenKind::Colon);

            let declarator = declarators.pop()?;
            let body = self.parse_body(Clause::FunctionDef);

            return Some(Stmt::CFunctionDef(ast::StmtCFunctionDef {
                range: self.node_range(start),
                node_index: AtomicNodeIndex::NONE,
                payload: Box::new(ast::CFunctionDefPayload {
                    return_type: has_base_type.then(|| Box::new(base_type)),
                    declarator,
                    decorator_list: ThinVec::new(),
                    kind: CDefKind::Implicit,
                    visibility,
                    api,
                    inline_count,
                }),
                body,
            }));
        }

        let mut progress = ParserProgress::default();
        while self.eat(TokenKind::Comma) {
            progress.assert_progressing(self);
            if self.at(TokenKind::Newline) || self.at(TokenKind::EndOfFile) {
                break;
            }
            declarators.push(self.parse_c_declarator(context));
        }

        self.expect_end_of_c_line()?;

        Some(Stmt::CDecl(ast::StmtCDecl {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CDeclPayload {
                base_type: has_base_type.then(|| Box::new(base_type)),
                declarators,
                decorator_list: ThinVec::new(),
                // The enclosing block supplied the keyword, so the declaration records only what
                // was written on this line.
                kind: CDefKind::Implicit,
                visibility,
                api,
                inline_count,
            }),
        }))
    }

    /// Parses a string that stands alone on the first line of a block body.
    ///
    /// In an `extern` body the string is C code that Cython copies into the generated file, kept as
    /// [`ast::CExternPayload::verbatim`]. In an `enum` body it is the docstring a `cpdef enum`
    /// passes on to Python, and in a `cppclass` body it is an ordinary expression statement.
    ///
    /// Returns `None` without consuming anything if the body does not start with one, or if the
    /// string turns out to be the beginning of a longer expression such as `"a" + b`.
    fn parse_c_leading_string(&mut self) -> Option<ast::ExprStringLiteral> {
        if !self.at(TokenKind::String) {
            return None;
        }

        let checkpoint = self.checkpoint();

        // test_ok cython_extern_concatenated_verbatim
        // # parse_options: {"mode": "cython"}
        // cdef extern from *:
        //     """
        //     #define A 1
        //     """ "#define B 2"
        //     int A
        if let Expr::StringLiteral(string) = self.parse_strings()
            && self.eat(TokenKind::Newline)
        {
            return Some(string);
        }

        self.rewind(checkpoint);
        None
    }

    /// Parses a string literal that Cython requires in a fixed position, such as the header name
    /// of `cdef extern from "stdio.h":`.
    fn parse_c_string_literal(&mut self) -> Option<StringLiteral> {
        // test_ok cython_bytes_paths
        // # parse_options: {"mode": "cython"}
        // cdef extern from b"math.h":
        //     double sqrt(double)
        // cdef extern from rb"math.h":
        //     double cbrt(double)
        // include b"helpers.pxi"
        // include rb"helpers.pxi"

        // test_err cython_bytes_path_concatenated
        // # parse_options: {"mode": "cython"}
        // include b"helpers" b".pxi"
        if !self.at(TokenKind::String) {
            self.add_error(
                ParseErrorType::OtherError("Expected a string literal".to_string()),
                self.current_token_range(),
            );
            return None;
        }

        match self.parse_string_or_byte_literal() {
            StringType::Str(literal) => Some(literal),
            _ => None,
        }
    }

    /// Parses the header name of `cdef extern from "stdio.h":`. Cython reads it as text even when it
    /// is written as a byte string, as in `cdef extern from b"stdio.h":`.
    fn parse_c_header_name(&mut self) -> Option<ast::CPathLiteral> {
        if !self.at(TokenKind::String) {
            self.add_error(
                ParseErrorType::OtherError("Expected a string literal".to_string()),
                self.current_token_range(),
            );
            return None;
        }

        match self.parse_string_or_byte_literal() {
            StringType::Str(literal) => Some(ast::CPathLiteral::String(literal)),
            StringType::Bytes(literal) => Some(ast::CPathLiteral::Bytes(literal)),
            _ => None,
        }
    }

    /// Consumes the end of a C declaration line: an optional `;` followed by the newline.
    ///
    /// Returns `None` if anything else is in the way, which abandons the enclosing definition.
    pub(super) fn expect_end_of_c_line(&mut self) -> Option<()> {
        self.eat(TokenKind::Semi);

        if self.eat(TokenKind::Newline) || self.at(TokenKind::EndOfFile) {
            Some(())
        } else {
            None
        }
    }

    /// Returns `true` if the parser is at a token that may name a definition or an enum constant.
    ///
    /// Python's soft keywords (`match`, `case`, `type`) are ordinary identifiers in Cython's C
    /// grammar, so `cdef struct type:` names a struct `type`.
    fn at_c_definition_name(&self) -> bool {
        self.at(TokenKind::Identifier) || self.current_token_kind().is_soft_keyword()
    }
}

/// Wraps a docstring back up as the expression statement it was written as.
fn string_literal_statement(string: ast::ExprStringLiteral) -> Stmt {
    Stmt::Expr(ast::StmtExpr {
        range: string.range,
        node_index: AtomicNodeIndex::NONE,
        value: Box::new(Expr::StringLiteral(string)),
    })
}
