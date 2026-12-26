//! Rules from [flake8-errmsg](https://pypi.org/project/flake8-errmsg/).
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test]
    fn defaults() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_errmsg/EM.py"),
            &settings::LinterSettings::for_rules(vec![
                Rule::StringLiteralInException,
                Rule::FStringInException,
                Rule::StrFormatInException,
            ]),
        )?;
        assert_diagnostics!("defaults", diagnostics);
        Ok(())
    }

    #[test]
    fn custom() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_errmsg/EM.py"),
            &settings::LinterSettings {
                flake8_errmsg: super::settings::Settings {
                    max_string_length: 20,
                },
                ..settings::LinterSettings::for_rules(vec![
                    Rule::StringLiteralInException,
                    Rule::FStringInException,
                    Rule::StrFormatInException,
                ])
            },
        )?;
        assert_diagnostics!("custom", diagnostics);
        Ok(())
    }

    #[test_case(Rule::StringLiteralInException, Path::new("EM101.pyx"))]
    #[test_case(Rule::FStringInException, Path::new("EM102.pyx"))]
    #[test_case(Rule::StrFormatInException, Path::new("EM103.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_errmsg/cython").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
