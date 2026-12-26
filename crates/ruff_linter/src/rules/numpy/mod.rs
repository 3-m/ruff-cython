//! NumPy-specific rules.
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

    #[test_case(Rule::NumpyDeprecatedTypeAlias, Path::new("cython/NPY001.pyx"))]
    #[test_case(Rule::NumpyLegacyRandom, Path::new("cython/NPY002.pyx"))]
    #[test_case(Rule::NumpyDeprecatedFunction, Path::new("cython/NPY003.pyx"))]
    #[test_case(Rule::Numpy2Deprecation, Path::new("cython/NPY201.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("numpy").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
