//! Ruff-specific rules.

mod helpers;
pub(crate) mod rules;
pub mod settings;
pub(crate) mod typing;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use regex::Regex;
    use ruff_python_ast::PythonVersion;
    use rustc_hash::FxHashSet;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::settings::types::{CompiledPerFileIgnoreList, PerFileIgnore, PreviewMode};
    use crate::source_kind::SourceKind;
    use crate::test::{test_contents, test_path, test_resource_path, test_snippet};
    use crate::{UnresolvedRuleSelector, assert_diagnostics, assert_diagnostics_diff, settings};

    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_0.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_1.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_2.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_3.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_4.py"))]
    #[test_case(Rule::QuadraticListSummation, Path::new("RUF017_0.py"))]
    #[test_case(Rule::NeverUnion, Path::new("RUF020.py"))]
    #[test_case(Rule::PossiblyMissingFStringPrefix, Path::new("RUF027_0.py"))]
    #[test_case(Rule::IncorrectlyParenthesizedTupleInSubscript, Path::new("RUF031.py"))]
    #[test_case(Rule::NoneNotAtEndOfUnion, Path::new("RUF036.pyi"))]
    #[test_case(Rule::UnnecessaryNestedLiteral, Path::new("RUF041.pyi"))]
    #[test_case(Rule::UnnecessaryCastToInt, Path::new("RUF046_CR.py"))]
    #[test_case(Rule::NeedlessElse, Path::new("RUF047_if.py"))]
    #[test_case(Rule::NeedlessElse, Path::new("RUF047_for.py"))]
    #[test_case(Rule::NeedlessElse, Path::new("RUF047_while.py"))]
    #[test_case(Rule::NeedlessElse, Path::new("RUF047_try.py"))]
    #[test_case(Rule::IfKeyInDictDel, Path::new("RUF051.py"))]
    #[test_case(Rule::UsedDummyVariable, Path::new("RUF052_0.py"))]
    #[test_case(Rule::FalsyDictGetFallback, Path::new("RUF056.py"))]
    #[test_case(Rule::IncorrectDecoratorOrder, Path::new("RUF074.py"))]
    #[test_case(Rule::UnknownRuleInSuppressionComment, Path::new("RUF102.py"))]
    #[test_case(Rule::UnknownRuleInSuppressionComment, Path::new("RUF102_1.py"))]
    #[test_case(Rule::NonEmptyInitModule, Path::new("RUF067/modules/__init__.py"))]
    #[test_case(
        Rule::CollectionLiteralConcatenation,
        Path::new("cython/RUF005_RUF015_RUF021_RUF043_RUF059.pyx")
    )]
    #[test_case(
        Rule::UnnecessaryIterableAllocationForFirstElement,
        Path::new("cython/RUF005_RUF015_RUF021_RUF043_RUF059.pyx")
    )]
    #[test_case(
        Rule::UnclearBooleanPrecedence,
        Path::new("cython/RUF005_RUF015_RUF021_RUF043_RUF059.pyx")
    )]
    #[test_case(
        Rule::PytestRaisesAmbiguousPattern,
        Path::new("cython/RUF005_RUF015_RUF021_RUF043_RUF059.pyx")
    )]
    #[test_case(
        Rule::UnusedUnpackedVariable,
        Path::new("cython/RUF005_RUF015_RUF021_RUF043_RUF059.pyx")
    )]
    #[test_case(Rule::AsyncioDanglingTask, Path::new("cython/RUF006.pyx"))]
    #[test_case(Rule::ZipInsteadOfPairwise, Path::new("cython/RUF007.pyx"))]
    #[test_case(Rule::MutableDataclassFieldDefault, Path::new("cython/RUF008.pyx"))]
    #[test_case(
        Rule::FunctionCallInDataclassFieldDefault,
        Path::new("cython/RUF009.pyx")
    )]
    #[test_case(Rule::ExplicitFStringTypeConversion, Path::new("cython/RUF010.pyx"))]
    #[test_case(Rule::ImplicitOptional, Path::new("cython/RUF013.pyx"))]
    #[test_case(Rule::InvalidIndexType, Path::new("cython/RUF016.pyx"))]
    #[test_case(Rule::QuadraticListSummation, Path::new("cython/RUF017.pyx"))]
    #[test_case(Rule::AssignmentInAssert, Path::new("cython/RUF018.pyx"))]
    #[test_case(Rule::UnnecessaryKeyCheck, Path::new("cython/RUF019.pyx"))]
    #[test_case(Rule::NeverUnion, Path::new("cython/RUF020.pyx"))]
    #[test_case(Rule::UnsortedDunderAll, Path::new("cython/RUF022.pyx"))]
    #[test_case(Rule::UnsortedDunderSlots, Path::new("cython/RUF023.pyx"))]
    #[test_case(Rule::MutableFromkeysValue, Path::new("cython/RUF024.pyx"))]
    #[test_case(Rule::DefaultFactoryKwarg, Path::new("cython/RUF026.pyx"))]
    #[test_case(Rule::PossiblyMissingFStringPrefix, Path::new("cython/RUF027.pyx"))]
    #[test_case(
        Rule::InvalidFormatterSuppressionComment,
        Path::new("cython/RUF028.pyx")
    )]
    #[test_case(Rule::UnusedAsync, Path::new("cython/RUF029.pyx"))]
    #[test_case(Rule::AssertWithPrintMessage, Path::new("cython/RUF030.pyx"))]
    #[test_case(
        Rule::IncorrectlyParenthesizedTupleInSubscript,
        Path::new("cython/RUF031.pyx")
    )]
    #[test_case(Rule::DecimalFromFloatLiteral, Path::new("cython/RUF032.pyx"))]
    #[test_case(Rule::PostInitDefault, Path::new("cython/RUF033.pyx"))]
    #[test_case(Rule::IfExprWithIdenticalBranches, Path::new("cython/RUF034.pyx"))]
    #[test_case(Rule::NoneNotAtEndOfUnion, Path::new("cython/RUF036.pyx"))]
    #[test_case(
        Rule::UnnecessaryEmptyIterableWithinDequeCall,
        Path::new("cython/RUF037.pyx")
    )]
    #[test_case(Rule::RedundantBoolLiteral, Path::new("cython/RUF038.pyx"))]
    #[test_case(Rule::NonStringLiteralAsAssertMessage, Path::new("cython/RUF040.pyx"))]
    #[test_case(Rule::UnnecessaryNestedLiteral, Path::new("cython/RUF041.pyx"))]
    #[test_case(Rule::UnnecessaryCastToInt, Path::new("cython/RUF046.pyx"))]
    #[test_case(Rule::NeedlessElse, Path::new("cython/RUF047.pyx"))]
    #[test_case(Rule::MapIntVersionParsing, Path::new("cython/RUF048.pyx"))]
    #[test_case(Rule::DataclassEnum, Path::new("cython/RUF049.pyx"))]
    #[test_case(Rule::UnnecessaryIf, Path::new("cython/RUF050.pyx"))]
    #[test_case(Rule::IfKeyInDictDel, Path::new("cython/RUF051.pyx"))]
    #[test_case(Rule::UsedDummyVariable, Path::new("cython/RUF052.pyx"))]
    #[test_case(Rule::FalsyDictGetFallback, Path::new("cython/RUF056.pyx"))]
    #[test_case(Rule::UnnecessaryRound, Path::new("cython/RUF057.pyx"))]
    #[test_case(Rule::StarmapZip, Path::new("cython/RUF058.pyx"))]
    #[test_case(Rule::InEmptyCollection, Path::new("cython/RUF060.pyx"))]
    #[test_case(Rule::PytestLegacyCallableForm, Path::new("cython/RUF061.pyx"))]
    #[test_case(Rule::NonOctalPermissions, Path::new("cython/RUF064.pyx"))]
    #[test_case(Rule::LoggingEagerConversion, Path::new("cython/RUF065.pyx"))]
    #[test_case(Rule::PropertyWithoutReturn, Path::new("cython/RUF066.pyx"))]
    #[test_case(Rule::DuplicateEntryInDunderAll, Path::new("cython/RUF068.pyx"))]
    #[test_case(Rule::OsPathCommonprefix, Path::new("cython/RUF071.pyx"))]
    #[test_case(Rule::IncorrectDecoratorOrder, Path::new("cython/RUF074.pyx"))]
    #[test_case(Rule::RenamedRuleInSuppressionComment, Path::new("cython/RUF101.pyx"))]
    #[test_case(Rule::UnknownRuleInSuppressionComment, Path::new("cython/RUF102.pyx"))]
    #[test_case(Rule::MutableClassDefault, Path::new("cython/RUF012.pyx"))]
    #[test_case(Rule::NonEmptyInitModule, Path::new("cython/RUF067/__init__.pyx"))]
    #[test_case(Rule::NonEmptyInitModule, Path::new("cython/RUF067/okay.pyx"))]
    #[test_case(Rule::NonEmptyInitModule, Path::new("cython/RUF067/pxd/__init__.pxd"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("ruff").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn quadratic_list_summation_py315() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF017_0.py"),
            &settings::LinterSettings::for_rule(Rule::QuadraticListSummation)
                .with_target_version(PythonVersion::PY315),
        )?;
        assert_diagnostics!("PY315_RUF017_RUF017_0.py", diagnostics);
        Ok(())
    }

    /// Test that RUF072 (useless-finally) and RUF047 (needless-else) converge
    /// when both are enabled on the same `try` statement: RUF072 removes the
    /// empty `finally` and RUF047 removes the empty `else` independently
    #[test]
    fn useless_finally_and_needless_else() -> Result<()> {
        use ruff_python_ast::{PySourceType, SourceType};

        let path = test_resource_path("fixtures").join("ruff/RUF072_RUF047.py");
        let source_type = SourceType::Python(PySourceType::from(&path));
        let source_kind = SourceKind::from_path(&path, source_type)?.expect("valid source");
        let settings =
            settings::LinterSettings::for_rules(vec![Rule::UselessFinally, Rule::NeedlessElse]);

        let (diagnostics, transformed) = test_contents(&source_kind, &path, &settings);
        assert_diagnostics!(diagnostics);

        insta::assert_snapshot!(transformed.source_code());
        Ok(())
    }

    /// Test that RUF072 (useless-finally) and SIM105 (suppressible-exception)
    /// converge: RUF072 removes the empty `finally` first, unblocking SIM105
    /// to rewrite `try/except: pass` into `contextlib.suppress()`
    #[test]
    fn useless_finally_and_suppressible_exception() -> Result<()> {
        use ruff_python_ast::{PySourceType, SourceType};

        let path = test_resource_path("fixtures").join("ruff/RUF072_SIM105.py");
        let source_type = SourceType::Python(PySourceType::from(&path));
        let source_kind = SourceKind::from_path(&path, source_type)?.expect("valid source");
        let settings = settings::LinterSettings::for_rules(vec![
            Rule::UselessFinally,
            Rule::SuppressibleException,
        ]);

        let (diagnostics, transformed) = test_contents(&source_kind, &path, &settings);
        assert_diagnostics!(diagnostics);

        insta::assert_snapshot!(transformed.source_code());
        Ok(())
    }

    /// Test that RUF072 + RUF047 + SIM105 converge when all three non-body
    /// clauses (except, else, finally) are no-ops
    #[test]
    fn useless_finally_and_needless_else_and_suppressible_exception() -> Result<()> {
        use ruff_python_ast::{PySourceType, SourceType};

        let path = test_resource_path("fixtures").join("ruff/RUF072_RUF047_SIM105.py");
        let source_type = SourceType::Python(PySourceType::from(&path));
        let source_kind = SourceKind::from_path(&path, source_type)?.expect("valid source");
        let settings = settings::LinterSettings::for_rules(vec![
            Rule::UselessFinally,
            Rule::NeedlessElse,
            Rule::SuppressibleException,
        ]);

        let (diagnostics, transformed) = test_contents(&source_kind, &path, &settings);
        assert_diagnostics!(diagnostics);

        insta::assert_snapshot!(transformed.source_code());
        Ok(())
    }

    /// Test that RUF047 (needless-else) and RUF050 (unnecessary-if) converge
    /// when both are enabled: RUF047 removes the empty `else` first, then
    /// RUF050 removes the remaining empty `if` on the next fix iteration.
    #[test]
    fn unnecessary_if_and_needless_else() -> Result<()> {
        use ruff_python_ast::{PySourceType, SourceType};

        let path = test_resource_path("fixtures").join("ruff/RUF050_RUF047.py");
        let source_type = SourceType::Python(PySourceType::from(&path));
        let source_kind = SourceKind::from_path(&path, source_type)?.expect("valid source");
        let settings =
            settings::LinterSettings::for_rules(vec![Rule::NeedlessElse, Rule::UnnecessaryIf]);

        let (diagnostics, transformed) = test_contents(&source_kind, &path, &settings);
        assert_diagnostics!(diagnostics);

        insta::assert_snapshot!(transformed.source_code());
        Ok(())
    }

    /// Reproduces issue #9472: F401 removes unused imports leaving empty `if`
    /// blocks, then RUF050 removes those, then F401 cleans up the now-unused
    /// guard imports. Verifies the full chain converges and produces the
    /// expected output.
    #[test]
    fn unnecessary_if_and_unused_import() -> Result<()> {
        use ruff_python_ast::{PySourceType, SourceType};

        let path = test_resource_path("fixtures").join("ruff/RUF050_F401.py");
        let source_type = SourceType::Python(PySourceType::from(&path));
        let source_kind = SourceKind::from_path(&path, source_type)?.expect("valid source");
        let settings =
            settings::LinterSettings::for_rules(vec![Rule::UnusedImport, Rule::UnnecessaryIf]);

        let (diagnostics, transformed) = test_contents(&source_kind, &path, &settings);
        assert_diagnostics!(diagnostics);

        insta::assert_snapshot!(transformed.source_code());
        Ok(())
    }

    #[test]
    fn missing_fstring_syntax_backslash_py311() -> Result<()> {
        assert_diagnostics_diff!(
            Path::new("ruff/RUF027_0.py"),
            &LinterSettings::for_rule(Rule::PossiblyMissingFStringPrefix)
                .with_target_version(PythonVersion::PY312),
            &LinterSettings::for_rule(Rule::PossiblyMissingFStringPrefix)
                .with_target_version(PythonVersion::PY311),
        );
        Ok(())
    }

    #[test]
    fn no_remove_parentheses_starred_expr_py310() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF031.py"),
            &LinterSettings {
                ruff: super::settings::Settings {
                    parenthesize_tuple_in_subscript: false,
                    ..super::settings::Settings::default()
                },
                unresolved_target_version: PythonVersion::PY310.into(),
                ..LinterSettings::for_rule(Rule::IncorrectlyParenthesizedTupleInSubscript)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Path::new("RUF013_0.py"))]
    #[test_case(Path::new("RUF013_1.py"))]
    fn implicit_optional_py39(path: &Path) -> Result<()> {
        let snapshot = format!(
            "PY39_{}_{}",
            Rule::ImplicitOptional.name(),
            path.to_string_lossy()
        );
        let diagnostics = test_path(
            Path::new("ruff").join(path).as_path(),
            &settings::LinterSettings::for_rule(Rule::ImplicitOptional)
                .with_target_version(PythonVersion::PY39),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn incorrect_decorator_order_py312() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF074.py"),
            &settings::LinterSettings::for_rule(Rule::IncorrectDecoratorOrder)
                .with_target_version(PythonVersion::PY312),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn access_annotations_from_class_dict_py39_no_typing_extensions() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF063.py"),
            &LinterSettings {
                typing_extensions: false,
                unresolved_target_version: PythonVersion::PY39.into(),
                ..LinterSettings::for_rule(Rule::AccessAnnotationsFromClassDict)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn access_annotations_from_class_dict_py39_with_typing_extensions() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF063.py"),
            &LinterSettings {
                typing_extensions: true,
                unresolved_target_version: PythonVersion::PY39.into(),
                ..LinterSettings::for_rule(Rule::AccessAnnotationsFromClassDict)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    // mdtest can't cover these: its assertion comments take a line above the delimiter, so the
    // flagged delimiter can never be on the first line.
    #[test_case("# %%\n\n# %% A\n# coding: latin-1\n", &[true]; "second line after the deletion")]
    #[test_case("# %%\n# %% A\n# %%\n# %% coding: latin-1\n", &[false, true]; "earlier fix in same pass")]
    #[test_case("# %%\n# %% A\n# B\n# %%\n# %% coding: latin-1\n", &[false, false]; "kept line in between")]
    fn empty_percent_format_cell_encoding_fix_safety(source: &str, expected_unsafe: &[bool]) {
        let diagnostics = test_snippet(
            source,
            &LinterSettings {
                preview: PreviewMode::Enabled,
                ..LinterSettings::for_rule(Rule::EmptyPercentFormatCell)
            },
        );
        let is_unsafe: Vec<bool> = diagnostics
            .iter()
            .map(|diagnostic| {
                diagnostic
                    .fix()
                    .expect("every diagnostic has a fix")
                    .applicability()
                    == crate::Applicability::Unsafe
            })
            .collect();
        assert_eq!(is_unsafe, expected_unsafe);
    }

    #[test]
    fn access_annotations_from_class_dict_py310() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF063.py"),
            &LinterSettings::for_rule(Rule::AccessAnnotationsFromClassDict)
                .with_target_version(PythonVersion::PY310),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn access_annotations_from_class_dict_py314() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF063.py"),
            &LinterSettings::for_rule(Rule::AccessAnnotationsFromClassDict)
                .with_target_version(PythonVersion::PY314),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn confusables() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/confusables.py"),
            &settings::LinterSettings {
                allowed_confusables: FxHashSet::from_iter(['−', 'ρ', '∗']),
                ..settings::LinterSettings::for_rules(vec![
                    Rule::AmbiguousUnicodeCharacterString,
                    Rule::AmbiguousUnicodeCharacterDocstring,
                    Rule::AmbiguousUnicodeCharacterComment,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn confusables_deferred_annotations_diff() -> Result<()> {
        assert_diagnostics_diff!(
            Path::new("ruff/confusables.py"),
            &LinterSettings {
                unresolved_target_version: PythonVersion::PY313.into(),
                allowed_confusables: FxHashSet::from_iter(['−', 'ρ', '∗']),
                ..settings::LinterSettings::for_rules(vec![
                    Rule::AmbiguousUnicodeCharacterString,
                    Rule::AmbiguousUnicodeCharacterDocstring,
                    Rule::AmbiguousUnicodeCharacterComment,
                ])
            },
            &LinterSettings {
                unresolved_target_version: PythonVersion::PY314.into(),
                allowed_confusables: FxHashSet::from_iter(['−', 'ρ', '∗']),
                ..settings::LinterSettings::for_rules(vec![
                    Rule::AmbiguousUnicodeCharacterString,
                    Rule::AmbiguousUnicodeCharacterDocstring,
                    Rule::AmbiguousUnicodeCharacterComment,
                ])
            },
        );
        Ok(())
    }

    #[test]
    fn preview_confusables() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/confusables.py"),
            &settings::LinterSettings {
                preview: PreviewMode::Enabled,
                allowed_confusables: FxHashSet::from_iter(['−', 'ρ', '∗']),
                ..settings::LinterSettings::for_rules(vec![
                    Rule::AmbiguousUnicodeCharacterString,
                    Rule::AmbiguousUnicodeCharacterDocstring,
                    Rule::AmbiguousUnicodeCharacterComment,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn range_suppressions() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/suppressions.py"),
            &settings::LinterSettings::for_rules(vec![
                Rule::UnusedVariable,
                Rule::UnusedFunctionParameter,
                Rule::UnusedMethodParameter,
                Rule::AmbiguousVariableName,
                Rule::UnusedSuppressionComment,
                Rule::UnknownRuleInSuppressionComment,
                Rule::InvalidSuppressionComment,
                Rule::UnmatchedSuppressionComment,
            ])
            .with_external_rules(&["TK421"])
            .with_preview_mode(),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ruf100_0() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF100_0.py"),
            &settings::LinterSettings {
                external: vec!["V101".to_string()],
                ..settings::LinterSettings::for_rules(vec![
                    Rule::UnusedSuppressionComment,
                    Rule::LineTooLong,
                    Rule::UnusedImport,
                    Rule::UnusedVariable,
                    Rule::TabIndentation,
                    Rule::YodaConditions,
                    Rule::Eval,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ruf100_0_prefix() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF100_0.py"),
            &settings::LinterSettings {
                external: vec!["V".to_string()],
                ..settings::LinterSettings::for_rules(vec![
                    Rule::UnusedSuppressionComment,
                    Rule::LineTooLong,
                    Rule::UnusedImport,
                    Rule::UnusedVariable,
                    Rule::TabIndentation,
                    Rule::YodaConditions,
                    Rule::Eval,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ruf100_3() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF100_3.py"),
            &settings::LinterSettings::for_rules(vec![
                Rule::UnusedSuppressionComment,
                Rule::LineTooLong,
                Rule::UndefinedName,
            ]),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ruff_noqa_filedirective_unused() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF100_6.py"),
            &settings::LinterSettings::for_rules(vec![Rule::UnusedSuppressionComment]),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ruff_noqa_filedirective_unused_last_of_many() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/RUF100_7.py"),
            &settings::LinterSettings::for_rules(vec![
                Rule::UnusedSuppressionComment,
                Rule::FStringMissingPlaceholders,
                Rule::LineTooLong,
                Rule::UnusedVariable,
            ]),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Path::new("ruff/RUF102.py"))]
    #[test_case(Path::new("ruff/RUF102_1.py"))]
    fn unknown_rule_in_suppression_comment_external_rules(path: &Path) -> Result<()> {
        let snapshot = format!(
            "unknown_rule_in_suppression_comment_external_rules_{}",
            path.to_string_lossy(),
        );
        let diagnostics = test_path(
            path,
            &settings::LinterSettings {
                external: vec!["V".to_string()],
                preview: PreviewMode::Enabled,
                ..settings::LinterSettings::for_rule(Rule::UnknownRuleInSuppressionComment)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn ruff_per_file_ignores() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/ruff_per_file_ignores.py"),
            &settings::LinterSettings {
                per_file_ignores: CompiledPerFileIgnoreList::resolve(
                    vec![PerFileIgnore::new(
                        "ruff_per_file_ignores.py".to_string(),
                        vec![
                            UnresolvedRuleSelector::cli("F401"),
                            UnresolvedRuleSelector::cli("RUF100"),
                        ],
                        None,
                    )],
                    PreviewMode::Disabled,
                )
                .unwrap(),
                ..settings::LinterSettings::for_rules(vec![
                    Rule::UnusedImport,
                    Rule::UnusedSuppressionComment,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ruff_per_file_ignores_empty() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/ruff_per_file_ignores.py"),
            &settings::LinterSettings {
                per_file_ignores: CompiledPerFileIgnoreList::resolve(
                    vec![PerFileIgnore::new(
                        "ruff_per_file_ignores.py".to_string(),
                        vec![UnresolvedRuleSelector::cli("RUF100")],
                        None,
                    )],
                    PreviewMode::Disabled,
                )
                .unwrap(),
                ..settings::LinterSettings::for_rules(vec![Rule::UnusedSuppressionComment])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Rule::UselessFinally, Path::new("RUF072.py"))]
    #[test_case(Rule::UnrawRePattern, Path::new("cython/RUF039.pyx"))]
    #[test_case(Rule::UnnecessaryRegularExpression, Path::new("cython/RUF055.pyx"))]
    #[test_case(Rule::IndentedFormFeed, Path::new("cython/RUF054.pyx"))]
    #[test_case(Rule::ImplicitClassVarInDataclass, Path::new("cython/RUF045.pyx"))]
    #[test_case(Rule::FloatEqualityComparison, Path::new("cython/RUF069.pyx"))]
    #[test_case(Rule::UnnecessaryAssignBeforeYield, Path::new("cython/RUF070.pyx"))]
    #[test_case(Rule::UselessFinally, Path::new("cython/RUF072.pyx"))]
    #[test_case(Rule::FStringPercentFormat, Path::new("cython/RUF073.pyx"))]
    fn preview_rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("preview__{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("ruff").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code).with_preview_mode(),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::UnrawRePattern, Path::new("RUF039_py_version_sensitive.py"))]
    fn preview_rules_py37(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!(
            "preview__py37__{}_{}",
            rule_code.name(),
            path.to_string_lossy()
        );
        let diagnostics = test_path(
            Path::new("ruff").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code)
                .with_preview_mode()
                .with_target_version(PythonVersion::PY37),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::UnrawRePattern, Path::new("RUF039_py_version_sensitive.py"))]
    fn preview_rules_py38(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!(
            "preview__py38__{}_{}",
            rule_code.name(),
            path.to_string_lossy()
        );
        let diagnostics = test_path(
            Path::new("ruff").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code)
                .with_preview_mode()
                .with_target_version(PythonVersion::PY38),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::UsedDummyVariable, Path::new("RUF052_0.py"), r"^_+", 1)]
    #[test_case(Rule::UsedDummyVariable, Path::new("RUF052_0.py"), r"", 2)]
    fn custom_regexp_preset(
        rule_code: Rule,
        path: &Path,
        regex_pattern: &str,
        id: u8,
    ) -> Result<()> {
        // Compile the regex from the pattern string
        let regex = Regex::new(regex_pattern).unwrap();

        let snapshot = format!(
            "custom_dummy_var_regexp_preset__{}_{}_{}",
            rule_code.name(),
            path.to_string_lossy(),
            id,
        );
        let diagnostics = test_path(
            Path::new("ruff").join(path).as_path(),
            &settings::LinterSettings {
                dummy_variable_rgx: regex,
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_0.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_1.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_2.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_3.py"))]
    #[test_case(Rule::ImplicitOptional, Path::new("RUF013_4.py"))]
    fn ruf013_add_future_import(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("add_future_import_{}", path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("ruff").join(path).as_path(),
            &settings::LinterSettings {
                future_annotations: true,
                unresolved_target_version: PythonVersion::PY39.into(),
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn strictly_empty_init_modules_ruf067() -> Result<()> {
        assert_diagnostics_diff!(
            Path::new("ruff/RUF067/modules/__init__.py"),
            &LinterSettings {
                ruff: super::settings::Settings {
                    strictly_empty_init_modules: false,
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::NonEmptyInitModule)
            },
            &LinterSettings {
                ruff: super::settings::Settings {
                    strictly_empty_init_modules: true,
                    ..super::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::NonEmptyInitModule)
            },
        );
        Ok(())
    }

    #[test]
    fn ruf100_cython() -> Result<()> {
        let diagnostics = test_path(
            Path::new("ruff/cython/RUF100.pyx"),
            &settings::LinterSettings::for_rules(vec![
                Rule::UnusedSuppressionComment,
                Rule::UnusedImport,
                Rule::YodaConditions,
            ]),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Rule::AmbiguousUnicodeCharacterString, Path::new("RUF001.pyx"))]
    #[test_case(Rule::AmbiguousUnicodeCharacterDocstring, Path::new("RUF002.pyx"))]
    #[test_case(Rule::AccessAnnotationsFromClassDict, Path::new("RUF063.pyx"))]
    #[test_case(Rule::FallibleContextManager, Path::new("RUF075.pyx"))]
    #[test_case(Rule::MethodReceiverDefault, Path::new("RUF077.pyx"))]
    #[test_case(Rule::InvalidSuppressionComment, Path::new("RUF103.pyx"))]
    #[test_case(Rule::UnmatchedSuppressionComment, Path::new("RUF104.pyx"))]
    #[test_case(Rule::NoqaComments, Path::new("RUF105.pyx"))]
    #[test_case(Rule::RuleCodesInSuppressionComments, Path::new("RUF106.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("ruff/cython").join(path).as_path(),
            &if rule_code == Rule::UnmatchedSuppressionComment {
                // An unmatched suppression comment is only reported for a rule that's enabled.
                LinterSettings::for_rules([
                    rule_code,
                    Rule::UnusedVariable,
                    Rule::AmbiguousVariableName,
                ])
            } else {
                LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
