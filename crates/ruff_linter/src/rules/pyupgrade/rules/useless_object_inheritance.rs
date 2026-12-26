use ruff_diagnostics::Applicability;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast as ast;
use ruff_text_size::Ranged;

use crate::CythonSupport;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::{Parentheses, remove_argument};
use crate::rules::pyupgrade::rules::unnecessary_class_parentheses::c_class_parentheses;
use crate::{AlwaysFixableViolation, Edit, Fix};

/// ## What it does
/// Checks for classes that inherit from `object`.
///
/// ## Why is this bad?
/// Since Python 3, all classes inherit from `object` by default, so `object` can
/// be omitted from the list of base classes.
///
/// ## Example
///
/// ```python
/// class Foo(object): ...
/// ```
///
/// Use instead:
///
/// ```python
/// class Foo: ...
/// ```
///
/// ## Fix safety
/// This fix is unsafe if it would cause comments to be deleted.
///
/// ## References
/// - [PEP 3115 – Metaclasses in Python 3000](https://peps.python.org/pep-3115/)
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.155",
    category = Category::Complexity,
    cython = CythonSupport::Supported
)]
pub(crate) struct UselessObjectInheritance {
    name: String,
}

impl AlwaysFixableViolation for UselessObjectInheritance {
    #[derive_message_formats]
    fn message(&self) -> String {
        let UselessObjectInheritance { name } = self;
        format!("Class `{name}` inherits from `object`")
    }

    fn fix_title(&self) -> String {
        "Remove `object` inheritance".to_string()
    }
}

/// UP004
pub(crate) fn useless_object_inheritance(checker: &Checker, class_def: &ast::StmtClassDef) {
    let Some(arguments) = class_def.arguments.as_deref() else {
        return;
    };

    for base in &*arguments.args {
        if !checker.semantic().match_builtin_expr(base, "object") {
            continue;
        }

        let mut diagnostic = checker.report_diagnostic(
            UselessObjectInheritance {
                name: class_def.name.to_string(),
            },
            base.range(),
        );

        diagnostic.try_set_fix(|| {
            let edit = remove_argument(
                base,
                arguments,
                Parentheses::Remove,
                checker.locator().contents(),
                checker.tokens(),
            )?;

            let range = edit.range();
            let applicability = if checker.comment_ranges().intersects(range) {
                Applicability::Unsafe
            } else {
                Applicability::Safe
            };

            Ok(Fix::applicable_edit(edit, applicability))
        });
    }
}

/// UP004, for the base of a `cdef class`.
pub(crate) fn useless_object_inheritance_c_class(
    checker: &Checker,
    class_def: &ast::StmtCClassDef,
) {
    let payload = &class_def.payload;

    for base in &payload.bases {
        if !is_object_type(base) || !checker.semantic().has_builtin_binding("object") {
            continue;
        }

        let mut diagnostic = checker.report_diagnostic(
            UselessObjectInheritance {
                name: payload.name.to_string(),
            },
            base.range(),
        );

        // Extension types have at most one base, so a lone `object` is the only case in which
        // dropping the parentheses is the whole fix.
        if let [_] = &*payload.bases
            && let Some(range) = c_class_parentheses(checker, class_def)
        {
            let applicability = if checker.comment_ranges().intersects(range) {
                Applicability::Unsafe
            } else {
                Applicability::Safe
            };
            diagnostic.set_fix(Fix::applicable_edit(
                Edit::range_deletion(range),
                applicability,
            ));
        }
    }
}

/// Returns `true` if `type_id` is the bare name `object`.
///
/// Depending on how the type is parsed, the name `object` is either a named base type with a
/// nameless declarator, or the name of the declarator of a type without a base type.
fn is_object_type(type_id: &ast::CTypeId) -> bool {
    match (type_id.base_type.as_deref(), &type_id.declarator) {
        (
            Some(ast::CType::Name(ast::CTypeName {
                path,
                name: Some(name),
                is_basic: false,
                is_complex: false,
                signedness: ast::CSignedness::Unspecified,
                longness: ast::CLongness::Unspecified,
                ..
            })),
            ast::CDeclarator::Name(ast::CDeclaratorName { name: None, .. }),
        ) => path.is_empty() && name == "object",
        (
            None,
            ast::CDeclarator::Name(ast::CDeclaratorName {
                name: Some(name), ..
            }),
        ) => name == "object",
        _ => false,
    }
}
