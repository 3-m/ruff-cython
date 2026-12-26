//! Rules from [pyupgrade](https://pypi.org/project/pyupgrade/).
pub(crate) mod fixes;
mod helpers;
pub(crate) mod rules;
pub mod settings;
pub(crate) mod types;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use anyhow::Result;
    use ruff_python_ast::{PySourceType, PythonVersion};
    use ruff_python_parser::ParseOptions;
    use ruff_python_semantic::{MemberNameImport, NameImport};
    use test_case::test_case;

    use crate::registry::{Linter, Rule};
    use crate::rules::{isort, pyupgrade};
    use crate::settings::types::PreviewMode;
    use crate::source_kind::SourceKind;
    use crate::test::{test_contents, test_path, test_resource_path, test_snippet};
    use crate::{assert_diagnostics, assert_diagnostics_diff, settings};

    #[test_case(Rule::UnnecessaryLiteralConstructor, Path::new("UP018_CR.py"))]
    #[test_case(Rule::NonPEP604Isinstance, Path::new("UP038.py"))]
    #[test_case(Rule::OSErrorAlias, Path::new("UP024_0.py"))]
    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_0.py"))]
    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_1.py"))]
    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_2.pyi"))]
    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_3.py"))]
    #[test_case(Rule::TimeoutErrorAlias, Path::new("UP041.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_0.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_1.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_2.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_3.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_4.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_5.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_6.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_7.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_8.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_9.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_10.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_other_other.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_other_utf8.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_utf8_other.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_utf8_utf8.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_utf8_utf8_other.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_utf8_code_other.py"))]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_code_utf8_utf8.py"))]
    #[test_case(
        Rule::UTF8EncodingDeclaration,
        Path::new("UP009_hashbang_utf8_other.py")
    )]
    #[test_case(Rule::UTF8EncodingDeclaration, Path::new("UP009_many_empty_lines.py"))]
    #[test_case(Rule::UnnecessaryFutureImport, Path::new("UP010_0.py"))]
    #[test_case(Rule::UselessObjectInheritance, Path::new("UP004.py"))]
    #[test_case(Rule::NonPEP695TypeAlias, Path::new("UP040.py"))]
    #[test_case(Rule::UselessClassMetaclassType, Path::new("UP050.py"))]
    #[test_case(Rule::FunctionalNamedTuple, Path::new("cython/UP014.pyx"))]
    #[test_case(Rule::FunctionalTypedDict, Path::new("cython/UP013.pyx"))]
    #[test_case(Rule::DeprecatedCElementTree, Path::new("cython/UP023.pyx"))]
    #[test_case(Rule::DeprecatedMockImport, Path::new("cython/UP026.pyx"))]
    #[test_case(Rule::LRUCacheWithMaxsizeNone, Path::new("cython/UP033.pyx"))]
    #[test_case(Rule::OSErrorAlias, Path::new("cython/UP024.pyx"))]
    #[test_case(Rule::OpenAlias, Path::new("cython/UP020.pyx"))]
    #[test_case(Rule::OutdatedVersionBlock, Path::new("cython/UP036.pyx"))]
    #[test_case(Rule::QuotedAnnotation, Path::new("cython/UP037.pyx"))]
    #[test_case(Rule::TimeoutErrorAlias, Path::new("cython/UP041.pyx"))]
    #[test_case(Rule::ManualStrEnum, Path::new("cython/UP042.pyx"))]
    #[test_case(Rule::TypingTextStrAlias, Path::new("cython/UP019.pyx"))]
    #[test_case(Rule::UnnecessaryBuiltinImport, Path::new("cython/UP029.pyx"))]
    #[test_case(Rule::UnnecessaryDefaultTypeArguments, Path::new("cython/UP043.pyx"))]
    #[test_case(Rule::DeprecatedUnittestAlias, Path::new("cython/UP005.pyx"))]
    #[test_case(Rule::ExtraneousParentheses, Path::new("cython/UP034.pyx"))]
    #[test_case(Rule::StrFormat, Path::new("cython/UP032.pyx"))]
    #[test_case(
        Rule::UnnecessaryPositionalStrFormatIndices,
        Path::new("cython/UP030.pyx")
    )]
    #[test_case(Rule::LRUCacheCallWithoutArguments, Path::new("cython/UP011.pyx"))]
    #[test_case(Rule::UnnecessaryLiteralConstructor, Path::new("cython/UP018.pyx"))]
    #[test_case(Rule::PrintfStringFormatting, Path::new("cython/UP031.pyx"))]
    #[test_case(Rule::RedundantOpenModes, Path::new("cython/UP015.pyx"))]
    #[test_case(
        Rule::SubprocessRunWithPipedStdoutAndStderr,
        Path::new("cython/UP022.pyx")
    )]
    #[test_case(
        Rule::SubprocessRunWithUniversalNewlines,
        Path::new("cython/UP021.pyx")
    )]
    #[test_case(Rule::RedundantSuperArguments, Path::new("cython/UP008.pyx"))]
    #[test_case(Rule::TypeOfPrimitive, Path::new("cython/UP003.pyx"))]
    #[test_case(Rule::UnicodeKindPrefix, Path::new("cython/UP025.pyx"))]
    #[test_case(Rule::UnnecessaryClassParentheses, Path::new("cython/UP039.pyx"))]
    #[test_case(Rule::UnnecessaryEncodeUTF8, Path::new("cython/UP012.pyx"))]
    #[test_case(Rule::UselessObjectInheritance, Path::new("cython/UP004.pyx"))]
    #[test_case(Rule::UselessClassMetaclassType, Path::new("cython/UP050.pyx"))]
    #[test_case(Rule::WhileOne, Path::new("cython/UP048.pyx"))]
    #[test_case(Rule::TypeOfPrimitive, Path::new("cython/UP003_unknown_cimport.pyx"))]
    #[test_case(Rule::TypeOfPrimitive, Path::new("cython/UP003_relative_cimport.pyx"))]
    #[test_case(
        Rule::TypeOfPrimitive,
        Path::new("cython/UP003_cimport_identity_unknown.pyx")
    )]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = path.to_string_lossy().to_string();
        let diagnostics = test_path(
            Path::new("pyupgrade").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// The whole pyupgrade family is run over these fixtures at once, because the question each
    /// one asks is which rules reach Cython at all. Only the rules the Cython gate in
    /// `linter::check_path` admits can appear in these snapshots;
    /// `docs/cython.md` records why each rule is in or out.
    ///
    /// `UP_disabled.pyx` must produce an empty snapshot: every construct in it is one where a
    /// pyupgrade rule's premise fails on Cython.
    #[test_case(Path::new("cython/UP_enabled.pyx"))]
    #[test_case(Path::new("cython/UP_disabled.pyx"))]
    #[test_case(Path::new("cython/UP_declarations.pxd"))]
    #[test_case(Path::new("cython/UP009_coding_comment.pyx"))]
    #[test_case(Path::new("cython/UP009_directive_comment.pyx"))]
    fn cython(path: &Path) -> Result<()> {
        let snapshot = path.to_string_lossy().replace('/', "__");
        let diagnostics = test_path(
            Path::new("pyupgrade").join(path).as_path(),
            &settings::LinterSettings::for_rules(Linter::Pyupgrade.rules()),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// pyupgrade rewrites source rather than merely reporting on it, so the fix is the thing that
    /// has to be checked: a fix that produces text Cython cannot parse breaks a build instead of
    /// annoying a reader. Apply every enabled pyupgrade fix to each Cython fixture and reparse the
    /// result as Cython.
    ///
    /// This asserts against Ruff's own Cython grammar. See `docs/cython.md` for wider testing
    /// across Cython's corpus.
    #[test_case(Path::new("cython/UP_enabled.pyx"))]
    #[test_case(Path::new("cython/UP_disabled.pyx"))]
    #[test_case(Path::new("cython/UP_declarations.pxd"))]
    #[test_case(Path::new("cython/UP009_coding_comment.pyx"))]
    #[test_case(Path::new("cython/UP009_directive_comment.pyx"))]
    fn cython_fixes_stay_valid(path: &Path) -> Result<()> {
        let path = test_resource_path("fixtures/pyupgrade").join(path);
        let source_type = ruff_python_ast::SourceType::Python(PySourceType::from(&path));
        let source_kind = SourceKind::from_path(path.as_ref(), source_type)?.expect("valid source");

        // `test_contents` applies fixes to convergence, unsafe ones included.
        let settings = settings::LinterSettings::for_rules(Linter::Pyupgrade.rules());
        let (_, fixed) = test_contents(&source_kind, &path, &settings);

        let parsed = ruff_python_parser::parse_unchecked(
            fixed.source_code(),
            ParseOptions::from(PySourceType::from(&path)),
        );
        let errors = parsed.errors();
        assert!(
            errors.is_empty(),
            "fixed output of {} no longer parses as Cython: {errors:?}",
            path.display()
        );
        Ok(())
    }

    #[test_case(PythonVersion::PY37)]
    #[test_case(PythonVersion::PY312)]
    #[test_case(PythonVersion::PY313)]
    fn context_manager_iterator(target_version: PythonVersion) -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/UP052.py"),
            &settings::LinterSettings::for_rule(Rule::ContextManagerIterator)
                .with_preview_mode()
                .with_target_version(target_version),
        )?;
        assert_diagnostics!(format!("UP052_{target_version}"), diagnostics);
        Ok(())
    }

    /// Test that enabling preview switches from `FA100` to the rule when `future-annotations` is on.
    #[test_case(Rule::NonPEP585Annotation, Path::new("UP006_4.py"))]
    #[test_case(Rule::NonPEP604AnnotationUnion, Path::new("UP007_2.py"))]
    #[test_case(Rule::NonPEP604AnnotationOptional, Path::new("UP045_2.py"))]
    fn preview_with_fa100(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("preview_with_fa100_{}", path.to_string_lossy());
        assert_diagnostics_diff!(
            snapshot,
            Path::new("pyupgrade").join(path),
            &settings::LinterSettings {
                future_annotations: true,
                preview: PreviewMode::Disabled,
                unresolved_target_version: PythonVersion::PY38.into(),
                ..settings::LinterSettings::for_rules(vec![
                    rule_code,
                    Rule::FutureRewritableTypeAnnotation
                ])
            },
            &settings::LinterSettings {
                future_annotations: true,
                preview: PreviewMode::Enabled,
                unresolved_target_version: PythonVersion::PY38.into(),
                ..settings::LinterSettings::for_rules(vec![
                    rule_code,
                    Rule::FutureRewritableTypeAnnotation
                ])
            },
        );
        Ok(())
    }

    /// Test that `FA100` fires when added alongside the rule in preview on 3.8 with
    /// `future-annotations` disabled.
    #[test_case(Rule::NonPEP585Annotation, Path::new("UP006_4.py"))]
    #[test_case(Rule::NonPEP604AnnotationUnion, Path::new("UP007_2.py"))]
    #[test_case(Rule::NonPEP604AnnotationOptional, Path::new("UP045_2.py"))]
    fn preview_with_fa100_no_future_annotations_setting(
        rule_code: Rule,
        path: &Path,
    ) -> Result<()> {
        let snapshot = format!(
            "preview_with_fa100_no_future_annotations_{}",
            path.to_string_lossy()
        );
        assert_diagnostics_diff!(
            snapshot,
            Path::new("pyupgrade").join(path),
            &settings::LinterSettings {
                preview: PreviewMode::Enabled,
                unresolved_target_version: PythonVersion::PY38.into(),
                ..settings::LinterSettings::for_rule(rule_code)
            },
            &settings::LinterSettings {
                preview: PreviewMode::Enabled,
                unresolved_target_version: PythonVersion::PY38.into(),
                ..settings::LinterSettings::for_rules(vec![
                    rule_code,
                    Rule::FutureRewritableTypeAnnotation,
                ])
            },
        );
        Ok(())
    }

    /// On 3.10, the `__future__` import is unnecessary from either the `future-annotations` setting
    /// or from FA100.
    #[test_case(Rule::NonPEP585Annotation, Path::new("UP006_4.py"))]
    #[test_case(Rule::NonPEP604AnnotationUnion, Path::new("UP007_2.py"))]
    #[test_case(Rule::NonPEP604AnnotationOptional, Path::new("UP045_2.py"))]
    fn preview_with_fa100_and_future_annotations_py310(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!(
            "{}_preview_with_fa100_and_future_annotations_py310",
            path.to_string_lossy()
        );
        let diagnostics = test_path(
            Path::new("pyupgrade").join(path).as_path(),
            &settings::LinterSettings {
                preview: PreviewMode::Enabled,
                future_annotations: true,
                unresolved_target_version: PythonVersion::PY310.into(),
                ..settings::LinterSettings::for_rules(vec![
                    rule_code,
                    Rule::FutureRewritableTypeAnnotation,
                ])
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::OSErrorAlias, Path::new("UP024_0.py"))]
    fn rules_preview(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}__preview", path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pyupgrade").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code).with_preview_mode(),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_3.py"))]
    fn rules_py313(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("rules_py313__{}", path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pyupgrade").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code)
                .with_target_version(PythonVersion::PY313),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::NonPEP695TypeAlias, Path::new("UP040.py"))]
    fn type_var_default_preview(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}__preview_diff", path.to_string_lossy());
        assert_diagnostics_diff!(
            snapshot,
            Path::new("pyupgrade").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
            &settings::LinterSettings::for_rule(rule_code).with_preview_mode(),
        );
        Ok(())
    }

    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_0.py"))]
    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_1.py"))]
    #[test_case(Rule::QuotedAnnotation, Path::new("UP037_2.pyi"))]
    fn up037_add_future_annotation(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("add_future_annotation_{}", path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pyupgrade").join(path).as_path(),
            &settings::LinterSettings {
                future_annotations: true,
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn async_timeout_error_alias_not_applied_py310() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/UP041.py"),
            &settings::LinterSettings::for_rule(Rule::TimeoutErrorAlias)
                .with_target_version(PythonVersion::PY310),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn non_pep695_type_alias_not_applied_py311() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/UP040.py"),
            &settings::LinterSettings::for_rule(Rule::NonPEP695TypeAlias)
                .with_target_version(PythonVersion::PY311),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn future_annotations_keep_runtime_typing_p37() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/future_annotations.py"),
            &settings::LinterSettings {
                pyupgrade: pyupgrade::settings::Settings {
                    keep_runtime_typing: true,
                },
                unresolved_target_version: PythonVersion::PY37.into(),
                ..settings::LinterSettings::for_rule(Rule::NonPEP585Annotation)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn future_annotations_keep_runtime_typing_p310() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/future_annotations.py"),
            &settings::LinterSettings {
                pyupgrade: pyupgrade::settings::Settings {
                    keep_runtime_typing: true,
                },
                unresolved_target_version: PythonVersion::PY310.into(),
                ..settings::LinterSettings::for_rule(Rule::NonPEP585Annotation)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn future_annotations_pep_585_p37() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/future_annotations.py"),
            &settings::LinterSettings::for_rule(Rule::NonPEP585Annotation)
                .with_target_version(PythonVersion::PY37),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn future_annotations_pep_585_py310() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/future_annotations.py"),
            &settings::LinterSettings::for_rule(Rule::NonPEP585Annotation)
                .with_target_version(PythonVersion::PY310),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn future_annotations_pep_604_p37() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/future_annotations.py"),
            &settings::LinterSettings {
                unresolved_target_version: PythonVersion::PY37.into(),
                ..settings::LinterSettings::for_rules([
                    Rule::NonPEP604AnnotationUnion,
                    Rule::NonPEP604AnnotationOptional,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn future_annotations_pep_604_py310() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pyupgrade/future_annotations.py"),
            &settings::LinterSettings {
                unresolved_target_version: PythonVersion::PY310.into(),
                ..settings::LinterSettings::for_rules([
                    Rule::NonPEP604AnnotationUnion,
                    Rule::NonPEP604AnnotationOptional,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn i002_conflict() {
        let diagnostics = test_snippet(
            "from pipes import quote, Template",
            &settings::LinterSettings {
                isort: isort::settings::Settings {
                    required_imports: BTreeSet::from_iter([
                        // https://github.com/astral-sh/ruff/issues/18729
                        NameImport::ImportFrom(MemberNameImport::member(
                            "__future__".to_string(),
                            "generator_stop".to_string(),
                        )),
                        // https://github.com/astral-sh/ruff/issues/16802
                        NameImport::ImportFrom(MemberNameImport::member(
                            "collections".to_string(),
                            "Sequence".to_string(),
                        )),
                        // Only bail out if _all_ the names in UP035 are required. `pipes.Template`
                        // isn't flagged by UP035, so requiring it shouldn't prevent `pipes.quote`
                        // from getting a diagnostic.
                        NameImport::ImportFrom(MemberNameImport::member(
                            "pipes".to_string(),
                            "Template".to_string(),
                        )),
                    ]),
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rules([
                    Rule::MissingRequiredImport,
                    Rule::UnnecessaryFutureImport,
                    Rule::DeprecatedImport,
                ])
            },
        );
        assert_diagnostics!(diagnostics, @"
        UP035 [*] Import from `shlex` instead: `quote`
         --> <filename>:1:1
          |
        1 | from pipes import quote, Template
          | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
        help: Import from `shlex`
          |
          - from pipes import quote, Template
        1 + from pipes import Template
        2 + from shlex import quote
          |

        I002 [*] Missing required import: `from __future__ import generator_stop`
        --> <filename>:1:1
        help: Insert required import: `from __future__ import generator_stop`
          |
        1 + from __future__ import generator_stop
        2 | from pipes import quote, Template
          |

        I002 [*] Missing required import: `from collections import Sequence`
        --> <filename>:1:1
        help: Insert required import: `from collections import Sequence`
          |
        1 + from collections import Sequence
        2 | from pipes import quote, Template
          |
        ");
    }

    #[test]
    fn unnecessary_default_type_arguments_stubs_py312() -> Result<()> {
        let snapshot = "UP043.pyi";
        let diagnostics = test_path(
            Path::new("pyupgrade/UP043.pyi"),
            &settings::LinterSettings::for_rule(Rule::UnnecessaryDefaultTypeArguments)
                .with_target_version(PythonVersion::PY312),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::DatetimeTimezoneUTC, Path::new("UP017.pyx"))]
    #[test_case(Rule::DeprecatedAbcDecorator, Path::new("UP051.pyx"))]
    #[test_case(Rule::ContextManagerIterator, Path::new("UP052.pyx"))]
    fn cython_rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pyupgrade/cython").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
