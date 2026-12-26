use crate::CythonSupport;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::is_dunder;
use ruff_python_ast::{
    Decorator, Expr, ExprName, Identifier, Stmt, StmtAssign, StmtCClassDef, StmtClassDef,
};
use ruff_text_size::Ranged;
use rustc_hash::FxHashSet;

use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::ruff::helpers::{DataclassKind, dataclass_kind};

/// ## What it does
/// Checks for implicit class variables in dataclasses.
///
/// Variables matching the [`lint.dummy-variable-rgx`] are excluded
/// from this rule.
///
/// ## Why is this bad?
/// Class variables are shared between all instances of that class.
/// In dataclasses, fields with no annotations at all
/// are implicitly considered class variables, and a `TypeError` is
/// raised if a user attempts to initialize an instance of the class
/// with this field.
///
///
/// ```python
/// @dataclass
/// class C:
///     a = 1
///     b: str = ""
///
/// C(a = 42)  # TypeError: C.__init__() got an unexpected keyword argument 'a'
/// ```
///
/// ## Example
///
/// ```python
/// from dataclasses import dataclass
///
///
/// @dataclass
/// class C:
///     a = 1
/// ```
///
/// Use instead:
///
/// ```python
/// from dataclasses import dataclass
/// from typing import ClassVar
///
///
/// @dataclass
/// class C:
///     a: ClassVar[int] = 1
/// ```
///
/// ## Options
/// - [`lint.dummy-variable-rgx`]
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "0.9.7", category = Category::Suspicious, cython = CythonSupport::Supported)]
pub(crate) struct ImplicitClassVarInDataclass;

impl Violation for ImplicitClassVarInDataclass {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Assignment without annotation found in dataclass body".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Use `ClassVar[...]`".to_string())
    }
}

/// RUF045
pub(crate) fn implicit_class_var_in_dataclass(checker: &mut Checker, class_def: &StmtClassDef) {
    implicit_class_var_in_dataclass_in(checker, &class_def.decorator_list, &class_def.body);
}

/// RUF045, for a Cython `cdef class`.
pub(crate) fn implicit_class_var_in_c_dataclass(checker: &mut Checker, class_def: &StmtCClassDef) {
    implicit_class_var_in_dataclass_in(checker, &class_def.payload.decorator_list, &class_def.body);
}

fn implicit_class_var_in_dataclass_in(
    checker: &mut Checker,
    decorator_list: &[Decorator],
    body: &[Stmt],
) {
    let dataclass_kind = dataclass_kind(decorator_list, checker.semantic());

    if !matches!(dataclass_kind, Some((DataclassKind::Stdlib, _))) {
        return;
    }

    let c_declared_names = body
        .iter()
        .filter_map(Stmt::as_c_decl_stmt)
        .flat_map(|statement| statement.payload.declarators.iter())
        .filter_map(|declarator| declarator.name())
        .map(Identifier::as_str)
        .collect::<FxHashSet<_>>();

    for statement in body {
        let Stmt::Assign(StmtAssign { targets, .. }) = statement else {
            continue;
        };

        if targets.len() > 1 {
            continue;
        }

        let target = targets.first().unwrap();
        let Expr::Name(ExprName { id, .. }) = target else {
            continue;
        };

        if c_declared_names.contains(id.as_str()) {
            continue;
        }

        if checker.settings().dummy_variable_rgx.is_match(id.as_str()) {
            continue;
        }

        if is_dunder(id.as_str()) {
            continue;
        }

        checker.report_diagnostic(ImplicitClassVarInDataclass, target.range());
    }
}
