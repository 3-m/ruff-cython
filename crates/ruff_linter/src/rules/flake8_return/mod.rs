//! Rules from [flake8-return](https://pypi.org/project/flake8-return/).
mod branch;
mod helpers;
pub(crate) mod rules;
mod visitor;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use ruff_python_ast::PySourceType;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::cython_companion::DISK_COMPANION_SOURCE;
    use crate::linter::{ParseSource, lint_only};
    use crate::registry::Rule;
    use crate::settings::{LinterSettings, flags};
    use crate::source_kind::SourceKind;
    use crate::test::test_path;

    #[test_case(Rule::UnnecessaryReturnNone, Path::new("cython/RET501.pyx"))]
    #[test_case(Rule::ImplicitReturnValue, Path::new("cython/RET502.pyx"))]
    #[test_case(Rule::ImplicitReturn, Path::new("cython/RET503.pyx"))]
    #[test_case(Rule::UnnecessaryAssign, Path::new("cython/RET504.pyx"))]
    #[test_case(Rule::UnnecessaryElseAfterReturn, Path::new("cython/RET505.pyx"))]
    #[test_case(Rule::UnnecessaryElseAfterRaise, Path::new("cython/RET506.pyx"))]
    #[test_case(Rule::UnnecessaryElseAfterContinue, Path::new("cython/RET507.pyx"))]
    #[test_case(Rule::UnnecessaryElseAfterBreak, Path::new("cython/RET508.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_return").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(PySourceType::Python, "", "cython.int", true; "python_annotations_are_not_c_types")]
    #[test_case(PySourceType::CythonPure, "", "cython.int", false; "pure_cython_c_return")]
    #[test_case(PySourceType::Cython, "", "cython.int", false; "cython_c_return")]
    #[test_case(PySourceType::CythonPure, "# cython: annotation_typing=False\n", "cython.int", true; "pure_cython_annotations_disabled")]
    #[test_case(PySourceType::Cython, "# cython: annotation_typing=False\n", "cython.int", true; "cython_annotations_disabled")]
    #[test_case(PySourceType::CythonPure, "", "bool", false; "pure_cython_bool_return")]
    #[test_case(PySourceType::CythonPure, "", "cython.object", true; "pure_cython_object_return")]
    #[test_case(PySourceType::CythonPure, "", "bool | None", true; "pure_cython_union_return")]
    #[test_case(PySourceType::CythonPure, "", "Alias", false; "pure_cython_typedef_c_return")]
    #[test_case(PySourceType::CythonPure, "", "ObjectAlias", true; "pure_cython_typedef_object_return")]
    fn annotated_c_return(
        source_type: PySourceType,
        directive: &str,
        annotation: &str,
        expected_diagnostic: bool,
    ) {
        let source = SourceKind::Python {
            code: format!(
                "{directive}import cython\nAlias = cython.typedef(cython.int)\nObjectAlias = cython.typedef(object)\n@cython.ccall\ndef f(flag: cython.bint) -> {annotation}:\n    if flag:\n        return 1\n"
            ),
            source_type,
        };
        let result = lint_only(
            Path::new("annotated_return.py"),
            None,
            &LinterSettings::for_rule(Rule::ImplicitReturn),
            flags::Noqa::Enabled,
            &source,
            source_type,
            ParseSource::None,
            &DISK_COMPANION_SOURCE,
        );
        assert!(!result.has_invalid_syntax());
        assert_eq!(!result.diagnostics.is_empty(), expected_diagnostic);
    }
}
