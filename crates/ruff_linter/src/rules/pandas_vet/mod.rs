//! Rules from [pandas-vet](https://pypi.org/project/pandas-vet/).
pub(crate) mod helpers;
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::{Linter, Rule};
    use crate::test::{assert_notebook_path, test_path, test_resource_path, test_snippet};
    use crate::{assert_diagnostics, settings};

    #[test_case(
        r"
        import pandas as pd
        employees = pd.DataFrame(employee_dict)
    ",
        "PD901_pass_non_df"
    )]
    #[test_case(
        r"
        import pandas as pd
        employees_df = pd.DataFrame(employee_dict)
    ",
        "PD901_pass_part_df"
    )]
    #[test_case(
        r"
        import pandas as pd
        my_function(df=data)
    ",
        "PD901_pass_df_param"
    )]
    #[test_case(
        r"
        import pandas as pd
        df = pd.DataFrame()
    ",
        "PD901_fail_df_var"
    )]
    fn contents(contents: &str, snapshot: &str) {
        let diagnostics = test_snippet(
            contents,
            &settings::LinterSettings::for_rules(Linter::PandasVet.rules()),
        );
        assert_diagnostics!(snapshot, diagnostics);
    }

    #[test_case(Rule::PandasUseOfInplaceArgument, Path::new("PD002.py"))]
    #[test_case(
        Rule::PandasUseOfDotReadTable,
        Path::new("cython/pandas_use_of_dot_read_table.pyx")
    )]
    #[test_case(Rule::PandasUseOfInplaceArgument, Path::new("cython/PD002.pyx"))]
    #[test_case(Rule::PandasNuniqueConstantSeriesCheck, Path::new("cython/PD101.pyx"))]
    fn paths(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pandas_vet").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn pd002_fix_at_notebook_cell_start() -> Result<()> {
        let actual = test_resource_path("fixtures").join("pandas_vet/PD002_cell_start.ipynb");
        let expected =
            test_resource_path("fixtures").join("pandas_vet/PD002_cell_start_expected.ipynb");

        assert_notebook_path(
            actual,
            expected,
            &settings::LinterSettings::for_rule(Rule::PandasUseOfInplaceArgument),
        )?;

        Ok(())
    }

    #[test_case(Rule::PandasUseOfDotIsNull, Path::new("PD003.pyx"))]
    #[test_case(Rule::PandasUseOfDotNotNull, Path::new("PD004.pyx"))]
    #[test_case(Rule::PandasUseOfDotIx, Path::new("PD007.pyx"))]
    #[test_case(Rule::PandasUseOfDotAt, Path::new("PD008.pyx"))]
    #[test_case(Rule::PandasUseOfDotIat, Path::new("PD009.pyx"))]
    #[test_case(Rule::PandasUseOfDotPivotOrUnstack, Path::new("PD010.pyx"))]
    #[test_case(Rule::PandasUseOfDotValues, Path::new("PD011.pyx"))]
    #[test_case(Rule::PandasUseOfDotStack, Path::new("PD013.pyx"))]
    #[test_case(Rule::PandasUseOfPdMerge, Path::new("PD015.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pandas_vet/cython").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
