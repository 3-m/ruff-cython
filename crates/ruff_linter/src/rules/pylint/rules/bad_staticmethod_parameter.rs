use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast as ast;
use ruff_python_ast::{Decorator, Identifier};
use ruff_python_semantic::Scope;
use ruff_python_semantic::analyze::function_type;
use ruff_python_semantic::analyze::function_type::FunctionType;
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{CythonSupport, Violation};

/// ## What it does
/// Checks for static methods that use `self` or `cls` as their first parameter.
/// This rule also applies to `__new__` methods, which are implicitly static.
///
/// ## Why is this bad?
/// [PEP 8] recommends the use of `self` and `cls` as the first parameters for
/// instance methods and class methods, respectively. Naming the first parameter
/// of a static method as `self` or `cls` can be misleading, as static methods
/// do not receive an instance or class reference as their first argument.
///
/// ## Example
/// ```python
/// class Wolf:
///     @staticmethod
///     def eat(self):
///         pass
/// ```
///
/// Use instead:
/// ```python
/// class Wolf:
///     @staticmethod
///     def eat(sheep):
///         pass
/// ```
///
/// ## Options
///
/// - `lint.pep8-naming.classmethod-decorators`
/// - `lint.pep8-naming.staticmethod-decorators`
///
/// [PEP 8]: https://peps.python.org/pep-0008/#function-and-method-arguments
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "0.6.0",
    category = Category::Suspicious,
    cython = CythonSupport::Supported
)]
pub(crate) struct BadStaticmethodParameter {
    argument_name: String,
}

impl Violation for BadStaticmethodParameter {
    #[derive_message_formats]
    fn message(&self) -> String {
        let Self { argument_name } = self;
        format!("First parameter of a static method should not be named `{argument_name}`")
    }
}

/// PLW0211
pub(crate) fn bad_staticmethod_parameter(checker: &Checker, scope: &Scope) {
    let Some(func) = scope.kind.as_function() else {
        return;
    };

    let ast::StmtFunctionDef {
        name,
        decorator_list,
        parameters,
        ..
    } = func;

    let Some(parent) = checker.semantic().first_non_type_parent_scope(scope) else {
        return;
    };

    let Some(self_or_cls) = parameters.first_positional() else {
        return;
    };

    check_staticmethod_argument(
        checker,
        name,
        decorator_list,
        Some((
            &self_or_cls.name,
            self_or_cls.range_without_default(checker.tokens()),
        )),
        parent.kind.is_class_body(),
    );
}

pub(crate) fn bad_c_staticmethod_argument(checker: &Checker, function: &ast::StmtCFunctionDef) {
    let payload = &function.payload;
    let Some(name) = payload.declarator.name() else {
        return;
    };
    let first_parameter = payload
        .declarator
        .parameters()
        .and_then(|parameters| parameters.first())
        .and_then(ast::CParameter::name);
    check_staticmethod_argument(
        checker,
        name,
        &payload.decorator_list,
        first_parameter.map(|name| (name, name.range())),
        true,
    );
}

fn check_staticmethod_argument(
    checker: &Checker,
    name: &Identifier,
    decorator_list: &[Decorator],
    first_parameter: Option<(&Identifier, TextRange)>,
    is_method: bool,
) {
    if !is_method {
        return;
    }
    let type_ = function_type::classify_in_class(
        name,
        decorator_list,
        checker.semantic(),
        &checker.settings().pep8_naming.classmethod_decorators,
        &checker.settings().pep8_naming.staticmethod_decorators,
    );
    if !matches!(type_, FunctionType::StaticMethod | FunctionType::NewMethod) {
        return;
    }
    let Some((self_or_cls, range)) = first_parameter else {
        return;
    };

    match (name.as_str(), self_or_cls.as_str()) {
        ("__new__", "cls") => {
            return;
        }
        (_, "self" | "cls") => {}
        _ => return,
    }

    checker.report_diagnostic(
        BadStaticmethodParameter {
            argument_name: self_or_cls.to_string(),
        },
        range,
    );
}
