//! Parsing for the syntax Cython adds to Python, split by area of the grammar: C declarations
//! ([`decl`]), definitions with a body ([`func`]), `extern` blocks and C type definitions
//! ([`r#extern`]), Cython-only expressions ([`expr`]) and the Pyrex-era constructs ([`legacy`]).

use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{DecoratorList, Stmt, StringLiteral};

use crate::Mode;
use crate::error::ParseErrorType;
use crate::parser::Parser;
use crate::string::StringType;

pub(super) mod decl;
pub(super) mod expr;
pub(super) mod r#extern;
pub(super) mod func;
pub(super) mod legacy;

/// Keywords that introduce a definition owned by another part of the Cython grammar, and which
/// therefore can never start a plain variable declaration or function definition.
/// Used in both C type and C function parsing to disambiguate the start of a declaration.
pub(in crate::parser) const CYTHON_DECLARATION_KEYWORDS: &[&str] =
    &["cppclass", "struct", "union", "enum", "packed", "fused"];

impl Parser<'_> {
    /// Returns `true` if Cython's C-level syntax, such as `cdef`, casts and `NULL`, is available.
    ///
    /// Cython disables it in pure Python mode, where a `.py` file must remain valid Python; see
    /// `PyrexScanner.in_python_file`. The rest of Cython's grammar applies to both.
    pub(in crate::parser) fn allows_c_syntax(&self) -> bool {
        self.options.mode == Mode::Cython && !self.options.cython_pure
    }

    /// Runs `parse` with `async` and `await` reserved, as they are inside an `async def`.
    ///
    /// PEP 492 originally made the two keywords only within a coroutine definition, and Cython
    /// still implements them that way: its scanner adds them to its keyword table when it starts
    /// an `async def` and removes them again at the end of its body. Everywhere else they remain
    /// ordinary names, so `def foo(await): ...` is valid Cython at `language_level=3` even though
    /// CPython 3.7 made `await` reserved throughout.
    pub(in crate::parser) fn with_async_keywords<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> T,
    ) -> T {
        self.async_depth += 1;
        let parsed = parse(self);
        self.async_depth = self.async_depth.saturating_sub(1);
        parsed
    }

    /// Returns `true` if the `await` or `async` token the parser is positioned at is a name.
    ///
    /// This is only ever true in [`Mode::Cython`], and only outside an `async def`; see
    /// [`Parser::with_async_keywords`].
    ///
    /// Callers that reach a point where `async def`, `async for` or `async with` could legally
    /// begin must additionally check the following token, as [`Parser::at_async_statement`] does:
    /// Cython recognizes those three compound statements even where `async` is otherwise a name.
    pub(in crate::parser) fn at_async_keyword_used_as_name(&self) -> bool {
        // test_ok cython_await_and_async_as_names
        // # parse_options: {"mode": "cython"}
        // def foo(await):
        //     async def foo(): pass
        // await = 1
        // async = 1
        // def await(): pass
        // def async(): pass
        // class await: pass
        // f = lambda await: 1
        // f(await=1, async=2)
        // await.b = 1
        // x = await[0] + async
        // import await
        // from async import await as async

        // test_ok cython_await_is_a_keyword_inside_async_def
        // # parse_options: {"mode": "cython"}
        // async def f():
        //     await g()
        // @decorator
        // async def h():
        //     async with a:
        //         async for i in b:
        //             await c
        self.options.mode == Mode::Cython
            && self.async_depth == 0
            && matches!(
                self.current_token_kind(),
                TokenKind::Await | TokenKind::Async
            )
    }

    /// Returns `true` if the `async` token the parser is positioned at introduces a statement
    /// rather than naming something.
    pub(in crate::parser) fn at_async_statement(&mut self) -> bool {
        !self.at_async_keyword_used_as_name()
            || matches!(
                self.peek(),
                TokenKind::Def | TokenKind::For | TokenKind::With
            )
    }

    /// Returns `true` if the parser is at the given Cython soft keyword.
    ///
    /// Soft keywords are context-dependent identifiers that act like keywords only in certain
    /// positions, allowing them to remain valid names elsewhere in the code.
    pub(in crate::parser) fn at_cython_keyword(&self, keyword: &str) -> bool {
        self.at(TokenKind::Identifier) && self.current_token_text() == keyword
    }

    /// Consumes the given Cython soft keyword if the parser is at it, returning `true` if consumed.
    pub(in crate::parser) fn eat_cython_keyword(&mut self, keyword: &str) -> bool {
        if self.at_cython_keyword(keyword) {
            self.bump(TokenKind::Identifier);
            true
        } else {
            false
        }
    }

    /// Parses the string literal that gives a C name to a definition, as in
    /// `cdef int x "actual_c_name"` or `cdef struct Value "value_t":`.
    ///
    /// Returns `None` if the parser is not at a string literal.
    pub(in crate::parser) fn parse_c_opt_cname(&mut self) -> Option<Box<StringLiteral>> {
        if !self.at(TokenKind::String) {
            return None;
        }

        let range = self.current_token_range();
        match self.parse_string_or_byte_literal() {
            StringType::Str(literal) => Some(Box::new(literal)),
            _ => {
                self.add_error(
                    ParseErrorType::OtherError(
                        "A C name must be a plain string literal".to_string(),
                    ),
                    range,
                );
                None
            }
        }
    }
}

/// Attaches decorators to the statement they were written above, extending its range to cover
/// them.
///
/// Only a C declaration can carry them here. Inside a C++ class body that is because only a
/// declaration may turn out to be the member function that a decorator such as `@staticmethod`
/// describes; at module level it is because [`ast::CDeclPayload`](ruff_python_ast::CDeclPayload)
/// is the only declaration payload with a `decorator_list`.
///
/// Cython also accepts two forms whose decorators it then ignores, and they are kept as written:
/// a `cdef:` block holding a single declaration (Cython's `p_statement_list` returns that lone
/// declaration, which may be decorated), and, when `in_cpp_class` is set, a nested `cppclass`,
/// `ctypedef`, `struct`, `union` or `enum` in a `cppclass` body (`p_cpp_class_attribute`).
///
/// Returns `None` for any other statement rather than discarding the decorators. The caller
/// rewinds, and the decorators are then reported as a syntax error, which matches Cython: a
/// decorator may only be followed by a function or a class.
pub(in crate::parser) fn attach_c_decorators(
    statement: Stmt,
    decorators: DecoratorList,
    in_cpp_class: bool,
) -> Option<Stmt> {
    if decorators.is_empty() {
        return Some(statement);
    }

    match statement {
        Stmt::CDecl(mut declaration) => {
            declaration.payload.decorator_list = decorators;
            // The decorators are written above the declaration, so they extend its range.
            if let Some(first) = declaration.payload.decorator_list.first() {
                declaration.range = declaration.range.cover(first.range);
            }
            Some(Stmt::CDecl(declaration))
        }
        Stmt::CFunctionDef(mut function) => {
            function.payload.decorator_list = decorators;
            if let Some(first) = function.payload.decorator_list.first() {
                function.range = function.range.cover(first.range);
            }
            Some(Stmt::CFunctionDef(function))
        }
        Stmt::CDefBlock(mut block) if block.body.len() == 1 => {
            block.range = block.range.cover(decorators[0].range);
            block.decorator_list = decorators;
            Some(Stmt::CDefBlock(block))
        }
        Stmt::CTypedef(mut typedef) if in_cpp_class => {
            typedef.range = typedef.range.cover(decorators[0].range);
            typedef.decorator_list = decorators;
            Some(Stmt::CTypedef(typedef))
        }
        Stmt::CStruct(mut definition) if in_cpp_class => {
            definition.range = definition.range.cover(decorators[0].range);
            definition.payload.decorator_list = decorators;
            Some(Stmt::CStruct(definition))
        }
        Stmt::CEnum(mut definition) if in_cpp_class => {
            definition.range = definition.range.cover(decorators[0].range);
            definition.payload.decorator_list = decorators;
            Some(Stmt::CEnum(definition))
        }
        Stmt::CppClass(mut definition) if in_cpp_class => {
            definition.range = definition.range.cover(decorators[0].range);
            definition.payload.decorator_list = decorators;
            Some(Stmt::CppClass(definition))
        }
        _ => None,
    }
}
