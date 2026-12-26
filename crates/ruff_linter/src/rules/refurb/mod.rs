//! Rules from [refurb](https://pypi.org/project/refurb/)/

pub(crate) mod helpers;
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use ruff_python_ast::PythonVersion;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::ManualPathWrite, Path::new("FURB103_0.py"))]
    #[test_case(Rule::SlicedIntegerBaseConversion, Path::new("FURB116.py"))]
    #[test_case(Rule::ManualPathRead, Path::new("cython/FURB101.pyx"))]
    #[test_case(Rule::RepeatedAppend, Path::new("cython/FURB113.pyx"))]
    #[test_case(Rule::IfExprWithBodyAsCondition, Path::new("cython/FURB110.pyx"))]
    #[test_case(Rule::ReimplementedOperator, Path::new("cython/FURB118.pyx"))]
    #[test_case(Rule::ForLoopWrites, Path::new("cython/FURB122.pyx"))]
    #[test_case(Rule::ReadlinesInFor, Path::new("cython/FURB129.pyx"))]
    #[test_case(Rule::DeleteFullSlice, Path::new("cython/FURB131.pyx"))]
    #[test_case(Rule::CheckAndRemoveFromSet, Path::new("cython/FURB132.pyx"))]
    #[test_case(Rule::IfExprMinMax, Path::new("cython/FURB136.pyx"))]
    #[test_case(Rule::ReimplementedStarmap, Path::new("cython/FURB140.pyx"))]
    #[test_case(Rule::ForLoopSetMutations, Path::new("cython/FURB142.pyx"))]
    #[test_case(Rule::SliceCopy, Path::new("cython/FURB145.pyx"))]
    #[test_case(Rule::UnnecessaryEnumerate, Path::new("cython/FURB148.pyx"))]
    #[test_case(Rule::HardcodedMathConstant, Path::new("cython/FURB152.pyx"))]
    #[test_case(
        Rule::ConsecutiveGlobalOrNonlocalStatements,
        Path::new("cython/FURB154.pyx")
    )]
    #[test_case(Rule::HardcodedStringCharset, Path::new("cython/FURB156.pyx"))]
    #[test_case(Rule::VerboseDecimalConstructor, Path::new("cython/FURB157.pyx"))]
    #[test_case(Rule::UnnecessaryFromFloat, Path::new("cython/FURB164.pyx"))]
    #[test_case(Rule::PrintEmptyString, Path::new("cython/FURB105.pyx"))]
    #[test_case(Rule::ImplicitCwd, Path::new("cython/FURB177.pyx"))]
    #[test_case(Rule::SingleItemMembershipTest, Path::new("cython/FURB171.pyx"))]
    #[test_case(Rule::BitCount, Path::new("cython/FURB161.pyx"))]
    #[test_case(Rule::IntOnSlicedStr, Path::new("cython/FURB166.pyx"))]
    #[test_case(Rule::RegexFlagAlias, Path::new("cython/FURB167.pyx"))]
    #[test_case(Rule::IsinstanceTypeNone, Path::new("cython/FURB168.pyx"))]
    #[test_case(Rule::TypeNoneComparison, Path::new("cython/FURB169.pyx"))]
    #[test_case(Rule::RedundantLogBase, Path::new("cython/FURB163.pyx"))]
    #[test_case(Rule::MetaClassABCMeta, Path::new("cython/FURB180.pyx"))]
    #[test_case(Rule::HashlibDigestHex, Path::new("cython/FURB181.pyx"))]
    #[test_case(Rule::ListReverseCopy, Path::new("cython/FURB187.pyx"))]
    #[test_case(Rule::ManualPathWrite, Path::new("cython/FURB103.pyx"))]
    #[test_case(Rule::SlicedIntegerBaseConversion, Path::new("cython/FURB116.pyx"))]
    #[test_case(Rule::SortedMinMax, Path::new("cython/FURB192.pyx"))]
    #[test_case(Rule::SliceToRemovePrefixOrSuffix, Path::new("cython/FURB188.pyx"))]
    #[test_case(Rule::SubclassBuiltin, Path::new("cython/FURB189.pyx"))]
    #[test_case(Rule::FromisoformatReplaceZ, Path::new("cython/FURB162.pyx"))]
    #[test_case(
        Rule::ReimplementedOperator,
        Path::new("cython/FURB118_annotation_typing_false.pyx")
    )]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("refurb").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn manual_path_write_python_39() -> Result<()> {
        let diagnostics = test_path(
            Path::new("refurb/FURB103_0.py"),
            &settings::LinterSettings::for_rule(Rule::ManualPathWrite)
                .with_target_version(PythonVersion::PY39),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn fstring_number_format_python_311() -> Result<()> {
        let diagnostics = test_path(
            Path::new("refurb/FURB116.py"),
            &settings::LinterSettings::for_rule(Rule::SlicedIntegerBaseConversion)
                .with_target_version(PythonVersion::PY311),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }
}
