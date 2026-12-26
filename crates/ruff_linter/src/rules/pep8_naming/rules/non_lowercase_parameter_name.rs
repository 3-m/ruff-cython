use crate::CythonSupport;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{CDeclarator, ExprLambda, Parameters, StmtCFunctionDef, StmtFunctionDef};
use ruff_python_semantic::analyze::visibility::is_override;
use ruff_python_stdlib::str;
use ruff_text_size::{Ranged, TextRange};

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::pep8_naming::helpers::c_parameter_name;

/// ## What it does
/// Checks for parameter names that are not lowercase.
///
/// ## Why is this bad?
/// [PEP 8] recommends that function names should be lower case and separated
/// by underscores (also known as `snake_case`).
///
/// > Function names should be lowercase, with words separated by underscores
/// > as necessary to improve readability.
/// >
/// > Variable names follow the same convention as function names.
/// >
/// > mixedCase is allowed only in contexts where that’s already the
/// > prevailing style (e.g. threading.py), to retain backwards compatibility.
///
/// Methods decorated with [`@typing.override`][override] are ignored.
///
/// ## Example
/// ```python
/// def my_function(A, myArg):
///     pass
/// ```
///
/// Use instead:
/// ```python
/// def my_function(a, my_arg):
///     pass
/// ```
///
/// ## Options
/// - `lint.pep8-naming.ignore-names`
/// - `lint.pep8-naming.extend-ignore-names`
///
/// [PEP 8]: https://peps.python.org/pep-0008/#function-and-method-arguments
/// [preview]: https://docs.astral.sh/ruff/preview/
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.77",
    category = Category::Pedantic,
    cython = CythonSupport::Supported
)]
pub(crate) struct NonLowercaseParameterName {
    name: String,
}

impl Violation for NonLowercaseParameterName {
    #[derive_message_formats]
    fn message(&self) -> String {
        let NonLowercaseParameterName { name } = self;
        format!("Argument name `{name}` should be lowercase")
    }
}

/// N803
pub(crate) fn non_lowercase_parameter_name_function(
    checker: &Checker,
    function_def: &StmtFunctionDef,
) {
    let semantic = checker.semantic();
    let scope = semantic.current_scope();

    if scope.kind.is_class_body() && is_override(&function_def.decorator_list, semantic) {
        return;
    }

    non_lowercase_parameter_name(checker, &function_def.parameters);
}

/// N803
pub(crate) fn non_lowercase_parameter_name_c_function(
    checker: &Checker,
    function_def: &StmtCFunctionDef,
) {
    let semantic = checker.semantic();

    if semantic.current_scope().kind.is_class_body()
        && is_override(&function_def.payload.decorator_list, semantic)
    {
        return;
    }

    let Some(parameters) = function_def.payload.declarator.parameters() else {
        return;
    };

    for parameter in parameters {
        // The name of an untyped parameter, as in `cdef f(Arg)`, is included.
        if let Some(name) = parameter.name() {
            check_parameter_name(checker, name.as_str(), name.range());
        }
    }
}

/// N803 for a bodyless C function declaration.
pub(crate) fn invalid_argument_name_c_declaration(checker: &Checker, declarator: &CDeclarator) {
    if let Some(parameters) = declarator.parameters() {
        for parameter in parameters {
            if let Some(name) = c_parameter_name(checker.semantic(), parameter) {
                check_parameter_name(checker, name.as_str(), name.range());
            }
        }
    }
}

/// N803
pub(crate) fn non_lowercase_parameter_name_lambda(checker: &Checker, lambda: &ExprLambda) {
    let Some(parameters) = &lambda.parameters else {
        return;
    };

    non_lowercase_parameter_name(checker, parameters);
}

/// N803
fn non_lowercase_parameter_name(checker: &Checker, parameters: &Parameters) {
    for parameter in parameters {
        check_parameter_name(checker, parameter.name().as_str(), parameter.range());
    }
}

fn check_parameter_name(checker: &Checker, name: &str, range: TextRange) {
    if str::is_lowercase(name) || checker.settings().pep8_naming.ignore_names.matches(name) {
        return;
    }

    checker.report_diagnostic(
        NonLowercaseParameterName {
            name: name.to_string(),
        },
        range,
    );
}
