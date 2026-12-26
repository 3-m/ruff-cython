//! Generate Python source code from an abstract syntax tree (AST).

use std::fmt::Write;
use std::ops::Deref;

use ruff_python_ast::str::Quote;
use ruff_python_ast::{
    self as ast, Alias, AnyStringFlags, ArgOrKeyword, BoolOp, BytesLiteralFlags, CDeclarator,
    CDefKind, CEnumItem, CEnumScope, CExceptionKind, CExceptionSpec, CGilState, CLongness,
    CNoneCheck, CParameter, CParameterType, CPlusHandler, CPxdDefault, CSignedness, CSizeofOperand,
    CStructKind, CType, CTypeArgument, CVisibility, CmpOp, Comprehension, ConversionFlag,
    DebugText, ExceptHandler, Expr, Identifier, MatchCase, Operator, Parameter, Parameters,
    Pattern, PatternOrKeyword, Singleton, Stmt, StringFlags, Suite, TypeParam, TypeParamKind,
    TypeParams, WithItem,
};
use ruff_python_literal::escape::{AsciiEscape, Escape, UnicodeEscape};
use ruff_source_file::LineEnding;
use ruff_text_size::Ranged;

use super::stylist::{Indentation, Stylist};

mod precedence {
    pub(crate) const MIN: u8 = 0;
    pub(crate) const NAMED_EXPR: u8 = 1;
    pub(crate) const ASSIGN: u8 = 3;
    pub(crate) const ANN_ASSIGN: u8 = 5;
    pub(crate) const AUG_ASSIGN: u8 = 5;
    pub(crate) const EXPR: u8 = 5;
    pub(crate) const YIELD: u8 = 7;
    pub(crate) const YIELD_FROM: u8 = 7;
    pub(crate) const IF: u8 = 9;
    pub(crate) const FOR: u8 = 9;
    pub(crate) const WHILE: u8 = 9;
    pub(crate) const RETURN: u8 = 11;
    pub(crate) const SLICE: u8 = 13;
    pub(crate) const SUBSCRIPT: u8 = 13;
    pub(crate) const COMPREHENSION_TARGET: u8 = 19;
    pub(crate) const TUPLE: u8 = 19;
    pub(crate) const FORMATTED_VALUE: u8 = 19;
    pub(crate) const COMMA: u8 = 21;
    pub(crate) const ASSERT: u8 = 23;
    pub(crate) const COMPREHENSION_ELEMENT: u8 = 27;
    pub(crate) const LAMBDA: u8 = 27;
    pub(crate) const IF_EXP: u8 = 27;
    pub(crate) const COMPREHENSION: u8 = 29;
    pub(crate) const OR: u8 = 31;
    pub(crate) const AND: u8 = 33;
    pub(crate) const NOT: u8 = 35;
    pub(crate) const CMP: u8 = 37;
    pub(crate) const BIT_OR: u8 = 39;
    pub(crate) const BIT_XOR: u8 = 41;
    pub(crate) const BIT_AND: u8 = 43;
    pub(crate) const LSHIFT: u8 = 45;
    pub(crate) const RSHIFT: u8 = 45;
    pub(crate) const ADD: u8 = 47;
    pub(crate) const SUB: u8 = 47;
    pub(crate) const MULT: u8 = 49;
    pub(crate) const DIV: u8 = 49;
    pub(crate) const MOD: u8 = 49;
    pub(crate) const FLOORDIV: u8 = 49;
    pub(crate) const MAT_MULT: u8 = 49;
    pub(crate) const INVERT: u8 = 53;
    pub(crate) const UADD: u8 = 53;
    pub(crate) const USUB: u8 = 53;
    /// Cython's `&x`, `sizeof(T)` and C++'s `new T()`, which bind like a unary operator.
    pub(crate) const C_UNARY: u8 = 53;
    /// A Cython cast, `<int>x`, which binds tighter than any binary operator but looser than a
    /// unary one: `<int>a + b` casts only `a`, while `<int>-a` casts the negated value.
    pub(crate) const C_CAST: u8 = 51;
    pub(crate) const POW: u8 = 55;
    pub(crate) const AWAIT: u8 = 57;
    pub(crate) const MAX: u8 = 63;
}

#[derive(Default)]
pub enum Mode {
    /// Ruff's default unparsing behaviour.
    #[default]
    Default,
    /// Emits same output as [`ast.unparse`](https://docs.python.org/3/library/ast.html#ast.unparse).
    AstUnparse,
}

impl Mode {
    /// Quote style to use.
    ///
    /// - [`Default`](`Mode::Default`): Output of `[AnyStringFlags.quote_style`].
    /// - [`AstUnparse`](`Mode::AstUnparse`): Always return [`Quote::Single`].
    #[must_use]
    fn quote_style(&self, flags: impl StringFlags) -> Quote {
        match self {
            Self::Default => flags.quote_style(),
            Self::AstUnparse => Quote::Single,
        }
    }
}

pub struct Generator<'a> {
    /// The indentation style to use.
    indent: &'a Indentation,
    /// The line ending to use.
    line_ending: LineEnding,
    /// Unparsed code style. See [`Mode`] for more info.
    mode: Mode,
    buffer: String,
    indent_depth: usize,
    /// Nested C++ class declarations cannot repeat the `cdef` keyword.
    in_cpp_class: bool,
    num_newlines: usize,
    initial: bool,
}

impl<'a> From<&'a Stylist<'a>> for Generator<'a> {
    fn from(stylist: &'a Stylist<'a>) -> Self {
        Self {
            indent: stylist.indentation(),
            line_ending: stylist.line_ending(),
            mode: Mode::default(),
            buffer: String::new(),
            indent_depth: 0,
            in_cpp_class: false,
            num_newlines: 0,
            initial: true,
        }
    }
}

impl<'a> Generator<'a> {
    pub const fn new(indent: &'a Indentation, line_ending: LineEnding) -> Self {
        Self {
            // Style preferences.
            indent,
            line_ending,
            mode: Mode::Default,
            // Internal state.
            buffer: String::new(),
            indent_depth: 0,
            in_cpp_class: false,
            num_newlines: 0,
            initial: true,
        }
    }

    /// Sets the mode for code unparsing.
    #[must_use]
    pub fn with_mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }

    /// Generate source code from a [`Stmt`].
    pub fn stmt(mut self, stmt: &Stmt) -> String {
        self.unparse_stmt(stmt);
        self.generate()
    }

    /// Generate source code from an [`Expr`].
    pub fn expr(mut self, expr: &Expr) -> String {
        self.unparse_expr(expr, 0);
        self.generate()
    }

    fn newline(&mut self) {
        if !self.initial {
            self.num_newlines = std::cmp::max(self.num_newlines, 1);
        }
    }

    fn newlines(&mut self, extra: usize) {
        if !self.initial {
            self.num_newlines = std::cmp::max(self.num_newlines, 1 + extra);
        }
    }

    fn body(&mut self, stmts: &[Stmt]) {
        self.indent_depth = self.indent_depth.saturating_add(1);
        for stmt in stmts {
            self.unparse_stmt(stmt);
        }
        self.indent_depth = self.indent_depth.saturating_sub(1);
    }

    /// Emit an indented block, substituting `pass` when there is nothing to emit.
    ///
    /// Several Cython headers keep their body outside `body`, or legitimately have no body at all:
    /// `cdef extern from "x.h": pass` parses to an empty block. Re-emitting the header alone would
    /// produce a file that no longer parses.
    fn body_or_pass(&mut self, stmts: &[Stmt]) {
        if stmts.is_empty() {
            self.indent_depth = self.indent_depth.saturating_add(1);
            self.start_line();
            self.p("pass");
            self.indent_depth = self.indent_depth.saturating_sub(1);
        } else {
            self.body(stmts);
        }
    }

    /// Begin a fresh line at the current indentation.
    ///
    /// Cython blocks contain lines that are not statements, such as enum constants and the member
    /// types of a fused type, so they cannot go through [`Generator::unparse_stmt`].
    fn start_line(&mut self) {
        self.newline();
        self.p(&self.indent.deref().repeat(self.indent_depth));
        self.initial = false;
    }

    fn p(&mut self, s: &str) {
        if self.num_newlines > 0 {
            for _ in 0..self.num_newlines {
                self.buffer += &self.line_ending;
            }
            self.num_newlines = 0;
        }
        self.buffer += s;
    }

    fn p_id(&mut self, s: &Identifier) {
        self.p(s.as_str());
    }

    fn p_bytes_repr(&mut self, s: &[u8], flags: BytesLiteralFlags) {
        // raw bytes are interpreted without escapes and should all be ascii (it's a python syntax
        // error otherwise), but if this assumption is violated, a `Utf8Error` will be returned from
        // `p_raw_bytes`, and we should fall back on the normal escaping behavior instead of
        // panicking
        if flags.prefix().is_raw() {
            if let Ok(s) = std::str::from_utf8(s) {
                write!(self.buffer, "{}", flags.display_contents(s))
                    .expect("Writing to a String buffer should never fail");
                return;
            }
        }
        let quote_style = self.mode.quote_style(flags);
        let escape = AsciiEscape::with_preferred_quote(s, quote_style);
        if let Some(len) = escape.layout().len {
            self.buffer.reserve(len);
        }
        escape
            .bytes_repr(flags.triple_quotes())
            .write(&mut self.buffer)
            .expect("Writing to a String buffer should never fail");
    }

    fn p_str_repr(&mut self, s: &str, flags: impl Into<AnyStringFlags>) {
        let flags = flags.into();
        if flags.prefix().is_raw() {
            write!(self.buffer, "{}", flags.display_contents(s))
                .expect("Writing to a String buffer should never fail");
            return;
        }
        self.p(flags.prefix().as_str());

        let quote_style = self.mode.quote_style(flags);
        let escape = UnicodeEscape::with_preferred_quote(s, quote_style);
        if let Some(len) = escape.layout().len {
            self.buffer.reserve(len);
        }
        escape
            .str_repr(flags.triple_quotes())
            .write(&mut self.buffer)
            .expect("Writing to a String buffer should never fail");
    }

    fn p_if(&mut self, cond: bool, s: &str) {
        if cond {
            self.p(s);
        }
    }

    fn p_delim(&mut self, first: &mut bool, s: &str) {
        self.p_if(!std::mem::take(first), s);
    }

    pub(crate) fn generate(self) -> String {
        self.buffer
    }

    pub fn unparse_suite(&mut self, suite: &Suite) {
        for stmt in suite {
            self.unparse_stmt(stmt);
        }
    }

    fn unparse_stmt(&mut self, ast: &Stmt) {
        macro_rules! statement {
            ($body:block) => {{
                self.newline();
                self.p(&self.indent.deref().repeat(self.indent_depth));
                $body
                self.initial = false;
            }};
        }

        match ast {
            Stmt::FunctionDef(ast::StmtFunctionDef {
                is_async,
                name,
                parameters,
                body,
                returns,
                decorator_list,
                type_params,
                ..
            }) => {
                self.newlines(if self.indent_depth == 0 { 2 } else { 1 });
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    if *is_async {
                        self.p("async ");
                    }
                    self.p("def ");
                    self.p_id(name);
                    if let Some(type_params) = type_params {
                        self.unparse_type_params(type_params);
                    }
                    self.p("(");
                    self.unparse_parameters(parameters);
                    self.p(")");
                    if let Some(returns) = returns {
                        self.p(" -> ");
                        self.unparse_expr(returns, precedence::MAX);
                    }
                    self.p(":");
                });
                self.body(body);
                if self.indent_depth == 0 {
                    self.newlines(2);
                }
            }
            Stmt::ClassDef(ast::StmtClassDef {
                name,
                arguments,
                body,
                decorator_list,
                type_params,
                range: _,
                node_index: _,
            }) => {
                self.newlines(if self.indent_depth == 0 { 2 } else { 1 });
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.p("class ");
                    self.p_id(name);
                    if let Some(type_params) = type_params {
                        self.unparse_type_params(type_params);
                    }
                    if let Some(arguments) = arguments {
                        self.p("(");
                        let mut first = true;
                        for arg_or_keyword in arguments.iter_source_order() {
                            match arg_or_keyword {
                                ArgOrKeyword::Arg(arg) => {
                                    self.p_delim(&mut first, ", ");
                                    self.unparse_expr(arg, precedence::MAX);
                                }
                                ArgOrKeyword::Keyword(keyword) => {
                                    self.p_delim(&mut first, ", ");
                                    if let Some(arg) = &keyword.arg {
                                        self.p_id(arg);
                                        self.p("=");
                                    } else {
                                        self.p("**");
                                    }
                                    self.unparse_expr(&keyword.value, precedence::MAX);
                                }
                            }
                        }
                        self.p(")");
                    }
                    self.p(":");
                });
                self.body(body);
                if self.indent_depth == 0 {
                    self.newlines(2);
                }
            }
            Stmt::Return(ast::StmtReturn {
                value,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    if let Some(expr) = value {
                        self.p("return ");
                        self.unparse_expr(expr, precedence::RETURN);
                    } else {
                        self.p("return");
                    }
                });
            }
            Stmt::Delete(ast::StmtDelete {
                targets,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("del ");
                    let mut first = true;
                    for expr in targets {
                        self.p_delim(&mut first, ", ");
                        self.unparse_expr(expr, precedence::COMMA);
                    }
                });
            }
            Stmt::Assign(ast::StmtAssign { targets, value, .. }) => {
                statement!({
                    for target in targets {
                        self.unparse_expr(target, precedence::ASSIGN);
                        self.p(" = ");
                    }
                    self.unparse_expr(value, precedence::ASSIGN);
                });
            }
            Stmt::AugAssign(ast::StmtAugAssign {
                target,
                op,
                value,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.unparse_expr(target, precedence::AUG_ASSIGN);
                    self.p(" ");
                    self.p(match op {
                        Operator::Add => "+",
                        Operator::Sub => "-",
                        Operator::Mult => "*",
                        Operator::MatMult => "@",
                        Operator::Div => "/",
                        Operator::Mod => "%",
                        Operator::Pow => "**",
                        Operator::LShift => "<<",
                        Operator::RShift => ">>",
                        Operator::BitOr => "|",
                        Operator::BitXor => "^",
                        Operator::BitAnd => "&",
                        Operator::FloorDiv => "//",
                    });
                    self.p("= ");
                    self.unparse_expr(value, precedence::AUG_ASSIGN);
                });
            }
            Stmt::AnnAssign(ast::StmtAnnAssign {
                target,
                annotation,
                value,
                simple,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    let need_parens = matches!(target.as_ref(), Expr::Name(_)) && !simple;
                    self.p_if(need_parens, "(");
                    self.unparse_expr(target, precedence::ANN_ASSIGN);
                    self.p_if(need_parens, ")");
                    self.p(": ");
                    self.unparse_expr(annotation, precedence::COMMA);
                    if let Some(value) = value {
                        self.p(" = ");
                        self.unparse_expr(value, precedence::COMMA);
                    }
                });
            }
            Stmt::For(ast::StmtFor {
                is_async,
                target,
                iter,
                body,
                orelse,
                ..
            }) => {
                statement!({
                    if *is_async {
                        self.p("async ");
                    }
                    self.p("for ");
                    self.unparse_expr(target, precedence::FOR);
                    self.p(" in ");
                    self.unparse_expr(iter, precedence::MAX);
                    self.p(":");
                });
                self.body(body);
                if !orelse.is_empty() {
                    statement!({
                        self.p("else:");
                    });
                    self.body(orelse);
                }
            }
            Stmt::While(ast::StmtWhile {
                test,
                body,
                orelse,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("while ");
                    self.unparse_expr(test, precedence::WHILE);
                    self.p(":");
                });
                self.body(body);
                if !orelse.is_empty() {
                    statement!({
                        self.p("else:");
                    });
                    self.body(orelse);
                }
            }
            Stmt::If(ast::StmtIf {
                test,
                body,
                elif_else_clauses,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("if ");
                    self.unparse_expr(test, precedence::IF);
                    self.p(":");
                });
                self.body(body);

                for clause in elif_else_clauses {
                    if let Some(test) = &clause.test {
                        statement!({
                            self.p("elif ");
                            self.unparse_expr(test, precedence::IF);
                            self.p(":");
                        });
                    } else {
                        statement!({
                            self.p("else:");
                        });
                    }
                    self.body(&clause.body);
                }
            }
            Stmt::With(ast::StmtWith {
                is_async,
                items,
                body,
                ..
            }) => {
                statement!({
                    if *is_async {
                        self.p("async ");
                    }
                    self.p("with ");
                    let mut first = true;
                    for item in items {
                        self.p_delim(&mut first, ", ");
                        self.unparse_with_item(item);
                    }
                    self.p(":");
                });
                self.body(body);
            }
            Stmt::Match(ast::StmtMatch {
                subject,
                cases,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("match ");
                    self.unparse_expr(subject, precedence::MAX);
                    self.p(":");
                });
                for case in cases {
                    self.indent_depth = self.indent_depth.saturating_add(1);
                    statement!({
                        self.unparse_match_case(case);
                    });
                    self.indent_depth = self.indent_depth.saturating_sub(1);
                }
            }
            Stmt::TypeAlias(ast::StmtTypeAlias {
                name,
                range: _,
                node_index: _,
                type_params,
                value,
            }) => {
                statement!({
                    self.p("type ");
                    self.unparse_expr(name, precedence::MAX);
                    if let Some(type_params) = type_params {
                        self.unparse_type_params(type_params);
                    }
                    self.p(" = ");
                    self.unparse_expr(value, precedence::ASSIGN);
                });
            }
            Stmt::Raise(ast::StmtRaise {
                exc,
                cause,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("raise");
                    if let Some(exc) = exc {
                        self.p(" ");
                        self.unparse_expr(exc, precedence::MAX);
                    }
                    if let Some(cause) = cause {
                        self.p(" from ");
                        self.unparse_expr(cause, precedence::MAX);
                    }
                });
            }
            Stmt::Try(ast::StmtTry {
                body,
                handlers,
                orelse,
                finalbody,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("try:");
                });
                self.body(body);

                for handler in handlers {
                    statement!({
                        self.unparse_except_handler(handler);
                    });
                }

                if !orelse.is_empty() {
                    statement!({
                        self.p("else:");
                    });
                    self.body(orelse);
                }
                if !finalbody.is_empty() {
                    statement!({
                        self.p("finally:");
                    });
                    self.body(finalbody);
                }
            }
            Stmt::Assert(ast::StmtAssert {
                test,
                msg,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("assert ");
                    self.unparse_expr(test, precedence::ASSERT);
                    if let Some(msg) = msg {
                        self.p(", ");
                        self.unparse_expr(msg, precedence::ASSERT);
                    }
                });
            }
            Stmt::Import(ast::StmtImport {
                names,
                is_lazy,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    if *is_lazy {
                        self.p("lazy ");
                    }
                    self.p("import ");
                    let mut first = true;
                    for alias in names {
                        self.p_delim(&mut first, ", ");
                        self.unparse_alias(alias);
                    }
                });
            }
            Stmt::ImportFrom(ast::StmtImportFrom {
                module,
                names,
                level,
                is_lazy,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    if *is_lazy {
                        self.p("lazy ");
                    }
                    self.p("from ");
                    if *level > 0 {
                        for _ in 0..*level {
                            self.p(".");
                        }
                    }
                    if let Some(module) = module {
                        self.p_id(module);
                    }
                    self.p(" import ");
                    let mut first = true;
                    for alias in names {
                        self.p_delim(&mut first, ", ");
                        self.unparse_alias(alias);
                    }
                });
            }
            Stmt::CImport(ast::StmtCImport { names, .. }) => {
                statement!({
                    self.p("cimport ");
                    let mut first = true;
                    for alias in names {
                        self.p_delim(&mut first, ", ");
                        self.unparse_alias(alias);
                    }
                });
            }
            Stmt::CImportFrom(ast::StmtCImportFrom {
                module,
                names,
                level,
                ..
            }) => {
                statement!({
                    self.p("from ");
                    for _ in 0..*level {
                        self.p(".");
                    }
                    if let Some(module) = module {
                        self.p_id(module);
                    }
                    self.p(" cimport ");
                    let mut first = true;
                    for alias in names {
                        self.p_delim(&mut first, ", ");
                        self.unparse_alias(alias);
                    }
                });
            }
            Stmt::COpaque(ast::StmtCOpaque { value, .. }) => {
                statement!({
                    self.p(value);
                });
            }
            Stmt::CDecl(ast::StmtCDecl { payload, .. }) => {
                let ast::CDeclPayload {
                    base_type,
                    declarators,
                    decorator_list,
                    kind,
                    visibility,
                    api,
                    inline_count,
                } = &**payload;
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.unparse_c_def_prefix(*kind, *visibility, *api, *inline_count);
                    if let Some(base_type) = base_type {
                        self.unparse_c_type_and_declarators(base_type, declarators);
                    } else {
                        let mut first = true;
                        for declarator in declarators {
                            self.p_delim(&mut first, ", ");
                            self.unparse_c_declarator(declarator);
                        }
                    }
                });
            }
            Stmt::CFunctionDef(ast::StmtCFunctionDef { payload, body, .. }) => {
                let ast::CFunctionDefPayload {
                    return_type,
                    declarator,
                    decorator_list,
                    kind,
                    visibility,
                    api,
                    inline_count,
                } = &**payload;
                self.newlines(usize::from(self.indent_depth == 0));
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.unparse_c_def_prefix(*kind, *visibility, *api, *inline_count);
                    if let Some(return_type) = return_type {
                        self.unparse_c_type_and_declarator(return_type, declarator);
                    } else {
                        self.unparse_c_declarator(declarator);
                    }
                    self.p(":");
                });
                self.body_or_pass(body);
            }
            Stmt::CDefBlock(ast::StmtCDefBlock {
                decorator_list,
                visibility,
                api,
                nogil,
                body,
                range: _,
                node_index: _,
            }) => {
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.p("cdef");
                    let vis_str = visibility.as_str();
                    if !vis_str.is_empty() {
                        self.p(" ");
                        self.p(vis_str);
                    }
                    self.p_if(*api, " api");
                    self.p_if(*nogil, " nogil");
                    self.p(":");
                });
                self.body_or_pass(body);
            }
            Stmt::CExtern(ast::StmtCExtern { payload, body, .. }) => {
                let ast::CExternPayload {
                    include_file,
                    namespace,
                    verbatim,
                    nogil,
                    is_legacy_import,
                } = &**payload;
                statement!({
                    self.p(if *is_legacy_import {
                        "cdef import from "
                    } else {
                        "cdef extern from "
                    });
                    match include_file {
                        Some(include_file) => self.unparse_c_path_literal(include_file),
                        // `cdef extern from *:` declares things that have no header at all.
                        None => self.p("*"),
                    }
                    if let Some(namespace) = namespace {
                        self.p(" namespace ");
                        self.unparse_string_literal(namespace);
                    }
                    self.p_if(*nogil, " nogil");
                    self.p(":");
                });
                // A leading string in an `extern` block is C source that Cython copies into the
                // generated file, not a docstring, so the parser keeps it on the payload instead
                // of in the body. It has to go back as the body's first line.
                self.indent_depth = self.indent_depth.saturating_add(1);
                if let Some(verbatim) = verbatim {
                    self.start_line();
                    self.unparse_string_literal_value(&verbatim.value);
                }
                if verbatim.is_none() && body.is_empty() {
                    self.start_line();
                    self.p("pass");
                }
                for stmt in body {
                    self.unparse_stmt(stmt);
                }
                self.indent_depth = self.indent_depth.saturating_sub(1);
            }
            Stmt::CTypedef(ast::StmtCTypedef {
                decorator_list,
                base_type,
                declarators,
                visibility,
                api,
                range: _,
                node_index: _,
            }) => {
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.p("ctypedef ");
                    self.unparse_c_visibility(*visibility);
                    self.p_if(*api, "api ");
                    self.unparse_c_type_and_declarators(base_type, declarators);
                });
            }
            Stmt::CStruct(ast::StmtCStruct { payload, body, .. }) => {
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
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.p(if *is_ctypedef { "ctypedef " } else { "cdef " });
                    self.unparse_c_visibility(*visibility);
                    self.p_if(*api, "api ");
                    self.p_if(*packed, "packed ");
                    self.p(match kind {
                        CStructKind::Struct => "struct ",
                        CStructKind::Union => "union ",
                    });
                    self.p_id(name);
                    if let Some(cname) = cname {
                        self.p(" ");
                        self.unparse_string_literal(cname);
                    }
                    // A forward declaration such as `ctypedef struct Opaque` has no `:` at all,
                    // which is not the same as an empty body.
                    self.p_if(*has_body, ":");
                });
                if *has_body {
                    self.body_or_pass(body);
                }
            }
            Stmt::CEnum(ast::StmtCEnum { payload, .. }) => {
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
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.p(if *is_ctypedef {
                        "ctypedef "
                    } else if *create_wrapper {
                        "cpdef "
                    } else {
                        "cdef "
                    });
                    self.unparse_c_visibility(*visibility);
                    self.p_if(*api, "api ");
                    self.p("enum");
                    match scoped_kind {
                        CEnumScope::Unscoped => {}
                        CEnumScope::Class => self.p(" class"),
                        CEnumScope::Struct => self.p(" struct"),
                    }
                    if let Some(name) = name {
                        self.p(" ");
                        self.p_id(name);
                    }
                    if let Some(cname) = cname {
                        self.p(" ");
                        self.unparse_string_literal(cname);
                    }
                    if let Some(underlying_type) = underlying_type {
                        self.p("(");
                        self.unparse_c_type(underlying_type);
                        self.p(")");
                    }
                    self.p(":");
                    if *single_line {
                        self.p(" ");
                        // `cdef enum: pass` introduces no constants, and its body is the one word
                        // the parser discards, so there is nothing left to write but `pass`.
                        if items.is_empty() {
                            self.p("pass");
                        }
                        let mut first = true;
                        for item in items {
                            self.p_delim(&mut first, ", ");
                            self.unparse_c_enum_item(item);
                        }
                    }
                });
                if !*single_line {
                    self.indent_depth = self.indent_depth.saturating_add(1);
                    if let Some(doc) = doc {
                        self.start_line();
                        self.unparse_string_literal_value(&doc.value);
                    }
                    for item in items {
                        self.start_line();
                        self.unparse_c_enum_item(item);
                    }
                    if items.is_empty() && doc.is_none() {
                        self.start_line();
                        self.p("pass");
                    }
                    self.indent_depth = self.indent_depth.saturating_sub(1);
                }
            }
            Stmt::CFused(ast::StmtCFused {
                name,
                types,
                is_ctypedef,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p(if *is_ctypedef { "ctypedef " } else { "cdef " });
                    self.p("fused ");
                    self.p_id(name);
                    self.p(":");
                });
                self.indent_depth = self.indent_depth.saturating_add(1);
                if types.is_empty() {
                    self.start_line();
                    self.p("pass");
                }
                for type_id in types {
                    self.start_line();
                    self.unparse_c_type_id(type_id);
                }
                self.indent_depth = self.indent_depth.saturating_sub(1);
            }
            Stmt::CppClass(ast::StmtCppClass { payload, body, .. }) => {
                let ast::CppClassPayload {
                    decorator_list,
                    name,
                    cname,
                    templates,
                    bases,
                    nogil,
                    has_body,
                } = &**payload;
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.p_if(!self.in_cpp_class, "cdef ");
                    self.p("cppclass ");
                    self.p_id(name);
                    if let Some(cname) = cname {
                        self.p(" ");
                        self.unparse_string_literal(cname);
                    }
                    // An empty bracket is a different thing from no bracket at all.
                    if let Some(templates) = templates {
                        self.p("[");
                        let mut first = true;
                        for template in templates {
                            self.p_delim(&mut first, ", ");
                            self.p_id(&template.name);
                            self.p_if(!template.required, "=*");
                        }
                        self.p("]");
                    }
                    if !bases.is_empty() {
                        self.p("(");
                        let mut first = true;
                        for base in bases {
                            self.p_delim(&mut first, ", ");
                            self.unparse_c_type_id(base);
                        }
                        self.p(")");
                    }
                    self.p_if(*nogil, " nogil");
                    self.p_if(*has_body, ":");
                });
                if *has_body {
                    let was_in_cpp_class = std::mem::replace(&mut self.in_cpp_class, true);
                    self.body_or_pass(body);
                    self.in_cpp_class = was_in_cpp_class;
                }
            }
            Stmt::CClassDef(ast::StmtCClassDef { payload, body, .. }) => {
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
                self.newlines(usize::from(self.indent_depth == 0));
                for decorator in decorator_list {
                    statement!({
                        self.p("@");
                        self.unparse_expr(&decorator.expression, precedence::MAX);
                    });
                }
                statement!({
                    self.p(if *is_ctypedef { "ctypedef " } else { "cdef " });
                    self.unparse_c_visibility(*visibility);
                    self.p_if(*api, "api ");
                    self.p("class ");
                    for segment in module_path {
                        self.p_id(segment);
                        self.p(".");
                    }
                    self.p_id(name);
                    // The `as` alias binds to the dotted name, so it comes before the base list
                    // and the option bracket rather than after them.
                    if let Some(as_name) = as_name {
                        self.p(" as ");
                        self.p_id(as_name);
                    }
                    if !bases.is_empty() {
                        self.p("(");
                        let mut first = true;
                        for base in bases {
                            self.p_delim(&mut first, ", ");
                            self.unparse_c_type_id(base);
                        }
                        self.p(")");
                    }
                    if let Some(options) = options {
                        self.p(" ");
                        self.unparse_c_class_options(options);
                    }
                    self.p_if(*has_body, ":");
                });
                if *has_body {
                    self.body_or_pass(body);
                }
            }
            Stmt::CProperty(ast::StmtCProperty {
                name,
                body,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("property ");
                    self.p_id(name);
                    self.p(":");
                });
                self.body_or_pass(body);
            }
            Stmt::CInclude(ast::StmtCInclude {
                path,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("include ");
                    self.unparse_c_path_literal(path);
                });
            }
            Stmt::CompileTimeDef(ast::StmtCompileTimeDef {
                name,
                value,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("DEF ");
                    self.p_id(name);
                    self.p(" = ");
                    self.unparse_expr(value, precedence::ASSIGN);
                });
            }
            Stmt::CompileTimeIf(ast::StmtCompileTimeIf {
                test,
                body,
                elif_else_clauses,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("IF ");
                    self.unparse_expr(test, precedence::IF);
                    self.p(":");
                });
                self.body_or_pass(body);
                for clause in elif_else_clauses {
                    statement!({
                        match &clause.test {
                            Some(test) => {
                                self.p("ELIF ");
                                self.unparse_expr(test, precedence::IF);
                            }
                            None => self.p("ELSE"),
                        }
                        self.p(":");
                    });
                    self.body_or_pass(&clause.body);
                }
            }
            Stmt::CForFrom(ast::StmtCForFrom {
                payload,
                body,
                orelse,
                ..
            }) => {
                let ast::CForFromPayload {
                    target,
                    bound1,
                    relation1,
                    bound2,
                    relation2,
                    step,
                    has_from,
                } = &**payload;
                statement!({
                    self.p("for ");
                    // The shorter `for 0 <= i < n:` omits both `from` and the leading target, but
                    // the target still appears between the two relations.
                    if *has_from {
                        self.unparse_expr(target, precedence::FOR);
                        self.p(" from ");
                    }
                    self.unparse_expr(bound1, precedence::BIT_OR);
                    self.p(" ");
                    self.p(relation1.as_str());
                    self.p(" ");
                    self.unparse_expr(target, precedence::FOR);
                    self.p(" ");
                    self.p(relation2.as_str());
                    self.p(" ");
                    self.unparse_expr(bound2, precedence::BIT_OR);
                    if let Some(step) = step {
                        self.p(" by ");
                        self.unparse_expr(step, precedence::BIT_OR);
                    }
                    self.p(":");
                });
                self.body_or_pass(body);
                if !orelse.is_empty() {
                    statement!({
                        self.p("else:");
                    });
                    self.body(orelse);
                }
            }
            Stmt::CWithTemplate(ast::StmtCWithTemplate {
                templates,
                body,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("with template[");
                    let mut first = true;
                    for template in templates {
                        self.p_delim(&mut first, ", ");
                        self.p_id(template);
                    }
                    self.p("]:");
                });
                self.body_or_pass(body);
            }
            Stmt::Global(ast::StmtGlobal {
                names,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("global ");
                    let mut first = true;
                    for name in names {
                        self.p_delim(&mut first, ", ");
                        self.p_id(name);
                    }
                });
            }
            Stmt::Nonlocal(ast::StmtNonlocal {
                names,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.p("nonlocal ");
                    let mut first = true;
                    for name in names {
                        self.p_delim(&mut first, ", ");
                        self.p_id(name);
                    }
                });
            }
            Stmt::Expr(ast::StmtExpr {
                value,
                range: _,
                node_index: _,
            }) => {
                statement!({
                    self.unparse_expr(value, precedence::EXPR);
                });
            }
            Stmt::Pass(_) => {
                statement!({
                    self.p("pass");
                });
            }
            Stmt::Break(_) => {
                statement!({
                    self.p("break");
                });
            }
            Stmt::Continue(_) => {
                statement!({
                    self.p("continue");
                });
            }
            Stmt::IpyEscapeCommand(ast::StmtIpyEscapeCommand { kind, value, .. }) => {
                statement!({
                    self.p(&format!("{kind}{value}"));
                });
            }
        }
    }

    fn unparse_except_handler(&mut self, ast: &ExceptHandler) {
        let ExceptHandler {
            is_star,
            type_,
            name,
            name_after_comma,
            cython_target,
            body,
            range: _,
            node_index: _,
        } = ast;
        self.p("except");
        if *is_star {
            self.p("*");
        }
        if let Some(type_) = type_ {
            self.p(" ");
            self.unparse_expr(type_, precedence::MAX);
        }
        if let Some(name) = name {
            self.p(if *name_after_comma { ", " } else { " as " });
            self.p_id(name);
        } else if let Some(target) = cython_target {
            self.p(", ");
            self.unparse_expr(target, precedence::MAX);
        }
        self.p(":");
        self.body(body);
    }

    fn unparse_pattern(&mut self, ast: &Pattern) {
        match ast {
            Pattern::MatchValue(ast::PatternMatchValue {
                value,
                range: _,
                node_index: _,
            }) => {
                self.unparse_expr(value, precedence::MAX);
            }
            Pattern::MatchSingleton(ast::PatternMatchSingleton {
                value,
                range: _,
                node_index: _,
            }) => {
                self.unparse_singleton(*value);
            }
            Pattern::MatchSequence(ast::PatternMatchSequence {
                patterns,
                range: _,
                node_index: _,
            }) => {
                self.p("[");
                let mut first = true;
                for pattern in patterns {
                    self.p_delim(&mut first, ", ");
                    self.unparse_pattern(pattern);
                }
                self.p("]");
            }
            Pattern::MatchMapping(mapping) => {
                self.p("{");
                let mut first = true;
                for item in &mapping.items {
                    self.p_delim(&mut first, ", ");
                    match item {
                        ast::MappingPatternItem::KeyPatternPair { key, pattern } => {
                            self.unparse_expr(key, precedence::MAX);
                            self.p(": ");
                            self.unparse_pattern(pattern);
                        }
                        ast::MappingPatternItem::Rest(rest) => {
                            self.p("**");
                            self.p_id(rest);
                        }
                    }
                }
                self.p("}");
            }
            Pattern::MatchClass(ast::PatternMatchClass {
                cls,
                arguments,
                range: _,
                node_index: _,
            }) => {
                self.unparse_expr(cls, precedence::MAX);
                self.p("(");
                let mut first = true;
                for pattern_or_keyword in &arguments.items {
                    self.p_delim(&mut first, ", ");
                    match pattern_or_keyword {
                        PatternOrKeyword::Pattern(pattern) => self.unparse_pattern(pattern),
                        PatternOrKeyword::Keyword(keyword) => {
                            self.p_id(&keyword.attr);
                            self.p("=");
                            self.unparse_pattern(&keyword.pattern);
                        }
                    }
                }
                self.p(")");
            }
            Pattern::MatchStar(ast::PatternMatchStar {
                name,
                range: _,
                node_index: _,
            }) => {
                self.p("*");
                if let Some(name) = name {
                    self.p_id(name);
                } else {
                    self.p("_");
                }
            }
            Pattern::MatchAs(ast::PatternMatchAs {
                pattern,
                name,
                range: _,
                node_index: _,
            }) => {
                if let Some(pattern) = pattern {
                    self.unparse_pattern(pattern);
                    self.p(" as ");
                }
                if let Some(name) = name {
                    self.p_id(name);
                } else {
                    self.p("_");
                }
            }
            Pattern::MatchOr(ast::PatternMatchOr {
                patterns,
                range: _,
                node_index: _,
            }) => {
                let mut first = true;
                for pattern in patterns {
                    self.p_delim(&mut first, " | ");
                    self.unparse_pattern(pattern);
                }
            }
        }
    }

    fn unparse_match_case(&mut self, ast: &MatchCase) {
        self.p("case ");
        self.unparse_pattern(&ast.pattern);
        if let Some(guard) = &ast.guard {
            self.p(" if ");
            self.unparse_expr(guard, precedence::MAX);
        }
        self.p(":");
        self.body(&ast.body);
    }

    fn unparse_type_params(&mut self, type_params: &TypeParams) {
        self.p("[");
        let mut first = true;
        for type_param in type_params {
            self.p_delim(&mut first, ", ");
            self.unparse_type_param(type_param);
        }
        self.p("]");
    }

    fn unparse_type_param(&mut self, param: &TypeParam) {
        match param.kind {
            TypeParamKind::TypeVar => {}
            TypeParamKind::TypeVarTuple => self.p("*"),
            TypeParamKind::ParamSpec => self.p("**"),
        }
        self.p_id(&param.name);
        if let Some(bound) = param.bound() {
            self.p(": ");
            self.unparse_expr(bound, precedence::MAX);
        }
        if let Some(default) = param.default() {
            self.p(" = ");
            self.unparse_expr(default, precedence::MAX);
        }
    }

    fn unparse_expr(&mut self, ast: &Expr, level: u8) {
        macro_rules! opprec {
            ($opty:ident, $x:expr, $enu:path, $($var:ident($op:literal, $prec:ident)),*$(,)?) => {
                match $x {
                    $(<$enu>::$var => (opprec!(@space $opty, $op), precedence::$prec),)*
                }
            };
            (@space bin, $op:literal) => {
                concat!(" ", $op, " ")
            };
            (@space un, $op:literal) => {
                $op
            };
        }
        macro_rules! group_if {
            ($lvl:expr, $body:block) => {{
                let group = level > $lvl;
                self.p_if(group, "(");
                let ret = $body;
                self.p_if(group, ")");
                ret
            }};
        }
        match ast {
            Expr::BoolOp(ast::ExprBoolOp {
                op,
                values,
                range: _,
                node_index: _,
            }) => {
                let (op, prec) = opprec!(bin, op, BoolOp, And("and", AND), Or("or", OR));
                group_if!(prec, {
                    let mut first = true;
                    for val in values {
                        self.p_delim(&mut first, op);
                        self.unparse_expr(val, prec + 1);
                    }
                });
            }
            Expr::Named(ast::ExprNamed {
                target,
                value,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::NAMED_EXPR, {
                    self.unparse_expr(target, precedence::NAMED_EXPR);
                    self.p(" := ");
                    self.unparse_expr(value, precedence::NAMED_EXPR + 1);
                });
            }
            Expr::BinOp(ast::ExprBinOp {
                left,
                op,
                right,
                range: _,
                node_index: _,
            }) => {
                let rassoc = matches!(op, Operator::Pow);
                let (op, prec) = opprec!(
                    bin,
                    op,
                    Operator,
                    Add("+", ADD),
                    Sub("-", SUB),
                    Mult("*", MULT),
                    MatMult("@", MAT_MULT),
                    Div("/", DIV),
                    Mod("%", MOD),
                    Pow("**", POW),
                    LShift("<<", LSHIFT),
                    RShift(">>", RSHIFT),
                    BitOr("|", BIT_OR),
                    BitXor("^", BIT_XOR),
                    BitAnd("&", BIT_AND),
                    FloorDiv("//", FLOORDIV),
                );
                group_if!(prec, {
                    self.unparse_expr(left, prec + u8::from(rassoc));
                    self.p(op);
                    self.unparse_expr(right, prec + u8::from(!rassoc));
                });
            }
            Expr::UnaryOp(ast::ExprUnaryOp {
                op,
                operand,
                range: _,
                node_index: _,
            }) => {
                let (op, prec) = opprec!(
                    un,
                    op,
                    ruff_python_ast::UnaryOp,
                    Invert("~", INVERT),
                    Not("not ", NOT),
                    UAdd("+", UADD),
                    USub("-", USUB)
                );
                group_if!(prec, {
                    self.p(op);
                    self.unparse_expr(operand, prec);
                });
            }
            Expr::Lambda(ast::ExprLambda {
                parameters,
                body,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::LAMBDA, {
                    self.p("lambda");
                    if let Some(parameters) = parameters {
                        self.p(" ");
                        self.unparse_parameters(parameters);
                    }
                    self.p(": ");
                    self.unparse_expr(body, precedence::LAMBDA);
                });
            }
            Expr::If(ast::ExprIf {
                test,
                body,
                orelse,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::IF_EXP, {
                    self.unparse_expr(body, precedence::IF_EXP + 1);
                    self.p(" if ");
                    self.unparse_expr(test, precedence::IF_EXP + 1);
                    self.p(" else ");
                    self.unparse_expr(orelse, precedence::IF_EXP);
                });
            }
            Expr::Dict(dict) => {
                self.p("{");
                let mut first = true;
                for ast::DictItem { key, value } in dict {
                    self.p_delim(&mut first, ", ");
                    if let Some(key) = key {
                        self.unparse_expr(key, precedence::COMMA);
                        self.p(": ");
                        self.unparse_expr(value, precedence::COMMA);
                    } else {
                        self.p("**");
                        self.unparse_expr(value, precedence::MAX);
                    }
                }
                self.p("}");
            }
            Expr::Set(set) => {
                if set.is_empty() {
                    self.p("set()");
                } else {
                    self.p("{");
                    let mut first = true;
                    for item in set {
                        self.p_delim(&mut first, ", ");
                        self.unparse_expr(item, precedence::COMMA);
                    }
                    self.p("}");
                }
            }
            Expr::ListComp(ast::ExprListComp {
                elt,
                generators,
                range: _,
                node_index: _,
            }) => {
                self.p("[");
                self.unparse_expr(elt, precedence::COMPREHENSION_ELEMENT);
                self.unparse_comp(generators);
                self.p("]");
            }
            Expr::SetComp(ast::ExprSetComp {
                elt,
                generators,
                range: _,
                node_index: _,
            }) => {
                self.p("{");
                self.unparse_expr(elt, precedence::COMPREHENSION_ELEMENT);
                self.unparse_comp(generators);
                self.p("}");
            }
            Expr::DictComp(ast::ExprDictComp {
                key,
                value,
                generators,
                range: _,
                node_index: _,
            }) => {
                self.p("{");
                if let Some(key) = key {
                    self.unparse_expr(key, precedence::COMPREHENSION_ELEMENT);
                    self.p(": ");
                } else {
                    self.p("**");
                }
                self.unparse_expr(value, precedence::COMPREHENSION_ELEMENT);
                self.unparse_comp(generators);
                self.p("}");
            }
            Expr::Generator(ast::ExprGenerator {
                elt,
                generators,
                parenthesized: _,
                range: _,
                node_index: _,
            }) => {
                self.p("(");
                self.unparse_expr(elt, precedence::COMPREHENSION_ELEMENT);
                self.unparse_comp(generators);
                self.p(")");
            }
            Expr::Await(ast::ExprAwait {
                value,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::AWAIT, {
                    self.p("await ");
                    self.unparse_expr(value, precedence::MAX);
                });
            }
            Expr::Yield(ast::ExprYield {
                value,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::YIELD, {
                    self.p("yield");
                    if let Some(value) = value {
                        self.p(" ");
                        self.unparse_expr(value, precedence::YIELD + 1);
                    }
                });
            }
            Expr::YieldFrom(ast::ExprYieldFrom {
                value,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::YIELD_FROM, {
                    self.p("yield from ");
                    self.unparse_expr(value, precedence::MAX);
                });
            }
            Expr::Compare(compare) => {
                group_if!(precedence::CMP, {
                    let new_lvl = precedence::CMP + 1;
                    self.unparse_expr(compare.first_operand(), new_lvl);
                    for (_, op, cmp) in compare.iter() {
                        let op = match op {
                            CmpOp::Eq => " == ",
                            CmpOp::NotEq => " != ",
                            CmpOp::Lt => " < ",
                            CmpOp::LtE => " <= ",
                            CmpOp::Gt => " > ",
                            CmpOp::GtE => " >= ",
                            CmpOp::Is => " is ",
                            CmpOp::IsNot => " is not ",
                            CmpOp::In => " in ",
                            CmpOp::NotIn => " not in ",
                        };
                        self.p(op);
                        self.unparse_expr(cmp, new_lvl);
                    }
                });
            }
            Expr::Call(ast::ExprCall {
                func,
                arguments,
                range_start: _,
                node_index: _,
            }) => {
                self.unparse_expr(func, precedence::MAX);
                self.p("(");
                if let (
                    [
                        Expr::Generator(ast::ExprGenerator {
                            elt,
                            generators,
                            range: _,
                            node_index: _,
                            parenthesized: _,
                        }),
                    ],
                    [],
                ) = (arguments.args.as_ref(), arguments.keywords.as_ref())
                {
                    // Ensure that a single generator doesn't get double-parenthesized.
                    self.unparse_expr(elt, precedence::COMMA);
                    self.unparse_comp(generators);
                } else {
                    let mut first = true;

                    for arg_or_keyword in arguments.iter_source_order() {
                        match arg_or_keyword {
                            ArgOrKeyword::Arg(arg) => {
                                self.p_delim(&mut first, ", ");
                                self.unparse_expr(arg, precedence::COMMA);
                            }
                            ArgOrKeyword::Keyword(keyword) => {
                                self.p_delim(&mut first, ", ");
                                if let Some(arg) = &keyword.arg {
                                    self.p_id(arg);
                                    self.p("=");
                                    self.unparse_expr(&keyword.value, precedence::COMMA);
                                } else {
                                    self.p("**");
                                    self.unparse_expr(&keyword.value, precedence::MAX);
                                }
                            }
                        }
                    }
                }
                self.p(")");
            }
            Expr::FString(ast::ExprFString { value, .. }) => {
                self.unparse_f_string_value(value);
            }
            Expr::TString(ast::ExprTString { value, .. }) => {
                self.unparse_t_string_value(value);
            }
            Expr::StringLiteral(ast::ExprStringLiteral { value, .. }) => {
                self.unparse_string_literal_value(value);
            }
            Expr::BytesLiteral(ast::ExprBytesLiteral { value, .. }) => {
                let mut first = true;
                for bytes_literal in value {
                    self.p_delim(&mut first, " ");
                    self.p_bytes_repr(&bytes_literal.value, bytes_literal.flags);
                }
            }
            #[expect(clippy::eq_op)]
            Expr::NumberLiteral(ast::ExprNumberLiteral { value, suffix, .. }) => {
                static INF_STR: &str = "1e309";
                assert_eq!(f64::MAX_10_EXP, 308);

                match value {
                    ast::Number::Int(i) => {
                        self.p(&format!("{i}"));
                    }
                    ast::Number::Float(fp) => {
                        if fp.is_infinite() {
                            self.p(INF_STR);
                        } else {
                            self.p(&ruff_python_literal::float::to_string(*fp));
                        }
                    }
                    ast::Number::Complex { real, imag } => {
                        let value = if *real == 0.0 {
                            format!("{imag}j")
                        } else {
                            format!("({real}{imag:+}j)")
                        };
                        if real.is_infinite() || imag.is_infinite() {
                            self.p(&value.replace("inf", INF_STR));
                        } else {
                            self.p(&value);
                        }
                    }
                }
                // A Cython integer may carry a C width suffix, as in `cdef long x = 1UL`. Dropping
                // it would change the literal's C type.
                self.p(suffix.as_str());
            }
            Expr::BooleanLiteral(ast::ExprBooleanLiteral { value, .. }) => {
                self.p(if *value { "True" } else { "False" });
            }
            Expr::NoneLiteral(_) => {
                self.p("None");
            }
            Expr::EllipsisLiteral(_) => {
                self.p("...");
            }
            Expr::Attribute(ast::ExprAttribute { value, attr, .. }) => {
                if let Expr::NumberLiteral(ast::ExprNumberLiteral {
                    value: ast::Number::Int(_),
                    ..
                }) = value.as_ref()
                {
                    self.p("(");
                    self.unparse_expr(value, precedence::MAX);
                    self.p(").");
                } else {
                    self.unparse_expr(value, precedence::MAX);
                    self.p(".");
                }
                self.p_id(attr);
            }
            Expr::Subscript(ast::ExprSubscript { value, slice, .. }) => {
                self.unparse_expr(value, precedence::MAX);
                self.p("[");
                self.unparse_expr(slice, precedence::SUBSCRIPT);
                self.p("]");
            }
            Expr::Starred(ast::ExprStarred { value, .. }) => {
                self.p("*");
                self.unparse_expr(value, precedence::MAX);
            }
            Expr::Name(ast::ExprName { id, .. }) => self.p(id.as_str()),
            Expr::List(list) => {
                self.p("[");
                let mut first = true;
                for item in list {
                    self.p_delim(&mut first, ", ");
                    self.unparse_expr(item, precedence::COMMA);
                }
                self.p("]");
            }
            Expr::Tuple(tuple) => {
                if tuple.is_empty() {
                    self.p("()");
                } else {
                    let lvl = match self.mode {
                        Mode::Default => precedence::TUPLE,
                        Mode::AstUnparse => precedence::MIN,
                    };
                    group_if!(lvl, {
                        let mut first = true;
                        for item in tuple {
                            self.p_delim(&mut first, ", ");
                            self.unparse_expr(item, precedence::COMMA);
                        }
                        self.p_if(tuple.len() == 1, ",");
                    });
                }
            }
            Expr::Slice(ast::ExprSlice {
                lower,
                upper,
                step,
                range: _,
                node_index: _,
            }) => {
                if let Some(lower) = lower {
                    self.unparse_expr(lower, precedence::SLICE);
                }
                self.p(":");
                if let Some(upper) = upper {
                    self.unparse_expr(upper, precedence::SLICE);
                }
                if let Some(step) = step {
                    self.p(":");
                    self.unparse_expr(step, precedence::SLICE);
                }
            }
            Expr::IpyEscapeCommand(ast::ExprIpyEscapeCommand { kind, value, .. }) => {
                self.p(&format!("{kind}{value}"));
            }
            Expr::CCast(ast::ExprCCast {
                base_type,
                declarator,
                value,
                typecheck,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::C_CAST, {
                    self.p("<");
                    self.unparse_c_type_and_declarator(base_type, declarator);
                    // `<object?>p` checks the type at run time instead of trusting it.
                    self.p(if *typecheck { "?>" } else { ">" });
                    self.unparse_expr(value, precedence::C_CAST + 1);
                });
            }
            Expr::CSizeof(ast::ExprCSizeof {
                operand,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::C_UNARY, {
                    self.p("sizeof(");
                    match &**operand {
                        CSizeofOperand::Type(type_id) => self.unparse_c_type_id(type_id),
                        CSizeofOperand::Value(value) => self.unparse_expr(value, precedence::MIN),
                    }
                    self.p(")");
                });
            }
            Expr::CAddressOf(ast::ExprCAddressOf {
                operand,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::C_UNARY, {
                    self.p("&");
                    self.p_if(matches!(operand.as_ref(), Expr::CAddressOf(_)), " ");
                    self.unparse_expr(operand, precedence::C_UNARY);
                });
            }
            Expr::CNew(ast::ExprCNew {
                base_type,
                arguments,
                range: _,
                node_index: _,
            }) => {
                group_if!(precedence::C_UNARY, {
                    self.p("new ");
                    self.unparse_c_type(base_type);
                    self.p("(");
                    let mut first = true;
                    for arg_or_keyword in arguments.iter_source_order() {
                        match arg_or_keyword {
                            ArgOrKeyword::Arg(arg) => {
                                self.p_delim(&mut first, ", ");
                                self.unparse_expr(arg, precedence::COMMA);
                            }
                            ArgOrKeyword::Keyword(keyword) => {
                                self.p_delim(&mut first, ", ");
                                if let Some(arg) = &keyword.arg {
                                    self.p_id(arg);
                                    self.p("=");
                                    self.unparse_expr(&keyword.value, precedence::COMMA);
                                } else {
                                    self.p("**");
                                    self.unparse_expr(&keyword.value, precedence::MAX);
                                }
                            }
                        }
                    }
                    self.p(")");
                });
            }
            Expr::CNull(_) => {
                self.p("NULL");
            }
            Expr::CGil(ast::ExprCGil {
                state,
                condition,
                range: _,
                node_index: _,
            }) => {
                self.p(match state {
                    CGilState::Gil => "gil",
                    CGilState::NoGil => "nogil",
                });
                if let Some(condition) = condition {
                    self.p("(");
                    self.unparse_expr(condition, precedence::MIN);
                    self.p(")");
                }
            }
            Expr::CBackquote(ast::ExprCBackquote { operand, .. }) => {
                self.p("`");
                self.unparse_expr(operand, precedence::COMMA);
                self.p("`");
            }
            Expr::CCharLiteral(ast::ExprCCharLiteral {
                value,
                range: _,
                node_index: _,
            }) => {
                // The text keeps C's escapes unresolved, so it is written back exactly as it was
                // read. Only the quote has to be chosen, and `c"'"` is the one spelling whose
                // text cannot go back inside single quotes.
                let quote = if value.contains('\'') && !value.contains('"') {
                    '"'
                } else {
                    '\''
                };
                self.p("c");
                self.p(&format!("{quote}{value}{quote}"));
            }
            Expr::CForFromBounds(bounds) => self.unparse_c_for_from_bounds(&bounds.payload),
        }
    }

    fn unparse_singleton(&mut self, singleton: Singleton) {
        match singleton {
            Singleton::None => self.p("None"),
            Singleton::True => self.p("True"),
            Singleton::False => self.p("False"),
        }
    }

    /// Emit the keywords that introduce a C declaration, each with its trailing space.
    ///
    /// `cpdef readonly api inline int f()` is the full form; `kind` is
    /// [`CDefKind::Implicit`] inside a `cdef:` or `cdef extern from` block, where the enclosing
    /// header already supplied the keyword and repeating it would not parse.
    fn unparse_c_def_prefix(
        &mut self,
        kind: CDefKind,
        visibility: CVisibility,
        api: bool,
        inline_count: u32,
    ) {
        let kind_str = kind.as_str();
        if !kind_str.is_empty() {
            self.p(kind_str);
            self.p(" ");
        }
        self.unparse_c_visibility(visibility);
        self.p_if(api, "api ");
        for _ in 0..inline_count {
            self.p("inline ");
        }
    }

    fn unparse_c_visibility(&mut self, visibility: CVisibility) {
        let vis_str = visibility.as_str();
        if !vis_str.is_empty() {
            self.p(vis_str);
            self.p(" ");
        }
    }

    fn unparse_c_none_check(&mut self, none_check: CNoneCheck) {
        self.p(match none_check {
            CNoneCheck::Unspecified => "",
            CNoneCheck::NotNone => " not None",
            CNoneCheck::OrNone => " or None",
        });
    }

    /// Emit a base type followed by the one declarator that wraps it, as in `int *p`.
    fn unparse_c_type_and_declarator(&mut self, base_type: &CType, declarator: &CDeclarator) {
        self.unparse_c_type(base_type);
        if !declarator.is_empty() {
            self.p(" ");
            self.unparse_c_declarator(declarator);
        }
    }

    /// Emit one base type shared by several declarators, as in `cdef int *a, b[4]`.
    fn unparse_c_type_and_declarators(&mut self, base_type: &CType, declarators: &[CDeclarator]) {
        self.unparse_c_type(base_type);
        self.p_if(!declarators.is_empty(), " ");
        let mut first = true;
        for declarator in declarators {
            self.p_delim(&mut first, ", ");
            self.unparse_c_declarator(declarator);
        }
    }

    fn unparse_c_type_id(&mut self, type_id: &ast::CTypeId) {
        if let Some(base_type) = &type_id.base_type {
            self.unparse_c_type_and_declarator(base_type, &type_id.declarator);
        } else {
            self.unparse_c_declarator(&type_id.declarator);
        }
    }

    fn unparse_c_type(&mut self, base_type: &CType) {
        match base_type {
            CType::Name(ast::CTypeName {
                path,
                name,
                signedness,
                longness,
                is_complex,
                is_basic: _,
                range: _,
                node_index: _,
            }) => {
                // The sign and width are stored as meanings, so `long unsigned x` comes back as
                // `unsigned long x`.
                if *signedness != CSignedness::Unspecified {
                    self.p(signedness.as_str());
                    self.p(" ");
                }
                if *longness != CLongness::Unspecified {
                    self.p(longness.as_str());
                    self.p(" ");
                }
                for segment in path {
                    self.p_id(segment);
                    self.p(".");
                }
                if let Some(name) = name {
                    self.p_id(name);
                } else if *signedness != CSignedness::Unspecified
                    || *longness != CLongness::Unspecified
                {
                    // `cdef unsigned x` means `unsigned int`, and the keywords above already left
                    // a trailing space that would otherwise run into the declarator.
                    self.buffer.pop();
                }
                self.p_if(*is_complex, " complex");
            }
            CType::Qualified(ast::CTypeQualified {
                base_type,
                is_const,
                is_volatile,
                range: _,
                node_index: _,
            }) => {
                // Cython accepts `const volatile char` and `volatile const char` alike and records
                // only the two flags, so both come back in this one order.
                self.p_if(*is_const, "const ");
                self.p_if(*is_volatile, "volatile ");
                self.unparse_c_type(base_type);
            }
            CType::Grouped(ast::CTypeGrouped {
                base_type,
                declarator,
                range: _,
                node_index: _,
            }) => {
                self.p("(");
                if let Some(base_type) = base_type {
                    self.unparse_c_type_and_declarator(base_type, declarator);
                } else {
                    self.unparse_c_declarator(declarator);
                }
                self.p(")");
            }
            CType::Tuple(ast::CTypeTuple {
                components,
                range: _,
                node_index: _,
            }) => {
                self.p("(");
                let mut first = true;
                for component in components {
                    self.p_delim(&mut first, ", ");
                    self.unparse_c_type_id(component);
                }
                // Without the trailing comma `(int)` would parse back as a grouped type.
                self.p_if(components.len() == 1, ",");
                self.p(")");
            }
            CType::Templated(ast::CTypeTemplated {
                base_type,
                arguments,
                keywords,
                range: _,
                node_index: _,
            }) => {
                self.unparse_c_type(base_type);
                self.p("[");
                let mut first = true;
                for argument in arguments {
                    self.p_delim(&mut first, ", ");
                    self.unparse_c_type_argument(argument);
                }
                for keyword in keywords {
                    self.p_delim(&mut first, ", ");
                    self.p_id(&keyword.name);
                    self.p("=");
                    self.unparse_c_type_argument(&keyword.value);
                }
                self.p("]");
            }
            CType::MemoryView(ast::CTypeMemoryView {
                base_type,
                axes,
                range: _,
                node_index: _,
            }) => {
                self.unparse_c_type(base_type);
                self.p("[");
                let mut first = true;
                for axis in axes {
                    self.p_delim(&mut first, ", ");
                    self.unparse_expr(axis, precedence::SLICE);
                }
                self.p("]");
            }
            CType::Nested(ast::CTypeNested {
                base_type,
                name,
                range: _,
                node_index: _,
            }) => {
                self.unparse_c_type(base_type);
                self.p(".");
                self.p_id(name);
            }
        }
    }

    fn unparse_c_type_argument(&mut self, argument: &CTypeArgument) {
        match argument {
            CTypeArgument::Type(type_id) => self.unparse_c_type_id(type_id),
            CTypeArgument::Value(value) => self.unparse_expr(value, precedence::COMMA),
        }
    }

    fn unparse_c_declarator(&mut self, declarator: &CDeclarator) {
        match declarator {
            CDeclarator::Name(ast::CDeclaratorName {
                name,
                cname,
                default,
                calling_convention,
                range: _,
                node_index: _,
            }) => {
                let conv_str = calling_convention.as_str();
                if !conv_str.is_empty() {
                    self.p(conv_str);
                    self.p(" ");
                }
                if let Some(name) = name {
                    self.p_id(name);
                }
                if let Some(cname) = cname {
                    self.p(" ");
                    self.unparse_string_literal(cname);
                }
                if let Some(default) = default {
                    self.p(" = ");
                    self.unparse_expr(default, precedence::COMMA);
                }
            }
            CDeclarator::Operator(ast::CDeclaratorOperator { op, .. }) => {
                // The text already includes the `operator` keyword, as in `operator==`.
                self.p(op);
            }
            CDeclarator::Pointer(ast::CDeclaratorPointer {
                base,
                written_as_double,
                calling_convention,
                range: _,
                node_index: _,
            }) => {
                // The convention stays in front of the `*` it was written on, as in the
                // `(__cdecl *handler)(int)` of a function pointer.
                if *calling_convention != ast::CCallingConvention::Unspecified {
                    self.p(calling_convention.as_str());
                    self.p(" ");
                }
                if *written_as_double {
                    // `**argv` is one token but two nodes, so the inner pointer is the other half
                    // of the `**` that was just emitted and must not print a `*` of its own.
                    self.p("**");
                    match &**base {
                        CDeclarator::Pointer(inner) => {
                            self.unparse_c_declarator(&inner.base);
                        }
                        base => self.unparse_c_declarator(base),
                    }
                } else {
                    self.p("*");
                    // `PyObject* *p` is two pointer tokens, but `**` is a single one that parses
                    // into a different tree, so the two stars have to stay apart.
                    self.p_if(base.is_pointer_c_declarator(), " ");
                    self.unparse_c_declarator(base);
                }
            }
            CDeclarator::Qualified(ast::CDeclaratorQualified {
                base,
                is_const,
                is_restrict,
                range: _,
                node_index: _,
            }) => {
                self.p_if(*is_const, "const ");
                self.p_if(*is_restrict, "restrict ");
                self.unparse_c_declarator(base);
            }
            CDeclarator::Reference(ast::CDeclaratorReference {
                base,
                is_rvalue,
                calling_convention,
                range: _,
                node_index: _,
            }) => {
                if *calling_convention != ast::CCallingConvention::Unspecified {
                    self.p(calling_convention.as_str());
                    self.p(" ");
                }
                self.p(if *is_rvalue { "&&" } else { "&" });
                self.unparse_c_declarator(base);
            }
            CDeclarator::Array(ast::CDeclaratorArray {
                base,
                dimension,
                range: _,
                node_index: _,
            }) => {
                self.unparse_c_declarator(base);
                self.p("[");
                if let Some(dimension) = dimension {
                    self.unparse_expr(dimension, precedence::MIN);
                }
                self.p("]");
            }
            CDeclarator::Function(ast::CDeclaratorFunction {
                base,
                parameters,
                has_varargs,
                exception,
                nogil,
                with_gil,
                is_const_method,
                range: _,
                node_index: _,
            }) => {
                self.unparse_c_declarator(base);
                self.p("(");
                let mut first = true;
                for (index, parameter) in parameters.iter().enumerate() {
                    self.p_delim(&mut first, ", ");
                    if parameter.kw_only
                        && !parameters[..index].iter().any(|earlier| earlier.kw_only)
                    {
                        self.p("*, ");
                    }
                    self.unparse_c_parameter(parameter);
                    if parameter.pos_only
                        && !parameters[index + 1..].iter().any(|later| later.pos_only)
                    {
                        self.p(", /");
                    }
                }
                if *has_varargs {
                    self.p_delim(&mut first, ", ");
                    self.p("...");
                }
                self.p(")");
                self.p_if(*is_const_method, " const");
                if let Some(exception) = exception {
                    self.p(" ");
                    self.unparse_c_exception_spec(exception);
                }
                self.p_if(*nogil, " nogil");
                self.p_if(*with_gil, " with gil");
            }
            CDeclarator::Grouped(ast::CDeclaratorGrouped { inner, .. }) => {
                self.p("(");
                self.unparse_c_declarator(inner);
                self.p(")");
            }
        }
    }

    fn unparse_c_exception_spec(&mut self, exception: &CExceptionSpec) {
        match &exception.kind {
            CExceptionKind::NoExcept => self.p("noexcept"),
            CExceptionKind::Star => self.p("except *"),
            CExceptionKind::Value { value, check } => {
                self.p(if *check { "except? " } else { "except " });
                // Cython parses the value as a conditional expression, so `except? -1` needs no
                // parentheses but a ternary or a tuple does.
                self.unparse_expr(value, precedence::IF + 1);
            }
            CExceptionKind::Plus { handler } => {
                self.p("except +");
                match handler {
                    None => {}
                    Some(CPlusHandler::Star) => self.p("*"),
                    Some(CPlusHandler::Name(name)) => self.p_id(name),
                }
            }
        }
    }

    fn unparse_c_parameter(&mut self, parameter: &CParameter) {
        let CParameter {
            base_type,
            declarator,
            annotation,
            default,
            pxd_default,
            none_check,
            kw_only: _,
            pos_only: _,
            range: _,
            node_index: _,
        } = parameter;
        if let Some(base_type) = base_type {
            self.unparse_c_type_and_declarator(base_type, declarator);
        } else {
            self.unparse_c_declarator(declarator);
        }
        self.unparse_c_none_check(*none_check);
        if let Some(annotation) = annotation {
            self.p(": ");
            self.unparse_expr(annotation, precedence::COMMA);
        }
        if let Some(default) = default {
            self.p("=");
            self.unparse_expr(default, precedence::COMMA);
        }
        // A `.pxd` declaration cannot repeat the default, so it writes a placeholder instead.
        self.p(match pxd_default {
            CPxdDefault::Unspecified => "",
            CPxdDefault::Star => "=*",
            CPxdDefault::Question => "=?",
        });
    }

    fn unparse_c_enum_item(&mut self, item: &CEnumItem) {
        self.p_id(&item.name);
        if let Some(cname) = &item.cname {
            self.p(" ");
            self.unparse_string_literal(cname);
        }
        if let Some(value) = &item.value {
            self.p(" = ");
            self.unparse_expr(value, precedence::COMMA);
        }
    }

    fn unparse_c_class_options(&mut self, options: &ast::CClassOptions) {
        let ast::CClassOptions {
            objstruct_name,
            typeobj_name,
            check_size,
            range: _,
            node_index: _,
        } = options;
        // Cython accepts the options in any order, and the order the source used is recoverable
        // from the identifiers' positions, so `[type T, object S]` does not get reshuffled.
        let mut written = [
            objstruct_name.as_ref().map(|name| ("object ", name)),
            typeobj_name.as_ref().map(|name| ("type ", name)),
            check_size.as_ref().map(|name| ("check_size ", name)),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        written.sort_unstable_by_key(|(_, name)| name.start());
        self.p("[");
        let mut first = true;
        for (keyword, name) in written {
            self.p_delim(&mut first, ", ");
            self.p(keyword);
            self.p_id(name);
        }
        self.p("]");
    }

    fn unparse_parameters(&mut self, parameters: &Parameters) {
        let mut first = true;
        let slash_after = parameters.iter().rposition(Parameter::is_positional_only);
        let mut seen_star = false;

        for (index, parameter) in parameters.iter().enumerate() {
            self.p_delim(&mut first, ", ");
            match parameter.kind {
                ast::ParameterKind::Vararg => {
                    self.p("*");
                    seen_star = true;
                }
                ast::ParameterKind::KeywordOnly if !seen_star => {
                    self.p("*, ");
                    seen_star = true;
                }
                ast::ParameterKind::Kwarg => self.p("**"),
                _ => {}
            }
            self.unparse_parameter(parameter);
            if slash_after == Some(index) {
                self.p(", /");
            }
        }
    }

    fn unparse_parameter(&mut self, parameter: &Parameter) {
        // A `def` function in a `.pyx` file may give a parameter a C type: `def f(int x)`. The
        // declarator, when there is one, already contains the name.
        if let Some(cython) = &parameter.cython {
            let CParameterType {
                base_type,
                declarator,
                none_check,
                range: _,
                node_index: _,
            } = &**cython;
            if let Some(base_type) = base_type {
                self.unparse_c_type(base_type);
                self.p(" ");
            }
            match declarator {
                Some(declarator) => self.unparse_c_declarator(declarator),
                None => self.p_id(&parameter.name),
            }
            self.unparse_c_none_check(*none_check);
        } else {
            self.p_id(&parameter.name);
        }
        if let Some(ann) = &parameter.annotation {
            self.p(": ");
            self.unparse_expr(ann, precedence::COMMA);
        }
        if let Some(default) = &parameter.default {
            self.p("=");
            self.unparse_expr(default, precedence::COMMA);
        }
    }

    fn unparse_comp(&mut self, generators: &[Comprehension]) {
        for comp in generators {
            self.p(if comp.is_async {
                " async for "
            } else {
                " for "
            });
            if let Expr::CForFromBounds(bounds) = &comp.iter {
                if bounds.payload.has_from {
                    self.unparse_expr(&comp.target, precedence::COMPREHENSION_TARGET);
                    self.p(" ");
                }
                self.unparse_c_for_from_bounds(&bounds.payload);
            } else {
                self.unparse_expr(&comp.target, precedence::COMPREHENSION_TARGET);
                self.p(" in ");
                self.unparse_expr(&comp.iter, precedence::COMPREHENSION);
            }
            for cond in &comp.ifs {
                self.p(" if ");
                self.unparse_expr(cond, precedence::COMPREHENSION);
            }
        }
    }

    fn unparse_c_for_from_bounds(&mut self, bounds: &ast::CForFromBounds) {
        if bounds.has_from {
            self.p("from ");
        }
        self.unparse_expr(&bounds.bound1, precedence::BIT_OR);
        self.p(" ");
        self.p(bounds.relation1.as_str());
        self.p(" ");
        self.p_id(&bounds.name);
        self.p(" ");
        self.p(bounds.relation2.as_str());
        self.p(" ");
        self.unparse_expr(&bounds.bound2, precedence::BIT_OR);
        if let Some(step) = &bounds.step {
            self.p(" by ");
            self.unparse_expr(step, precedence::BIT_OR);
        }
    }

    fn unparse_c_path_literal(&mut self, path: &ast::CPathLiteral) {
        match path {
            ast::CPathLiteral::String(string) => self.unparse_string_literal(string),
            ast::CPathLiteral::Bytes(bytes) => self.p_bytes_repr(&bytes.value, bytes.flags),
        }
    }

    fn unparse_string_literal(&mut self, string_literal: &ast::StringLiteral) {
        let ast::StringLiteral { value, flags, .. } = string_literal;
        self.p_str_repr(value, *flags);
    }

    fn unparse_string_literal_value(&mut self, value: &ast::StringLiteralValue) {
        let mut first = true;
        for string_literal in value {
            self.p_delim(&mut first, " ");
            self.unparse_string_literal(string_literal);
        }
    }

    fn unparse_f_string_value(&mut self, value: &ast::FStringValue) {
        let mut first = true;
        for f_string_part in value {
            self.p_delim(&mut first, " ");
            match f_string_part {
                ast::FStringPartRef::Literal(string_literal) => {
                    self.unparse_string_literal(string_literal);
                }
                ast::FStringPartRef::FString(f_string) => {
                    self.unparse_interpolated_string(&f_string.elements, f_string.flags.into());
                }
            }
        }
    }

    fn unparse_interpolated_string_body(
        &mut self,
        values: &[ast::InterpolatedStringElement],
        flags: AnyStringFlags,
    ) {
        for value in values {
            self.unparse_interpolated_string_element(value, flags);
        }
    }

    fn unparse_interpolated_element(
        &mut self,
        val: &Expr,
        debug_text: Option<&DebugText>,
        conversion: ConversionFlag,
        spec: Option<&ast::InterpolatedStringFormatSpec>,
        flags: AnyStringFlags,
    ) {
        let mut generator = Generator::new(self.indent, self.line_ending);
        generator.unparse_expr(val, precedence::FORMATTED_VALUE);
        let brace = if generator.buffer.starts_with('{') {
            // put a space to avoid escaping the bracket
            "{ "
        } else {
            "{"
        };
        self.p(brace);

        if let Some(debug_text) = debug_text {
            self.buffer += debug_text.leading();
        }

        self.buffer += &generator.buffer;

        if let Some(debug_text) = debug_text {
            self.buffer += debug_text.trailing();
        }

        if !conversion.is_none() {
            self.p("!");

            self.p(&format!("{}", conversion as u8 as char));
        }

        if let Some(spec) = spec {
            self.p(":");
            self.unparse_f_string_specifier(&spec.elements, flags);
        }

        self.p("}");
    }

    fn unparse_interpolated_string_element(
        &mut self,
        element: &ast::InterpolatedStringElement,
        flags: AnyStringFlags,
    ) {
        match element {
            ast::InterpolatedStringElement::Literal(ast::InterpolatedStringLiteralElement {
                value,
                ..
            }) => {
                self.unparse_interpolated_string_literal_element(value, flags);
            }
            ast::InterpolatedStringElement::Interpolation(ast::InterpolatedElement {
                expression,
                debug_text,
                conversion,
                format_spec,
                range: _,
                node_index: _,
            }) => self.unparse_interpolated_element(
                expression,
                debug_text.as_ref(),
                *conversion,
                format_spec.as_deref(),
                flags,
            ),
        }
    }

    fn unparse_interpolated_string_literal_element(&mut self, s: &str, flags: AnyStringFlags) {
        let s = s.replace('{', "{{").replace('}', "}}");
        if flags.prefix().is_raw() {
            self.buffer += &s;
            return;
        }

        let quote_style = self.mode.quote_style(flags);
        let escape = UnicodeEscape::with_preferred_quote(&s, quote_style);
        if let Some(len) = escape.layout().len {
            self.buffer.reserve(len);
        }
        escape
            .write_body(&mut self.buffer)
            .expect("Writing to a String buffer should never fail");
    }

    fn unparse_f_string_specifier(
        &mut self,
        values: &[ast::InterpolatedStringElement],
        flags: AnyStringFlags,
    ) {
        self.unparse_interpolated_string_body(values, flags);
    }

    /// Unparse `values` with [`Generator::unparse_f_string_body`], using `quote` as the preferred
    /// surrounding quote style.
    fn unparse_interpolated_string(
        &mut self,
        values: &[ast::InterpolatedStringElement],
        flags: AnyStringFlags,
    ) {
        self.p(flags.prefix().as_str());

        let quote_style = self.mode.quote_style(flags);
        let flags = flags.with_quote_style(quote_style);
        self.p(flags.quote_str());
        self.unparse_interpolated_string_body(values, flags);
        self.p(flags.quote_str());
    }

    fn unparse_t_string_value(&mut self, value: &ast::TStringValue) {
        let mut first = true;
        for t_string in value {
            self.p_delim(&mut first, " ");
            self.unparse_interpolated_string(&t_string.elements, t_string.flags.into());
        }
    }

    fn unparse_alias(&mut self, alias: &Alias) {
        self.p_id(&alias.name);
        if let Some(asname) = &alias.asname {
            self.p(" as ");
            self.p_id(asname);
        }
    }

    fn unparse_with_item(&mut self, with_item: &WithItem) {
        self.unparse_expr(&with_item.context_expr, precedence::MAX);
        if let Some(optional_vars) = &with_item.optional_vars {
            self.p(" as ");
            self.unparse_expr(optional_vars, precedence::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use ruff_python_ast::{Expr, Mod, ModModule, Stmt};
    use ruff_python_parser::{self, Mode, ParseOptions, parse_module};
    use ruff_source_file::LineEnding;

    use crate::stylist::Indentation;

    use super::{Generator, Mode as UnparseMode};

    fn round_trip(contents: &str) -> String {
        let indentation = Indentation::default();
        let line_ending = LineEnding::default();
        let module = parse_module(contents).unwrap();
        let mut generator = Generator::new(&indentation, line_ending);
        generator.unparse_suite(module.suite());
        generator.generate()
    }

    #[test]
    fn recovered_parameters_have_one_positional_separator() {
        let source = "
def f(a, **kw, b, /):
    pass
"
        .trim();
        let parsed = ruff_python_parser::parse_unchecked(source, ParseOptions::from(Mode::Module))
            .try_into_module()
            .unwrap();
        let indentation = Indentation::default();
        let mut generator = Generator::new(&indentation, LineEnding::Lf);
        generator.unparse_suite(parsed.suite());
        assert_eq!(generator.generate(), source);
    }

    /// Like [`round_trip`] but configure the [`Generator`] with the requested
    /// `indentation`, `line_ending` and `unparse_mode` settings.
    fn round_trip_with(
        indentation: &Indentation,
        line_ending: LineEnding,
        unparse_mode: UnparseMode,
        contents: &str,
    ) -> String {
        let module = parse_module(contents).unwrap();
        let mut generator = Generator::new(indentation, line_ending).with_mode(unparse_mode);
        generator.unparse_suite(module.suite());
        generator.generate()
    }

    fn jupyter_round_trip(contents: &str) -> String {
        let indentation = Indentation::default();
        let line_ending = LineEnding::default();
        let parsed =
            ruff_python_parser::parse(contents, ParseOptions::from(Mode::Ipython)).unwrap();
        let Mod::Module(ModModule { body, .. }) = parsed.into_syntax() else {
            panic!("Source code didn't return ModModule")
        };
        let [stmt] = body.as_slice() else {
            panic!("Expected only one statement in source code")
        };
        let mut generator = Generator::new(&indentation, line_ending);
        generator.unparse_stmt(stmt);
        generator.generate()
    }

    /// Parses Cython and regenerates it from the AST.
    fn cython_generate(contents: &str) -> String {
        let indentation = Indentation::default();
        let line_ending = LineEnding::default();
        let parsed = ruff_python_parser::parse(contents, ParseOptions::from(Mode::Cython)).unwrap();
        let Mod::Module(ModModule { body, .. }) = parsed.into_syntax() else {
            panic!("Source code didn't return ModModule")
        };
        let mut generator = Generator::new(&indentation, line_ending);
        generator.unparse_suite(&body);
        generator.generate()
    }

    #[test]
    fn cython_for_from_preserves_bound_parentheses() {
        for header in [
            "for i from (a if flag else b) <= i < (c if flag else d) by (e if flag else f):",
            "for (a or b) <= i < (c and d) by (e < f):",
        ] {
            let source = format!("{header}\n    pass");
            let generated = cython_generate(&source);
            assert_eq!(generated, source);
            assert!(
                ruff_python_parser::parse(&generated, ParseOptions::from(Mode::Cython)).is_ok()
            );
        }
    }

    #[test]
    fn codegen_separates_adjacent_c_address_operators() {
        let parsed = ruff_python_parser::parse("& &x", ParseOptions::from(Mode::Cython)).unwrap();
        let Mod::Module(ModModule { body, .. }) = parsed.into_syntax() else {
            panic!("Source code didn't return ModModule");
        };
        let [Stmt::Expr(expr)] = body.as_slice() else {
            panic!("Expected an expression statement");
        };
        assert!(matches!(expr.value.as_ref(), Expr::CAddressOf(_)));

        let indentation = Indentation::default();
        let generated = Generator::new(&indentation, LineEnding::default()).expr(&expr.value);
        assert_eq!(generated, "& &x");
        assert!(ruff_python_parser::parse(&generated, ParseOptions::from(Mode::Cython)).is_ok());
    }

    #[test]
    fn unparse_cimports() {
        assert_eq!(cython_generate("cimport x"), "cimport x");
        assert_eq!(
            cython_generate("cimport x.y as z, a"),
            "cimport x.y as z, a"
        );
        assert_eq!(cython_generate("from m cimport x"), "from m cimport x");
        assert_eq!(
            cython_generate("from m.n cimport a as b, c"),
            "from m.n cimport a as b, c"
        );
        assert_eq!(cython_generate("from . cimport x"), "from . cimport x");
        assert_eq!(
            cython_generate("from ..pkg cimport x"),
            "from ..pkg cimport x"
        );
    }

    #[test]
    fn unparse_nested_cpp_classes() {
        let source = r#"cdef extern from "types.h":
    cdef cppclass Outer:
        cppclass Inner:
            cppclass Deep:
                pass
        cppclass Forward
    cdef cppclass Sibling:
        pass
cdef cppclass After:
    pass"#;
        assert_eq!(cython_generate(source), source);
    }

    #[test]
    fn unparse_calling_convention_where_written() {
        let source = r#"cdef extern from *:
    int (__cdecl *handler)(int)
    ctypedef void (__stdcall *callback)(int)
    int __stdcall direct(int)"#;
        assert_eq!(cython_generate(source), source);
    }

    #[test]
    fn unparse_c_declarations() {
        assert_eq!(cython_generate("cdef int x = 1"), "cdef int x = 1");
        assert_eq!(cython_generate("cdef int ps, as"), "cdef int ps, as");
        assert_eq!(
            cython_generate("cdef inline inline int f()"),
            "cdef inline inline int f()"
        );
        assert_eq!(
            cython_generate("cdef inline inline int f():\n    return 1"),
            "cdef inline inline int f():\n    return 1"
        );
        assert_eq!(cython_generate("cdef:\n    int x"), "cdef:\n    int x");
        let repeated = format!("cdef {}int f()", "inline ".repeat(256));
        assert_eq!(cython_generate(&repeated), repeated);
        assert_eq!(
            cython_generate("cdef class Foo:\n    cdef int x"),
            "cdef class Foo:\n    cdef int x"
        );
        assert_eq!(
            cython_generate("cdef public readonly_name"),
            "cdef public readonly_name"
        );
        assert_eq!(cython_generate("cdef int *a, b[4]"), "cdef int *a, b[4]");
        assert_eq!(
            cython_generate("ctypedef void (*cb)(void*) noexcept nogil"),
            "ctypedef void (*cb)(void *) noexcept nogil"
        );
        assert_eq!(
            cython_generate("cdef int divide(int a, int b) except? -1 nogil:\n    pass"),
            "cdef int divide(int a, int b) except? -1 nogil:\n    pass"
        );
    }

    #[test]
    fn unparse_cython_keyword_attribute() {
        assert_eq!(
            cython_generate("value.ps = value.as = 0"),
            "value.ps = value.as = 0"
        );
    }

    #[test]
    fn unparse_cython_except_comma_target() {
        for source in [
            "try:\n    pass\nexcept ValueError, error:\n    pass",
            "try:\n    pass\nexcept (KeyError, IndexError), c[0]:\n    pass",
            "try:\n    pass\nexcept ValueError, self.error:\n    pass",
            "try:\n    pass\nexcept ValueError, (a, b):\n    pass",
        ] {
            assert_eq!(cython_generate(source), source);
        }
    }

    /// `**p` is a single token that means two pointers, so the two spellings have to stay apart.
    #[test]
    fn unparse_c_pointer_spellings() {
        assert_eq!(cython_generate("cdef char **argv"), "cdef char **argv");
        assert_eq!(cython_generate("cdef char* *argv"), "cdef char * *argv");
        assert_eq!(cython_generate("cdef int ** const p"), "cdef int **const p");
    }

    /// The AST records `const` and `volatile` as two flags, and the sign and length keywords as
    /// two more, so the order the source wrote them in is lost and both orders normalise to one
    /// spelling. A formatter that needs the original order has to read the tokens.
    #[test]
    fn unparse_c_type_keyword_order_is_normalized() {
        assert_eq!(
            cython_generate("cdef const volatile char *a"),
            "cdef const volatile char *a"
        );
        assert_eq!(
            cython_generate("cdef volatile const char *b"),
            "cdef const volatile char *b"
        );
        assert_eq!(
            cython_generate("cdef unsigned long x"),
            "cdef unsigned long x"
        );
        assert_eq!(
            cython_generate("cdef long unsigned y"),
            "cdef unsigned long y"
        );
        assert_eq!(cython_generate("cdef unsigned z"), "cdef unsigned z");
    }

    /// Extension-type options may be written in any order, and unlike the type keywords above the
    /// order is recoverable from the identifiers' positions, so it is preserved.
    #[test]
    fn unparse_c_class_option_order_is_preserved() {
        assert_eq!(
            cython_generate("cdef extern class m.C [object S, type T]:\n    pass"),
            "cdef extern class m.C [object S, type T]:\n    pass"
        );
        assert_eq!(
            cython_generate("cdef extern class m.C [type T, object S]:\n    pass"),
            "cdef extern class m.C [type T, object S]:\n    pass"
        );
    }

    #[test]
    fn unparse_c_expressions() {
        assert_eq!(
            cython_generate("x = ``value``.strip()"),
            "x = ``value``.strip()"
        );
        assert_eq!(cython_generate("x = `(value,)`"), "x = `(value,)`");
        assert_eq!(cython_generate("x = <int>y"), "x = <int>y");
        assert_eq!(cython_generate("x = <object?>y"), "x = <object?>y");
        assert_eq!(cython_generate("x = (<int>y).z"), "x = (<int>y).z");
        assert_eq!(cython_generate("x = <int>y + 1"), "x = <int>y + 1");
        assert_eq!(cython_generate("x = sizeof(int*)"), "x = sizeof(int *)");
        assert_eq!(cython_generate("x = sizeof(y)"), "x = sizeof(y)");
        assert_eq!(
            cython_generate("x = (sizeof(int))[0]"),
            "x = (sizeof(int))[0]"
        );
        assert_eq!(cython_generate("x = (sizeof(y)).z"), "x = (sizeof(y)).z");
        assert_eq!(cython_generate("x = -sizeof(y)"), "x = -sizeof(y)");
        assert_eq!(cython_generate("x = (&y)[0]"), "x = (&y)[0]");
        assert_eq!(cython_generate("x = &y"), "x = &y");
        assert_eq!(cython_generate("x = NULL"), "x = NULL");
        assert_eq!(
            cython_generate("x = new vector[int](3)"),
            "x = new vector[int](3)"
        );
    }

    /// A C width suffix changes the literal's C type, so dropping it would change the program.
    #[test]
    fn unparse_c_integer_suffixes() {
        assert_eq!(cython_generate("cdef long x = 1UL"), "cdef long x = 1UL");
        assert_eq!(cython_generate("cdef long x = 1LL"), "cdef long x = 1LL");
        assert_eq!(cython_generate("cdef long x = 1u"), "cdef long x = 1U");
    }

    /// C character literals keep their escapes unresolved, so the text goes back out as it came in
    /// and only the quote is chosen.
    #[test]
    fn unparse_c_char_literals() {
        assert_eq!(cython_generate("x = c'x'"), "x = c'x'");
        assert_eq!(cython_generate("x = C'y'"), "x = c'y'");
        assert_eq!(cython_generate(r"x = c'\n'"), r"x = c'\n'");
        assert_eq!(cython_generate(r#"x = c"'""#), r#"x = c"'""#);
    }

    #[test]
    fn unparse_cython_string_prefixes() {
        assert_eq!(cython_generate("x = u'a'"), "x = u'a'");
        assert_eq!(cython_generate("x = b'a'"), "x = b'a'");
        assert_eq!(cython_generate("x = ru'a'"), "x = ru'a'");
        assert_eq!(cython_generate("x = ur'a'"), "x = ur'a'");
    }

    /// A `def` function in a `.pyx` file may give a parameter a C type.
    #[test]
    fn unparse_cython_def_parameters() {
        assert_eq!(
            cython_generate("def f(int x):\n    pass"),
            "def f(int x):\n    pass"
        );
        assert_eq!(
            cython_generate("def f(int *x):\n    pass"),
            "def f(int *x):\n    pass"
        );
        assert_eq!(
            cython_generate("def f(dict d not None):\n    pass"),
            "def f(dict d not None):\n    pass"
        );
    }

    /// Cython's legacy inequality operator. The lexer does not produce a `<>` token today, so the
    /// only way to reach this arm is to build the node directly.
    #[cfg(test)]
    macro_rules! assert_round_trip {
        ($contents:expr) => {
            assert_eq!(
                round_trip($contents),
                $contents.replace('\n', LineEnding::default().as_str())
            );
        };
    }

    #[test]
    fn unparse_magic_commands() {
        assert_eq!(
            jupyter_round_trip("%matplotlib inline"),
            "%matplotlib inline"
        );
        assert_eq!(
            jupyter_round_trip("%matplotlib \\\n  inline"),
            "%matplotlib   inline"
        );
        assert_eq!(jupyter_round_trip("dir = !pwd"), "dir = !pwd");
    }

    #[test]
    fn unparse() {
        assert_round_trip!("{i for i in b async for i in a if await i for b in i}");
        assert_round_trip!("f(**x)");
        assert_round_trip!("{**x}");
        assert_round_trip!("f(**([] or 5))");
        assert_round_trip!(r#"my_function(*[1], *[2], **{"three": 3}, **{"four": "four"})"#);
        assert_round_trip!("{**([] or 5)}");
        assert_round_trip!("del l[0]");
        assert_round_trip!("del obj.x");
        assert_round_trip!("a @ b");
        assert_round_trip!("a @= b");
        assert_round_trip!("x.foo");
        assert_round_trip!("return await (await bar())");
        assert_round_trip!("(5).foo");
        assert_round_trip!(r#"our_dict = {"a": 1, **{"b": 2, "c": 3}}"#);
        assert_round_trip!(r"j = [1, 2, 3]");
        assert_round_trip!(
            r#"def test(a1, a2, b1=j, b2="123", b3={}, b4=[]):
    pass"#
        );
        assert_round_trip!("a @ b");
        assert_round_trip!("a @= b");
        assert_round_trip!("[1, 2, 3]");
        assert_round_trip!("foo(1)");
        assert_round_trip!("foo(1, 2)");
        assert_round_trip!("foo(x for x in y)");
        assert_round_trip!("foo([x for x in y])");
        assert_round_trip!("foo([(x := 2) for x in y])");
        assert_round_trip!("x = yield 1");
        assert_round_trip!("return (yield 1)");
        assert_round_trip!("lambda: (1, 2, 3)");
        assert_round_trip!("return 3 and 4");
        assert_round_trip!("return 3 or 4");
        assert_round_trip!("yield from some()");
        assert_round_trip!(r#"assert (1, 2, 3), "msg""#);
        assert_round_trip!("import ast");
        assert_round_trip!("import operator as op");
        assert_round_trip!("from math import floor");
        assert_round_trip!("from .. import foobar");
        assert_round_trip!("from ..aaa import foo, bar as bar2");
        assert_round_trip!(r#"return f"functools.{qualname}({', '.join(args)})""#);
        assert_round_trip!(r#"my_function(*[1], *[2], **{"three": 3}, **{"four": "four"})"#);
        assert_round_trip!(r#"our_dict = {"a": 1, **{"b": 2, "c": 3}}"#);
        assert_round_trip!("f(**x)");
        assert_round_trip!("{**x}");
        assert_round_trip!("f(**([] or 5))");
        assert_round_trip!("{**([] or 5)}");
        assert_round_trip!(r#"return f"functools.{qualname}({', '.join(args)})""#);
        assert_round_trip!(
            r#"class TreeFactory(*[FactoryMixin, TreeBase], **{"metaclass": Foo}):
    pass"#
        );
        assert_round_trip!(
            r"class Foo(Bar, object):
    pass"
        );
        assert_round_trip!(
            r"class Foo[T]:
    pass"
        );
        assert_round_trip!(
            r"class Foo[T](Bar):
    pass"
        );
        assert_round_trip!(
            r"class Foo[*Ts]:
    pass"
        );
        assert_round_trip!(
            r"class Foo[**P]:
    pass"
        );
        assert_round_trip!(
            r"class Foo[T, U, *Ts, **P]:
    pass"
        );
        assert_round_trip!(
            r"def f() -> (int, str):
    pass"
        );
        assert_round_trip!("[await x async for x in y]");
        assert_round_trip!("[await i for i in b if await c]");
        assert_round_trip!("(await x async for x in y)");
        assert_round_trip!(
            r#"async def read_data(db):
    async with connect(db) as db_cxn:
        data = await db_cxn.fetch("SELECT foo FROM bar;")
    async for datum in data:
        if quux(datum):
            return datum"#
        );
        assert_round_trip!(
            r"def f() -> (int, int):
    pass"
        );
        assert_round_trip!(
            r"def test(a, b, /, c, *, d, **kwargs):
    pass"
        );
        assert_round_trip!(
            r"def test(a=3, b=4, /, c=7):
    pass"
        );
        assert_round_trip!(
            r"def test(a, b=4, /, c=8, d=9):
    pass"
        );
        assert_round_trip!(
            r"def test[T]():
    pass"
        );
        assert_round_trip!(
            r"def test[*Ts]():
    pass"
        );
        assert_round_trip!(
            r"def test[**P]():
    pass"
        );
        assert_round_trip!(
            r"def test[T, U, *Ts, **P]():
    pass"
        );
        assert_round_trip!(
            r"def call(*popenargs, timeout=None, **kwargs):
    pass"
        );
        assert_round_trip!(
            r"@functools.lru_cache(maxsize=None)
def f(x: int, y: int) -> int:
    return x + y"
        );
        assert_round_trip!(
            r"try:
    pass
except Exception as e:
    pass"
        );
        assert_round_trip!(
            r"try:
    pass
except* Exception as e:
    pass"
        );
        assert_round_trip!(
            r"match x:
    case [1, 2, 3]:
        return 2
    case shape.Point(Empty(), y=other):
        return other
    case 4 as y:
        return y"
        );
        assert_round_trip!(
            r"type X = int
type Y = str"
        );
        assert_eq!(round_trip(r"x = (1, 2, 3)"), r"x = 1, 2, 3");
        assert_eq!(round_trip(r"x = (1, (2, 3))"), r"x = 1, (2, 3)");
        assert_eq!(round_trip(r"-(1) + ~(2) + +(3)"), r"-1 + ~2 + +3");
        assert_round_trip!(
            r"def f():

    def f():
        pass"
        );
        assert_round_trip!(
            r"@foo
def f():

    @foo
    def f():
        pass"
        );

        assert_round_trip!(
            r"@foo
class Foo:

    @foo
    def f():
        pass"
        );

        assert_round_trip!(r"[lambda n: n for n in range(10)]");
        assert_round_trip!(r"[n[0:2] for n in range(10)]");
        assert_round_trip!(r"[n[0] for n in range(10)]");
        assert_round_trip!(r"[(n, n * 2) for n in range(10)]");
        assert_round_trip!(r"[1 if n % 2 == 0 else 0 for n in range(10)]");
        assert_round_trip!(r"[n % 2 == 0 or 0 for n in range(10)]");
        assert_round_trip!(r"[(n := 2) for n in range(10)]");
        assert_round_trip!(r"((n := 2) for n in range(10))");
        assert_round_trip!(r"[n * 2 for n in range(10)]");
        assert_round_trip!(r"{n * 2 for n in range(10)}");
        assert_round_trip!(r"{i: n * 2 for i, n in enumerate(range(10))}");
        assert_round_trip!(
            "class SchemaItem(NamedTuple):
    fields: ((\"property_key\", str),)"
        );
        assert_round_trip!(
            "def func():
    return (i := 1)"
        );
        assert_round_trip!("yield (i := 1)");
        assert_round_trip!("x = (i := 1)");
        assert_round_trip!("x += (i := 1)");

        // Type aliases
        assert_round_trip!(r"type Foo = int | str");
        assert_round_trip!(r"type Foo[T] = list[T]");
        assert_round_trip!(r"type Foo[*Ts] = ...");
        assert_round_trip!(r"type Foo[**P] = ...");
        assert_round_trip!(r"type Foo[T = int] = list[T]");
        assert_round_trip!(r"type Foo[*Ts = int] = ...");
        assert_round_trip!(r"type Foo[*Ts = *int] = ...");
        assert_round_trip!(r"type Foo[**P = int] = ...");
        assert_round_trip!(r"type Foo[T, U, *Ts, **P] = ...");
        // https://github.com/astral-sh/ruff/issues/6498
        assert_round_trip!(r"f(a=1, *args, **kwargs)");
        assert_round_trip!(r"f(*args, a=1, **kwargs)");
        assert_round_trip!(r"f(*args, a=1, *args2, **kwargs)");
        assert_round_trip!("class A(*args, a=2, *args2, **kwargs):\n    pass");
    }

    #[test]
    fn quote() {
        assert_round_trip!(r#""hello""#);
        assert_round_trip!(r"'hello'");
        assert_round_trip!(r"u'hello'");
        assert_round_trip!(r"r'hello'");
        assert_round_trip!(r"b'hello'");
        assert_round_trip!(r#"b"hello""#);
        assert_round_trip!(r"f'hello'");
        assert_round_trip!(r#"f"hello""#);
        assert_eq!(round_trip(r#"("abc" "def" "ghi")"#), r#""abc" "def" "ghi""#);
        assert_eq!(round_trip(r#""he\"llo""#), r#"'he"llo'"#);
        assert_eq!(round_trip(r#"b"he\"llo""#), r#"b'he"llo'"#);
        assert_eq!(round_trip(r#"f"abc{'def'}{1}""#), r#"f"abc{'def'}{1}""#);
        assert_round_trip!(r#"f'abc{"def"}{1}'"#);
    }

    /// test all of the valid string literal prefix and quote combinations from
    /// <https://docs.python.org/3/reference/lexical_analysis.html#string-and-bytes-literals>
    ///
    /// Note that the numeric ids on the input/output and quote fields prevent name conflicts from
    /// the `test_matrix` but are otherwise unnecessary
    #[test_case::test_matrix(
        [
            ("r", "r", 0),
            ("u", "u", 1),
            ("R", "R", 2),
            ("U", "u", 3), // case not tracked
            ("f", "f", 4),
            ("F", "f", 5),   // f case not tracked
            ("fr", "rf", 6), // r before f
            ("Fr", "rf", 7), // f case not tracked, r before f
            ("fR", "Rf", 8), // r before f
            ("FR", "Rf", 9), // f case not tracked, r before f
            ("rf", "rf", 10),
            ("rF", "rf", 11), // f case not tracked
            ("Rf", "Rf", 12),
            ("RF", "Rf", 13), // f case not tracked
            // bytestrings
            ("b", "b", 14),
            ("B", "b", 15),   // b case
            ("br", "rb", 16), // r before b
            ("Br", "rb", 17), // b case, r before b
            ("bR", "Rb", 18), // r before b
            ("BR", "Rb", 19), // b case, r before b
            ("rb", "rb", 20),
            ("rB", "rb", 21), // b case
            ("Rb", "Rb", 22),
            ("RB", "Rb", 23), // b case
        ],
        [("\"", 0), ("'",1), ("\"\"\"", 2), ("'''", 3)],
        ["hello", "{hello} {world}"]
    )]
    fn prefix_quotes((inp, out, _id): (&str, &str, u8), (quote, _id2): (&str, u8), base: &str) {
        let input = format!("{inp}{quote}{base}{quote}");
        let output = format!("{out}{quote}{base}{quote}");
        assert_eq!(round_trip(&input), output);
    }

    #[test]
    fn raw() {
        assert_round_trip!(r#"r"a\.b""#); // https://github.com/astral-sh/ruff/issues/9663
        assert_round_trip!(r#"R"a\.b""#);
    }

    #[test]
    fn self_documenting_fstring() {
        assert_round_trip!(r#"f"{ chr(65)  =   }""#);
        assert_round_trip!(r#"f"{ chr(65)  =   !s}""#);
        assert_round_trip!(r#"f"{ chr(65)  =   !r}""#);
        assert_round_trip!(r#"f"{ chr(65)  =   :#x}""#);
        assert_round_trip!(r#"f"{  ( chr(65)  ) = }""#);
        assert_round_trip!(r#"f"{a=!r:0.05f}""#);
        // https://github.com/astral-sh/ruff/issues/18742
        assert_eq!(
            round_trip(
                r#"
f"{1=
}"
"#
            ),
            r#"
f"{1=
}"
"#
            .trim()
        );
    }

    #[test]
    fn implicit_string_concatenation() {
        assert_round_trip!(r#""first" "second" "third""#);
        assert_round_trip!(r#"b"first" b"second" b"third""#);
        assert_round_trip!(r#""first" "second" f"third {var}""#);
    }

    #[test]
    fn indent() {
        assert_eq!(
            round_trip(
                r"
if True:
  pass
"
                .trim(),
            ),
            r"
if True:
    pass
"
            .trim()
            .replace('\n', LineEnding::default().as_str())
        );
    }

    #[test]
    fn set_indent() {
        assert_eq!(
            round_trip_with(
                &Indentation::new("    ".to_string()),
                LineEnding::default(),
                UnparseMode::Default,
                r"
if True:
  pass
"
                .trim(),
            ),
            r"
if True:
    pass
"
            .trim()
            .replace('\n', LineEnding::default().as_str())
        );
        assert_eq!(
            round_trip_with(
                &Indentation::new("  ".to_string()),
                LineEnding::default(),
                UnparseMode::Default,
                r"
if True:
  pass
"
                .trim(),
            ),
            r"
if True:
  pass
"
            .trim()
            .replace('\n', LineEnding::default().as_str())
        );
        assert_eq!(
            round_trip_with(
                &Indentation::new("\t".to_string()),
                LineEnding::default(),
                UnparseMode::Default,
                r"
if True:
  pass
"
                .trim(),
            ),
            r"
if True:
	pass
"
            .trim()
            .replace('\n', LineEnding::default().as_str())
        );
    }

    #[test]
    fn set_line_ending() {
        assert_eq!(
            round_trip_with(
                &Indentation::default(),
                LineEnding::Lf,
                UnparseMode::Default,
                "if True:\n    print(42)",
            ),
            "if True:\n    print(42)",
        );

        assert_eq!(
            round_trip_with(
                &Indentation::default(),
                LineEnding::CrLf,
                UnparseMode::Default,
                "if True:\n    print(42)",
            ),
            "if True:\r\n    print(42)",
        );

        assert_eq!(
            round_trip_with(
                &Indentation::default(),
                LineEnding::Cr,
                UnparseMode::Default,
                "if True:\n    print(42)",
            ),
            "if True:\r    print(42)",
        );
    }

    #[test_case::test_case(r#""'hello'""#, r#""'hello'""# ; "basic str ignored")]
    #[test_case::test_case(r#"b"'hello'""#, r#"b"'hello'""# ; "basic bytes ignored")]
    #[test_case::test_case(r#""hello""#, "'hello'" ; "basic str single")]
    #[test_case::test_case(r#"b"hello""#, "b'hello'" ; "basic bytes single")]
    #[test_case::test_case("'hello'", "'hello'"  ; "remain str single")]
    #[test_case::test_case(r#"x: list["str"]"#, "x: list['str']" ; "type ann single")]
    #[test_case::test_case(r#"f"hello""#, "f'hello'" ; "basic fstring single")]
    fn ast_unparse_quote(inp: &str, out: &str) {
        let got = round_trip_with(
            &Indentation::default(),
            LineEnding::default(),
            UnparseMode::AstUnparse,
            inp,
        );
        assert_eq!(got, out);
    }

    #[test_case::test_case("a,", "(a,)" ; "basic single")]
    #[test_case::test_case("a, b", "(a, b)" ; "basic multi")]
    #[test_case::test_case("x = a,", "x = (a,)" ; "basic assign single")]
    #[test_case::test_case("x = a, b", "x = (a, b)" ; "basic assign multi")]
    #[test_case::test_case("a, (b, c)", "(a, (b, c))" ; "nested")]
    fn ast_tuple_parentheses(inp: &str, out: &str) {
        let got = round_trip_with(
            &Indentation::default(),
            LineEnding::default(),
            UnparseMode::AstUnparse,
            inp,
        );
        assert_eq!(got, out);
    }
}
