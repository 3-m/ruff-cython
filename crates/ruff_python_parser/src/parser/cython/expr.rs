//! Parsing for Cython-only expressions: casts (`<int>x`), `sizeof`, `&x`, `new`, `NULL`, C
//! character literals (`c'x'`) and integer suffixes (`0xFFUL`). Casts, `sizeof` and `&` bind like
//! Python's unary operators, so `<int>a + b` casts only `a`.

use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{
    self as ast, AtomicNodeIndex, CIntSuffix, CSizeofOperand, Expr, OperatorPrecedence,
};
use thin_vec::ThinVec;

use crate::parser::Parser;
use crate::parser::cython::decl::{CDeclaratorContext, CTypePosition};
use crate::parser::expression::{ArgumentsContext, ExpressionContext};
use crate::{Mode, ParseErrorType};

/// Splits a C integer suffix off the text of an integer token.
///
/// Cython's lexicon spells the suffix as an optional `U` and up to two `L`s in either order, so
/// `1u`, `2LL`, `3ul` and `4llu` are all accepted and the letters may be written in either case.
/// The suffix does not change the literal's value, which is why the digits are returned separately
/// from the shape of what was dropped.
///
/// No Python integer literal can end in one of these letters, so outside Cython this always returns
/// the whole text and [`CIntSuffix::None`].
pub(in crate::parser) fn split_c_int_suffix(text: &str) -> (&str, CIntSuffix) {
    let digits = text.trim_end_matches(['u', 'U', 'l', 'L']);
    let suffix = match &text.as_bytes()[digits.len()..] {
        b"" => CIntSuffix::None,
        [b'u' | b'U'] => CIntSuffix::Unsigned,
        [b'l' | b'L'] => CIntSuffix::Long,
        [b'l' | b'L', b'l' | b'L'] => CIntSuffix::LongLong,
        [b'u' | b'U', b'l' | b'L'] => CIntSuffix::UnsignedLong,
        [b'u' | b'U', b'l' | b'L', b'l' | b'L'] => CIntSuffix::UnsignedLongLong,
        // Normalize alternative spellings to canonical form
        [b'l' | b'L', b'u' | b'U'] => CIntSuffix::UnsignedLong,
        [b'l' | b'L', b'l' | b'L', b'u' | b'U'] => CIntSuffix::UnsignedLongLong,
        // The lexer only ever extends an integer token over a suffix the grammar above allows, so
        // nothing else can reach this. Treating a surprise as "no suffix" keeps the digits, which
        // is the part that carries the value.
        _ => return (text, CIntSuffix::None),
    };

    (digits, suffix)
}

impl Parser<'_> {
    /// Returns `true` if the parser is positioned at a Cython prefix expression.
    ///
    /// These are the forms that take the place of a unary operator: a cast, the address-of
    /// operator, and `sizeof`. The caller has already established that the parser is in
    /// [`Mode::Cython`](crate::Mode::Cython).
    pub(in crate::parser) fn at_c_prefix_expression(&mut self) -> bool {
        match self.current_token_kind() {
            // `<` cannot start a Python expression, so in operand position it always opens a cast.
            TokenKind::Less | TokenKind::Amper => true,
            TokenKind::Identifier => self.at_c_sizeof(),
            _ => false,
        }
    }

    /// Parses a Cython prefix expression: a cast, an address-of, or `sizeof`.
    ///
    /// # Panics
    ///
    /// If the parser is not positioned at one of the forms recognized by
    /// [`Parser::at_c_prefix_expression`].
    pub(in crate::parser) fn parse_c_prefix_expression(
        &mut self,
        context: ExpressionContext,
    ) -> Expr {
        match self.current_token_kind() {
            TokenKind::Less => Expr::CCast(self.parse_c_cast(context)),
            TokenKind::Amper => Expr::CAddressOf(self.parse_c_address_of(context)),
            _ => Expr::CSizeof(self.parse_c_sizeof()),
        }
    }

    /// Parses the operand of a Cython prefix expression.
    ///
    /// Cython's grammar gives all three forms a `factor` operand, the same production a unary `-`
    /// takes, so `<int>a + b` casts `a` alone while `<int>a ** b` casts `a ** b`.
    fn parse_c_factor(&mut self, context: ExpressionContext) -> Expr {
        self.parse_binary_expression_or_higher(OperatorPrecedence::PosNegBitNot, context)
            .expr
    }

    /// Parses a cast, as in `<int>x`.
    ///
    /// ```cython
    /// a = <int>x
    /// p = <void**>obj
    /// s = <MyClass?>ptr
    /// v = <int[:, ::1]>buffer
    /// ```
    ///
    /// A `?` written just before the closing `>` makes the cast a *typecheck*: Cython verifies the
    /// type at run time instead of trusting it.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a `<` token.
    fn parse_c_cast(&mut self, context: ExpressionContext) -> ast::ExprCCast {
        // test_ok cython_cast
        // # parse_options: {"mode": "cython"}
        // a = <int>x
        // b = <unsigned long>x
        // c = <void*>obj
        // d = <void**>obj
        // e = <MyClass?>ptr
        // f = <object>x
        // g = <int[:, ::1]>buffer
        // h = <vector[int]>v
        // i = <mod.Type>x
        // j = <int>-x
        // k = <int>x + y
        // l = <int>x ** y
        // m = <int><void*>x
        // n = <const char*>s
        // o = <int (*)(int)>fp

        // test_err cython_cast_unterminated
        // # parse_options: {"mode": "cython"}
        // a = <int x
        let start = self.node_start();
        self.bump(TokenKind::Less);

        let base_type = self.parse_c_base_type(CTypePosition::Standalone);
        let declarator = self.parse_c_declarator(CDeclaratorContext::abstract_declarator());
        let typecheck = self.eat(TokenKind::Question);
        self.expect(TokenKind::Greater);

        let value = self.parse_c_factor(context);

        ast::ExprCCast {
            base_type: Box::new(base_type),
            declarator: Box::new(declarator),
            value: Box::new(value),
            typecheck,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Parses `&x`.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at an `&` token.
    fn parse_c_address_of(&mut self, context: ExpressionContext) -> ast::ExprCAddressOf {
        // test_ok cython_address_of
        // # parse_options: {"mode": "cython"}
        // p = &x
        // q = &arr[0]
        // r = &obj.field
        // s = & &x
        // t = f(&x, &y)
        // u = &x + 1
        // cdef void **pp = &p

        // test_err cython_address_of_adjacent_ampersands
        // # parse_options: {"mode": "cython"}
        // p = &&x
        let start = self.node_start();
        let amper_range = self.current_token_range();
        self.bump(TokenKind::Amper);

        if self.options.mode == Mode::Cython
            && self.at(TokenKind::Amper)
            && self.current_token_range().start() == amper_range.end()
        {
            self.add_error(
                ParseErrorType::OtherError("Expected an identifier or literal".to_string()),
                self.current_token_range(),
            );
        }

        let operand = self.parse_c_factor(context);

        ast::ExprCAddressOf {
            operand: Box::new(operand),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Returns `true` if the parser is positioned at a `sizeof(...)` expression.
    ///
    /// `sizeof` is a soft keyword: Cython only treats it specially when a `(` follows immediately,
    /// so a variable or function named `sizeof` keeps working.
    fn at_c_sizeof(&mut self) -> bool {
        self.at_cython_keyword("sizeof") && self.peek() == TokenKind::Lpar
    }

    /// Parses `sizeof(...)`.
    ///
    /// ```cython
    /// n = sizeof(int)
    /// m = sizeof(x)
    /// k = sizeof(int*)
    /// ```
    ///
    /// The operand is read as a type only when it cannot be an expression, because `sizeof(x)` is
    /// a type when `x` happens to name one and an expression otherwise, and that is not something
    /// the parser can know. [`Parser::at_c_expression`] is the same lookahead Cython uses.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at the `sizeof` identifier.
    fn parse_c_sizeof(&mut self) -> ast::ExprCSizeof {
        // test_ok cython_sizeof
        // # parse_options: {"mode": "cython"}
        // a = sizeof(int)
        // b = sizeof(x)
        // c = sizeof(int*)
        // d = sizeof(unsigned long long)
        // e = sizeof(arr[0])
        // f = sizeof(MyStruct)
        // g = sizeof(vector[int])
        // h = sizeof(int) + sizeof(char)
        // i = sizeof(x.y)
        // j = sizeof(f(1))
        // sizeof = 3
        // k = sizeof + 1
        let start = self.node_start();
        self.bump(TokenKind::Identifier);
        self.bump(TokenKind::Lpar);

        let operand = if self.at_c_expression() {
            CSizeofOperand::Value(Box::new(self.parse_conditional_expression_or_higher().expr))
        } else {
            CSizeofOperand::Type(Box::new(self.parse_c_type_id()))
        };

        self.expect(TokenKind::Rpar);

        ast::ExprCSizeof {
            operand: Box::new(operand),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Returns `true` if the parser is positioned at a C++ `new` expression.
    ///
    /// `new` is a soft keyword, and Cython only reads it as an allocation when a name follows, so
    /// `new = 1` and `new.attr` still mean what they do in Python.
    pub(in crate::parser) fn at_c_new(&mut self) -> bool {
        self.at_cython_keyword("new")
            && (self.peek() == TokenKind::Identifier || self.peek().is_soft_keyword())
    }

    /// Parses `new T(...)`.
    ///
    /// ```cython
    /// v = new vector[int]()
    /// p = new Point(1, 2)
    /// ```
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at the `new` identifier.
    pub(in crate::parser) fn parse_c_new(&mut self) -> ast::ExprCNew {
        // test_ok cython_new
        // # parse_options: {"mode": "cython"}
        // a = new Point()
        // b = new Point(1, 2)
        // c = new vector[int]()
        // d = new mod.Thing(x)
        // e = new Pair[int, double](1, 2.0)
        // new = 1
        // f = new + 1
        // g = new.attr

        // test_err cython_new_without_arguments
        // # parse_options: {"mode": "cython"}
        // a = new Point
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        let base_type = self.parse_c_base_type(CTypePosition::Standalone);

        // Cython spells the allocation as a call and has no form without the parentheses, but a
        // missing argument list should not stop the rest of the file from parsing.
        let arguments = if self.at(TokenKind::Lpar) {
            self.parse_arguments(ArgumentsContext::Call)
        } else {
            let range = self.missing_node_range();
            self.add_error(
                ParseErrorType::ExpectedToken {
                    expected: TokenKind::Lpar,
                    found: self.current_token_kind(),
                },
                range,
            );
            ast::Arguments {
                args: ThinVec::new(),
                keywords: ThinVec::new(),
                range,
                node_index: AtomicNodeIndex::NONE,
            }
        };

        ast::ExprCNew {
            base_type: Box::new(base_type),
            arguments: Box::new(arguments),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Returns `true` if the parser is positioned at the `NULL` literal.
    pub(in crate::parser) fn at_c_null(&self) -> bool {
        self.at_cython_keyword("NULL")
    }

    /// Parses `NULL`.
    ///
    /// This is its own node rather than a name so that rules which report undefined names do not
    /// fire on it.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at the `NULL` identifier.
    pub(in crate::parser) fn parse_c_null(&mut self) -> ast::ExprCNull {
        // test_ok cython_null
        // # parse_options: {"mode": "cython"}
        // cdef void *p = NULL
        // if p is NULL:
        //     pass
        // f(NULL)
        // x = obj.NULL
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        ast::ExprCNull {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Returns `true` if the parser is positioned at a C character literal such as `c'x'`.
    ///
    /// Cython's scanner reads the `c` prefix and the quoted text as one token, so the two have to
    /// touch. Here they arrive as separate tokens, and requiring the string to start exactly where
    /// the identifier ends reproduces that rule: `c'x'` is a character literal, while `c = 'x'`,
    /// `f(c, 'x')` and any other use of a name spelled `c` are unaffected.
    pub(in crate::parser) fn at_c_char_literal(&mut self) -> bool {
        if !matches!(self.current_token_text(), "c" | "C") {
            return false;
        }
        if self.peek() != TokenKind::String {
            return false;
        }

        let after_prefix = self.current_token_range().end();
        self.source[usize::from(after_prefix)..].starts_with(['\'', '"'])
    }

    /// Parses a C character literal, such as `c'x'`.
    ///
    /// The text is kept exactly as written, escapes and all, because the escapes are C's rather
    /// than Python's and resolving them here would lose the spelling.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a character literal, which
    /// [`Parser::at_c_char_literal`] reports.
    pub(in crate::parser) fn parse_c_char_literal(&mut self) -> ast::ExprCCharLiteral {
        // test_ok cython_char_literal
        // # parse_options: {"mode": "cython"}
        // cdef char a = c'x'
        // cdef char b = C'y'
        // cdef char c = c'\n'
        // cdef char d = c"z"
        // cdef char e = c'\0'
        // DEF CHAR = c'x'
        // c = 'not a char literal'
        // f(c, 'also not one')
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        let value = self.bump_string_value();

        ast::ExprCCharLiteral {
            value: value.into(),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Returns the C integer suffix written on the integer token the parser is positioned at.
    ///
    /// The token's range already covers the suffix; see the note on the lexer in the module
    /// documentation.
    pub(in crate::parser) fn current_c_int_suffix(&self) -> CIntSuffix {
        // test_ok cython_int_suffix
        // # parse_options: {"mode": "cython"}
        // a = 1U
        // b = 1L
        // c = 1LL
        // d = 1UL
        // e = 1ULL
        // f = 1LU
        // g = 1LLU
        // h = 1u
        // i = 1ll
        // j = 0x1FL
        // k = 0xFFUL
        // l = 0o17L
        // m = 0b101UL
        // n = 100LL
        // o = 1_000UL
        // p = 666L
        // q = -1L
        // DEF LONG = 666L
        split_c_int_suffix(self.current_token_text()).1
    }
}
