//! Rules from [flake8-bugbear](https://pypi.org/project/flake8-bugbear/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use ruff_db::diagnostic::DiagnosticTag;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;

    use crate::settings::LinterSettings;
    use crate::test::{test_path, test_snippet};

    use ruff_python_ast::PythonVersion;

    #[test_case(Rule::ClassAsDataStructure, Path::new("class_as_data_structure.py"))]
    #[test_case(Rule::DuplicateValue, Path::new("B033.py"))]
    #[test_case(Rule::EmptyMethodWithoutAbstractDecorator, Path::new("B027.pyi"))]
    #[test_case(Rule::FunctionCallInParameterDefault, Path::new("B006_B008.py"))]
    #[test_case(Rule::MutableParameterDefault, Path::new("B006_4.py"))]
    #[test_case(Rule::MutableParameterDefault, Path::new("B006_9.py"))]
    #[test_case(Rule::MutableParameterDefault, Path::new("B006_B008.py"))]
    #[test_case(Rule::StripWithDuplicateCharacters, Path::new("B005.py"))]
    #[test_case(Rule::MapWithoutExplicitStrict, Path::new("B912.py"))]
    #[test_case(
        Rule::UnusedLoopControlVariable,
        Path::new("cython/B007_B008_B015_B020_B023.pyx")
    )]
    #[test_case(
        Rule::FunctionCallInParameterDefault,
        Path::new("cython/B007_B008_B015_B020_B023.pyx")
    )]
    #[test_case(
        Rule::UselessComparison,
        Path::new("cython/B007_B008_B015_B020_B023.pyx")
    )]
    #[test_case(
        Rule::LoopVariableOverridesIterator,
        Path::new("cython/B007_B008_B015_B020_B023.pyx")
    )]
    #[test_case(
        Rule::FunctionUsesLoopVariable,
        Path::new("cython/B007_B008_B015_B020_B023.pyx")
    )]
    #[test_case(
        Rule::AbstractBaseClassWithoutAbstractMethod,
        Path::new("cython/B024.pyx")
    )]
    #[test_case(
        Rule::AssertRaisesExceptionOrBaseException,
        Path::new("cython/B017.pyx")
    )]
    #[test_case(Rule::AssignmentToOsEnviron, Path::new("cython/B003.pyx"))]
    #[test_case(Rule::CachedInstanceMethod, Path::new("cython/B019.pyx"))]
    #[test_case(
        Rule::ClassAsDataStructure,
        Path::new("cython/class_as_data_structure.pyx")
    )]
    #[test_case(Rule::DuplicateHandlerException, Path::new("cython/B014.pyx"))]
    #[test_case(Rule::DuplicateTryBlockException, Path::new("cython/B025.pyx"))]
    #[test_case(Rule::DuplicateValue, Path::new("cython/B033.pyx"))]
    #[test_case(
        Rule::EmptyMethodWithoutAbstractDecorator,
        Path::new("cython/B027.pyx")
    )]
    #[test_case(Rule::ExceptWithEmptyTuple, Path::new("cython/B029.pyx"))]
    #[test_case(Rule::ExceptWithNonExceptionClasses, Path::new("cython/B030.pyx"))]
    #[test_case(Rule::FStringDocstring, Path::new("cython/B021.pyx"))]
    #[test_case(Rule::GetattrWithConstant, Path::new("cython/B009.pyx"))]
    #[test_case(Rule::JumpStatementInFinally, Path::new("cython/B012.pyx"))]
    #[test_case(Rule::NoExplicitStacklevel, Path::new("cython/B028.pyx"))]
    #[test_case(Rule::RaiseLiteral, Path::new("cython/B016.pyx"))]
    #[test_case(Rule::RaiseWithoutFromInsideExcept, Path::new("cython/B904.pyx"))]
    #[test_case(Rule::ReSubPositionalArguments, Path::new("cython/B034.pyx"))]
    #[test_case(Rule::RedundantTupleInExceptionHandler, Path::new("cython/B013.pyx"))]
    #[test_case(Rule::ReuseOfGroupbyGenerator, Path::new("cython/B031.pyx"))]
    #[test_case(Rule::DelattrWithConstant, Path::new("cython/B043.pyx"))]
    #[test_case(Rule::StarArgAfterKeyword, Path::new("cython/B026.pyx"))]
    #[test_case(Rule::StaticKeyDictComprehension, Path::new("cython/B035.pyx"))]
    #[test_case(Rule::StripWithDuplicateCharacters, Path::new("cython/B005.pyx"))]
    #[test_case(Rule::UnaryPrefixIncrementDecrement, Path::new("cython/B002.pyx"))]
    #[test_case(Rule::UnintentionalTypeAnnotation, Path::new("cython/B032.pyx"))]
    #[test_case(Rule::UnreliableCallableCheck, Path::new("cython/B004.pyx"))]
    #[test_case(Rule::UselessContextlibSuppress, Path::new("cython/B022.pyx"))]
    #[test_case(Rule::UselessExpression, Path::new("cython/B018.pyx"))]
    #[test_case(Rule::ReturnInGenerator, Path::new("cython/B901.pyx"))]
    #[test_case(Rule::LoopIteratorMutation, Path::new("cython/B909.pyx"))]
    #[test_case(Rule::MutableContextvarDefault, Path::new("cython/B039.pyx"))]
    #[test_case(Rule::BatchedWithoutExplicitStrict, Path::new("cython/B911.pyx"))]
    #[test_case(Rule::MapWithoutExplicitStrict, Path::new("cython/B912.pyx"))]
    #[test_case(Rule::SetattrWithConstant, Path::new("cython/B010.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_bugbear").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::MutableParameterDefault, Path::new("B006_4.py"))]
    #[test_case(Rule::MutableParameterDefault, Path::new("B006_9.py"))]
    #[test_case(Rule::MutableParameterDefault, Path::new("B006_B008.py"))]
    #[test_case(Rule::StripWithDuplicateCharacters, Path::new("B005.py"))]
    fn preview_rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("preview__{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_bugbear").join(path).as_path(),
            &LinterSettings::for_rule(rule_code)
                .with_preview_mode()
                .with_target_version(PythonVersion::PY314),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(
        Rule::ClassAsDataStructure,
        Path::new("class_as_data_structure.py"),
        PythonVersion::PY39
    )]
    #[test_case(
        Rule::MapWithoutExplicitStrict,
        Path::new("B912.py"),
        PythonVersion::PY313
    )]
    fn rules_with_target_version(
        rule_code: Rule,
        path: &Path,
        target_version: PythonVersion,
    ) -> Result<()> {
        let snapshot = format!(
            "{}_py{}{}_{}",
            rule_code.name(),
            target_version.major,
            target_version.minor,
            path.to_string_lossy(),
        );
        let diagnostics = test_path(
            Path::new("flake8_bugbear").join(path).as_path(),
            &LinterSettings::for_rule(rule_code).with_target_version(target_version),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn b007_unnecessary_tag_only_for_certain_cases() {
        let settings = LinterSettings::for_rule(Rule::UnusedLoopControlVariable);

        let certain = test_snippet(
            r"
for i in range(3):
    print(1)
",
            &settings,
        );
        assert_eq!(certain.len(), 1);
        assert!(
            certain[0]
                .primary_tags()
                .is_some_and(|tags| tags.contains(&DiagnosticTag::Unnecessary))
        );

        let uncertain = test_snippet(
            r"
for i in range(3):
    print(locals())
",
            &settings,
        );
        assert_eq!(uncertain.len(), 1);
        assert!(
            !uncertain[0]
                .primary_tags()
                .is_some_and(|tags| tags.contains(&DiagnosticTag::Unnecessary))
        );
    }

    #[test_case(Rule::ZipWithoutExplicitStrict, Path::new("B905.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_bugbear/cython").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
