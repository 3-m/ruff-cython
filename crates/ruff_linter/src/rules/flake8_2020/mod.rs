//! Rules from [flake8-2020](https://pypi.org/project/flake8-2020/).
mod helpers;
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::SysVersionSlice3, Path::new("cython/YTT101.pyx"))]
    #[test_case(Rule::SysVersion2, Path::new("cython/YTT102.pyx"))]
    #[test_case(Rule::SysVersionCmpStr3, Path::new("cython/YTT103.pyx"))]
    #[test_case(Rule::SysVersionInfo0Eq3, Path::new("cython/YTT201.pyx"))]
    #[test_case(Rule::SixPY3, Path::new("cython/YTT202.pyx"))]
    #[test_case(Rule::SysVersionInfo1CmpInt, Path::new("cython/YTT203.pyx"))]
    #[test_case(Rule::SysVersionInfoMinorCmpInt, Path::new("cython/YTT204.pyx"))]
    #[test_case(Rule::SysVersion0, Path::new("cython/YTT301.pyx"))]
    #[test_case(Rule::SysVersionCmpStr10, Path::new("cython/YTT302.pyx"))]
    #[test_case(Rule::SysVersionSlice1, Path::new("cython/YTT303.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_2020").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
