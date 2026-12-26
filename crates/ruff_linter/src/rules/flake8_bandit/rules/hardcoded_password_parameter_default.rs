use ruff_python_ast::{CParameter, Expr, Parameters};

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::cython::CythonSupport;

use crate::rules::flake8_bandit::helpers::{matches_password_name, string_literal};

/// ## What it does
/// Checks for potential uses of hardcoded passwords in function parameter
/// defaults.
///
/// ## Why is this bad?
/// Including a hardcoded password in source code is a security risk, as an
/// attacker could discover the password and use it to gain unauthorized
/// access.
///
/// Instead, store passwords and other secrets in configuration files,
/// environment variables, or other sources that are excluded from version
/// control.
///
/// ## Example
///
/// ```python
/// def connect_to_server(password="hunter2"): ...
/// ```
///
/// Use instead:
///
/// ```python
/// import os
///
///
/// def connect_to_server(password=os.environ["PASSWORD"]): ...
/// ```
///
/// ## References
/// - [Common Weakness Enumeration: CWE-259](https://cwe.mitre.org/data/definitions/259.html)
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.116",
    category = Category::Pedantic,
    cython = CythonSupport::Supported
)]
pub(crate) struct HardcodedPasswordParameterDefault {
    name: String,
}

impl Violation for HardcodedPasswordParameterDefault {
    #[derive_message_formats]
    fn message(&self) -> String {
        let HardcodedPasswordParameterDefault { name } = self;
        format!(
            "Possible hardcoded password assigned to function default: \"{}\"",
            name.escape_debug()
        )
    }
}

fn check_password_kwarg(checker: &Checker, kwarg_name: &str, default: &Expr) {
    if string_literal(default).is_none_or(str::is_empty) {
        return;
    }
    if !matches_password_name(kwarg_name) {
        return;
    }
    checker.report_diagnostic(
        HardcodedPasswordParameterDefault {
            name: kwarg_name.to_string(),
        },
        default.range(),
    );
}

/// S107
pub(crate) fn hardcoded_password_parameter_default(checker: &Checker, parameters: &Parameters) {
    for parameter in parameters {
        let Some(default) = parameter.default() else {
            continue;
        };
        check_password_kwarg(checker, &parameter.name, default);
    }
}

/// S107, for the parameters of a `cdef` or `cpdef` function.
pub(crate) fn hardcoded_password_default_c(checker: &Checker, parameters: &[CParameter]) {
    for parameter in parameters {
        if let Some(default) = parameter.default.as_deref()
            && let Some(name) = parameter.name()
        {
            check_password_kwarg(checker, name, default);
        }
    }
}
