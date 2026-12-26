use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast as ast;
use ruff_python_ast::{Decorator, Identifier};
use ruff_python_semantic::analyze::visibility;
use ruff_python_semantic::{Definition, DefinitionId, Member, MemberKind};
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::pylint::helpers::{is_cython_extension_type_method, is_known_dunder_method};
use crate::{CythonSupport, Violation};

/// ## What it does
/// Checks for dunder methods that have no special meaning in Python 3.
///
/// ## Why is this bad?
/// Misspelled or no longer supported dunder name methods may cause your code to not function
/// as expected.
///
/// Since dunder methods are associated with customizing the behavior
/// of a class in Python, introducing a dunder method such as `__foo__`
/// that diverges from standard Python dunder methods could potentially
/// confuse someone reading the code.
///
/// This rule will detect all methods starting and ending with at least
/// one underscore (e.g., `_str_`), but ignores known dunder methods (like
/// `__init__`), as well as methods that are marked with [`@override`][override].
///
/// Additional dunder methods names can be allowed via the
/// [`lint.pylint.allow-dunder-method-names`] setting.
///
/// ## Example
///
/// ```python
/// class Foo:
///     def __init_(self): ...
/// ```
///
/// Use instead:
///
/// ```python
/// class Foo:
///     def __init__(self): ...
/// ```
///
/// ## Options
/// - `lint.pylint.allow-dunder-method-names`
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(
    preview_since = "v0.0.285",
    category = Category::Pedantic,
    cython = CythonSupport::Supported
)]
pub(crate) struct BadDunderMethodName {
    name: String,
}

impl Violation for BadDunderMethodName {
    #[derive_message_formats]
    fn message(&self) -> String {
        let BadDunderMethodName { name } = self;
        format!("Dunder method `{name}` has no special meaning in Python 3")
    }
}

/// PLW3201
pub(crate) fn bad_dunder_method_name(
    checker: &Checker,
    method: &ast::StmtFunctionDef,
    parent: DefinitionId,
) {
    check_bad_dunder_method_name(checker, &method.name, &method.decorator_list, parent);
}

pub(crate) fn bad_c_dunder_method_name(
    checker: &Checker,
    method: &ast::StmtCFunctionDef,
    parent: DefinitionId,
) {
    let Some(name) = method.payload.declarator.name() else {
        return;
    };
    check_bad_dunder_method_name(checker, name, &method.payload.decorator_list, parent);
}

fn check_bad_dunder_method_name(
    checker: &Checker,
    name: &Identifier,
    decorator_list: &[Decorator],
    parent: DefinitionId,
) {
    // https://github.com/astral-sh/ruff/issues/14535
    if checker.source_type.is_stub() {
        return;
    }
    // If the name isn't a dunder, skip it.
    if !name.starts_with('_') || !name.ends_with('_') {
        return;
    }

    // If the name is explicitly allowed, skip it.
    if is_known_dunder_method(name)
        || (is_cython_extension_type_method(name) && is_in_extension_type(checker, parent))
        || checker
            .settings()
            .pylint
            .allow_dunder_method_names
            .contains(name.as_str())
        || matches!(name.as_str(), "_")
    {
        return;
    }

    if visibility::is_override(decorator_list, checker.semantic()) {
        return;
    }

    checker.report_diagnostic(
        BadDunderMethodName {
            name: name.to_string(),
        },
        name.range(),
    );
}

/// Returns `true` if the definition is an extension type (`cdef class`).
fn is_in_extension_type(checker: &Checker, parent: DefinitionId) -> bool {
    matches!(
        checker.semantic().definitions[parent],
        Definition::Member(Member {
            kind: MemberKind::CClass(_) | MemberKind::NestedCClass(_),
            ..
        })
    )
}
