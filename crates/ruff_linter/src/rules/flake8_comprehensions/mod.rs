//! Rules from [flake8-comprehensions](https://pypi.org/project/flake8-comprehensions/).
mod fixes;
mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::test::test_path;

    #[test_case(Rule::UnnecessaryCollectionCall, Path::new("C408.py"))]
    #[test_case(Rule::UnnecessaryListCallAroundSorted, Path::new("cython/C413.pyx"))]
    #[test_case(Rule::UnnecessaryCollectionCall, Path::new("cython/C408.pyx"))]
    #[test_case(Rule::UnnecessaryComprehension, Path::new("cython/C416.pyx"))]
    #[test_case(Rule::UnnecessaryComprehensionInAnyOrAll, Path::new("cython/C419.pyx"))]
    #[test_case(
        Rule::UnnecessaryDictComprehensionForIterable,
        Path::new("cython/C420.pyx")
    )]
    #[test_case(Rule::UnnecessaryDoubleCastOrProcess, Path::new("cython/C414.pyx"))]
    #[test_case(Rule::UnnecessaryListCall, Path::new("cython/C411.pyx"))]
    #[test_case(Rule::UnnecessaryListComprehensionDict, Path::new("cython/C404.pyx"))]
    #[test_case(Rule::UnnecessaryListComprehensionSet, Path::new("cython/C403.pyx"))]
    #[test_case(Rule::UnnecessaryLiteralDict, Path::new("cython/C406.pyx"))]
    #[test_case(Rule::UnnecessaryLiteralSet, Path::new("cython/C405.pyx"))]
    #[test_case(Rule::UnnecessaryLiteralWithinDictCall, Path::new("cython/C418.pyx"))]
    #[test_case(Rule::UnnecessaryLiteralWithinListCall, Path::new("cython/C410.pyx"))]
    #[test_case(Rule::UnnecessaryLiteralWithinTupleCall, Path::new("cython/C409.pyx"))]
    #[test_case(Rule::UnnecessaryMap, Path::new("cython/C417.pyx"))]
    #[test_case(Rule::UnnecessarySubscriptReversal, Path::new("cython/C415.pyx"))]
    #[test_case(Rule::UnnecessaryGeneratorDict, Path::new("cython/C400_C402.pyx"))]
    #[test_case(Rule::UnnecessaryGeneratorList, Path::new("cython/C400_C402.pyx"))]
    #[test_case(Rule::UnnecessaryGeneratorSet, Path::new("cython/C400_C402.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_comprehensions").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::UnnecessaryCollectionCall, Path::new("C408.py"))]
    fn allow_dict_calls_with_keyword_arguments(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!(
            "{}_{}_allow_dict_calls_with_keyword_arguments",
            rule_code.name(),
            path.to_string_lossy()
        );
        let diagnostics = test_path(
            Path::new("flake8_comprehensions").join(path).as_path(),
            &LinterSettings {
                flake8_comprehensions: super::settings::Settings {
                    allow_dict_calls_with_keyword_arguments: true,
                },
                ..LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
