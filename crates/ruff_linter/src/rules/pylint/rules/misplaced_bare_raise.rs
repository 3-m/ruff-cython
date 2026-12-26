use crate::CythonSupport;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, CDeclarator, CExceptionKind, CType, Stmt};
use ruff_python_semantic::ScopeKind;
use ruff_python_semantic::analyze::cython::is_python_object_c_type;
use ruff_python_stdlib::builtins::is_cython_c_type;
use ruff_text_size::Ranged;
use rustc_hash::FxHashSet;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::pylint::helpers::in_dunder_method;

/// ## What it does
/// Checks for bare `raise` statements outside of exception handlers.
///
/// ## Why is this bad?
/// A bare `raise` statement without an exception object will re-raise the last
/// exception that was active in the current scope, and is typically used
/// within an exception handler to re-raise the caught exception.
///
/// If a bare `raise` is used outside of an exception handler, it will generate
/// an error due to the lack of an active exception.
///
/// Note that a bare `raise` within a  `finally` block will work in some cases
/// (namely, when the exception is raised within the `try` block), but should
/// be avoided as it can lead to confusing behavior.
///
/// ## Example
/// ```python
/// from typing import Any
///
///
/// def is_some(obj: Any) -> bool:
///     if obj is None:
///         raise
/// ```
///
/// Use instead:
/// ```python
/// from typing import Any
///
///
/// def is_some(obj: Any) -> bool:
///     if obj is None:
///         raise ValueError("`obj` cannot be `None`")
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.5.0", category = Category::Suspicious, cython = CythonSupport::Supported)]
pub(crate) struct MisplacedBareRaise;

impl Violation for MisplacedBareRaise {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Bare `raise` statement is not inside an exception handler".to_string()
    }
}

/// PLE0704
pub(crate) fn misplaced_bare_raise(checker: &Checker, raise: &ast::StmtRaise) {
    if raise.exc.is_some() {
        return;
    }

    if checker.semantic().in_exception_handler() {
        return;
    }

    if let ScopeKind::CFunction(function) = checker.semantic().current_scope().kind {
        let propagates_exceptions =
            function
                .payload
                .declarator
                .exception_spec()
                .is_none_or(|exception| match &exception.kind {
                    CExceptionKind::NoExcept => {
                        function
                            .payload
                            .return_type
                            .as_deref()
                            .is_none_or(|return_type| {
                                !return_declarator_is_c_value(&function.payload.declarator)
                                    && !is_definitely_c_type(
                                        checker,
                                        return_type,
                                        &mut FxHashSet::default(),
                                    )
                            })
                    }
                    _ => true,
                });
        if propagates_exceptions {
            return;
        }
    }

    if in_dunder_method("__exit__", checker.semantic(), checker.settings()) {
        return;
    }

    checker.report_diagnostic(MisplacedBareRaise, raise.range());
}

fn is_definitely_c_type(
    checker: &Checker,
    c_type: &CType,
    visited: &mut FxHashSet<ruff_python_semantic::BindingId>,
) -> bool {
    if is_python_object_c_type(checker.semantic(), c_type) {
        return false;
    }

    match c_type {
        // `unsigned long` and `signed` have no explicit name: they are implicit-`int` spellings.
        CType::Name(name) if name.is_basic && name.name.is_none() => true,
        CType::Name(name) => {
            name.path.is_empty()
                && (name
                    .name
                    .as_ref()
                    .is_some_and(|name| is_cython_c_type(name.as_str()))
                    || name.name.as_ref().is_some_and(|name| {
                        checker
                            .semantic()
                            .lookup_symbol(name.as_str())
                            .binding_id()
                            .is_some_and(|binding_id| {
                                is_definitely_c_type_binding(checker, binding_id, visited)
                            })
                    }))
        }
        CType::Qualified(qualified) => is_definitely_c_type(checker, &qualified.base_type, visited),
        CType::Grouped(_)
        | CType::Tuple(_)
        | CType::Templated(_)
        | CType::MemoryView(_)
        | CType::Nested(_) => false,
    }
}

fn is_definitely_c_type_binding(
    checker: &Checker,
    binding_id: ruff_python_semantic::BindingId,
    visited: &mut FxHashSet<ruff_python_semantic::BindingId>,
) -> bool {
    if !visited.insert(binding_id) {
        return false;
    }
    let binding = checker.semantic().binding(binding_id);
    match binding.kind {
        ruff_python_semantic::BindingKind::CTypeDefinition => {
            let Some(statement) = binding.statement(checker.semantic()) else {
                return false;
            };
            match statement {
                Stmt::CTypedef(typedef) => {
                    is_definitely_c_type(checker, &typedef.base_type, visited)
                }
                Stmt::CStruct(_) | Stmt::CEnum(_) | Stmt::CppClass(_) => true,
                Stmt::CFused(_) => false,
                _ => false,
            }
        }
        _ => false,
    }
}

fn return_declarator_is_c_value(declarator: &CDeclarator) -> bool {
    match declarator {
        CDeclarator::Pointer(_) | CDeclarator::Reference(_) | CDeclarator::Array(_) => true,
        CDeclarator::Qualified(node) => return_declarator_is_c_value(&node.base),
        CDeclarator::Grouped(node) => return_declarator_is_c_value(&node.inner),
        CDeclarator::Function(node) => return_declarator_is_c_value(&node.base),
        CDeclarator::Name(_) | CDeclarator::Operator(_) => false,
    }
}
