use ruff_python_ast as ast;
use ruff_text_size::{Ranged, TextRange};

use ruff_macros::{ViolationMetadata, derive_message_formats};

use crate::CythonSupport;
use crate::Violation;
use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::rules::pycodestyle::helpers::is_ambiguous_name;

/// ## What it does
/// Checks for the use of the characters 'l', 'O', or 'I' as variable names.
///
/// Note: This rule is automatically disabled for all stub files
/// (files with `.pyi` extensions). The rule has little relevance for authors
/// of stubs: a well-written stub should aim to faithfully represent the
/// interface of the equivalent .py file as it exists at runtime, including any
/// ambiguously named variables in the runtime module.
///
/// ## Why is this bad?
/// In some fonts, these characters are indistinguishable from the
/// numerals one and zero. When tempted to use 'l', use 'L' instead.
///
/// ## Example
/// ```python
/// l = 0
/// O = 123
/// I = 42
/// ```
///
/// Use instead:
/// ```python
/// L = 0
/// o = 123
/// i = 42
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.34",
    category = Category::Pedantic,
    cython = CythonSupport::Supported
)]
pub(crate) struct AmbiguousVariableName(pub String);

impl Violation for AmbiguousVariableName {
    #[derive_message_formats]
    fn message(&self) -> String {
        let AmbiguousVariableName(name) = self;
        format!("Ambiguous variable name: `{name}`")
    }
}

/// E741
pub(crate) fn ambiguous_variable_name(checker: &Checker, name: &str, range: TextRange) {
    if checker.source_type.is_stub() {
        return;
    }
    if is_ambiguous_name(name) {
        checker.report_diagnostic(AmbiguousVariableName(name.to_string()), range);
    }
}

/// E741, for the variables a `cdef` declaration introduces.
///
/// Declarators with a parameter list declare functions (see E743), not variables.
pub(crate) fn ambiguous_c_declaration_name(checker: &Checker, c_decl: &ast::StmtCDecl) {
    for name in c_decl
        .payload
        .declarators
        .iter()
        .filter(|declarator| declarator.parameters().is_none())
        .filter_map(ast::CDeclarator::name)
    {
        ambiguous_variable_name(checker, name, name.range());
    }
}
