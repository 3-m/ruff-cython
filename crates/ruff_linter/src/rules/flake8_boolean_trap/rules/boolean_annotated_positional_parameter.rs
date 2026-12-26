use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::identifier::Identifier;
use ruff_python_ast::name::UnqualifiedName;
use ruff_python_ast::{self as ast, Decorator, Expr, Parameters};
use ruff_python_semantic::SemanticModel;
use ruff_python_semantic::analyze::function_type::is_cython_vtable_override_candidate;
use ruff_python_semantic::analyze::visibility;
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::flake8_boolean_trap::helpers::{
    add_liskov_substitution_principle_help, is_allowed_func_def,
};
use crate::{CythonSupport, Violation};

/// ## What it does
/// Checks for the use of boolean positional parameters in function definitions,
/// as determined by the presence of a type hint containing `bool` as an
/// evident subtype - e.g. `bool`, `bool | int`, `typing.Optional[bool]`, etc.
///
/// ## Why is this bad?
/// Calling a function with boolean positional arguments is confusing as the
/// meaning of the boolean value is not clear to the caller and to future
/// readers of the code.
///
/// The use of a boolean will also limit the function to only two possible
/// behaviors, which makes the function difficult to extend in the future.
///
/// Instead, consider refactoring into separate implementations for the
/// `True` and `False` cases, using an `Enum`, or making the parameter a
/// keyword-only parameter, to force callers to be explicit when providing
/// the argument.
///
/// Dunder methods that define operators are exempt from this rule, as are
/// setters and [`@override`][override] definitions.
///
/// ## Example
///
/// ```python
/// from math import ceil, floor
///
///
/// def round_number(number: float, up: bool) -> int:
///     return ceil(number) if up else floor(number)
///
///
/// round_number(1.5, True)  # What does `True` mean?
/// round_number(1.5, False)  # What does `False` mean?
/// ```
///
/// Instead, refactor into separate implementations:
///
/// ```python
/// from math import ceil, floor
///
///
/// def round_up(number: float) -> int:
///     return ceil(number)
///
///
/// def round_down(number: float) -> int:
///     return floor(number)
///
///
/// round_up(1.5)
/// round_down(1.5)
/// ```
///
/// Or, refactor to use an `Enum`:
///
/// ```python
/// from enum import Enum
///
///
/// class RoundingMethod(Enum):
///     UP = 1
///     DOWN = 2
///
///
/// def round_number(value: float, method: RoundingMethod) -> float: ...
/// ```
///
/// Or, make the parameter a keyword-only parameter:
///
/// ```python
/// from math import ceil, floor
///
///
/// def round_number(number: float, *, up: bool) -> int:
///     return ceil(number) if up else floor(number)
///
///
/// round_number(1.5, up=True)
/// round_number(1.5, up=False)
/// ```
///
/// ## References
/// - [Python documentation: Calls](https://docs.python.org/3/reference/expressions.html#calls)
/// - [_How to Avoid “The Boolean Trap”_ by Adam Johnson](https://adamj.eu/tech/2021/07/10/python-type-hints-how-to-avoid-the-boolean-trap/)
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.127",
    category = Category::Restriction,
    cython = CythonSupport::Supported
)]
pub(crate) struct BooleanAnnotatedPositionalParameter;

impl Violation for BooleanAnnotatedPositionalParameter {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Boolean-annotated positional parameter in function definition".to_string()
    }
}

/// FBT001
pub(crate) fn boolean_annotated_positional_parameter(
    checker: &Checker,
    name: &str,
    decorator_list: &[Decorator],
    parameters: &Parameters,
) {
    let candidates = parameters
        .iter_positionals()
        .map(|parameter| BooleanCandidate {
            range: parameter.identifier(),
            is_annotated_bool: parameter.annotation().is_some_and(|annotation| {
                match_annotation_to_complex_bool(annotation, checker.semantic())
            }),
            is_c_bool: is_c_bool_parameter(parameter),
        });
    check_boolean_candidates(checker, name, decorator_list, candidates);
}

/// FBT001, for the parameters of a `cdef` or `cpdef` function.
///
/// In Cython, a bare `bool` annotation on a C function's parameter is the C type `bint`, so
/// `flag: bool` is boolean-typed just as `bint flag` is.
pub(crate) fn boolean_annotated_positional_parameter_c(
    checker: &Checker,
    name: &str,
    decorator_list: &[Decorator],
    parameters: &[ast::CParameter],
) {
    // A `cdef` or `cpdef` method of an extension type with a base class may override an inherited
    // vtable entry, and can't be marked with `@typing.override`.
    if is_cython_vtable_override_candidate(checker.semantic().current_scope()) {
        return;
    }

    let candidates = parameters
        .iter()
        .filter(|parameter| !parameter.kw_only)
        .map(|parameter| BooleanCandidate {
            range: parameter.name().map_or(parameter.range, Ranged::range),
            is_annotated_bool: parameter.annotation.as_deref().is_some_and(|annotation| {
                match_annotation_to_complex_bool(annotation, checker.semantic())
            }),
            is_c_bool: parameter.implicit_name().is_none()
                && is_bint(
                    parameter.base_type.as_deref(),
                    Some(parameter.declarator.as_ref()),
                ),
        });
    check_boolean_candidates(checker, name, decorator_list, candidates);
}

/// A positional parameter that the rule may report.
struct BooleanCandidate {
    range: TextRange,
    /// Whether the parameter has a Python-style annotation that includes `bool`.
    is_annotated_bool: bool,
    /// Whether the parameter is declared with the C type `bint`.
    is_c_bool: bool,
}

fn check_boolean_candidates(
    checker: &Checker,
    name: &str,
    decorator_list: &[Decorator],
    candidates: impl Iterator<Item = BooleanCandidate>,
) {
    // https://github.com/astral-sh/ruff/issues/14535
    if checker.source_type.is_stub() {
        return;
    }
    // Allow Boolean type hints in explicitly-allowed functions.
    if is_allowed_func_def(name) {
        return;
    }

    for BooleanCandidate {
        range,
        is_annotated_bool,
        is_c_bool,
    } in candidates
    {
        if !is_annotated_bool && !is_c_bool {
            continue;
        }

        // Allow Boolean type hints in setters.
        if decorator_list.iter().any(|decorator| {
            UnqualifiedName::from_expr(&decorator.expression)
                .is_some_and(|unqualified_name| unqualified_name.segments() == [name, "setter"])
        }) {
            return;
        }

        // Allow Boolean defaults in `@override` methods, since they're required to adhere to
        // the parent signature.
        if visibility::is_override(decorator_list, checker.semantic()) {
            return;
        }

        // If `bool` isn't actually a reference to the `bool` built-in, return. A `bint` parameter
        // doesn't depend on the `bool` name.
        if !is_c_bool && !checker.semantic().has_builtin_binding("bool") {
            return;
        }

        let mut diagnostic = checker.report_diagnostic(BooleanAnnotatedPositionalParameter, range);

        add_liskov_substitution_principle_help(&mut diagnostic, name, decorator_list, checker);
    }
}

/// Returns `true` if a Cython `def` parameter is declared with the C boolean type, as in
/// `def f(bint flag)`.
fn is_c_bool_parameter(parameter: &ast::Parameter) -> bool {
    let Some(cython) = parameter.cython.as_deref() else {
        return false;
    };
    is_bint(cython.base_type.as_deref(), cython.declarator.as_deref())
}

/// Returns `true` if a parameter's C type is `bint` and its declarator is a plain name.
fn is_bint(base_type: Option<&ast::CType>, declarator: Option<&ast::CDeclarator>) -> bool {
    // A pointer, array or function declarator, as in `bint *flag`, isn't a boolean.
    if declarator.is_some_and(|declarator| !matches!(declarator, ast::CDeclarator::Name(_))) {
        return false;
    }
    // `const bint flag` and `volatile bint flag` are booleans too.
    let mut base_type = base_type;
    while let Some(ast::CType::Qualified(ast::CTypeQualified {
        base_type: inner, ..
    })) = base_type
    {
        base_type = Some(inner);
    }
    matches!(
        base_type,
        Some(ast::CType::Name(ast::CTypeName {
            path,
            name: Some(name),
            signedness: ast::CSignedness::Unspecified,
            longness: ast::CLongness::Unspecified,
            is_complex: false,
            ..
        })) if path.is_empty() && name.as_str() == "bint"
    )
}

/// Returns `true` if the annotation is a boolean type hint (e.g., `bool`), or a type hint that
/// includes boolean as a variant (e.g., `bool | int`).
fn match_annotation_to_complex_bool(annotation: &Expr, semantic: &SemanticModel) -> bool {
    match annotation {
        // Ex) `bool`
        Expr::Name(name) => &name.id == "bool",
        // Ex) `"bool"`
        Expr::StringLiteral(ast::ExprStringLiteral { value, .. }) => value == "bool",
        // Ex) `bool | int`
        Expr::BinOp(ast::ExprBinOp {
            left,
            op: ast::Operator::BitOr,
            right,
            ..
        }) => {
            match_annotation_to_complex_bool(left, semantic)
                || match_annotation_to_complex_bool(right, semantic)
        }
        // Ex) `typing.Union[bool, int]`
        Expr::Subscript(ast::ExprSubscript { value, slice, .. }) => {
            // If the typing modules were never imported, we'll never match below.
            if !semantic.seen_typing() {
                return false;
            }

            let qualified_name = semantic.resolve_qualified_name(value);
            if qualified_name.as_ref().is_some_and(|qualified_name| {
                semantic.match_typing_qualified_name(qualified_name, "Union")
            }) {
                if let Expr::Tuple(ast::ExprTuple { elts, .. }) = slice.as_ref() {
                    elts.iter()
                        .any(|elt| match_annotation_to_complex_bool(elt, semantic))
                } else {
                    // Union with a single type is an invalid type annotation
                    false
                }
            } else if qualified_name.as_ref().is_some_and(|qualified_name| {
                semantic.match_typing_qualified_name(qualified_name, "Optional")
            }) {
                match_annotation_to_complex_bool(slice, semantic)
            } else {
                false
            }
        }
        _ => false,
    }
}
