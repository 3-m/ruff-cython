//! Rules from [flake8-pytest-style](https://pypi.org/project/flake8-pytest-style/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub mod settings;
pub mod types;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::settings::types::IdentifierPattern;
    use crate::test::test_path;
    use crate::{assert_diagnostics, assert_diagnostics_diff, settings};

    use super::settings::Settings;
    use super::types;

    #[test_case(
        Rule::PytestFixtureIncorrectParenthesesStyle,
        Path::new("PT001.py"),
        Settings::default(),
        "PT001_default"
    )]
    #[test_case(
        Rule::PytestFixtureIncorrectParenthesesStyle,
        Path::new("PT001.py"),
        Settings {
            fixture_parentheses: true,
            ..Settings::default()
        },
        "PT001_parentheses"
    )]
    #[test_case(
        Rule::PytestExtraneousScopeFunction,
        Path::new("PT003.py"),
        Settings::default(),
        "PT003"
    )]
    #[test_case(
        Rule::PytestParametrizeNamesWrongType,
        Path::new("PT006.py"),
        Settings::default(),
        "PT006_default"
    )]
    #[test_case(
        Rule::PytestParametrizeNamesWrongType,
        Path::new("PT006.py"),
        Settings {
            parametrize_names_type: types::ParametrizeNameType::Csv,
            ..Settings::default()
        },
        "PT006_csv"
    )]
    #[test_case(
        Rule::PytestParametrizeNamesWrongType,
        Path::new("PT006.py"),
        Settings {
            parametrize_names_type: types::ParametrizeNameType::List,
            ..Settings::default()
        },
        "PT006_list"
    )]
    #[test_case(
        Rule::PytestParametrizeValuesWrongType,
        Path::new("PT007.py"),
        Settings::default(),
        "PT007_list_of_tuples"
    )]
    #[test_case(
        Rule::PytestParametrizeValuesWrongType,
        Path::new("PT007.py"),
        Settings {
            parametrize_values_type: types::ParametrizeValuesType::Tuple,
            ..Settings::default()
        },
        "PT007_tuple_of_tuples"
    )]
    #[test_case(
        Rule::PytestParametrizeValuesWrongType,
        Path::new("PT007.py"),
        Settings {
            parametrize_values_type: types::ParametrizeValuesType::Tuple,
            parametrize_values_row_type: types::ParametrizeValuesRowType::List,
            ..Settings::default()
        },
        "PT007_tuple_of_lists"
    )]
    #[test_case(
        Rule::PytestParametrizeValuesWrongType,
        Path::new("PT007.py"),
        Settings {
            parametrize_values_row_type: types::ParametrizeValuesRowType::List,
            ..Settings::default()
        },
        "PT007_list_of_lists"
    )]
    #[test_case(
        Rule::PytestRaisesTooBroad,
        Path::new("PT011.py"),
        Settings::default(),
        "PT011_default"
    )]
    #[test_case(
        Rule::PytestRaisesTooBroad,
        Path::new("PT011.py"),
        Settings {
            raises_extend_require_match_for: vec![IdentifierPattern::new("ZeroDivisionError").unwrap()],
            ..Settings::default()
        },
        "PT011_extend_broad_exceptions"
    )]
    #[test_case(
        Rule::PytestRaisesTooBroad,
        Path::new("PT011.py"),
        Settings {
            raises_require_match_for: vec![IdentifierPattern::new("ZeroDivisionError").unwrap()],
            ..Settings::default()
        },
        "PT011_replace_broad_exceptions"
    )]
    #[test_case(
        Rule::PytestRaisesTooBroad,
        Path::new("PT011.py"),
        Settings {
            raises_require_match_for: vec![IdentifierPattern::new("*").unwrap()],
            ..Settings::default()
        },
        "PT011_glob_all"
    )]
    #[test_case(
        Rule::PytestRaisesTooBroad,
        Path::new("PT011.py"),
        Settings {
            raises_require_match_for: vec![IdentifierPattern::new("pickle.*").unwrap()],
            ..Settings::default()
        },
        "PT011_glob_prefix"
    )]
    #[test_case(
        Rule::PytestDuplicateParametrizeTestCases,
        Path::new("PT014.py"),
        Settings::default(),
        "PT014"
    )]
    #[test_case(
        Rule::PytestCompositeAssertion,
        Path::new("PT018.py"),
        Settings::default(),
        "PT018"
    )]
    #[test_case(
        Rule::PytestDeprecatedYieldFixture,
        Path::new("PT020.py"),
        Settings::default(),
        "PT020"
    )]
    #[test_case(
        Rule::PytestDeprecatedYieldFixture,
        Path::new("PT020_1.py"),
        Settings::default(),
        "PT020_1"
    )]
    #[test_case(
        Rule::PytestDeprecatedYieldFixture,
        Path::new("PT020_2.py"),
        Settings::default(),
        "PT020_2"
    )]
    #[test_case(
        Rule::PytestIncorrectMarkParenthesesStyle,
        Path::new("PT023.py"),
        Settings::default(),
        "PT023_default"
    )]
    #[test_case(
        Rule::PytestIncorrectMarkParenthesesStyle,
        Path::new("PT023.py"),
        Settings {
            mark_parentheses: true,
            ..Settings::default()
        },
        "PT023_parentheses"
    )]
    #[test_case(
        Rule::PytestUnittestRaisesAssertion,
        Path::new("PT027_1.py"),
        Settings::default(),
        "PT027_1"
    )]
    #[test_case(
        Rule::PytestWarnsTooBroad,
        Path::new("PT030.py"),
        Settings::default(),
        "PT030_default"
    )]
    #[test_case(
        Rule::PytestWarnsTooBroad,
        Path::new("PT030.py"),
        Settings {
            warns_extend_require_match_for: vec![IdentifierPattern::new("EncodingWarning").unwrap()],
            ..Settings::default()
        },
        "PT030_extend_broad_exceptions"
    )]
    #[test_case(
        Rule::PytestWarnsTooBroad,
        Path::new("PT030.py"),
        Settings {
            warns_require_match_for: vec![IdentifierPattern::new("EncodingWarning").unwrap()],
            ..Settings::default()
        },
        "PT030_replace_broad_exceptions"
    )]
    #[test_case(
        Rule::PytestWarnsTooBroad,
        Path::new("PT030.py"),
        Settings {
            warns_require_match_for: vec![IdentifierPattern::new("*").unwrap()],
            ..Settings::default()
        },
        "PT030_glob_all"
    )]
    #[test_case(
        Rule::PytestWarnsTooBroad,
        Path::new("PT030.py"),
        Settings {
            warns_require_match_for: vec![IdentifierPattern::new("foo.*").unwrap()],
            ..Settings::default()
        },
        "PT030_glob_prefix"
    )]
    #[test_case(
        Rule::PytestParameterWithDefaultValue,
        Path::new("cython/is_pytest_test.pyx"),
        Settings::default(),
        "is_pytest_test_cython"
    )]
    #[test_case(
        Rule::PytestFixtureIncorrectParenthesesStyle,
        Path::new("cython/PT001.pyx"),
        Settings::default(),
        "PT001_default_cython"
    )]
    #[test_case(
        Rule::PytestFixturePositionalArguments,
        Path::new("cython/PT002.pyx"),
        Settings::default(),
        "PT002_cython"
    )]
    #[test_case(
        Rule::PytestExtraneousScopeFunction,
        Path::new("cython/PT003.pyx"),
        Settings::default(),
        "PT003_cython"
    )]
    #[test_case(
        Rule::PytestPatchWithLambda,
        Path::new("cython/PT008.pyx"),
        Settings::default(),
        "PT008_cython"
    )]
    #[test_case(
        Rule::PytestUnittestAssertion,
        Path::new("cython/PT009.pyx"),
        Settings::default(),
        "PT009_cython";
        "PT009_cython"
    )]
    #[test_case(
        Rule::PytestRaisesWithoutException,
        Path::new("cython/PT010.pyx"),
        Settings::default(),
        "PT010_cython"
    )]
    #[test_case(
        Rule::PytestRaisesTooBroad,
        Path::new("cython/PT011.pyx"),
        Settings::default(),
        "PT011_default_cython"
    )]
    #[test_case(
        Rule::PytestRaisesWithMultipleStatements,
        Path::new("cython/PT012.pyx"),
        Settings::default(),
        "PT012_cython"
    )]
    #[test_case(
        Rule::PytestIncorrectPytestImport,
        Path::new("cython/PT013.pyx"),
        Settings::default(),
        "PT013_cython"
    )]
    #[test_case(
        Rule::PytestDuplicateParametrizeTestCases,
        Path::new("cython/PT014.pyx"),
        Settings::default(),
        "PT014_cython"
    )]
    #[test_case(
        Rule::PytestAssertAlwaysFalse,
        Path::new("cython/PT015.pyx"),
        Settings::default(),
        "PT015_cython"
    )]
    #[test_case(
        Rule::PytestFailWithoutMessage,
        Path::new("cython/PT016.pyx"),
        Settings::default(),
        "PT016_cython"
    )]
    #[test_case(
        Rule::PytestDeprecatedYieldFixture,
        Path::new("cython/PT020.pyx"),
        Settings::default(),
        "PT020_cython"
    )]
    #[test_case(
        Rule::PytestFixtureFinalizerCallback,
        Path::new("cython/PT021.pyx"),
        Settings::default(),
        "PT021_cython"
    )]
    #[test_case(
        Rule::PytestUselessYieldFixture,
        Path::new("cython/PT022.pyx"),
        Settings::default(),
        "PT022_cython"
    )]
    #[test_case(
        Rule::PytestIncorrectMarkParenthesesStyle,
        Path::new("cython/PT023.pyx"),
        Settings::default(),
        "PT023_cython"
    )]
    #[test_case(
        Rule::PytestUnnecessaryAsyncioMarkOnFixture,
        Path::new("cython/PT024.pyx"),
        Settings::default(),
        "PT024_cython"
    )]
    #[test_case(
        Rule::PytestErroneousUseFixturesOnFixture,
        Path::new("cython/PT025.pyx"),
        Settings::default(),
        "PT025_cython"
    )]
    #[test_case(
        Rule::PytestUseFixturesWithoutArguments,
        Path::new("cython/PT026.pyx"),
        Settings::default(),
        "PT026_cython"
    )]
    #[test_case(
        Rule::PytestUnittestRaisesAssertion,
        Path::new("cython/PT027.pyx"),
        Settings::default(),
        "PT027_0_cython"
    )]
    #[test_case(
        Rule::PytestWarnsTooBroad,
        Path::new("cython/PT030.pyx"),
        Settings::default(),
        "PT030_default_cython"
    )]
    #[test_case(
        Rule::PytestWarnsWithMultipleStatements,
        Path::new("cython/PT031.pyx"),
        Settings::default(),
        "PT031_cython"
    )]
    fn test_pytest_style(
        rule_code: Rule,
        path: &Path,
        plugin_settings: Settings,
        name: &str,
    ) -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_pytest_style").join(path).as_path(),
            &settings::LinterSettings {
                flake8_pytest_style: plugin_settings,
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(name, diagnostics);
        Ok(())
    }

    #[test_case(Rule::PytestExtraneousScopeFunction, Path::new("PT003.py"))]
    #[test_case(Rule::PytestCompositeAssertion, Path::new("PT018.py"))]
    #[test_case(Rule::PytestDeprecatedYieldFixture, Path::new("PT020.py"))]
    #[test_case(Rule::PytestDeprecatedYieldFixture, Path::new("PT020_1.py"))]
    #[test_case(Rule::PytestDeprecatedYieldFixture, Path::new("PT020_2.py"))]
    fn preview_rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("preview__{}_{}", rule_code.name(), path.to_string_lossy());
        assert_diagnostics_diff!(
            snapshot,
            Path::new("flake8_pytest_style").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
            &settings::LinterSettings::for_rule(rule_code).with_preview_mode(),
        );
        Ok(())
    }
}
