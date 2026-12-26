use ruff_python_ast::{Mod, ModModule, Stmt};
use ruff_python_parser::{Mode, ParseOptions, parse};
use ruff_source_file::LineEnding;

use ruff_python_codegen::{Generator, Indentation};

fn generate_expression(source: &str) -> String {
    let parsed = parse(source, ParseOptions::from(Mode::Cython)).unwrap();
    let Mod::Module(ModModule { body, .. }) = parsed.into_syntax() else {
        panic!("Cython parsing should produce a module");
    };
    let [statement] = body.as_slice() else {
        panic!("Expected a single Cython statement");
    };
    let expression = match statement {
        Stmt::Expr(expression) => &expression.value,
        Stmt::Assign(assignment) => &assignment.value,
        other => panic!("Expected an expression statement or assignment, got {other:?}"),
    };
    let indentation = Indentation::default();
    Generator::new(&indentation, LineEnding::default()).expr(expression)
}

#[test]
fn counted_comprehensions_round_trip() {
    for source in [
        "[i for i from 0 <= i < n by step if i != 2]",
        "{i for 0 < i <= n}",
        "{i: i for i from 0 < i <= n}",
        "(i for 0 <= i < n)",
        "consume(i for i from 0 <= i < n)",
    ] {
        assert_eq!(generate_expression(source), source);
    }
}

#[test]
fn counted_comprehension_bounds_preserve_parentheses() {
    let source = "values = [i for i from (start if reverse else 0) <= i < (end if reverse else limit) by (step if custom_step else 1)]\n";
    let generated = generate_expression(source);
    assert!(parse(&generated, ParseOptions::from(Mode::Cython)).is_ok());
    assert_eq!(
        generated,
        "[i for i from (start if reverse else 0) <= i < (end if reverse else limit) by (step if custom_step else 1)]"
    );
}
