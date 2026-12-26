//! Rules from [flake8-annotations](https://pypi.org/project/flake8-annotations/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use ruff_python_ast::PythonVersion;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::test::test_path;

    #[test]
    fn auto_return_type() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_annotations/auto_return_type.py"),
            &LinterSettings {
                ..LinterSettings::for_rules(vec![
                    Rule::MissingReturnAnnotationForPublicFunction,
                    Rule::MissingReturnAnnotationForPrivateFunction,
                    Rule::MissingReturnAnnotationForSpecialMethod,
                    Rule::MissingReturnAnnotationForStaticMethod,
                    Rule::MissingReturnAnnotationForClassMethod,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn auto_return_type_py38() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_annotations/auto_return_type.py"),
            &LinterSettings {
                unresolved_target_version: PythonVersion::PY38.into(),
                ..LinterSettings::for_rules(vec![
                    Rule::MissingReturnAnnotationForPublicFunction,
                    Rule::MissingReturnAnnotationForPrivateFunction,
                    Rule::MissingReturnAnnotationForSpecialMethod,
                    Rule::MissingReturnAnnotationForStaticMethod,
                    Rule::MissingReturnAnnotationForClassMethod,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Rule::UnannotatedParameter, Path::new("cython/ANN001.pyx"))]
    #[test_case(Rule::UnannotatedArgs, Path::new("cython/ANN002.pyx"))]
    #[test_case(Rule::UnannotatedKwargs, Path::new("cython/ANN003.pyx"))]
    #[test_case(
        Rule::MissingReturnAnnotationForPublicFunction,
        Path::new("cython/ANN201.pyx")
    )]
    #[test_case(
        Rule::MissingReturnAnnotationForPrivateFunction,
        Path::new("cython/ANN202.pyx")
    )]
    #[test_case(
        Rule::MissingReturnAnnotationForSpecialMethod,
        Path::new("cython/ANN204.pyx")
    )]
    #[test_case(
        Rule::MissingReturnAnnotationForStaticMethod,
        Path::new("cython/ANN205.pyx")
    )]
    #[test_case(
        Rule::MissingReturnAnnotationForClassMethod,
        Path::new("cython/ANN206.pyx")
    )]
    #[test_case(Rule::AnyType, Path::new("cython/ANN401.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_annotations").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
