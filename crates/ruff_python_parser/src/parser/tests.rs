use std::assert_matches;

use ruff_python_ast::comparable::ComparableStmt;
use ruff_python_ast::statement_visitor::{self, StatementVisitor};
use ruff_python_ast::token::TokenKind;
use ruff_python_ast::visitor::{
    self, Visitor,
    source_order::SourceOrderVisitor,
    transformer::{self, Transformer},
};
use ruff_python_ast::{
    self as ast, CDeclarator, CDefKind, CExceptionKind, CGilState, CLongness, CSignedness, CType,
    CVisibility, CmpOp, Expr, InterpolatedStringElement, IpyEscapeKind, Number, Stmt, Suite,
};
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

use crate::{
    InterpolatedStringErrorType, LexicalErrorType, Mode, ParseError, ParseErrorType, ParseOptions,
    parse, parse_cells_unchecked, parse_expression, parse_module, parse_unchecked,
};

#[derive(Default)]
struct StatementSummary {
    declarations: Vec<String>,
    passes: usize,
}

impl<'a> StatementVisitor<'a> for StatementSummary {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::CDecl(declaration) => self.declarations.extend(
                declaration
                    .payload
                    .declarators
                    .iter()
                    .filter_map(CDeclarator::name)
                    .map(|name| name.as_str().to_string()),
            ),
            Stmt::CFunctionDef(function) => {
                if let Some(name) = function.payload.declarator.name() {
                    self.declarations.push(name.as_str().to_string());
                }
            }
            Stmt::Pass(_) => self.passes += 1,
            _ => {}
        }
        statement_visitor::walk_stmt(self, stmt);
    }
}

#[test]
fn yield_recovery_reports_errors_in_source_order() {
    let source = "def f():\n    yield if flag\n";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::Module));

    assert!(
        matches!(
            parsed.errors(),
            [
                ParseError {
                    error: ParseErrorType::UnparenthesizedYieldExpression,
                    location: yield_range,
                },
                ParseError {
                    error: ParseErrorType::ExpectedToken {
                        expected: TokenKind::Else,
                        ..
                    },
                    location: else_range,
                },
            ] if yield_range.start() < else_range.start()
        ),
        "{:?}",
        parsed.errors()
    );
}

#[test]
fn test_modes() {
    let source = "a[0][1][2][3][4]";

    assert!(parse(source, ParseOptions::from(Mode::Expression)).is_ok());
    assert!(parse(source, ParseOptions::from(Mode::Module)).is_ok());
    assert!(parse(source, ParseOptions::from(Mode::Cython)).is_ok());
    assert!(parse("cdef int value", ParseOptions::from(Mode::Cython)).is_ok());
}

/// Parses `source` as Cython, asserting that it contains no syntax errors.
fn parse_cython(source: &str) -> Suite {
    parse(source, ParseOptions::from(Mode::Cython))
        .unwrap_or_else(|error| panic!("Failed to parse Cython source: {error}"))
        .try_into_module()
        .expect("Cython mode should produce a module")
        .into_suite()
}

/// Parses `source` as Cython and returns its single statement.
fn parse_cython_stmt(source: &str) -> Stmt {
    let mut suite = parse_cython(source);
    assert_eq!(
        suite.len(),
        1,
        "Expected exactly one statement in {source:?}"
    );
    suite.pop().expect("Length was just asserted to be one")
}

fn cimport_names(stmt: &Stmt) -> Vec<(String, Option<String>)> {
    let names = match stmt {
        Stmt::CImport(cimport) => &cimport.names,
        Stmt::CImportFrom(cimport_from) => &cimport_from.names,
        other => panic!("Expected a `cimport` statement, got {other:?}"),
    };

    names
        .iter()
        .map(|alias| {
            (
                alias.name.to_string(),
                alias.asname.as_ref().map(ToString::to_string),
            )
        })
        .collect()
}

#[test]
fn cython_cimport() {
    assert_eq!(
        cimport_names(&parse_cython_stmt("cimport x")),
        [("x".to_string(), None)]
    );
    assert_eq!(
        cimport_names(&parse_cython_stmt("cimport x.y as z")),
        [("x.y".to_string(), Some("z".to_string()))]
    );
    assert_eq!(
        cimport_names(&parse_cython_stmt("cimport a, b")),
        [("a".to_string(), None), ("b".to_string(), None)]
    );
}

#[test]
fn cython_cimport_from() {
    let stmt = parse_cython_stmt("from m cimport x");
    assert_eq!(cimport_names(&stmt), [("x".to_string(), None)]);
    let Stmt::CImportFrom(cimport_from) = &stmt else {
        panic!("Expected a `from ... cimport ...` statement, got {stmt:?}");
    };
    assert_eq!(cimport_from.module.as_deref(), Some("m"));
    assert_eq!(cimport_from.level, 0);

    assert_eq!(
        cimport_names(&parse_cython_stmt("from m cimport x as y")),
        [("x".to_string(), Some("y".to_string()))]
    );
    assert_eq!(
        cimport_names(&parse_cython_stmt("from m cimport (a, b)")),
        [("a".to_string(), None), ("b".to_string(), None)]
    );
    assert_eq!(
        cimport_names(&parse_cython_stmt("from m.n cimport (\n    a,\n    b,\n)")),
        [("a".to_string(), None), ("b".to_string(), None)]
    );
}

#[test]
fn cython_relative_cimport_from() {
    let stmt = parse_cython_stmt("from . cimport x");
    let Stmt::CImportFrom(cimport_from) = &stmt else {
        panic!("Expected a `from ... cimport ...` statement, got {stmt:?}");
    };
    assert_eq!(cimport_from.module, None);
    assert_eq!(cimport_from.level, 1);

    let stmt = parse_cython_stmt("from ..pkg cimport x");
    let Stmt::CImportFrom(cimport_from) = &stmt else {
        panic!("Expected a `from ... cimport ...` statement, got {stmt:?}");
    };
    assert_eq!(cimport_from.module.as_deref(), Some("pkg"));
    assert_eq!(cimport_from.level, 2);
}

/// A `from ... import ...` statement in a Cython file is still a plain Python import.
#[test]
fn cython_python_import_is_unaffected() {
    assert_matches!(parse_cython_stmt("import os"), Stmt::Import(_));
    assert_matches!(
        parse_cython_stmt("from os import path"),
        Stmt::ImportFrom(_)
    );
    assert_matches!(
        parse_cython_stmt("from . import sibling"),
        Stmt::ImportFrom(_)
    );
}

/// Returns the source text each statement of `source` covers.
fn cython_stmt_texts(source: &str) -> Vec<&str> {
    parse_cython(source)
        .iter()
        .map(|stmt| &source[stmt.range()])
        .collect()
}

#[test]
fn cython_compile_time_if_in_definition_blocks() {
    let source = "\
cdef extern from *:
    IF COND:
        int x
    ELIF OTHER:
        int y
    ELSE:
        int z
";
    let Stmt::CExtern(extern_block) = parse_cython_stmt(source) else {
        panic!("expected a C extern block");
    };
    let [Stmt::CompileTimeIf(compile_time_if)] = extern_block.body.as_slice() else {
        panic!("expected a compile-time conditional in the extern block");
    };
    assert_matches!(compile_time_if.body.as_slice(), [Stmt::CDecl(_)]);
    assert_matches!(
        compile_time_if.elif_else_clauses.as_slice(),
        [elif_clause, else_clause]
            if matches!(elif_clause.body.as_slice(), [Stmt::CDecl(_)])
                && matches!(else_clause.body.as_slice(), [Stmt::CDecl(_)])
    );

    for source in [
        "cdef struct Point:\n    IF COND:\n        int x\n",
        "cdef cppclass Vector:\n    IF COND:\n        int size\n",
        "cdef:\n    IF COND:\n        int value\n",
    ] {
        let statement = parse_cython_stmt(source);
        let body = match &statement {
            Stmt::CStruct(statement) => statement.body.as_slice(),
            Stmt::CppClass(statement) => statement.body.as_slice(),
            Stmt::CDefBlock(statement) => statement.body.as_slice(),
            other => panic!("expected a native C definition block, got {other:?}"),
        };
        assert_matches!(body, [Stmt::CompileTimeIf(_)]);
    }
}

/// Python 2 tuple-unpacking parameters are out of scope. Their opaque fallback swallows the
/// indented block that belongs to the definition, including nested blocks.
#[test]
fn cython_opaque_blocks() {
    let source = "\
def unpack((left, right)):
    if left:
        return right
import os
";
    assert_eq!(
        cython_stmt_texts(source),
        [
            "def unpack((left, right)):\n    if left:\n        return right",
            "import os"
        ]
    );
    assert_matches!(parse_cython(source)[0], Stmt::COpaque(_));
}

/// The fallback consumes a definition head continued inside brackets as one logical line.
#[test]
fn cython_opaque_spans_whole_logical_line() {
    let source = "\
def unpack(
    (left, right)
):
    return left
cimport x
";
    assert_matches!(
        parse_cython(source)[..],
        [Stmt::COpaque(_), Stmt::CImport(_)]
    );
}

/// A `def` keeps its Python syntax tree even when its parameters are given C types, so that
/// every rule written against [`Stmt::FunctionDef`] keeps working on Cython source.
#[test]
fn cython_typed_signatures_stay_python_functions() {
    for source in [
        "def f(int x):\n    return x\n",
        "def f(x):\n    return x\n",
        "@decorator\ndef f(int x):\n    pass\n",
        "@decorator\ndef f(x):\n    pass\n",
    ] {
        assert_matches!(parse_cython_stmt(source), Stmt::FunctionDef(_));
    }

    let Stmt::FunctionDef(function) = parse_cython_stmt("def f(int x, y):\n    return x\n") else {
        panic!("Expected a function definition");
    };
    let [typed, untyped] = &function.parameters.items[..] else {
        panic!("Expected two parameters");
    };
    assert_eq!(typed.name.id.as_str(), "x");
    assert!(typed.cython.is_some());
    assert_eq!(untyped.name.id.as_str(), "y");
    assert!(untyped.cython.is_none());
}

/// Cython declarations are recognised inside blocks too, not just at module level.
#[test]
fn cython_declaration_nested_in_python_block() {
    let source = "\
def f():
    cdef int x = 1
    return x
";
    let stmt = parse_cython_stmt(source);
    let Stmt::FunctionDef(function) = &stmt else {
        panic!("Expected a function definition, got {stmt:?}");
    };
    assert_matches!(function.body[..], [Stmt::CDecl(_), Stmt::Return(_)]);
}

/// The opaque fallback is driven by Cython syntax, not by parse failures in general, so ordinary
/// malformed Python in a Cython file is still reported as a syntax error.
#[test]
fn cython_reports_syntax_errors() {
    assert!(parse("x = = 1", ParseOptions::from(Mode::Cython)).is_err());
    assert!(parse("for in x:\n    pass\n", ParseOptions::from(Mode::Cython)).is_err());
    assert!(parse("import", ParseOptions::from(Mode::Cython)).is_err());
    assert!(parse("from m cimport", ParseOptions::from(Mode::Cython)).is_err());
}

/// Cython keywords are ordinary identifiers in Python mode.
#[test]
fn cython_keywords_are_identifiers_in_python_mode() {
    assert_matches!(
        parse_module("cimport = 1").unwrap().into_suite()[..],
        [Stmt::Assign(_)]
    );
    assert_matches!(
        parse_module("from m import x").unwrap().into_suite()[..],
        [Stmt::ImportFrom(_)]
    );
    assert!(parse_module("cimport x").is_err());
    assert!(parse_module("cdef int x = 1").is_err());
}

/// Names that are ordinary identifiers in Cython keep their Python meaning.
#[test]
fn cython_contextual_keywords_stay_identifiers() {
    assert_matches!(parse_cython_stmt("include = True"), Stmt::Assign(_));
    assert_matches!(parse_cython_stmt("include(x)"), Stmt::Expr(_));
}

#[test]
fn cython_language_level_3str_is_accepted() {
    let parsed = parse(
        "# cython: language_level=3str\npass",
        ParseOptions::from(Mode::Cython),
    );
    assert!(parsed.is_ok());
}

#[test]
fn cython_python_two_language_level_is_rejected() {
    let error = parse(
        "# cython: language_level=2\npass",
        ParseOptions::from(Mode::Cython),
    )
    .expect_err("Python 2 language level should be rejected");
    assert_eq!(
        error.error,
        ParseErrorType::OtherError(
            "Cython `language_level=2` is not supported because Ruff does not support Python 2"
                .to_string()
        )
    );
}

#[test]
fn cython_python_two_language_level_reports_print_once() {
    let parsed = crate::parse_unchecked(
        "# cython: language_level=2\nprint x\n",
        ParseOptions::from(Mode::Cython),
    );
    assert_eq!(parsed.errors().len(), 1);
}

#[test]
fn test_expr_mode_invalid_syntax1() {
    let source = "first second";
    let error = parse_expression(source).unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_expr_mode_invalid_syntax2() {
    let source = r"first

second
";
    let error = parse_expression(source).unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_expr_mode_invalid_syntax3() {
    let source = r"first

second

third
";
    let error = parse_expression(source).unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_expr_mode_valid_syntax() {
    let source = "first

";
    let parsed = parse_expression(source).unwrap();

    insta::assert_debug_snapshot!(parsed.expr());
}

#[test]
fn test_unicode_aliases() {
    // https://github.com/RustPython/RustPython/issues/4566
    let source = r#"x = "\N{BACKSPACE}another cool trick""#;
    let suite = parse_module(source).unwrap().into_suite();

    insta::assert_debug_snapshot!(suite);
}

#[test]
fn nfkc_normalizes_names() {
    let parsed = parse_expression("𝒞").unwrap();
    let Expr::Name(name) = parsed.expr() else {
        panic!("expected name expression, got {:?}", parsed.expr());
    };

    assert_eq!(name.id.as_str(), "C");
}

#[test]
fn nfkc_normalizes_dotted_names() {
    let suite = parse_module("import 𝒞.𝒟").unwrap().into_suite();
    let [Stmt::Import(import)] = suite.as_slice() else {
        panic!("expected a single import statement, got {suite:?}");
    };
    let [alias] = import.names.as_slice() else {
        panic!("expected a single import alias, got {:?}", import.names);
    };

    assert_eq!(alias.name.id.as_str(), "C.D");
}

#[test]
fn postfix_operations_clear_parenthesized_flag() {
    let is_parenthesized = |source| {
        let mut parser = super::Parser::new(source, ParseOptions::from(Mode::Expression));
        let parsed = parser.parse_conditional_expression_or_higher();
        parsed.is_parenthesized
    };

    assert!(!is_parenthesized("(x).attr"));
    assert!(!is_parenthesized("(x)[0]"));
    assert!(!is_parenthesized("(x)()"));
}

#[test]
fn number_values() {
    let cases = [
        ("1E400", Number::Float(f64::INFINITY)),
        (
            "1E400J",
            Number::Complex {
                real: 0.0,
                imag: f64::INFINITY,
            },
        ),
        (
            "123_456_789_123_456_789_123_456_789_123_456_789",
            Number::Int("123456789123456789123456789123456789".parse().unwrap()),
        ),
        (
            "000_123_456_789_123_456_789_123_456_789_123_456_789J",
            Number::Complex {
                real: 0.0,
                imag: 1.234_567_891_234_567_8e35,
            },
        ),
    ];

    for (source, expected) in cases {
        let parsed = parse_expression(source).unwrap();
        let Expr::NumberLiteral(number) = parsed.expr() else {
            panic!(
                "expected number expression for {source:?}, got {:?}",
                parsed.expr()
            );
        };

        assert_eq!(number.value, expected, "source: {source:?}");
    }
}

#[test]
fn malformed_radix_literals() {
    for source in ["0x", "0o", "0b", "0x_", "0x__1"] {
        assert!(parse_expression(source).is_err(), "source: {source:?}");
    }
}

#[test]
fn interpolated_string_escaped_brace_values() {
    let cases = [
        (r"f'\{{1}}'", r"\{1}"),
        (r"f'\}}'", r"\}"),
        (r"f'\\{{1}}'", r"\{1}"),
        (r"f'\\\{{1}}'", r"\\{1}"),
        (r"t'\{{1}}'", r"\{1}"),
        (r"t'\}}'", r"\}"),
        (r"t'\\{{1}}'", r"\{1}"),
        (r"t'\\\{{1}}'", r"\\{1}"),
        (r"rf'\{{1}}'", r"\{1}"),
        (r"rt'\{{1}}'", r"\{1}"),
    ];

    for (source, expected) in cases {
        let parsed = parse_expression(source).unwrap();
        let elements = match parsed.expr() {
            Expr::FString(string) => &string.as_single_part_fstring().unwrap().elements,
            Expr::TString(string) => &string.as_single_part_tstring().unwrap().elements,
            expression => panic!("expected interpolated string for {source:?}, got {expression:?}"),
        };
        let [InterpolatedStringElement::Literal(literal)] = &**elements else {
            panic!("expected one literal element for {source:?}");
        };

        assert_eq!(&*literal.value, expected, "source: {source:?}");
    }
}

#[test]
fn ipython_escape_command_values() {
    let cases = [
        ("?foo?", IpyEscapeKind::Help, "foo"),
        ("??   foo?", IpyEscapeKind::Help, "foo"),
        ("??   foo  ?", IpyEscapeKind::Help2, "   foo  ?"),
        ("?foo??", IpyEscapeKind::Help2, "foo"),
        ("%foo?", IpyEscapeKind::Help, "%foo"),
        ("%foo??", IpyEscapeKind::Help2, "%foo"),
        ("%%foo???", IpyEscapeKind::Magic2, "foo???"),
        ("!pwd?", IpyEscapeKind::Shell, "pwd?"),
        ("?? \\\n    foo?", IpyEscapeKind::Help, "foo"),
        ("?? \\\r    foo?", IpyEscapeKind::Help, "foo"),
        ("?? \\\r\n    foo?", IpyEscapeKind::Help, "foo"),
    ];

    for (source, expected_kind, expected_value) in cases {
        let suite = parse(source, ParseOptions::from(Mode::Ipython))
            .unwrap()
            .try_into_module()
            .unwrap()
            .into_suite();
        let [Stmt::IpyEscapeCommand(command)] = suite.as_slice() else {
            panic!("expected one IPython escape command for {source:?}, got {suite:?}");
        };

        assert_eq!(command.kind, expected_kind, "source: {source:?}");
        assert_eq!(&*command.value, expected_value, "source: {source:?}");
    }
}

#[test]
fn ipython_escape_command_expression_values() {
    let cases = [
        ("x = !!foo", IpyEscapeKind::Shell, "!foo"),
        ("x = %%foo", IpyEscapeKind::Magic, "%foo"),
    ];

    for (source, expected_kind, expected_value) in cases {
        let suite = parse(source, ParseOptions::from(Mode::Ipython))
            .unwrap()
            .try_into_module()
            .unwrap()
            .into_suite();
        let [Stmt::Assign(assign)] = suite.as_slice() else {
            panic!("expected one assignment for {source:?}, got {suite:?}");
        };
        let Expr::IpyEscapeCommand(command) = assign.value.as_ref() else {
            panic!(
                "expected an IPython escape command for {source:?}, got {:?}",
                assign.value
            );
        };

        assert_eq!(command.kind, expected_kind, "source: {source:?}");
        assert_eq!(&*command.value, expected_value, "source: {source:?}");
    }
}

#[test]
fn test_ipython_escape_commands() {
    let parsed = parse(
        r"
# Normal Python code
(
    a
    %
    b
)

# Dynamic object info
??a.foo
?a.foo
?a.foo?
??a.foo()??

# Line magic
%timeit a = b
%timeit foo(b) % 3
%alias showPath pwd && ls -a
%timeit a =\
  foo(b); b = 2
%matplotlib --inline
%matplotlib \
    --inline

# System shell access
!pwd && ls -a | sed 's/^/\    /'
!pwd \
  && ls -a | sed 's/^/\\    /'
!!cd /Users/foo/Library/Application\ Support/

# Let's add some Python code to make sure that earlier escapes were handled
# correctly and that we didn't consume any of the following code as a result
# of the escapes.
def foo():
    return (
        a
        !=
        b
    )

# Transforms into `foo(..)`
/foo 1 2
;foo 1 2
,foo 1 2

# Indented escape commands
for a in range(5):
    !ls

p1 = !pwd
p2: str = !pwd
foo = %foo \
    bar
bar = %foo?
baz = !pwd?

% foo
foo = %foo  # comment

# Help end line magics
foo?
foo.bar??
foo.bar.baz?
foo[0]??
foo[0][1]?
foo.bar[0].baz[1]??
foo.bar[0].baz[2].egg??
"
        .trim(),
        ParseOptions::from(Mode::Ipython),
    )
    .unwrap();
    insta::assert_debug_snapshot!(parsed.syntax());
}

#[test]
fn re_lexing_preserves_implicit_parentheses() {
    let source = "f\"{x\n";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::ParenthesizedExpression));

    // At EOF the lexer has already popped the f-string and restored the initial nesting
    // level. Re-lexing the newline would discard the missing-quote error.
    assert!(
        parsed
            .tokens()
            .iter()
            .any(|token| token.kind() == TokenKind::NonLogicalNewline)
    );
    assert_eq!(
        parsed.errors(),
        [ParseError {
            error: ParseErrorType::Lexical(LexicalErrorType::FStringError(
                InterpolatedStringErrorType::UnterminatedString,
            )),
            location: TextRange::empty(source.text_len()),
        }]
    );
}

#[test]
fn re_lexing_discards_stale_string_errors() {
    // Let the parser trigger re-lexing, then inspect the lexer errors before the merge.
    let lex_errors = |source: &str| {
        let mut parser = super::Parser::new(source, ParseOptions::from(Mode::Module));
        parser.parse_module();
        let (_, errors) = parser.tokens.finish();
        errors
    };

    // After recovery, `'abc` is part of the triple-quoted f-string.
    let source = r#"f"""{x
'abc
""""#;
    insta::assert_debug_snapshot!(lex_errors(source), @"[]");

    // Here the f-string ends at the newline. The lexer sees `'abc` twice
    // but should only report the unclosed string once.
    let source = r#"f"{x
'abc"#;
    insta::assert_debug_snapshot!(lex_errors(source), @"
    [
        LexicalError {
            error: FStringError(
                UnterminatedString,
            ),
            location: 4..4,
        },
        LexicalError {
            error: UnclosedStringError,
            location: 5..9,
        },
    ]
    ");
}

#[test]
fn test_fstring_expr_inner_line_continuation_and_t_string() {
    let source = r#"f'{\t"i}'"#;

    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_fstring_expr_inner_line_continuation_newline_t_string() {
    let source = r#"f'{\
t"i}'"#;

    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_tstring_fstring_middle() {
    let source = "t'{:{F'{\0}F";
    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_tstring_fstring_middle_fuzzer() {
    let source = "A1[A\u{c}\0:+,>1t'{:f\0:{f\"f\0:\0{fm\0:{f:\u{10}\0\0\0:bb\0{@f>f\u{1}'\0f";
    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn normal_python_unaffected() {
    let src = format!("x = {}1{}", "(".repeat(50), ")".repeat(50));
    parse_module(&src).unwrap();
}

/// The module range of a cell-wise parse matches a whole-source parse, so that offsets in the
/// notebook's trailing newline (for example, past the end of an empty last cell) are inside it.
#[test]
fn cells_module_range_spans_source() {
    // Two cells, `x = 1` and an empty one, each followed by a `\n` separator.
    let source = "x = 1\n\n";
    let ranges = [
        TextRange::new(TextSize::new(0), TextSize::new(5)),
        TextRange::empty(TextSize::new(6)),
    ];

    let parsed = parse_cells_unchecked(source, ranges, &ParseOptions::from(Mode::Ipython));

    assert_eq!(
        parsed.syntax().range(),
        parse_module(source).unwrap().syntax().range()
    );
}

#[cfg(all(
    feature = "stacker",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod stack_growth {
    use std::assert_matches;

    use ruff_python_ast::Stmt;

    use crate::{Mode, ParseOptions, parse_module};

    // Keep recursive ASTs shallow enough for Windows's 1 MiB test-thread stacks.
    const RECURSIVE_AST_TEST_DEPTH: usize = 1_000;

    #[test]
    fn nested_parens_grow_stack() {
        let src = format!("{}1{}", "(".repeat(1_000), ")".repeat(1_000));
        let parsed = stacker::grow(32 * 1024, || parse_module(&src));
        assert!(parsed.is_ok());
    }

    #[test]
    fn deep_nesting_preserves_surrounding_statements() {
        let src = format!(
            "before = 1\n{}1{}\nafter = 2\n",
            "(".repeat(1_000),
            ")".repeat(1_000),
        );
        let parsed = parse_module(&src).unwrap();

        assert_matches!(parsed.suite().first(), Some(Stmt::Assign(_)));
        assert_matches!(parsed.suite().last(), Some(Stmt::Assign(_)));
    }

    #[test]
    fn nested_def_blocks_grow_stack() {
        // Each nested function crosses the suite boundary where the parser rechecks the stack.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::new();
        for i in 0..depth {
            src.push_str(&"\t".repeat(i));
            src.push_str("def f():\n");
        }
        src.push_str(&"\t".repeat(depth));
        src.push_str("pass\n");
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_lists_grow_stack() {
        let src = format!("{}1{}", "[".repeat(1_000), "]".repeat(1_000));
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_calls_grow_stack() {
        let src = format!("x = {}1{}", "f(".repeat(1_000), ")".repeat(1_000));
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_subscripts_grow_stack() {
        let src = format!("x = {}1{}", "a[".repeat(1_000), "]".repeat(1_000));
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_match_patterns_grow_stack() {
        // Deeply parenthesised match patterns — exercises pattern-parsing
        // instrumentation in addition to statement / expression paths.
        let mut src = String::from("match x:\n case ");
        for _ in 0..600 {
            src.push('(');
        }
        src.push('y');
        for _ in 0..600 {
            src.push(')');
        }
        src.push_str(": pass\n");
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_invalid_mapping_pattern_keys_grow_stack() {
        let depth = 512;
        let src = format!(
            "match value:\n    case {}0{}:\n        pass\n",
            "{".repeat(depth),
            ": 0}".repeat(depth)
        );
        let parsed = crate::parse_unchecked(&src, ParseOptions::from(Mode::Module));
        assert!(!parsed.errors().is_empty());
    }

    #[test]
    fn binary_paren_interplay_grows_stack() {
        // `1+(1+(1+(1+...)))` — each level alternates a binary operator and a
        // parenthesised sub-expression, exactly like the pattern described in
        // the tracking issue.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::new();
        for _ in 0..depth {
            src.push_str("1+(");
        }
        src.push('1');
        for _ in 0..depth {
            src.push(')');
        }
        parse_module(&src).unwrap();
    }

    #[test]
    fn right_assoc_pow_chain_grows_stack() {
        // `1**1**1**...**1` — `**` is right-associative, so the right operand
        // is parsed by a recursive `parse_binary_expression_or_higher` call
        // *without* any intervening parentheses or atom nesting. This exercises
        // the binary-expression recursion path directly, unlike the
        // `1+(1+(...))` interplay test which recurses through parenthesised
        // atoms.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::with_capacity(depth * 3 + 1);
        for _ in 0..depth {
            src.push_str("1**");
        }
        src.push('1');
        parse_module(&src).unwrap();
    }

    #[test]
    fn ternary_else_chain_grows_stack() {
        // `1 if 1 else 1 if 1 else ...` — the `else` operand recurses at the
        // conditional layer (`parse_if_expression` -> `orelse`), which is not
        // covered by the binary-expression guard.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::with_capacity(depth * 12 + 1);
        for _ in 0..depth {
            src.push_str("1 if 1 else ");
        }
        src.push('1');
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_lambda_chain_grows_stack() {
        // `lambda: lambda: lambda: ...` — the lambda body recurses at the
        // conditional layer (`parse_lambda_expr` -> body), bypassing the
        // binary-expression guard entirely.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::from("x = ");
        for _ in 0..depth {
            src.push_str("lambda: ");
        }
        src.push('1');
        parse_module(&src).unwrap();
    }

    #[test]
    fn invalid_async_chain_grows_stack() {
        let source = format!("{}x = 1\n", "async ".repeat(5_000));
        let parsed = crate::parse_unchecked(&source, ParseOptions::from(Mode::Module));
        assert!(!parsed.errors().is_empty());
    }

    #[test]
    fn nested_unary_chains_grow_stack() {
        let depth = 300;
        let source = format!("{}1\n", "-~+".repeat(depth));
        parse_module(&source).unwrap();

        let source = format!("{}True\n", "not ".repeat(depth));
        parse_module(&source).unwrap();
    }
}

/// Parses `source` as Cython and returns its single C declaration.
fn parse_cython_decl(source: &str) -> ast::StmtCDecl {
    match parse_cython_stmt(source) {
        Stmt::CDecl(declaration) => declaration,
        other => panic!("Expected a C declaration in {source:?}, got {other:?}"),
    }
}

/// Parses `source` as Cython and returns the base type of its single C declaration.
/// Panics if there is no type.
fn cython_base_type(source: &str) -> &'static CType {
    Box::leak(
        parse_cython_decl(source)
            .payload
            .base_type
            .expect("expected a base type in the declaration"),
    )
}

/// Renders the structure of a declarator, leaving out source positions so that spellings which
/// differ only in whitespace can be compared directly.
fn declarator_shape(declarator: &CDeclarator) -> String {
    match declarator {
        CDeclarator::Name(declarator) => match &declarator.name {
            Some(name) => format!("name({})", name.as_str()),
            None => "name()".to_string(),
        },
        CDeclarator::Pointer(declarator) => {
            let star = if declarator.written_as_double {
                "**"
            } else {
                "*"
            };
            format!("{star}({})", declarator_shape(&declarator.base))
        }
        CDeclarator::Qualified(declarator) => {
            format!("qualified({})", declarator_shape(&declarator.base))
        }
        CDeclarator::Reference(declarator) => {
            format!("&({})", declarator_shape(&declarator.base))
        }
        CDeclarator::Array(declarator) => format!("array({})", declarator_shape(&declarator.base)),
        CDeclarator::Function(declarator) => {
            format!("function({})", declarator_shape(&declarator.base))
        }
        CDeclarator::Grouped(declarator) => {
            format!("grouped({})", declarator_shape(&declarator.inner))
        }
        CDeclarator::Operator(declarator) => format!("operator({})", declarator.op),
    }
}

/// Returns the shape of the single declarator of the declaration in `source`.
fn cython_declarator_shape(source: &str) -> String {
    let declaration = parse_cython_decl(source);
    let [declarator] = &declaration.payload.declarators[..] else {
        panic!("Expected exactly one declarator in {source:?}");
    };
    declarator_shape(declarator)
}

#[test]
fn cython_as_is_an_identifier() {
    let declaration = parse_cython_decl("cdef int ps, as");
    let shapes: Vec<_> = declaration
        .payload
        .declarators
        .iter()
        .map(declarator_shape)
        .collect();
    assert_eq!(shapes, ["name(ps)", "name(as)"]);

    let Stmt::Assign(assignment) = parse_cython_stmt("value.ps = value.as = 0") else {
        panic!("Expected an assignment");
    };
    let [Expr::Attribute(_), Expr::Attribute(attribute)] = &assignment.targets[..] else {
        panic!("Expected two attribute targets");
    };
    assert_eq!(attribute.attr.as_str(), "as");

    assert!(parse_module("value.as = 0").is_err());
    assert!(parse("value.class = 0", ParseOptions::from(Mode::Cython)).is_err());
}

#[test]
fn cython_declarator_wrappers_preserve_the_name_and_function() {
    let declaration = parse_cython_decl("cdef int *value = NULL, (*callback)(int) noexcept nogil");
    let value = &declaration.payload.declarators[0];
    let callback = &declaration.payload.declarators[1];
    assert!(
        value
            .name_declarator()
            .is_some_and(|name| name.default.is_some())
    );
    assert!(value.function().is_none());
    assert_eq!(
        callback.name().map(ast::Identifier::as_str),
        Some("callback")
    );
    assert!(callback.function().is_some_and(|function| function.nogil));
    assert!(callback.exception_spec().is_some());
}

#[test]
fn cython_declarators_distinguish_functions_from_function_pointers() {
    let is_function_declaration = |source| {
        let declaration = parse_cython_decl(source);
        let [declarator] = &declaration.payload.declarators[..] else {
            panic!("Expected exactly one declarator in {source:?}");
        };
        declarator.is_function_declaration()
    };

    assert!(!is_function_declaration("cdef int (*fp)(int)"));
    assert!(is_function_declaration("cdef int *f(int)"));
    assert!(is_function_declaration("cdef int (f)(int)"));
    assert!(is_function_declaration("cdef int identity[T](T value)"));
}

#[test]
fn cython_array_declarator_does_not_start_a_function_body() {
    let parsed = crate::parse_unchecked(
        "cdef int values[3]:\n    pass\ncdef int following\n",
        ParseOptions::from(Mode::Cython),
    );
    assert!(!parsed.errors().is_empty());
    let module = parsed.syntax().as_module().expect("Cython parses a module");
    let [Stmt::COpaque(invalid), Stmt::CDecl(following)] = module.body.as_slice() else {
        panic!("Expected an opaque invalid suite and the following declaration: {module:#?}");
    };
    assert_eq!(invalid.value.as_ref(), "cdef int values[3]:\n    pass");
    assert_eq!(
        declarator_shape(&following.payload.declarators[0]),
        "name(following)"
    );
}

#[test]
fn cython_malformed_nogil_blocks_complete_and_report_errors() {
    let malformed_block =
        "cdef nogil:\n    bint x[i]:\n                return True\n        return False\n";
    // This input previously retried entire malformed suites. Completion at this size guards
    // against that regression, but does not establish an asymptotic complexity bound.
    for mode in [Mode::Cython, Mode::Module] {
        for block_count in [10, 20, 40] {
            let source = malformed_block.repeat(block_count);
            let parsed = crate::parse_unchecked(&source, ParseOptions::from(mode));
            assert_eq!(parsed.syntax().range().end().to_usize(), source.len());
            assert!(!parsed.errors().is_empty());
            if matches!(mode, Mode::Cython) {
                let module = parsed.syntax().as_module().expect("Cython parses a module");
                let [Stmt::COpaque(invalid)] = module.body.as_slice() else {
                    panic!("Expected an opaque suite for invalid indentation: {module:#?}");
                };
                assert_eq!(invalid.value.as_ref(), source.trim_end());
            }
        }
    }
}

#[test]
fn cython_nested_malformed_blocks_recover_following_declaration() {
    for depth in [8, 16, 32] {
        let mut source = String::new();
        for level in 0..depth {
            source.push_str(&"    ".repeat(level));
            source.push_str("cdef nogil:\n");
        }
        source.push_str(&"    ".repeat(depth));
        source.push_str("bint values[3]:\n");
        source.push_str(&"    ".repeat(depth + 1));
        source.push_str("pass\n");
        source.push_str("cdef int following\n");
        let parsed = crate::parse_unchecked(&source, ParseOptions::from(Mode::Cython));
        assert!(!parsed.errors().is_empty());
        let module = parsed.syntax().as_module().expect("Cython parses a module");
        let Some(Stmt::CDecl(following)) = module.body.last() else {
            panic!("Expected the following declaration: {module:#?}");
        };
        assert_eq!(
            declarator_shape(&following.payload.declarators[0]),
            "name(following)"
        );
    }
}

#[test]
fn cython_extern_requires_colon_before_parsing_body() {
    let parsed = crate::parse_unchecked(
        "cdef extern from \"header.h\"\n    int member\ncdef int following\n",
        ParseOptions::from(Mode::Cython),
    );
    assert!(!parsed.errors().is_empty());
    let module = parsed.syntax().as_module().expect("Cython parses a module");
    assert!(
        !module
            .body
            .iter()
            .any(|stmt| matches!(stmt, Stmt::CExtern(_)))
    );
    let Some(Stmt::CDecl(following)) = module.body.last() else {
        panic!("Expected the following declaration: {module:#?}");
    };
    assert_eq!(
        declarator_shape(&following.payload.declarators[0]),
        "name(following)"
    );
}

#[test]
fn cython_compile_time_definitions_are_dispatched_in_c_blocks() {
    let suite = parse_cython(
        "cdef:\n    DEF BLOCK_SIZE = 8\n    IF FLAG:\n        DEF CONDITIONAL_SIZE = 4\n\
         cdef extern from \"header.h\":\n    DEF EXTERN_SIZE = 16\n    IF FLAG:\n        DEF CONDITIONAL_SIZE = 8\n",
    );
    let [Stmt::CDefBlock(def_block), Stmt::CExtern(extern_block)] = suite.as_slice() else {
        panic!("Expected a `cdef` block followed by an extern block");
    };
    assert!(matches!(&def_block.body[0], Stmt::CompileTimeDef(_)));
    assert!(matches!(&extern_block.body[0], Stmt::CompileTimeDef(_)));
    for body in [&def_block.body, &extern_block.body] {
        let Stmt::CompileTimeIf(conditional) = &body[1] else {
            panic!("Expected a compile-time conditional");
        };
        assert_matches!(conditional.body.as_slice(), [Stmt::CompileTimeDef(_)]);
    }
}

#[test]
fn cython_legacy_statements_respect_c_block_context() {
    for (header, statements) in [
        ("cdef:", &["include \"shared.pxi\""][..]),
        (
            "cdef extern from \"header.h\":",
            &["include \"shared.pxi\""][..],
        ),
        (
            "cdef struct S:",
            &["DEF SIZE = 8", "include \"shared.pxi\""][..],
        ),
        (
            "cdef union U:",
            &["DEF SIZE = 8", "include \"shared.pxi\""][..],
        ),
        (
            "cdef cppclass C:",
            &["DEF SIZE = 8", "include \"shared.pxi\""][..],
        ),
    ] {
        for statement in statements {
            for conditional in [false, true] {
                let member = if conditional {
                    format!("    IF FLAG:\n        {statement}\n")
                } else {
                    format!("    {statement}\n")
                };
                let source = format!("{header}\n{member}cdef int following\n");
                let parsed = crate::parse_unchecked(&source, ParseOptions::from(Mode::Cython));
                assert!(
                    !parsed.errors().is_empty(),
                    "Expected diagnostics for {source:?}"
                );
                let module = parsed.syntax().as_module().expect("Cython parses a module");
                let Some(Stmt::CDecl(following)) = module.body.last() else {
                    panic!("Expected the following declaration for {source:?}: {module:#?}");
                };
                assert_eq!(
                    declarator_shape(&following.payload.declarators[0]),
                    "name(following)"
                );
            }
        }
    }
}

#[test]
fn cython_module_legacy_statements_remain_valid() {
    let suite = parse_cython(
        "DEF SIZE = 8\ninclude \"shared.pxi\"\nIF FLAG:\n    include \"conditional.pxi\"\n",
    );
    assert_matches!(
        suite.as_slice(),
        [
            Stmt::CompileTimeDef(_),
            Stmt::CInclude(_),
            Stmt::CompileTimeIf(_)
        ]
    );
    let Stmt::CompileTimeIf(conditional) = &suite[2] else {
        panic!("Expected a compile-time conditional");
    };
    assert_matches!(conditional.body.as_slice(), [Stmt::CInclude(_)]);
}

#[test]
fn cython_cppclass_destructor_and_implicit_inline_member() {
    let source = "cdef extern from \"header.hpp\":\n\
         \x20   cdef cppclass C:\n\
         \x20       void __stdcall ~C()\n\
         \x20       inline int method()\n";
    let stmt = parse_cython_stmt(source);
    let Stmt::CExtern(extern_block) = stmt else {
        panic!("Expected an extern block");
    };
    let [Stmt::CppClass(cpp_class)] = extern_block.body.as_slice() else {
        panic!("Expected a C++ class");
    };
    let [Stmt::CDecl(destructor), Stmt::CDecl(inline_decl)] = cpp_class.body.as_slice() else {
        panic!("Expected a destructor and an inline declaration");
    };
    let Some(name) = destructor.payload.declarators[0].name() else {
        panic!("Expected a named destructor");
    };
    assert_eq!(name.as_str(), "~C");
    assert_eq!(&source[name.range()], "~C");
    assert!(destructor.payload.declarators[0].is_function_declaration());
    assert_eq!(inline_decl.payload.inline_count, 1);
}

#[test]
fn cython_async_keywords_follow_function_body_boundaries() {
    let suite = parse_cython(
        "cdef int await\n\
         cdef int async\n\
         cdef void takes(int await, int async)\n\
         def sync(await):\n\
         \x20   pass\n\
         @decorator\n\
         async def outer(value: int = 1) -> int:\n\
         \x20   await work()\n\
         \x20   def inner(value):\n\
         \x20       await work()\n",
    );
    let [
        Stmt::CDecl(_),
        Stmt::CDecl(_),
        Stmt::CDecl(_),
        Stmt::FunctionDef(sync),
        Stmt::FunctionDef(outer),
    ] = suite.as_slice()
    else {
        panic!("Expected C declarations and a synchronous then decorated async function");
    };
    let [Stmt::Pass(_)] = sync.body.as_slice() else {
        panic!("Expected a synchronous function body");
    };
    let [Stmt::Expr(await_expr), Stmt::FunctionDef(inner)] = outer.body.as_slice() else {
        panic!("Expected an await expression and a nested function");
    };
    let [Stmt::Expr(inner_await_expr)] = inner.body.as_slice() else {
        panic!("Expected an await expression in the nested function");
    };
    assert!(!sync.is_async);
    assert!(outer.is_async);
    assert!(matches!(await_expr.value.as_ref(), Expr::Await(_)));
    assert!(matches!(inner_await_expr.value.as_ref(), Expr::Await(_)));
    assert!(!inner.is_async);

    assert!(
        parse(
            "async def invalid(await):\n    pass\n",
            ParseOptions::from(Mode::Cython)
        )
        .is_err()
    );
    assert!(
        parse(
            "async def outer():\n    def invalid(await):\n        pass\n",
            ParseOptions::from(Mode::Cython)
        )
        .is_err()
    );
}

#[test]
fn statement_visitor_walks_c_block_bodies() {
    let suite = parse_cython(
        "cdef extern from \"header.h\":\n\
         \x20   cdef object make():\n\
         \x20       if True:\n\
         \x20           pass\n\
         cdef struct S:\n\
         \x20   IF FLAG:\n\
         \x20       int value\n\
         cdef cppclass C:\n\
         \x20   void run():\n\
         \x20       if True:\n\
         \x20           pass\n",
    );
    let mut visitor = StatementSummary::default();
    statement_visitor::walk_body(&mut visitor, &suite);
    assert_eq!(visitor.declarations, ["make", "value", "run"]);
    assert_eq!(visitor.passes, 2);
}

/// Where the `*` sits relative to the surrounding spaces carries no meaning.
#[test]
fn cython_pointer_spellings_agree() {
    for source in ["cdef int *a", "cdef int* a", "cdef int * a", "cdef int*a"] {
        assert_eq!(cython_declarator_shape(source), "*(name(a))", "{source}");
    }

    assert_eq!(cython_declarator_shape("cdef int **a"), "**(*(name(a)))");
}

/// One base type may introduce several names, each with its own declarator.
#[test]
fn cython_declaration_has_one_base_type_per_declarator_list() {
    let declaration = parse_cython_decl("cdef int *a, b[10], c = 3");
    let shapes: Vec<_> = declaration
        .payload
        .declarators
        .iter()
        .map(declarator_shape)
        .collect();
    assert_eq!(shapes, ["*(name(a))", "array(name(b))", "name(c)"]);

    // A trailing comma before the end of the line is allowed.
    assert_eq!(
        parse_cython_decl("cdef int a, b,")
            .payload
            .declarators
            .len(),
        2
    );
}

/// The sign and width keywords may stand on their own, because C then implies `int`.
#[test]
fn cython_base_type_sign_and_longness() {
    let CType::Name(base_type) = cython_base_type("cdef unsigned long long n") else {
        panic!("Expected a named base type");
    };
    assert_eq!(base_type.signedness, CSignedness::Unsigned);
    assert_eq!(base_type.longness, CLongness::LongLong);
    assert_eq!(base_type.name, None);
    assert!(base_type.is_basic);

    let CType::Name(base_type) = cython_base_type("cdef short int s") else {
        panic!("Expected a named base type");
    };
    assert_eq!(base_type.longness, CLongness::Short);
    assert_eq!(
        base_type.name.as_ref().map(ast::Identifier::as_str),
        Some("int")
    );

    let CType::Name(base_type) = cython_base_type("cdef double complex z") else {
        panic!("Expected a named base type");
    };
    assert!(base_type.is_complex);
}

/// The typedefs Cython knows about without a declaration behave like its own type keywords, but
/// the sign they imply is not written into the tree.
#[test]
fn cython_base_type_special_names() {
    for name in ["Py_ssize_t", "size_t", "bint"] {
        let CType::Name(base_type) = cython_base_type(&format!("cdef {name} n")) else {
            panic!("Expected a named base type for {name}");
        };
        assert_eq!(
            base_type.name.as_ref().map(ast::Identifier::as_str),
            Some(name)
        );
        assert!(base_type.is_basic, "{name}");
        assert_eq!(base_type.signedness, CSignedness::Unspecified, "{name}");
    }
}

/// A lone identifier is the declared name, but an identifier followed by anything a declarator can
/// start with is the type of that declarator.
#[test]
fn cython_base_type_name_belongs_to_declarator_when_nothing_follows() {
    // When there's no explicit type written, base_type is None
    let decl = parse_cython_decl("cdef spam");
    assert_eq!(decl.payload.base_type, None);
    assert_eq!(cython_declarator_shape("cdef spam"), "name(spam)");

    // `spam` is a function here, not a type.
    assert_eq!(
        cython_declarator_shape("cdef spam(x)"),
        "function(name(spam))"
    );

    for source in ["cdef Foo spam", "cdef Foo *spam", "cdef Foo &spam"] {
        let base_type = cython_base_type(source);
        let CType::Name(name_type) = base_type else {
            panic!("Expected a named base type in {source:?}");
        };
        assert_eq!(
            name_type.name.as_ref().map(ast::Identifier::as_str),
            Some("Foo"),
            "{source}"
        );
    }

    assert_matches!(cython_base_type("cdef Foo[int] spam"), CType::Templated(_));
}

/// Parentheses around a declarator change what the suffixes apply to.
#[test]
fn cython_grouped_declarator_changes_meaning() {
    assert_eq!(
        cython_declarator_shape("cdef int (*f)(int)"),
        "function(grouped(*(name(f))))"
    );
    assert_eq!(
        cython_declarator_shape("cdef int *f(int)"),
        "*(function(name(f)))"
    );
}

/// A qualifier before the type applies to the pointee, and one after the `*` to the pointer.
#[test]
fn cython_qualifiers_keep_their_position() {
    let CType::Qualified(base_type) = cython_base_type("cdef const char *s") else {
        panic!("Expected a qualified base type");
    };
    assert!(base_type.is_const);
    assert!(!base_type.is_volatile);
    assert_eq!(cython_declarator_shape("cdef const char *s"), "*(name(s))");

    assert_eq!(
        cython_declarator_shape("cdef int * const p"),
        "*(qualified(name(p)))"
    );

    // Cython moves the qualifier inside the memoryview; the source order is kept instead.
    assert_matches!(
        cython_base_type("cdef const int[:] view"),
        CType::Qualified(_)
    );
}

/// `const` and `volatile` may be written in either order, and so may the sign and width keywords.
///
/// Each pair below parses to the same tree, because the qualifiers are two independent booleans
/// and the sign and width are normalised. Whichever order was written is recoverable only from
/// the tokens the node's range covers, never from the tree.
#[test]
fn cython_qualifier_and_specifier_order_is_not_recorded() {
    for (source, name) in [
        ("cdef const volatile char *a", "a"),
        ("cdef volatile const char *b", "b"),
    ] {
        let CType::Qualified(base_type) = cython_base_type(source) else {
            panic!("Expected a qualified base type in {source:?}");
        };
        assert!(base_type.is_const, "{source}");
        assert!(base_type.is_volatile, "{source}");

        let CType::Name(qualified) = base_type.base_type.as_ref() else {
            panic!("Expected `char` under the qualifiers in {source:?}");
        };
        assert_eq!(
            qualified.name.as_ref().map(ast::Identifier::as_str),
            Some("char"),
            "{source}"
        );
        assert_eq!(
            cython_declarator_shape(source),
            format!("*(name({name}))"),
            "{source}"
        );
    }

    for (source, name) in [("cdef unsigned long x", "x"), ("cdef long unsigned y", "y")] {
        let CType::Name(base_type) = cython_base_type(source) else {
            panic!("Expected a named base type in {source:?}");
        };
        assert_eq!(base_type.signedness, CSignedness::Unsigned, "{source}");
        assert_eq!(base_type.longness, CLongness::Long, "{source}");
        // C implies `int`, but nothing was written, so no name is invented.
        assert_eq!(base_type.name, None, "{source}");
        assert_eq!(cython_declarator_shape(source), format!("name({name})"));
    }
}

/// A memoryview is told apart from a template by the colon in its first axis.
#[test]
fn cython_memory_view_types() {
    let CType::MemoryView(base_type) = cython_base_type("cdef int[:, ::1] view") else {
        panic!("Expected a memoryview base type");
    };
    assert_eq!(base_type.axes.len(), 2);

    let CType::MemoryView(base_type) = cython_base_type("cdef double[::1] row") else {
        panic!("Expected a memoryview base type");
    };
    assert_eq!(base_type.axes.len(), 1);

    assert_matches!(
        cython_base_type("cdef double[1:] tail"),
        CType::MemoryView(_)
    );
}

/// Brackets that are not a memoryview carry template or buffer arguments.
#[test]
fn cython_templated_types() {
    let CType::Templated(base_type) = cython_base_type("cdef vector[int] v") else {
        panic!("Expected a templated base type");
    };
    assert_eq!(base_type.arguments.len(), 1);
    assert!(base_type.keywords.is_empty());

    let CType::Templated(base_type) = cython_base_type("cdef np.ndarray[double, ndim=2] a") else {
        panic!("Expected a templated base type");
    };
    assert_eq!(base_type.arguments.len(), 1);
    assert_eq!(base_type.keywords.len(), 1);
    let CType::Name(inner) = &*base_type.base_type else {
        panic!("Expected a named base type inside the brackets");
    };
    assert_eq!(inner.path.len(), 1);

    // Brackets chain, each wrapping everything to their left.
    let CType::Templated(base_type) = cython_base_type("cdef vector[int][4] grid") else {
        panic!("Expected a templated base type");
    };
    assert_matches!(&*base_type.base_type, CType::Templated(_));

    assert_matches!(
        cython_base_type("cdef vector[int].iterator it"),
        CType::Nested(_)
    );
}

/// A parenthesised base type is either a grouping or a C tuple.
#[test]
fn cython_parenthesised_base_types() {
    let CType::Tuple(base_type) = cython_base_type("cdef (int, double) point = (1, 2.0)") else {
        panic!("Expected a C tuple base type");
    };
    assert_eq!(base_type.components.len(), 2);

    assert_matches!(cython_base_type("cdef (int,) single"), CType::Tuple(_));
    assert_matches!(cython_base_type("cdef (int*) p"), CType::Grouped(_));
}

/// The keyword before the type says who may see the declaration.
#[test]
fn cython_declaration_visibility() {
    assert_eq!(
        parse_cython_decl("cdef public int x").payload.visibility,
        CVisibility::Public
    );
    assert_eq!(
        parse_cython_decl("cdef readonly double y")
            .payload
            .visibility,
        CVisibility::Readonly
    );
    assert_eq!(
        parse_cython_decl("cdef extern int z").payload.visibility,
        CVisibility::Extern
    );
    assert!(parse_cython_decl("cdef api void f()").payload.api);
    assert_eq!(
        parse_cython_decl("cpdef int w = 1").payload.kind,
        CDefKind::Cpdef
    );
    assert_eq!(
        parse_cython_decl("cdef inline int g()")
            .payload
            .inline_count,
        1
    );
    assert_eq!(
        parse_cython_decl("cdef inline inline int g()")
            .payload
            .inline_count,
        2
    );
}

/// Repeated `inline` modifiers are counted exactly, including past `u8::MAX`.
#[test]
fn cython_inline_count_is_lossless() {
    for count in [255_u32, 256] {
        let modifiers = "inline ".repeat(count as usize);
        let decl = parse_cython_decl(&format!("cdef {modifiers}int g()"));
        assert_eq!(decl.payload.inline_count, count);

        let source = format!("cdef {modifiers}int g():\n    return 1");
        let Stmt::CFunctionDef(function) = parse_cython_stmt(&source) else {
            panic!("Expected a C function definition");
        };
        assert_eq!(function.payload.inline_count, count);
    }
}

/// A C name overrides the identifier used in the generated C.
#[test]
fn cython_declaration_cname() {
    let declaration = parse_cython_decl(r#"cdef int x "actual_c_name""#);
    let [CDeclarator::Name(declarator)] = &declaration.payload.declarators[..] else {
        panic!("Expected a single named declarator");
    };
    assert_eq!(
        declarator
            .cname
            .as_ref()
            .map(|cname| cname.value.to_string()),
        Some("actual_c_name".to_string())
    );
}

/// A `cdef` function without a body is a declaration, which is how `.pxd` files describe C
/// functions. Only a `:` suite makes it a definition.
#[test]
fn cython_bodyless_function_is_a_declaration() {
    let declaration = parse_cython_decl("cdef int f(int a, double b)");
    let [CDeclarator::Function(declarator)] = &declaration.payload.declarators[..] else {
        panic!("Expected a single function declarator");
    };
    assert_eq!(declarator.parameters.len(), 2);
    assert!(!declarator.has_varargs);

    assert!(
        parse_cython_decl("cdef int printf(const char *format, ...)")
            .payload
            .declarators
            .iter()
            .any(|declarator| matches!(
                declarator,
                CDeclarator::Function(function) if function.has_varargs
            ))
    );

    assert_matches!(
        parse_cython_stmt("cdef int f(int a):\n    return a\n"),
        Stmt::CFunctionDef(_)
    );
}

/// Returns the exception clause of the single function declarator in `source`.
fn cython_exception_kind(source: &str) -> Option<CExceptionKind> {
    let declaration = parse_cython_decl(source);
    let [CDeclarator::Function(declarator)] = &declaration.payload.declarators[..] else {
        panic!("Expected a single function declarator in {source:?}");
    };
    declarator
        .exception
        .as_ref()
        .map(|exception| exception.kind.clone())
}

/// Every spelling of the clause that says how a C function reports an exception.
#[test]
fn cython_function_exception_clauses() {
    assert_matches!(
        cython_exception_kind("cdef int f() except -1"),
        Some(CExceptionKind::Value { check: false, .. })
    );
    assert_matches!(
        cython_exception_kind("cdef int f() except? -1"),
        Some(CExceptionKind::Value { check: true, .. })
    );
    assert_matches!(
        cython_exception_kind("cdef void f() except *"),
        Some(CExceptionKind::Star)
    );
    assert_matches!(
        cython_exception_kind("cdef int f() except +"),
        Some(CExceptionKind::Plus { handler: None })
    );
    assert_matches!(
        cython_exception_kind("cdef int f() except +MemoryError"),
        Some(CExceptionKind::Plus { handler: Some(_) })
    );
    assert_matches!(
        cython_exception_kind("cdef int f() noexcept"),
        Some(CExceptionKind::NoExcept)
    );
    assert_eq!(cython_exception_kind("cdef int f()"), None);
}

/// Returns the single function declarator of the declaration in `source`.
fn cython_function_declarator(source: &str) -> ast::CDeclaratorFunction {
    let declaration = parse_cython_decl(source);
    let [CDeclarator::Function(declarator)] = &declaration.payload.declarators[..] else {
        panic!("Expected a single function declarator in {source:?}");
    };
    declarator.clone()
}

/// `nogil` is accepted on either side of the exception clause; both parse to the same tree.
#[test]
fn cython_function_gil_modifiers() {
    let declarator1 = cython_function_declarator("cdef void f() nogil");
    assert!(declarator1.nogil);
    assert!(declarator1.exception.is_none());

    let declarator2 = cython_function_declarator("cdef int f() except -1 nogil");
    let declarator3 = cython_function_declarator("cdef int f() nogil except -1");
    assert!(declarator2.nogil);
    assert!(declarator3.nogil);
    // Both orderings parse to the same tree with exception first, nogil second
    assert_eq!(
        (declarator2.nogil, declarator2.exception.is_some()),
        (declarator3.nogil, declarator3.exception.is_some())
    );

    // `except + nogil` is the `nogil` modifier, not a handler named `nogil`.
    let declarator = cython_function_declarator("cdef int f() except + nogil");
    assert!(declarator.nogil);
    assert_matches!(
        declarator
            .exception
            .as_deref()
            .map(|exception| &exception.kind),
        Some(CExceptionKind::Plus { handler: None })
    );

    assert!(cython_function_declarator("cdef void f() with gil").with_gil);
    assert!(cython_function_declarator("cdef size_t f() const").is_const_method);
}

/// A function pointer takes the same suffix a plain function does, because one production parses
/// the parameters and every trailing modifier wherever a function declarator may appear.
#[test]
fn cython_function_pointer_takes_the_full_function_suffix() {
    let source = "cdef int (*callback)(void *, int) except -1 nogil";
    assert_eq!(
        cython_declarator_shape(source),
        "function(grouped(*(name(callback))))"
    );

    let declaration = parse_cython_decl(source);
    let [CDeclarator::Function(declarator)] = &declaration.payload.declarators[..] else {
        panic!("Expected a single function declarator in {source:?}");
    };
    assert_eq!(declarator.parameters.len(), 2);
    assert!(declarator.nogil);
    assert_matches!(
        declarator
            .exception
            .as_deref()
            .map(|exception| &exception.kind),
        Some(CExceptionKind::Value { .. })
    );
}

/// A `cdef:` block supplies the keyword for the declarations inside it.
#[test]
fn cython_cdef_blocks() {
    let source = "\
cdef:
    int x
    double y
";
    let stmt = parse_cython_stmt(source);
    let Stmt::CDefBlock(block) = &stmt else {
        panic!("Expected a `cdef:` block, got {stmt:?}");
    };
    assert_eq!(block.visibility, CVisibility::Private);
    assert_eq!(block.body.len(), 2);
    assert_matches!(block.body[..], [Stmt::CDecl(_), Stmt::CDecl(_)]);

    let Stmt::CDecl(declaration) = &block.body[0] else {
        panic!("Expected a C declaration");
    };
    assert_eq!(declaration.payload.kind, CDefKind::Implicit);

    let stmt = parse_cython_stmt("cdef public:\n    int x\n");
    let Stmt::CDefBlock(block) = &stmt else {
        panic!("Expected a `cdef public:` block, got {stmt:?}");
    };
    assert_eq!(block.visibility, CVisibility::Public);

    let stmt = parse_cython_stmt("cdef nogil:\n    pass\n");
    let Stmt::CDefBlock(block) = &stmt else {
        panic!("Expected a `cdef nogil:` block, got {stmt:?}");
    };
    assert!(block.nogil);
    assert_matches!(block.body[..], [Stmt::Pass(_)]);
}

/// Python's soft keywords are ordinary names in a C declaration.
#[test]
fn cython_soft_keyword_names() {
    assert_eq!(cython_declarator_shape("cdef type t"), "name(t)");
    assert_eq!(cython_declarator_shape("cdef object match"), "name(match)");
    assert_eq!(cython_declarator_shape("cdef int case"), "name(case)");

    let CType::Name(base_type) = cython_base_type("cdef type t") else {
        panic!("Expected a named base type");
    };
    assert_eq!(
        base_type.name.as_ref().map(ast::Identifier::as_str),
        Some("type")
    );
}
/// `DEF` introduces a compile-time constant whose value is kept but never evaluated.
#[test]
fn cython_compile_time_def() {
    let stmt = parse_cython_stmt("DEF BUFFER_SIZE = 1024");
    let Stmt::CompileTimeDef(def) = &stmt else {
        panic!("Expected a compile-time `DEF`, got {stmt:?}");
    };
    assert_eq!(def.name.as_str(), "BUFFER_SIZE");
    assert_matches!(*def.value, Expr::NumberLiteral(_));

    // The value is an expression list, so a bare tuple is allowed.
    let stmt = parse_cython_stmt("DEF PAIR = 1, 2");
    let Stmt::CompileTimeDef(def) = &stmt else {
        panic!("Expected a compile-time `DEF`, got {stmt:?}");
    };
    assert_matches!(*def.value, Expr::Tuple(_));
}

/// Every branch of a compile-time conditional is kept, including the ones Cython would discard.
#[test]
fn cython_compile_time_if_keeps_every_branch() {
    let source = "\
IF WINDOWS:
    import winreg
ELIF POSIX:
    import posix
ELSE:
    pass
";
    let stmt = parse_cython_stmt(source);
    let Stmt::CompileTimeIf(compile_time_if) = &stmt else {
        panic!("Expected a compile-time `IF`, got {stmt:?}");
    };
    assert_matches!(compile_time_if.body[..], [Stmt::Import(_)]);
    assert_eq!(compile_time_if.elif_else_clauses.len(), 2);
    assert!(compile_time_if.elif_else_clauses[0].test.is_some());
    assert!(compile_time_if.elif_else_clauses[1].test.is_none());
}

/// A branch of a compile-time conditional uses the full statement grammar, so a declaration may
/// appear inside one.
#[test]
fn cython_compile_time_if_nests() {
    let source = "\
IF WINDOWS:
    cdef int handle
    IF WIDE:
        pass
";
    let stmt = parse_cython_stmt(source);
    let Stmt::CompileTimeIf(compile_time_if) = &stmt else {
        panic!("Expected a compile-time `IF`, got {stmt:?}");
    };
    assert_matches!(
        compile_time_if.body[..],
        [Stmt::CDecl(_), Stmt::CompileTimeIf(_)]
    );
}

/// `include` records the file name without reading the file.
#[test]
fn cython_include_records_the_path() {
    let stmt = parse_cython_stmt(r#"include "shared.pxi""#);
    let Stmt::CInclude(include) = &stmt else {
        panic!("Expected an `include` statement, got {stmt:?}");
    };
    assert_eq!(include.path.to_str(), "shared.pxi");
}

/// `include` is an ordinary name unless a string literal follows it.
#[test]
fn cython_include_is_an_ordinary_name() {
    assert_matches!(parse_cython_stmt("include = True"), Stmt::Assign(_));
    assert_matches!(parse_cython_stmt("include(x)"), Stmt::Expr(_));
}

/// The counted loop in its long spelling, with a target before `from`.
#[test]
fn cython_for_from_with_target() {
    let source = "\
for i from 0 <= i < n:
    work(i)
";
    let stmt = parse_cython_stmt(source);
    let Stmt::CForFrom(for_from) = &stmt else {
        panic!("Expected a `for ... from ...` loop, got {stmt:?}");
    };
    assert!(for_from.payload.has_from);
    assert_matches!(for_from.payload.target, Expr::Name(_));
    assert_eq!(for_from.payload.relation1, CmpOp::LtE);
    assert_eq!(for_from.payload.relation2, CmpOp::Lt);
    assert_matches!(for_from.payload.bound1, Expr::NumberLiteral(_));
    assert_matches!(for_from.payload.bound2, Expr::Name(_));
    assert!(for_from.payload.step.is_none());
    assert!(for_from.orelse.is_empty());
}

/// The short spelling omits `from` and the leading target, which is then taken from between the
/// two relations.
#[test]
fn cython_for_from_without_target() {
    let source = "\
for 0 <= i < n:
    work(i)
else:
    done()
";
    let stmt = parse_cython_stmt(source);
    let Stmt::CForFrom(for_from) = &stmt else {
        panic!("Expected a `for ... from ...` loop, got {stmt:?}");
    };
    assert!(!for_from.payload.has_from);
    let Expr::Name(target) = &for_from.payload.target else {
        panic!("Expected a name target, got {:?}", for_from.payload.target);
    };
    assert_eq!(target.id.as_str(), "i");
    assert_matches!(for_from.orelse[..], [Stmt::Expr(_)]);
}

/// The `by` clause supplies the step.
#[test]
fn cython_for_from_step() {
    let source = "\
for i from n > i >= 0 by 2:
    work(i)
";
    let stmt = parse_cython_stmt(source);
    let Stmt::CForFrom(for_from) = &stmt else {
        panic!("Expected a `for ... from ...` loop, got {stmt:?}");
    };
    assert_eq!(for_from.payload.relation1, CmpOp::Gt);
    assert_eq!(for_from.payload.relation2, CmpOp::GtE);
    assert_matches!(for_from.payload.step, Some(Expr::NumberLiteral(_)));
}

/// Counted comprehensions keep the bounds and their relations in the AST.
#[test]
fn cython_for_from_comprehension() {
    let source = "\
items = [i for i from 0 <= i < n by step if i != 2]
short = {i for 0 < i <= n}
mapping = {i: i for i from 0 < i <= n}
values = (i for 0 <= i < n)
consume(i for i from 0 <= i < n)
";
    let suite = parse_cython(source);
    assert_eq!(suite.len(), 5);

    let Stmt::Assign(assign) = &suite[0] else {
        panic!("Expected assignment, got {:?}", suite[0]);
    };
    let Expr::ListComp(comprehension) = &*assign.value else {
        panic!("Expected list comprehension, got {:?}", assign.value);
    };
    let generator = &comprehension.generators[0];
    let bounds = generator
        .iter
        .as_c_for_from_bounds_expr()
        .expect("Expected counted bounds")
        .payload
        .as_ref();
    assert!(bounds.has_from);
    assert_eq!(bounds.relation1, CmpOp::LtE);
    assert_eq!(bounds.name.as_str(), "i");
    assert_eq!(bounds.relation2, CmpOp::Lt);
    assert!(bounds.step.is_some());
    assert_eq!(generator.ifs.len(), 1);

    let Stmt::Assign(assign) = &suite[1] else {
        panic!("Expected assignment, got {:?}", suite[1]);
    };
    let Expr::SetComp(comprehension) = &*assign.value else {
        panic!("Expected set comprehension, got {:?}", assign.value);
    };
    let generator = &comprehension.generators[0];
    let bounds = generator
        .iter
        .as_c_for_from_bounds_expr()
        .expect("Expected counted bounds")
        .payload
        .as_ref();
    assert!(!bounds.has_from);
    assert_matches!(generator.target, Expr::Name(_));

    let Stmt::Assign(assign) = &suite[2] else {
        panic!("Expected assignment, got {:?}", suite[2]);
    };
    assert_matches!(&*assign.value, Expr::DictComp(_));

    let Stmt::Assign(assign) = &suite[3] else {
        panic!("Expected assignment, got {:?}", suite[3]);
    };
    assert_matches!(&*assign.value, Expr::Generator(_));
    assert_matches!(suite[4], Stmt::Expr(_));
}

#[test]
fn cython_for_from_comprehension_ast_traversal() {
    #[derive(Default)]
    struct NameCollector(Vec<String>);

    impl<'a> Visitor<'a> for NameCollector {
        fn visit_expr(&mut self, expr: &'a Expr) {
            if let Expr::Name(name) = expr {
                self.0.push(name.id.as_str().to_string());
            }
            visitor::walk_expr(self, expr);
        }
    }

    #[derive(Default)]
    struct SourceOrderNameCollector(Vec<String>);

    impl<'a> SourceOrderVisitor<'a> for SourceOrderNameCollector {
        fn visit_expr(&mut self, expr: &'a Expr) {
            if let Expr::Name(name) = expr {
                self.0.push(name.id.as_str().to_string());
            }
            visitor::source_order::walk_expr(self, expr);
        }
    }

    struct RenameBounds;

    impl Transformer for RenameBounds {
        fn visit_expr(&self, expr: &mut Expr) {
            if let Expr::Name(name) = expr {
                match name.id.as_str() {
                    "upper" => name.id = "limit".into(),
                    "stride" => name.id = "increment".into(),
                    _ => {}
                }
            } else {
                transformer::walk_expr(self, expr);
            }
        }
    }

    let suite = parse_cython("items = [i for 0 <= i < upper by stride]\n");
    let Stmt::Assign(assign) = &suite[0] else {
        panic!("Expected assignment");
    };
    let Expr::ListComp(comprehension) = &*assign.value else {
        panic!("Expected a list comprehension");
    };
    let iter = &comprehension.generators[0].iter;

    assert!(ast::helpers::any_over_expr(iter, |expr| {
        expr.as_name_expr()
            .is_some_and(|name| name.id.as_str() == "upper")
    }));
    assert!(ast::helpers::any_over_expr(iter, |expr| {
        expr.as_name_expr()
            .is_some_and(|name| name.id.as_str() == "stride")
    }));

    let mut collector = NameCollector::default();
    collector.visit_expr(iter);
    assert!(collector.0.iter().any(|name| name == "upper"));
    assert!(collector.0.iter().any(|name| name == "stride"));

    let mut collector = SourceOrderNameCollector::default();
    collector.visit_expr(&assign.value);
    assert_eq!(collector.0, ["i", "upper", "stride"]);

    let mut iter = iter.clone();
    RenameBounds.visit_expr(&mut iter);
    assert!(ast::helpers::any_over_expr(&iter, |expr| {
        expr.as_name_expr()
            .is_some_and(|name| name.id.as_str() == "limit")
    }));
    assert!(ast::helpers::any_over_expr(&iter, |expr| {
        expr.as_name_expr()
            .is_some_and(|name| name.id.as_str() == "increment")
    }));
}

#[test]
fn cython_for_from_comprehension_rejects_async() {
    let source = "async def f():\n    return [i async for i from 0 <= i < n]\n";
    assert!(parse(source, ParseOptions::from(Mode::Cython)).is_err());
}

#[test]
fn cython_for_from_rejects_inconsistent_headers_with_recovery() {
    for (header, message, location) in [
        (
            "for j from 0 <= i < n",
            "Variable name in for-from range does not match target",
            "i",
        ),
        (
            "for obj.i from 0 <= i < n",
            "Target of for-from statement must be a variable name",
            "obj.i",
        ),
        (
            "for 1 from 0 <= i < n",
            "Target of for-from statement must be a variable name",
            "1",
        ),
        (
            "for i from 0 <= i > n",
            "Relation directions in for-from do not match",
            ">",
        ),
        (
            "for n > i <= 0",
            "Relation directions in for-from do not match",
            "<=",
        ),
    ] {
        for comprehension in [false, true] {
            let source = if comprehension {
                format!("values = [i {header}]\nafter = 1\n")
            } else {
                format!("{header}:\n    work(i)\nelse:\n    done()\nafter = 1\n")
            };
            let parsed = crate::parse_unchecked(&source, ParseOptions::from(Mode::Cython));
            let [error] = parsed.errors() else {
                panic!(
                    "Expected one error for {source:?}, got {:?}",
                    parsed.errors()
                );
            };
            assert_eq!(error.error, ParseErrorType::OtherError(message.to_string()));
            assert_eq!(&source[error.range()], location);

            let suite = parsed.try_into_module().unwrap().into_suite();
            assert_eq!(suite.len(), 2, "{source}");
            assert_matches!(suite[1], Stmt::Assign(_));
            if comprehension {
                let Stmt::Assign(assign) = &suite[0] else {
                    panic!("Expected assignment");
                };
                let Expr::ListComp(comp) = &*assign.value else {
                    panic!("Expected counted comprehension");
                };
                assert_matches!(comp.generators[0].iter, Expr::CForFromBounds(_));
            } else {
                let Stmt::CForFrom(stmt) = &suite[0] else {
                    panic!("Expected counted loop");
                };
                assert_eq!(stmt.body.len(), 1);
                assert_eq!(stmt.orelse.len(), 1);
            }
        }
    }
}

#[test]
fn cython_for_from_requires_c_syntax() {
    for header in ["for i from 0 <= i < n", "for 0 <= i < n"] {
        for source in [
            format!("{header}:\n    pass\n"),
            format!("[i {header}]"),
            format!("{{i {header}}}"),
            format!("{{i: i {header}}}"),
            format!("(i {header})"),
            format!("consume(i {header})"),
        ] {
            assert!(parse(&source, ParseOptions::from(Mode::Cython)).is_ok());
            for source_type in [ast::PySourceType::CythonPure, ast::PySourceType::Python] {
                assert!(
                    parse(&source, ParseOptions::from(source_type)).is_err(),
                    "{source_type:?} accepted {source:?}"
                );
            }
        }
    }
}

#[test]
fn cython_for_from_preserves_python_comprehensions() {
    for source_type in [
        ast::PySourceType::Python,
        ast::PySourceType::Cython,
        ast::PySourceType::CythonPure,
    ] {
        for source in [
            "for a, b in pairs:\n    pass\n",
            "[i for i in range(n) if i > 0]",
            "{i for i in range(n)}",
            "{i: i for i in range(n)}",
            "(i for i in range(n))",
            "consume(i for i in range(n))",
            "async def f():\n    return [i async for i in values]\n",
        ] {
            assert!(
                parse(source, ParseOptions::from(source_type)).is_ok(),
                "{source}"
            );
        }
    }
}

/// An ordinary Python `for` loop in a Cython file is still a Python `for` loop.
#[test]
fn cython_for_in_is_unchanged() {
    assert_matches!(parse_cython_stmt("for x in y:\n    pass\n"), Stmt::For(_));
    assert_matches!(
        parse_cython_stmt("for a, b in pairs:\n    pass\n"),
        Stmt::For(_)
    );
    // The iterator may itself contain a comparison, which must not be mistaken for a relation.
    assert_matches!(
        parse_cython_stmt("for x in a < b:\n    pass\n"),
        Stmt::For(_)
    );
}

/// `with template[...]` holds exactly one C declaration written without `cdef`.
#[test]
fn cython_with_template() {
    let source = "\
with template[T, U]:
    void convert(T, U)
";
    let stmt = parse_cython_stmt(source);
    let Stmt::CWithTemplate(template) = &stmt else {
        panic!("Expected a `with template[...]` block, got {stmt:?}");
    };
    let names: Vec<_> = template
        .templates
        .iter()
        .map(ruff_python_ast::Identifier::as_str)
        .collect();
    assert_eq!(names, ["T", "U"]);
    assert_matches!(template.body[..], [Stmt::CDecl(_)]);
}

/// Cython rejects a `cdef` in front of the declaration, a second statement, and the block inside
/// `cdef extern from`. The block stays in the tree so that later analysis still sees it.
#[test]
fn cython_with_template_rejects_invalid_bodies() {
    for source in [
        "with template[T]:\n    cdef void swap(T& a, T& b)\n",
        "with template[T]:\n    void first(T a)\n    void second(T a)\n",
        "with template[T]:\n    pass\n",
        "cdef extern from \"x.h\":\n    with template[T]:\n        void swap(T& a, T& b)\n",
    ] {
        let parsed = crate::parse_unchecked(source, ParseOptions::from(Mode::Cython));
        assert!(
            !parsed.errors().is_empty(),
            "Expected a syntax error for {source:?}"
        );
        assert!(
            format!("{:?}", parsed.syntax()).contains("CWithTemplate"),
            "Expected the block to stay in the tree for {source:?}"
        );
    }
}

/// Outside Cython mode, `with template[T]:` is an ordinary `with` statement.
#[test]
fn python_with_template_is_a_with_statement() {
    let parsed = parse_module("with template[T]:\n    pass\n").expect("valid Python");
    assert_matches!(parsed.suite()[..], [Stmt::With(_)]);
}

/// `template` is only special directly after `with`.
#[test]
fn cython_template_is_an_ordinary_name() {
    assert_matches!(parse_cython_stmt("template = 1"), Stmt::Assign(_));
    assert_matches!(
        parse_cython_stmt("with open(template) as f:\n    pass\n"),
        Stmt::With(_)
    );
}

/// `with nogil:` and `with gil:` are ordinary `with` statements whose context manager records
/// which way the GIL moves.
#[test]
fn cython_with_gil() {
    let stmt = parse_cython_stmt("with nogil:\n    compute()\n");
    let Stmt::With(with) = &stmt else {
        panic!("Expected a `with` statement, got {stmt:?}");
    };
    let [item] = &with.items[..] else {
        panic!("Expected exactly one `with` item");
    };
    let Expr::CGil(gil) = &item.context_expr else {
        panic!(
            "Expected a GIL context manager, got {:?}",
            item.context_expr
        );
    };
    assert_eq!(gil.state, CGilState::NoGil);
    assert!(gil.condition.is_none());

    let stmt = parse_cython_stmt("with gil(ready):\n    callback()\n");
    let Stmt::With(with) = &stmt else {
        panic!("Expected a `with` statement, got {stmt:?}");
    };
    let [item] = &with.items[..] else {
        panic!("Expected exactly one `with` item");
    };
    let Expr::CGil(gil) = &item.context_expr else {
        panic!(
            "Expected a GIL context manager, got {:?}",
            item.context_expr
        );
    };
    assert_eq!(gil.state, CGilState::Gil);
    assert_matches!(gil.condition.as_deref(), Some(Expr::Name(_)));
}

/// `gil` and `nogil` are plain names everywhere except in `with`-item position.
#[test]
fn cython_gil_is_an_ordinary_name() {
    assert_matches!(parse_cython_stmt("nogil = 1"), Stmt::Assign(_));
    assert_matches!(parse_cython_stmt("f(nogil)"), Stmt::Expr(_));
}

/// None of the Cython-only statements are recognised in Python mode.
#[test]
fn cython_legacy_statements_are_python_in_python_mode() {
    assert!(parse_module("DEF SIZE = 1").is_err());
    assert_matches!(
        parse_module("with nogil:\n    pass\n")
            .unwrap()
            .into_suite()[..],
        [Stmt::With(_)]
    );
    assert!(parse_module("for i from 0 <= i < n:\n    pass\n").is_err());
}

/// Returns the comparable forms of the two statements in `suite`.
fn comparable_pair(suite: &Suite) -> (ComparableStmt<'_>, ComparableStmt<'_>) {
    let [first, second] = &suite[..] else {
        panic!("Expected exactly two statements, got {suite:?}");
    };
    (first.into(), second.into())
}

/// Asserts that the two statements of `source` have the same comparable form.
fn assert_same_shape(source: &str) {
    let suite = parse_cython(source);
    let (first, second) = comparable_pair(&suite);
    assert_eq!(first, second, "Expected the same shape in {source:?}");
}

/// Asserts that the two statements of `source` have different comparable forms.
fn assert_different_shape(source: &str) {
    let suite = parse_cython(source);
    let (first, second) = comparable_pair(&suite);
    assert_ne!(first, second, "Expected different shapes in {source:?}");
}

/// A comparable form ignores where its statement was written, which is what lets the formatter
/// compare a file against its own reformatted output: reformatting moves every construct.
#[test]
fn cython_comparable_ignores_position() {
    assert_same_shape(
        "\
cdef int *a

# Reformatting moves this one, and it still has to compare equal.
cdef int *a
",
    );
}

/// The `*` belongs to the declarator rather than to the base type, so `int *p` and `int* p` differ
/// only in whitespace.
#[test]
fn cython_comparable_ignores_whitespace() {
    assert_same_shape("cdef int *a\ncdef int* a\n");
    assert_same_shape("def f(int x): pass\ndef f( int  x ): pass\n");
}

#[test]
fn cython_comparable_distinguishes_base_types() {
    assert_different_shape("cdef int x\ncdef long x\n");
    assert_different_shape("cdef int x\ncdef unsigned int x\n");
}

/// `int (*f)(int)` is a pointer to a function returning `int`, while `int *f(int)` is a function
/// returning a pointer to `int`. The two differ only in how the declarator is parenthesised.
#[test]
fn cython_comparable_distinguishes_declarator_shapes() {
    assert_different_shape("cdef int (*f)(int)\ncdef int *f(int)\n");
    assert_different_shape("cdef int a[10]\ncdef int *a\n");
}

#[test]
fn cython_comparable_distinguishes_visibility() {
    assert_different_shape("cdef public int x\ncdef int x\n");
    assert_different_shape("cdef public int x\ncdef readonly int x\n");
}

#[test]
fn cython_comparable_distinguishes_exception_specs() {
    assert_different_shape("cdef int f() except -1\ncdef int f() except? -1\n");
    assert_different_shape("cdef int f() except -1\ncdef int f() except -2\n");
    assert_different_shape("cdef int f() except -1\ncdef int f() noexcept\n");
}

/// `1` and `1UL` have the same value but different C types.
#[test]
fn cython_comparable_distinguishes_integer_suffixes() {
    assert_different_shape("x = 1\nx = 1UL\n");
    assert_same_shape("x = 1UL\nx = 1UL\n");
    assert_different_shape("match x:\n    case 1: pass\nmatch x:\n    case 1UL: pass\n");
    assert!(
        parse(
            "match x:\n    case 1UL: pass\n",
            ParseOptions::from(ast::PySourceType::CythonPure)
        )
        .is_err()
    );
}

/// The C type of a `def` parameter lives on the Python [`ast::Parameter`], so it has to reach the
/// comparison through [`ComparableParameter`](ruff_python_ast::comparable::ComparableParameter).
#[test]
fn cython_comparable_includes_def_parameter_types() {
    assert_same_shape("def f(int x): pass\ndef f(int x): pass\n");
    assert_different_shape("def f(int x): pass\ndef f(long x): pass\n");
    assert_different_shape("def f(dict d not None): pass\ndef f(dict d): pass\n");
}

#[test]
fn cython_backquotes() {
    let source = "def f(x):\n    return `x, x + 1`\n";
    assert!(parse(source, ParseOptions::from(ast::PySourceType::CythonPure)).is_ok());
    assert!(parse_module(source).is_err());
    for invalid in ["``", "`x,`", "`x", "`x y`"] {
        assert!(
            parse(invalid, ParseOptions::from(Mode::Cython)).is_err(),
            "{invalid}"
        );
    }
}

/// Cython-only expressions compare structurally as well, not just the statements around them.
#[test]
fn cython_comparable_expressions() {
    assert_same_shape("`x, y`\n`(x, y)`\n");
    assert_different_shape("`x`\n`y`\n");
    assert_same_shape("x = <int*>p\nx = <int *> p\n");
    assert_different_shape("x = <object>p\nx = <object?>p\n");
    assert_different_shape("x = sizeof(int)\nx = sizeof(long)\n");
    assert_different_shape("x = sizeof(p)\nx = sizeof(q)\n");
    assert_same_shape("x = NULL\nx = NULL\n");
    assert_different_shape("x = c'a'\nx = c'b'\n");
}

/// The opaque fallback stands for source the parser does not model yet, so it carries nothing but
/// a range and two occurrences are never equal. It is the only Cython node that cannot compare
/// structurally, and this test disappears along with the node.
///
/// Python 2 tuple-unpacking parameters provide a deliberate out-of-scope fallback fixture. Replace
/// them with another unsupported construct if they ever become supported rather than deleting the
/// test.
#[test]
fn cython_comparable_opaque_statements_differ() {
    assert_different_shape(
        "\
def first((left, right)):
    return left
def second((left, right)):
    return left
",
    );
}
