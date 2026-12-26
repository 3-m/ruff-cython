use ruff_python_ast::PySourceType;
use ruff_python_semantic::Exceptions;
use ruff_python_stdlib::builtins::version_builtin_was_added;

use crate::checkers::ast::Checker;
use crate::codes::Rule;
use crate::rules::pyflakes;

/// Run lint rules over all [`UnresolvedReference`] entities in the [`SemanticModel`].
pub(crate) fn unresolved_references(checker: &Checker) {
    if !checker.any_rule_enabled(&[
        Rule::PossiblyUndefinedNameWithStarImport,
        Rule::UndefinedName,
    ]) {
        return;
    }

    // A `.pxi` is pasted into whichever file includes it, so unresolved references cannot be
    // checked until it is analyzed in that context.
    if checker.source_type == PySourceType::CythonInclude {
        return;
    }
    if checker.cython_declarations_may_be_incomplete() {
        return;
    }

    for reference in checker.semantic.unresolved_references() {
        if reference.is_wildcard_import() {
            // F405
            checker.report_diagnostic_if_enabled(
                pyflakes::rules::PossiblyUndefinedNameWithStarImport {
                    name: reference.name(checker.source()).to_string(),
                },
                reference.range(),
            );
        } else {
            // F821
            if checker.is_rule_enabled(Rule::UndefinedName) {
                // Wildcard imports can hide a declaration, but do not make wildcard-import
                // diagnostics or unrelated binding diagnostics uncertain.
                if checker.cython_wildcard_imports_may_define_names() {
                    continue;
                }
                if checker.semantic.in_no_type_check() {
                    continue;
                }

                // Avoid flagging if `NameError` is handled.
                if reference.exceptions().contains(Exceptions::NAME_ERROR) {
                    continue;
                }

                // Cython accepts a string annotation whose contents name nothing, because
                // `annotation_typing` resolves it against Cython's own types and falls back to
                // "Python object" when that fails. `def f(a: "no such type")` compiles cleanly,
                // so an unresolved name inside one is not an error here.
                if checker.source_type.is_cython() && reference.in_string_type_definition() {
                    continue;
                }

                // Cython analyzes all module-scope C declarations before any use, so a
                // reference to one that appears later in the file is still resolved:
                // `libcpp/string.pxd` calls `const string&` long before `cdef cppclass string`.
                if checker.source_type.is_cython()
                    && checker
                        .semantic
                        .cython_declares_at_module_scope(reference.name(checker.source()))
                {
                    continue;
                }

                // Cython's `autotestdict` directive, on by default, gives every compiled module a
                // `__test__` dict of its doctests. Nothing in the source declares it.
                if checker.source_type.is_cython() && reference.name(checker.source()) == "__test__"
                {
                    continue;
                }

                // Allow __path__.
                if checker.in_init_module() {
                    if reference.name(checker.source()) == "__path__" {
                        continue;
                    }
                }

                // Bare local annotations can be initialized through nested `nonlocal`
                // rebindings. If such a rebinding exists, skip F821.
                if let Some(annotation_binding_id) = reference.annotation_binding_id() {
                    if checker
                        .semantic
                        .rebinding_scopes(annotation_binding_id)
                        .is_some_and(|scopes| !scopes.is_empty())
                    {
                        continue;
                    }
                }

                let symbol_name = reference.name(checker.source());

                checker.report_diagnostic(
                    pyflakes::rules::UndefinedName {
                        name: symbol_name.to_string(),
                        minor_version_builtin_added: version_builtin_was_added(symbol_name),
                    },
                    reference.range(),
                );
            }
        }
    }
}
