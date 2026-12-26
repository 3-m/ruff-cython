//! Rules from [tryceratops](https://pypi.org/project/tryceratops/).
pub(crate) mod helpers;
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;

    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::RaiseExceptionOrBaseException, Path::new("cython/TRY002.pyx"))]
    #[test_case(Rule::RaiseExceptionWithMessage, Path::new("cython/TRY003.pyx"))]
    #[test_case(Rule::TypeCheckWithoutTypeError, Path::new("cython/TRY004.pyx"))]
    #[test_case(Rule::VerboseRaise, Path::new("cython/TRY201.pyx"))]
    #[test_case(Rule::UselessTryExcept, Path::new("cython/TRY203.pyx"))]
    #[test_case(Rule::TryConsiderElse, Path::new("cython/TRY300.pyx"))]
    #[test_case(Rule::RaiseWithinTry, Path::new("cython/TRY301.pyx"))]
    #[test_case(Rule::LoggingErrorInsteadOfException, Path::new("cython/TRY400.pyx"))]
    #[test_case(
        Rule::RedundantExceptionInLoggingMessage,
        Path::new("cython/TRY401.pyx")
    )]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("tryceratops").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
