//! Rules from [flake8-simplify](https://pypi.org/project/flake8-simplify/).
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::CollapsibleIf, Path::new("SIM102.py"))]
    #[test_case(Rule::SuppressibleException, Path::new("SIM105_4.py"))]
    #[test_case(Rule::IfElseAssignmentToSameVariable, Path::new("SIM108.py"))]
    #[test_case(Rule::DuplicateIsinstanceCall, Path::new("cython/SIM101.pyx"))]
    #[test_case(Rule::CollapsibleIf, Path::new("cython/SIM102.pyx"))]
    #[test_case(Rule::NeedlessBool, Path::new("cython/SIM103.pyx"))]
    #[test_case(Rule::SuppressibleException, Path::new("cython/SIM105.pyx"))]
    #[test_case(Rule::ReturnInTryExceptFinally, Path::new("cython/SIM107.pyx"))]
    #[test_case(Rule::IfElseAssignmentToSameVariable, Path::new("cython/SIM108.pyx"))]
    #[test_case(Rule::CompareWithTuple, Path::new("cython/SIM109.pyx"))]
    #[test_case(Rule::ReimplementedBuiltin, Path::new("cython/SIM110.pyx"))]
    #[test_case(
        Rule::UncapitalizedEnvironmentVariables,
        Path::new("cython/SIM112.pyx")
    )]
    #[test_case(Rule::ManualLoopCounter, Path::new("cython/SIM113.pyx"))]
    #[test_case(Rule::IfWithIdenticalBranches, Path::new("cython/SIM114.pyx"))]
    #[test_case(Rule::OpenFileWithoutContextManager, Path::new("cython/SIM115.pyx"))]
    #[test_case(Rule::IfElseBlockInsteadOfDictLookup, Path::new("cython/SIM116.pyx"))]
    #[test_case(Rule::MultipleWithStatements, Path::new("cython/SIM117.pyx"))]
    #[test_case(Rule::InDictKeys, Path::new("cython/SIM118.pyx"))]
    #[test_case(Rule::NegateEqualOp, Path::new("cython/SIM201.pyx"))]
    #[test_case(Rule::NegateNotEqualOp, Path::new("cython/SIM202.pyx"))]
    #[test_case(Rule::DoubleNegation, Path::new("cython/SIM208.pyx"))]
    #[test_case(Rule::IfExprWithTrueFalse, Path::new("cython/SIM210.pyx"))]
    #[test_case(Rule::IfExprWithFalseTrue, Path::new("cython/SIM211.pyx"))]
    #[test_case(Rule::IfExprWithNegatedElseAsCondition, Path::new("cython/SIM212.pyx"))]
    #[test_case(Rule::ExprAndNotExpr, Path::new("cython/SIM220.pyx"))]
    #[test_case(Rule::ExprOrNotExpr, Path::new("cython/SIM221.pyx"))]
    #[test_case(Rule::ExprOrTrue, Path::new("cython/SIM222.pyx"))]
    #[test_case(Rule::ExprAndFalse, Path::new("cython/SIM223.pyx"))]
    #[test_case(Rule::YodaConditions, Path::new("cython/SIM300.pyx"))]
    #[test_case(Rule::IfElseBlockInsteadOfDictGet, Path::new("cython/SIM401.pyx"))]
    #[test_case(Rule::SplitStaticString, Path::new("cython/SIM905.pyx"))]
    #[test_case(Rule::DictGetWithNoneDefault, Path::new("cython/SIM910.pyx"))]
    #[test_case(Rule::ZipDictKeysAndValues, Path::new("cython/SIM911.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_simplify").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
