//! Parsing for the constructs Cython inherited from Pyrex (`DEF`, `IF`, `include` and
//! `for ... from`), plus `with template[...]:` and `with gil`/`with nogil`. Every `IF` branch is
//! kept, and an `include`d file is never read.

use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{
    self as ast, AtomicNodeIndex, CForFromPayload, CGilState, CPathLiteral, CmpOp, Expr,
    ExprContext, Identifier, OperatorPrecedence, Stmt, StringLiteral,
};
use ruff_text_size::{Ranged, TextRange, TextSize};
use thin_vec::ThinVec;

use crate::ParseErrorType;
use crate::parser::cython::r#extern::CBlockKind;
use crate::parser::expression::ExpressionContext;
use crate::parser::progress::ParserProgress;
use crate::parser::statement::Clause;
use crate::parser::{Parser, RecoveryContextKind, helpers};
use crate::token_set::TokenSet;

/// The four relations Cython accepts in a `for ... from ...` loop.
///
/// Equality is absent: the loop needs a direction, and `==` has none.
const FOR_FROM_RELATION_SET: TokenSet = TokenSet::new([
    TokenKind::Less,
    TokenKind::LessEqual,
    TokenKind::Greater,
    TokenKind::GreaterEqual,
]);

impl Parser<'_> {
    /// Recognizes legacy statements before declaration parsing can reinterpret an unsupported
    /// `include "file.pxi"` as a name followed by a C name.
    pub(in crate::parser) fn at_c_block_legacy_statement(&mut self) -> bool {
        self.at_cython_keyword("DEF")
            || (self.at_cython_keyword("include") && self.peek() == TokenKind::String)
    }

    /// Parses a compile-time definition in a `cdef` or `extern` block.
    pub(in crate::parser) fn try_parse_c_block_compile_time_def(&mut self) -> Option<ast::Stmt> {
        if !self.at_cython_keyword("DEF") {
            return None;
        }
        let statement = ast::Stmt::CompileTimeDef(self.parse_compile_time_def_statement());

        self.eat(TokenKind::Semi);
        if !self.eat(TokenKind::Newline) && !self.at(TokenKind::EndOfFile) {
            return None;
        }
        Some(statement)
    }

    /// Parses `DEF NAME = <expr>`.
    ///
    /// ```cython
    /// DEF BUFFER_SIZE = 1024
    /// ```
    ///
    /// The value is an ordinary Python expression list, so `DEF PAIR = 1, 2` is a tuple. Cython
    /// evaluates it immediately and substitutes the result wherever the name is used later; we
    /// only record it.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a `DEF` identifier.
    pub(in crate::parser) fn parse_compile_time_def_statement(
        &mut self,
    ) -> ast::StmtCompileTimeDef {
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        let name = self.parse_identifier();

        // test_err cython_compile_time_def_missing_value
        // # parse_options: {"mode": "cython"}
        // DEF SIZE =
        self.expect(TokenKind::Equal);

        // test_ok cython_compile_time_def
        // # parse_options: {"mode": "cython"}
        // DEF BUFFER_SIZE = 1024
        // DEF NAME = "ruff"
        // DEF PAIR = 1, 2
        // DEF DERIVED = BUFFER_SIZE * 2
        let value = self.parse_expression_list(ExpressionContext::default());

        ast::StmtCompileTimeDef {
            name,
            value: Box::new(value.expr),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Parses an `IF` / `ELIF` / `ELSE` chain.
    ///
    /// ```cython
    /// IF UNAME_SYSNAME == "Windows":
    ///     cdef extern from "windows.h":
    ///         pass
    /// ELIF HAVE_POSIX:
    ///     pass
    /// ELSE:
    ///     pass
    /// ```
    ///
    /// Every branch is parsed and kept. Cython would discard all but the one whose condition is
    /// true, which it can do because it knows the value of every `DEF` constant; a tool that has to
    /// report on the whole file cannot.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at an `IF` identifier.
    pub(in crate::parser) fn parse_compile_time_if_statement(&mut self) -> ast::StmtCompileTimeIf {
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        // test_err cython_compile_time_if_missing_colon
        // # parse_options: {"mode": "cython"}
        // IF WINDOWS
        //     pass
        let test = self.parse_expression_list(ExpressionContext::default());
        self.expect(TokenKind::Colon);
        let body = self.parse_body(Clause::If);

        let elif_else_snapshot = self.elif_else_scratch.snapshot();

        // test_ok cython_compile_time_if
        // # parse_options: {"mode": "cython"}
        // IF WINDOWS:
        //     pass
        // ELIF POSIX:
        //     IF HAVE_EPOLL:
        //         pass
        //     ELSE:
        //         pass
        // ELIF OTHER:
        //     pass
        // ELSE:
        //     pass
        let mut progress = ParserProgress::default();
        while self.at_cython_keyword("ELIF") {
            progress.assert_progressing(self);
            let clause = self.parse_compile_time_elif_else_clause(CompileTimeBranch::Elif);
            self.elif_else_scratch.push(clause);
        }

        if self.at_cython_keyword("ELSE") {
            let clause = self.parse_compile_time_elif_else_clause(CompileTimeBranch::Else);
            self.elif_else_scratch.push(clause);
        }

        ast::StmtCompileTimeIf {
            test: Box::new(test.expr),
            body,
            elif_else_clauses: self.elif_else_scratch.take_thin_vec(elif_else_snapshot),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Parses a single `ELIF` or `ELSE` clause of a compile-time conditional.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at the clause's keyword.
    fn parse_compile_time_elif_else_clause(
        &mut self,
        branch: CompileTimeBranch,
    ) -> ast::ElifElseClause {
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        let test = match branch {
            CompileTimeBranch::Elif => Some(
                self.parse_expression_list(ExpressionContext::default())
                    .expr,
            ),
            CompileTimeBranch::Else => None,
        };

        self.expect(TokenKind::Colon);
        let body = self.parse_body(branch.as_clause());

        ast::ElifElseClause {
            test,
            body,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    pub(in crate::parser) fn parse_c_compile_time_if_statement_in_block(
        &mut self,
        kind: CBlockKind,
    ) -> Option<ast::StmtCompileTimeIf> {
        self.parse_c_compile_time_if_statement(CCompileTimeBody::Block(kind))
    }

    pub(in crate::parser) fn parse_c_compile_time_if_statement_in_def_block(
        &mut self,
    ) -> Option<ast::StmtCompileTimeIf> {
        self.parse_c_compile_time_if_statement(CCompileTimeBody::DefBlock)
    }

    fn parse_c_compile_time_if_statement(
        &mut self,
        body_kind: CCompileTimeBody,
    ) -> Option<ast::StmtCompileTimeIf> {
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        let test = self.parse_expression_list(ExpressionContext::default());
        self.expect(TokenKind::Colon);
        let body = self.parse_c_compile_time_body(Clause::If, body_kind)?;

        let mut elif_else_clauses = ThinVec::new();

        let mut progress = ParserProgress::default();
        while self.at_cython_keyword("ELIF") {
            progress.assert_progressing(self);
            let clause =
                self.parse_c_compile_time_elif_else_clause(CompileTimeBranch::Elif, body_kind)?;
            elif_else_clauses.push(clause);
        }

        if self.at_cython_keyword("ELSE") {
            let clause =
                self.parse_c_compile_time_elif_else_clause(CompileTimeBranch::Else, body_kind)?;
            elif_else_clauses.push(clause);
        }

        Some(ast::StmtCompileTimeIf {
            test: Box::new(test.expr),
            body,
            elif_else_clauses,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        })
    }

    fn parse_c_compile_time_elif_else_clause(
        &mut self,
        branch: CompileTimeBranch,
        body_kind: CCompileTimeBody,
    ) -> Option<ast::ElifElseClause> {
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        let test = match branch {
            CompileTimeBranch::Elif => Some(
                self.parse_expression_list(ExpressionContext::default())
                    .expr,
            ),
            CompileTimeBranch::Else => None,
        };

        self.expect(TokenKind::Colon);
        let body = self.parse_c_compile_time_body(branch.as_clause(), body_kind)?;

        Some(ast::ElifElseClause {
            test,
            body,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        })
    }

    fn parse_c_compile_time_body(
        &mut self,
        parent_clause: Clause,
        body_kind: CCompileTimeBody,
    ) -> Option<ThinVec<ast::Stmt>> {
        let newline_range = self.current_token_range();
        if self.eat(TokenKind::Newline) {
            if !self.eat(TokenKind::Indent) {
                self.add_error(
                    ParseErrorType::OtherError(format!(
                        "Expected an indented block after {parent_clause}"
                    )),
                    if self.current_token_range().is_empty() {
                        newline_range
                    } else {
                        self.current_token_range()
                    },
                );
                return None;
            }

            let mut body = ThinVec::new();
            let mut progress = ParserProgress::default();
            while !self.at(TokenKind::Dedent) && !self.at(TokenKind::EndOfFile) {
                progress.assert_progressing(self);
                body.push(self.parse_c_compile_time_body_statement(body_kind)?);
            }

            if !self.eat(TokenKind::Dedent) {
                return None;
            }
            Some(body)
        } else {
            let mut body = ThinVec::new();
            body.push(self.parse_c_compile_time_body_statement(body_kind)?);
            Some(body)
        }
    }

    fn parse_c_compile_time_body_statement(
        &mut self,
        body_kind: CCompileTimeBody,
    ) -> Option<ast::Stmt> {
        match body_kind {
            CCompileTimeBody::Block(kind) => self.parse_c_block_member(kind),
            CCompileTimeBody::DefBlock => self.parse_c_block_statement(),
        }
    }

    /// Parses `include "file.pxi"`.
    ///
    /// ```cython
    /// include "shared_declarations.pxi"
    /// ```
    ///
    /// Cython reads the named file and parses its statements in place of this one. We record the
    /// statement and stop there, so the tree describes the file that was written rather than the
    /// file Cython would have assembled.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at an `include` identifier.
    pub(in crate::parser) fn parse_c_include_statement(&mut self) -> ast::StmtCInclude {
        let start = self.node_start();
        self.bump(TokenKind::Identifier);

        // test_ok cython_include
        // # parse_options: {"mode": "cython"}
        // include "shared.pxi"
        // include 'other.pxi'
        let path = self.parse_c_include_path();

        ast::StmtCInclude {
            path: Box::new(path),
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Parses the file name of an `include` statement.
    ///
    /// Cython reads a single string token here, so implicit concatenation such as
    /// `include "a" "b"` is not part of the grammar. We parse the strings Python's way and keep the
    /// first part, which gives a well-formed tree for that misspelling instead of a cascade of
    /// errors.
    fn parse_c_include_path(&mut self) -> CPathLiteral {
        // test_err cython_include_concatenated_path
        // # parse_options: {"mode": "cython"}
        // include "helpers" ".pxi"
        let range = self.current_token_range();

        if !self.at(TokenKind::String) {
            self.add_error(
                ParseErrorType::OtherError("Expected a string literal after `include`".to_string()),
                range,
            );
            return CPathLiteral::String(StringLiteral::invalid(range));
        }

        let invalid = |range| CPathLiteral::String(StringLiteral::invalid(range));
        match self.parse_strings() {
            Expr::StringLiteral(string) => {
                // Cython's `p_include_statement` reads exactly one string literal, so
                // `include "a" ".pxi"` is an error there rather than the name `a.pxi`.
                if let [_, second, .., last] | [_, second @ last] = string.value.as_slice() {
                    self.add_error(
                        ParseErrorType::OtherError(
                            "`include` takes a single string literal; write the file name as one string"
                                .to_string(),
                        ),
                        TextRange::new(second.start(), last.end()),
                    );
                }
                string
                    .value
                    .as_slice()
                    .first()
                    .cloned()
                    .map_or_else(|| invalid(string.range), CPathLiteral::String)
            }
            // Cython reads `include b"helpers.pxi"` exactly like `include "helpers.pxi"`.
            Expr::BytesLiteral(bytes) => {
                if let [_, second, .., last] | [_, second @ last] = bytes.value.as_slice() {
                    self.add_error(
                        ParseErrorType::OtherError(
                            "`include` takes a single string literal; write the file name as one string"
                                .to_string(),
                        ),
                        TextRange::new(second.start(), last.end()),
                    );
                }
                bytes
                    .value
                    .as_slice()
                    .first()
                    .cloned()
                    .map_or_else(|| invalid(bytes.range), CPathLiteral::Bytes)
            }
            // An f-string here is not a file name, but the surrounding statement is still an
            // `include`, so keep the node and flag only the operand.
            other => {
                self.add_error(
                    ParseErrorType::OtherError(
                        "Expected a plain string literal after `include`".to_string(),
                    ),
                    other.range(),
                );
                invalid(other.range())
            }
        }
    }

    /// Returns `true` if the `for` the parser is positioned at opens a Pyrex counted loop rather
    /// than a Python `for ... in ...` loop.
    ///
    /// The two are told apart by what follows the loop target, and the target can be arbitrarily
    /// long, so this speculatively parses it and then restores the parser. Note that the target is
    /// parsed at the precedence of a bitwise-or expression, which is what lets the short spelling
    /// `for 0 <= i < n:` work at all: a comparison binds looser, so the parse stops at `<=`
    /// instead of swallowing the whole condition.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a `for` token.
    pub(in crate::parser) fn at_c_for_from(&mut self) -> bool {
        let checkpoint = self.checkpoint();
        self.bump(TokenKind::For);
        self.parse_c_for_from_bit_expression();

        let is_for_from = self.at(TokenKind::From) || self.at_ts(FOR_FROM_RELATION_SET);

        self.rewind(checkpoint);
        is_for_from
    }

    /// Parses the Pyrex counted loop.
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
    /// The target must be a plain name repeated between two relations pointing the same way.
    /// Invalid headers produce diagnostics but retain a complete recovery tree, like Cython.
    ///
    /// One consequence of the node's shape is worth knowing: the name written between the two
    /// relations is not stored separately. In the long spelling the payload's `target` is the name
    /// written after `for`, matching what Cython uses as the loop variable; in the short spelling,
    /// where there is nothing after `for`, it is the name between the relations.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a `for` token.
    pub(in crate::parser) fn parse_c_for_from_statement(
        &mut self,
        start: TextSize,
    ) -> ast::StmtCForFrom {
        self.bump(TokenKind::For);

        // The long spelling names the loop variable up front and introduces the bounds with
        // `from`; the short one drops both, so the expression just parsed is the lower bound
        // instead of the target.
        let first = self.parse_c_for_from_bit_expression();
        let (target, bound1) = if self.eat(TokenKind::From) {
            (Some(first), self.parse_c_for_from_bit_expression())
        } else {
            (None, first)
        };

        let relation1 = self.parse_c_for_from_relation();
        let middle_name = self.parse_identifier();
        let relation2_range = self.current_token_range();
        let relation2 = self.parse_c_for_from_relation();
        let bound2 = self.parse_c_for_from_bit_expression();

        // test_ok cython_for_from_by
        // # parse_options: {"mode": "cython"}
        // for i from n > i >= 0 by 2:
        //     pass
        let step = self.at_cython_keyword("by").then(|| {
            self.bump(TokenKind::Identifier);
            self.parse_c_for_from_bit_expression()
        });

        let has_from = target.is_some();
        let mut target = target.unwrap_or_else(|| {
            Expr::Name(ast::ExprName {
                id: middle_name.id.clone(),
                ctx: ExprContext::Load,
                range: middle_name.range(),
                node_index: AtomicNodeIndex::NONE,
            })
        });
        self.validate_c_for_from_header(
            &target,
            &middle_name,
            relation1,
            relation2,
            relation2_range,
        );
        helpers::set_expr_ctx(&mut target, ExprContext::Store);

        // test_err cython_for_from_missing_colon
        // # parse_options: {"mode": "cython"}
        // for i from 0 <= i < n
        //     pass
        self.expect(TokenKind::Colon);

        // test_ok cython_for_from
        // # parse_options: {"mode": "cython"}
        // for i from 0 <= i < n:
        //     work(i)
        // else:
        //     done()
        // for 0 <= i < n:
        //     work(i)
        let body = self.parse_body(Clause::For);

        let orelse = if self.eat(TokenKind::Else) {
            self.expect(TokenKind::Colon);
            self.parse_body(Clause::Else)
        } else {
            ast::Suite::new()
        };

        ast::StmtCForFrom {
            payload: Box::new(CForFromPayload {
                target,
                bound1,
                relation1,
                bound2,
                relation2,
                step,
                has_from,
            }),
            body,
            orelse,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    pub(in crate::parser) fn validate_c_for_from_header(
        &mut self,
        target: &Expr,
        middle_name: &Identifier,
        relation1: CmpOp,
        relation2: CmpOp,
        relation2_range: TextRange,
    ) {
        match target {
            Expr::Name(name) if name.id != middle_name.id => self.add_error(
                ParseErrorType::OtherError(
                    "Variable name in for-from range does not match target".to_string(),
                ),
                middle_name.range(),
            ),
            Expr::Name(_) => {}
            _ => self.add_error(
                ParseErrorType::OtherError(
                    "Target of for-from statement must be a variable name".to_string(),
                ),
                target.range(),
            ),
        }

        if matches!(
            (relation1, relation2),
            (CmpOp::Lt | CmpOp::LtE, CmpOp::Gt | CmpOp::GtE)
                | (CmpOp::Gt | CmpOp::GtE, CmpOp::Lt | CmpOp::LtE)
        ) {
            self.add_error(
                ParseErrorType::OtherError(
                    "Relation directions in for-from do not match".to_string(),
                ),
                relation2_range,
            );
        }
    }

    /// Parses one of `<`, `<=`, `>` or `>=`.
    ///
    /// A directionless comparison such as `==` is consumed and reported, which keeps the rest of
    /// the loop header parsing and limits the user to a single diagnostic. Anything that is not a
    /// comparison at all is reported and left in place, and the relation is taken to be `<`.
    pub(in crate::parser) fn parse_c_for_from_relation(&mut self) -> CmpOp {
        match self.current_token_kind() {
            TokenKind::Less => {
                self.bump(TokenKind::Less);
                CmpOp::Lt
            }
            TokenKind::LessEqual => {
                self.bump(TokenKind::LessEqual);
                CmpOp::LtE
            }
            TokenKind::Greater => {
                self.bump(TokenKind::Greater);
                CmpOp::Gt
            }
            TokenKind::GreaterEqual => {
                self.bump(TokenKind::GreaterEqual);
                CmpOp::GtE
            }
            // test_err cython_for_from_invalid_relation
            // # parse_options: {"mode": "cython"}
            // for i from 0 == i == n:
            //     pass
            TokenKind::EqEqual => {
                self.add_for_from_relation_error();
                self.bump(TokenKind::EqEqual);
                CmpOp::Eq
            }
            TokenKind::NotEqual => {
                self.add_for_from_relation_error();
                self.bump(TokenKind::NotEqual);
                CmpOp::NotEq
            }
            _ => {
                self.add_for_from_relation_error();
                CmpOp::Lt
            }
        }
    }

    fn add_for_from_relation_error(&mut self) {
        self.add_error(
            ParseErrorType::OtherError(
                "Expected one of `<`, `<=`, `>` or `>=` in a `for ... from ...` loop".to_string(),
            ),
            self.current_token_range(),
        );
    }

    /// Parses an expression that stops short of any comparison operator.
    ///
    /// Every operand of a counted loop is parsed this way, because the relations that separate
    /// them are themselves comparison operators and must not be absorbed into an operand.
    pub(in crate::parser) fn parse_c_for_from_bit_expression(&mut self) -> Expr {
        self.parse_binary_expression_or_higher(
            OperatorPrecedence::ComparisonsMembershipIdentity,
            ExpressionContext::default(),
        )
        .expr
    }

    /// Returns `true` if the `with` the parser is positioned at opens a `with template[...]:`
    /// block.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a `with` token.
    pub(in crate::parser) fn at_c_with_template(&mut self) -> bool {
        let checkpoint = self.checkpoint();
        self.bump(TokenKind::With);

        let is_template = self.at_cython_keyword("template");

        self.rewind(checkpoint);
        is_template
    }

    /// Parses `with template[...]:`.
    ///
    /// ```cython
    /// with template[T]:
    ///     void swap(T& a, T& b)
    /// ```
    ///
    /// Cython parses exactly one C function or variable declaration under the wrapper, written
    /// without `cdef`, and throws the wrapper away. It never gives the names in brackets any
    /// meaning, so they are not types inside the block. We keep the wrapper so that the source is
    /// recoverable from the tree. A body that does not have the accepted shape is reported and
    /// parsed as an ordinary block, so that a `cdef` declaration or an unexpected second statement
    /// is still placed in the tree rather than lost.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a `with` token.
    pub(in crate::parser) fn parse_c_with_template_statement(
        &mut self,
        start: TextSize,
    ) -> ast::StmtCWithTemplate {
        self.bump(TokenKind::With);
        self.bump(TokenKind::Identifier);

        let mut templates: ThinVec<Identifier> = ThinVec::new();

        // test_err cython_with_template_missing_bracket
        // # parse_options: {"mode": "cython"}
        // with template:
        //     void swap(int&, int&)
        if self.expect(TokenKind::Lsqb) {
            // test_ok cython_with_template
            // # parse_options: {"mode": "cython"}
            // with template[T]:
            //     void swap(T& a, T& b)
            // with template[T, U]:
            //     int convert(int value):
            //         return value
            // with template[T]:
            //     T value

            // test_err cython_with_template_body
            // # parse_options: {"mode": "cython"}
            // with template[T]:
            //     cdef void swap(T&, T&)
            // with template[T]:
            //     void first(T)
            //     void second(T)
            self.parse_comma_separated_list(RecoveryContextKind::TypeParams, |parser| {
                let name = parser.parse_identifier();
                if name.is_empty() {
                    // test_err cython_with_template_invalid_parameter
                    // # parse_options: {"mode": "cython"}
                    // with template[*]:
                    //     void swap(int& a, int& b)

                    // `parse_identifier` reports a missing name without consuming anything, such
                    // as the `*` of `[*]`, so step over it to keep the list making progress.
                    parser.bump_any();
                }
                templates.push(name);
            });
            self.expect(TokenKind::Rsqb);
        }

        templates.shrink_to_fit();

        // test_err cython_with_template_cdef_body
        // # parse_options: {"mode": "cython"}
        // with template[T]:
        //     cdef void swap(T& a, T& b)

        // test_err cython_with_template_multiple_statements
        // # parse_options: {"mode": "cython"}
        // with template[T]:
        //     void first(T a)
        //     void second(T a)

        // test_ok with_template_python_mode
        // with template[T]:
        //     pass
        self.expect(TokenKind::Colon);
        let declaration_start = self.node_start();
        let body = self.parse_c_with_template_body().unwrap_or_else(|| {
            let body = self.parse_body(Clause::With);
            let range = match (body.first(), body.last()) {
                (Some(first), Some(last)) => first.range().cover(last.range()),
                _ => TextRange::empty(declaration_start),
            };
            self.add_error(
                ParseErrorType::OtherError(
                    "Expected a C function or variable declaration in a `with template` block"
                        .to_string(),
                ),
                range,
            );
            body
        });

        ast::StmtCWithTemplate {
            templates,
            body,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }

    /// Parses the body that Cython's `p_with_template` expects: a newline, then exactly one C
    /// function or variable declaration written without `cdef`, as in
    ///
    /// ```cython
    /// with template[T]:
    ///     void swap(T&, T&)
    /// ```
    ///
    /// A `cdef` keyword or a second declaration is reported but kept in the tree. Returns `None`,
    /// with the parser rewound, when the body is not made of C declarations at all, so that it is
    /// parsed and reported as an ordinary block.
    fn parse_c_with_template_body(&mut self) -> Option<ThinVec<Stmt>> {
        let checkpoint = self.checkpoint();
        if !self.eat(TokenKind::Newline) || !self.eat(TokenKind::Indent) {
            self.rewind(checkpoint);
            return None;
        }

        let mut body = ThinVec::new();
        let mut progress = ParserProgress::default();
        while !self.at(TokenKind::Dedent) && !self.at(TokenKind::EndOfFile) {
            progress.assert_progressing(self);
            if !body.is_empty() {
                self.add_error(
                    ParseErrorType::OtherError(
                        "A `with template` block takes exactly one declaration".to_string(),
                    ),
                    self.current_token_range(),
                );
            }
            if ["cdef", "cpdef", "ctypedef"]
                .iter()
                .any(|keyword| self.at_cython_keyword(keyword))
            {
                self.add_error(
                    ParseErrorType::OtherError(
                        "A declaration in a `with template` block is written without `cdef`"
                            .to_string(),
                    ),
                    self.current_token_range(),
                );
            }
            let Some(member) = self
                .parse_c_block_member(CBlockKind::Extern)
                .filter(|member| matches!(member, Stmt::CDecl(_) | Stmt::CFunctionDef(_)))
            else {
                self.rewind(checkpoint);
                return None;
            };
            body.push(member);
        }
        self.eat(TokenKind::Dedent);

        if body.is_empty() {
            self.rewind(checkpoint);
            return None;
        }

        body.shrink_to_fit();
        Some(body)
    }

    /// Returns `true` if the parser is positioned at the `gil` or `nogil` context manager.
    ///
    /// This is only ever asked in `with`-item position. Elsewhere both words are ordinary names,
    /// and `nogil` in particular is also a modifier on a `cdef` function signature, which is a
    /// different production parsed elsewhere.
    pub(in crate::parser) fn at_c_gil_keyword(&self) -> bool {
        self.at_cython_keyword("gil") || self.at_cython_keyword("nogil")
    }

    /// Parses the `gil` or `nogil` context manager, including its optional condition.
    ///
    /// ```cython
    /// with nogil:
    ///     compute()
    /// with gil:
    ///     callback()
    /// with nogil(release_gil):
    ///     compute()
    /// ```
    ///
    /// The parenthesised form looks like a call but is not one: the condition decides at run time
    /// whether the GIL is actually released, and `nogil` is not a value that could be called.
    ///
    /// # Panics
    ///
    /// If the parser isn't positioned at a `gil` or `nogil` identifier.
    pub(in crate::parser) fn parse_c_gil_expression(&mut self) -> ast::ExprCGil {
        let start = self.node_start();

        let state = if self.at_cython_keyword("nogil") {
            CGilState::NoGil
        } else {
            CGilState::Gil
        };
        self.bump(TokenKind::Identifier);

        // test_ok cython_with_gil
        // # parse_options: {"mode": "cython"}
        // with nogil:
        //     compute()
        // with gil:
        //     callback()
        // with nogil(release):
        //     compute()
        // with nogil, gil:
        //     pass
        let condition = self.eat(TokenKind::Lpar).then(|| {
            let condition = self.parse_conditional_expression_or_higher().expr;
            self.expect(TokenKind::Rpar);
            Box::new(condition)
        });

        ast::ExprCGil {
            state,
            condition,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
        }
    }
}

/// Which branch of a compile-time conditional is being parsed.
#[derive(Clone, Copy, Debug)]
enum CompileTimeBranch {
    Elif,
    Else,
}

#[derive(Clone, Copy, Debug)]
enum CCompileTimeBody {
    Block(CBlockKind),
    DefBlock,
}

impl CompileTimeBranch {
    /// The clause used when reporting a missing indented block.
    const fn as_clause(self) -> Clause {
        match self {
            CompileTimeBranch::Elif => Clause::ElIf,
            CompileTimeBranch::Else => Clause::Else,
        }
    }
}
