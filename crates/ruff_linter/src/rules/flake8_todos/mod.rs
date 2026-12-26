pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::MissingTodoColon, Path::new("cython/TD004.pyx"))]
    #[test_case(Rule::MissingTodoDescription, Path::new("cython/TD005.pyx"))]
    #[test_case(Rule::InvalidTodoCapitalization, Path::new("cython/TD006.pyx"))]
    #[test_case(Rule::MissingSpaceAfterTodoColon, Path::new("cython/TD007.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_todos").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
