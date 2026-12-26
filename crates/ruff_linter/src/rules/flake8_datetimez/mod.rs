//! Rules from [flake8-datetimez](https://pypi.org/project/flake8-datetimez/).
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

    #[test_case(Rule::CallDatetimeWithoutTzinfo, Path::new("cython/DTZ001.pyx"))]
    #[test_case(Rule::CallDatetimeToday, Path::new("cython/DTZ002.pyx"))]
    #[test_case(Rule::CallDatetimeUtcnow, Path::new("cython/DTZ003.pyx"))]
    #[test_case(Rule::CallDatetimeUtcfromtimestamp, Path::new("cython/DTZ004.pyx"))]
    #[test_case(Rule::CallDatetimeNowWithoutTzinfo, Path::new("cython/DTZ005.pyx"))]
    #[test_case(Rule::CallDatetimeFromtimestamp, Path::new("cython/DTZ006.pyx"))]
    #[test_case(Rule::CallDatetimeStrptimeWithoutZone, Path::new("cython/DTZ007.pyx"))]
    #[test_case(Rule::CallDateToday, Path::new("cython/DTZ011.pyx"))]
    #[test_case(Rule::CallDateFromtimestamp, Path::new("cython/DTZ012.pyx"))]
    #[test_case(Rule::DatetimeMinMax, Path::new("cython/DTZ901.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_datetimez").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
