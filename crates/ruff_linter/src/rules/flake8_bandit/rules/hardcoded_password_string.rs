use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, CDeclarator, CDeclaratorName, Expr};
use ruff_text_size::Ranged;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::cython::CythonSupport;

use crate::rules::flake8_bandit::helpers::{matches_password_name, string_literal};

/// ## What it does
/// Checks for potential uses of hardcoded passwords in strings.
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
/// ```python
/// SECRET_KEY = "hunter2"
/// ```
///
/// Use instead:
/// ```python
/// import os
///
/// SECRET_KEY = os.environ["SECRET_KEY"]
/// ```
///
/// ## References
/// - [Common Weakness Enumeration: CWE-259](https://cwe.mitre.org/data/definitions/259.html)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.116", category = Category::Pedantic, cython = CythonSupport::Supported)]
pub(crate) struct HardcodedPasswordString {
    name: String,
}

impl Violation for HardcodedPasswordString {
    #[derive_message_formats]
    fn message(&self) -> String {
        let HardcodedPasswordString { name } = self;
        format!(
            "Possible hardcoded password assigned to: \"{}\"",
            name.escape_debug()
        )
    }
}

fn password_target(target: &Expr) -> Option<&str> {
    let target_name = match target {
        // variable = "s3cr3t"
        Expr::Name(ast::ExprName { id, .. }) => id.as_str(),
        // d["password"] = "s3cr3t"
        Expr::Subscript(ast::ExprSubscript { slice, .. }) => match slice.as_ref() {
            Expr::StringLiteral(ast::ExprStringLiteral { value, .. }) => value.to_str(),
            _ => return None,
        },
        // obj.password = "s3cr3t"
        Expr::Attribute(ast::ExprAttribute { attr, .. }) => attr,
        _ => return None,
    };

    if matches_password_name(target_name) {
        Some(target_name)
    } else {
        None
    }
}

/// S105
pub(crate) fn compare_to_hardcoded_password_string(checker: &Checker, compare: &ast::ExprCompare) {
    for comp in compare.comparators() {
        if string_literal(comp).is_none_or(str::is_empty) {
            continue;
        }
        let Some(name) = password_target(compare.first_operand()) else {
            continue;
        };
        checker.report_diagnostic(
            HardcodedPasswordString {
                name: name.to_string(),
            },
            comp.range(),
        );
    }
}

/// S105
pub(crate) fn assign_hardcoded_password_string(checker: &Checker, value: &Expr, targets: &[Expr]) {
    if string_literal(value)
        .as_ref()
        .is_some_and(|string| !string.is_empty())
    {
        for target in targets {
            if let Some(name) = password_target(target) {
                checker.report_diagnostic(
                    HardcodedPasswordString {
                        name: name.to_string(),
                    },
                    value.range(),
                );
                return;
            }
        }
    }
}

/// S105, for the initialized declarators of a `cdef` or `cpdef` declaration, such as
/// `cdef str password = "s3cr3t"`.
pub(crate) fn assign_hardcoded_password_string_c(checker: &Checker, c_decl: &ast::StmtCDecl) {
    for declarator in &c_decl.payload.declarators {
        if let Some(CDeclaratorName {
            name: Some(name),
            default: Some(value),
            ..
        }) = initialized_name(declarator)
            && string_literal(value).is_some_and(|string| !string.is_empty())
            && matches_password_name(name.as_str())
        {
            checker.report_diagnostic(
                HardcodedPasswordString {
                    name: name.to_string(),
                },
                value.range(),
            );
        }
    }
}

/// Returns the name declarator at the leaf of `declarator`, which holds the initializer even when
/// the name is wrapped, as in `cdef char *password = "s3cr3t"`.
fn initialized_name(declarator: &CDeclarator) -> Option<&CDeclaratorName> {
    match declarator {
        CDeclarator::Name(name) => Some(name),
        CDeclarator::Pointer(ast::CDeclaratorPointer { base, .. })
        | CDeclarator::Qualified(ast::CDeclaratorQualified { base, .. })
        | CDeclarator::Reference(ast::CDeclaratorReference { base, .. })
        | CDeclarator::Array(ast::CDeclaratorArray { base, .. })
        | CDeclarator::Function(ast::CDeclaratorFunction { base, .. }) => initialized_name(base),
        CDeclarator::Grouped(ast::CDeclaratorGrouped { inner, .. }) => initialized_name(inner),
        CDeclarator::Operator(_) => None,
    }
}
