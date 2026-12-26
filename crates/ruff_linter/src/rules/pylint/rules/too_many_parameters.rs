use crate::CythonSupport;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast as ast;
use ruff_python_ast::identifier::Identifier;
use ruff_python_semantic::analyze::function_type::is_subject_to_liskov_substitution_principle;
use ruff_python_semantic::analyze::{function_type, visibility};
use ruff_text_size::TextRange;

use super::TooManyPositionalParameters;
use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::registry::Rule;

/// ## What it does
/// Checks for function definitions that include too many parameters.
///
/// By default, this rule allows up to five parameters, as configured by the
/// [`lint.pylint.max-args`] option.
///
/// This rule exempts methods decorated with [`@typing.override`][override].
/// Changing the signature of a subclass method may cause type checkers to
/// complain about a violation of the Liskov Substitution Principle if it
/// means that the method now incompatibly overrides a method defined on a
/// superclass. Explicitly decorating an overriding method with `@override`
/// signals to Ruff that the method is intended to override a superclass
/// method and that a type checker will enforce that it does so; Ruff
/// therefore knows that it should not enforce rules about methods having
/// too many parameters.
///
/// ## Why is this bad?
/// Functions with many parameters are harder to understand, maintain, and call.
/// Consider refactoring functions with many parameters into smaller functions
/// with fewer parameters, or using objects to group related values.
///
/// ## Example
/// ```python
/// def calculate_position(x_pos, y_pos, z_pos, x_vel, y_vel, z_vel, time):
///     new_x = x_pos + x_vel * time
///     new_y = y_pos + y_vel * time
///     new_z = z_pos + z_vel * time
///     return new_x, new_y, new_z
/// ```
///
/// Use instead:
/// ```python
/// from typing import NamedTuple
///
///
/// class Vector(NamedTuple):
///     x: float
///     y: float
///     z: float
///
///
/// def calculate_position(pos: Vector, vel: Vector, time: float) -> Vector:
///     return Vector(*(p + v * time for p, v in zip(pos, vel)))
/// ```
///
/// ## Options
/// - `lint.pylint.max-args`
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.238",
    category = Category::Restriction,
    cython = CythonSupport::Supported
)]
pub(crate) struct TooManyParameters {
    c_args: usize,
    max_args: usize,
}

impl Violation for TooManyParameters {
    #[derive_message_formats]
    fn message(&self) -> String {
        let TooManyParameters { c_args, max_args } = self;
        format!("Too many parameters in function definition ({c_args} > {max_args})")
    }
}

/// PLR0913, PLR0917
pub(crate) fn too_many_parameters(checker: &Checker, function_def: &ast::StmtFunctionDef) {
    check_parameters(
        checker,
        &function_def.name,
        &function_def.decorator_list,
        function_def
            .parameters
            .iter_non_variadic()
            .map(|param| (Some(param.name()), param.is_positional())),
        function_def.identifier(),
    );
}

/// PLR0913, PLR0917, for a Cython `cdef` or `cpdef` function.
pub(crate) fn c_too_many_parameters(checker: &Checker, function_def: &ast::StmtCFunctionDef) {
    if function_type::is_cython_vtable_override_candidate(checker.semantic().current_scope()) {
        return;
    }

    let Some(name) = function_def.payload.declarator.name() else {
        return;
    };

    // All C parameters accept positional arguments. The `...` marker is stored separately.
    let parameters = function_def
        .payload
        .declarator
        .parameters()
        .unwrap_or_default()
        .iter()
        .map(|param| (param.name(), true));

    check_parameters(
        checker,
        name,
        &function_def.payload.decorator_list,
        parameters,
        function_def.identifier(),
    );
}

fn check_parameters<'a>(
    checker: &Checker,
    name: &str,
    decorator_list: &[ast::Decorator],
    parameters: impl Iterator<Item = (Option<&'a ast::Identifier>, bool)>,
    range: TextRange,
) {
    // https://github.com/astral-sh/ruff/issues/14535
    if checker.source_type.is_stub() {
        return;
    }
    let settings = checker.settings();
    let mut total = 0usize;
    let mut positional = 0usize;
    for (name, is_positional) in parameters {
        if name.is_some_and(|name| settings.dummy_variable_rgx.is_match(name)) {
            continue;
        }
        total += 1;
        positional += usize::from(is_positional);
    }
    let exceeds_total = |count| {
        count > settings.pylint.max_args && checker.is_rule_enabled(Rule::TooManyParameters)
    };
    let exceeds_positional = |count| {
        count > settings.pylint.max_positional_args
            && checker.is_rule_enabled(Rule::TooManyPositionalParameters)
    };
    if !exceeds_total(total) && !exceeds_positional(positional) {
        return;
    }

    let semantic = checker.semantic();
    // Allow excessive arguments in `@override` or `@overload` methods, since they're required
    // to adhere to the parent signature.
    if visibility::is_override(decorator_list, semantic)
        || visibility::is_overload(decorator_list, semantic)
    {
        return;
    }

    // Check if the function is a method or class method.
    if matches!(
        function_type::classify(
            name,
            decorator_list,
            semantic.current_scope(),
            semantic,
            &checker.settings().pep8_naming.classmethod_decorators,
            &checker.settings().pep8_naming.staticmethod_decorators,
        ),
        function_type::FunctionType::Method
            | function_type::FunctionType::ClassMethod
            | function_type::FunctionType::NewMethod
    ) {
        // If so, we need to subtract one from the number of positional arguments, since the first
        // argument is always `self` or `cls`.
        total = total.saturating_sub(1);
        positional = positional.saturating_sub(1);
    }

    if !exceeds_total(total) && !exceeds_positional(positional) {
        return;
    }

    let help = is_subject_to_liskov_substitution_principle(
        name,
        decorator_list,
        semantic.current_scope(),
        semantic,
        &checker.settings().pep8_naming.classmethod_decorators,
        &checker.settings().pep8_naming.staticmethod_decorators,
    )
    .then_some(
        "Consider adding `@typing.override` if changing the function signature \
            would violate the Liskov Substitution Principle",
    );
    if exceeds_total(total) {
        let mut diagnostic = checker.report_diagnostic(
            TooManyParameters {
                c_args: total,
                max_args: settings.pylint.max_args,
            },
            range,
        );
        if let Some(help) = help {
            diagnostic.help(help);
        }
    }
    if exceeds_positional(positional) {
        let mut diagnostic = checker.report_diagnostic(
            TooManyPositionalParameters {
                c_pos: positional,
                max_pos: settings.pylint.max_positional_args,
            },
            range,
        );
        if let Some(help) = help {
            diagnostic.help(help);
        }
    }
}
