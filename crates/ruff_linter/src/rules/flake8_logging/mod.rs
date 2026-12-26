//! Rules from [flake8-logging](https://pypi.org/project/flake8-logging/).
pub(crate) mod helpers;
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::test::test_path;

    #[test_case(Rule::DirectLoggerInstantiation, Path::new("cython/LOG001.pyx"))]
    #[test_case(Rule::FilePathAsLoggerName, Path::new("cython/LOG002.pyx"))]
    #[test_case(Rule::LoggingExceptionWithFalsyExcInfo, Path::new("cython/LOG007.pyx"))]
    #[test_case(Rule::LoggingWarnConstant, Path::new("cython/LOG009.pyx"))]
    #[test_case(
        Rule::LoggingExceptionOutsideExceptHandler,
        Path::new("cython/LOG004.pyx")
    )]
    #[test_case(
        Rule::LoggingExcInfoOutsideExceptHandler,
        Path::new("cython/LOG014.pyx")
    )]
    #[test_case(Rule::RootLoggerCall, Path::new("cython/LOG015.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_logging").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
