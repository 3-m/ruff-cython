//! Rules from [pycodestyle](https://pypi.org/project/pycodestyle/).
pub(crate) mod rules;
pub mod settings;

pub(crate) mod helpers;
pub(super) mod overlong;

#[cfg(test)]
mod tests {
    use std::num::NonZeroU8;
    use std::path::Path;

    use anyhow::Result;

    use test_case::test_case;

    use crate::line_width::LineLength;
    use crate::registry::{Linter, Rule};
    use crate::rules::{isort, pycodestyle};
    use crate::settings::types::PreviewMode;
    use crate::test::{assert_notebook_path, test_path, test_resource_path};
    use crate::{assert_diagnostics, settings};

    use super::settings::Settings;

    #[test_case(Rule::AmbiguousClassName, Path::new("cython/E742.pyx"))]
    #[test_case(Rule::AmbiguousFunctionName, Path::new("cython/E743.pyx"))]
    // E741 is disapplied for `.pyi` files (see #13119 for rationale);
    // this fixture tests that we emit no errors there
    #[test_case(Rule::AmbiguousVariableName, Path::new("E741.pyi"))]
    #[test_case(Rule::AmbiguousVariableName, Path::new("cython/E741.pyx"))]
    #[test_case(Rule::LambdaAssignment, Path::new("cython/E731.pyx"))]
    #[test_case(Rule::BareExcept, Path::new("cython/E722.pyx"))]
    #[test_case(Rule::BlankLineWithWhitespace, Path::new("W29.py"))]
    #[test_case(Rule::BlankLineWithWhitespace, Path::new("W293.py"))]
    #[test_case(Rule::BlankLineWithWhitespace, Path::new("cython/W293.pyx"))]
    #[test_case(Rule::LineTooLong, Path::new("E501.py"))]
    #[test_case(Rule::LineTooLong, Path::new("E501_4.py"))]
    #[test_case(Rule::LineTooLong, Path::new("cython/E501.pyx"))]
    #[test_case(Rule::MixedSpacesAndTabs, Path::new("cython/E101.pyx"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E40.py"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E402_0.py"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E402_1.py"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("cython/E402.pyx"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E402.ipynb"))]
    #[test_case(Rule::MultipleImportsOnOneLine, Path::new("E40.py"))]
    #[test_case(Rule::MultipleImportsOnOneLine, Path::new("cython/E401.pyx"))]
    #[test_case(Rule::MultipleStatementsOnOneLineColon, Path::new("E70.py"))]
    #[test_case(Rule::MultipleStatementsOnOneLineColon, Path::new("cython/E701.pyx"))]
    #[test_case(Rule::MultipleStatementsOnOneLineSemicolon, Path::new("E70.py"))]
    #[test_case(
        Rule::MultipleStatementsOnOneLineSemicolon,
        Path::new("cython/E702.pyx")
    )]
    #[test_case(Rule::MissingNewlineAtEndOfFile, Path::new("cython/W292.pyx"))]
    #[test_case(Rule::NoneComparison, Path::new("cython/E711.pyx"))]
    #[test_case(Rule::NotInTest, Path::new("cython/E713.pyx"))]
    #[test_case(Rule::NotIsTest, Path::new("cython/E714.pyx"))]
    #[test_case(Rule::TabIndentation, Path::new("W19.py"))]
    #[test_case(Rule::TabIndentation, Path::new("cython/W191.pyx"))]
    #[test_case(Rule::TrailingWhitespace, Path::new("W29.py"))]
    #[test_case(Rule::TrailingWhitespace, Path::new("cython/W291.pyx"))]
    #[test_case(Rule::TrueFalseComparison, Path::new("cython/E712.pyx"))]
    #[test_case(Rule::TypeComparison, Path::new("cython/E721.pyx"))]
    #[test_case(Rule::UselessSemicolon, Path::new("E70.py"))]
    #[test_case(Rule::UselessSemicolon, Path::new("cython/E703.pyx"))]
    #[test_case(Rule::WhitespaceAfterDecorator, Path::new("cython/E204.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pycodestyle").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Cython spells its C declarations with the same punctuation Python uses for operators, so
    /// the whole pycodestyle family is run over these fixtures at once: what matters is that no
    /// valid Cython spelling is reported, and that an ordinary Python spacing mistake still is.
    ///
    /// Only the rules the Cython gate in `linter::check_path` admits can appear in these
    /// snapshots; `docs/cython.md` records why each rule is in or
    /// out.
    #[test_case(Path::new("cython/E2_declarations.pxd"))]
    #[test_case(Path::new("cython/E2_declarations.pyx"))]
    #[test_case(Path::new("cython/E2_expressions.pyx"))]
    #[test_case(Path::new("cython/E3_declarations.pxd"))]
    #[test_case(Path::new("cython/E3_definitions.pyx"))]
    #[test_case(Path::new("cython/E4_imports.pyx"))]
    #[test_case(Path::new("cython/E7_statements.pyx"))]
    #[test_case(Path::new("cython/W605_escapes.pyx"))]
    fn cython(path: &Path) -> Result<()> {
        let snapshot = path.to_string_lossy().replace('/', "__");
        let diagnostics = test_path(
            Path::new("pycodestyle").join(path).as_path(),
            &settings::LinterSettings::for_rules(Linter::Pycodestyle.rules()),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Cython rejects `&&`, and the parser reads it as `a &` followed by the address-of `&b`. The
    /// operator spacing rules must not report that `&` on top of the syntax error.
    #[test]
    fn double_ampersand_syntax_error_cython() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pycodestyle/cython/E2_double_ampersand.pyx"),
            &settings::LinterSettings::for_rules([
                Rule::MissingWhitespaceAroundOperator,
                Rule::MissingWhitespaceAroundBitwiseOrShiftOperator,
            ]),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E40.py"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E402_0.py"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E402_1.py"))]
    #[test_case(Rule::ModuleImportNotAtTopOfFile, Path::new("E402.ipynb"))]
    #[test_case(Rule::RedundantBackslash, Path::new("E502.py"))]
    #[test_case(Rule::RedundantBackslash, Path::new("cython/E502.pyx"))]
    #[test_case(Rule::TooManyNewlinesAtEndOfFile, Path::new("W391_0.py"))]
    #[test_case(Rule::TooManyNewlinesAtEndOfFile, Path::new("W391_2.py"))]
    #[test_case(Rule::TooManyNewlinesAtEndOfFile, Path::new("cython/W391.pyx"))]
    #[test_case(Rule::TooManyNewlinesAtEndOfFile, Path::new("W391.ipynb"))]
    fn preview_rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("preview__{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pycodestyle").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code).with_preview_mode(),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn w391_consecutive_empty_cells_ipynb() -> Result<()> {
        let actual =
            test_resource_path("fixtures").join("pycodestyle/W391_consecutive_empty_cells.ipynb");
        let expected = test_resource_path("fixtures")
            .join("pycodestyle/W391_consecutive_empty_cells_expected.ipynb");

        let tested_notebook = assert_notebook_path(
            &actual,
            &expected,
            &settings::LinterSettings::for_rule(Rule::TooManyNewlinesAtEndOfFile)
                .with_preview_mode(),
        )?;

        assert_eq!(tested_notebook.diagnostics.len(), 3);

        Ok(())
    }

    #[test]
    fn w391_after_fix_empties_cell_ipynb() -> Result<()> {
        let actual =
            test_resource_path("fixtures").join("pycodestyle/W391_after_empty_cell_fix.ipynb");
        let expected = test_resource_path("fixtures")
            .join("pycodestyle/W391_after_empty_cell_fix_expected.ipynb");

        assert_notebook_path(
            &actual,
            &expected,
            &settings::LinterSettings {
                preview: PreviewMode::Enabled,
                ..settings::LinterSettings::for_rules([
                    Rule::UnusedImport,
                    Rule::TooManyNewlinesAtEndOfFile,
                ])
            },
        )?;

        Ok(())
    }

    #[test]
    fn w292_4() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pycodestyle/W292_4.py"),
            &settings::LinterSettings::for_rule(Rule::MissingNewlineAtEndOfFile),
        )?;

        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Rule::IndentationWithInvalidMultiple, Path::new("E11.py"))]
    #[test_case(Rule::IndentationWithInvalidMultiple, Path::new("cython/E111.pyx"))]
    #[test_case(Rule::IndentationWithInvalidMultipleComment, Path::new("E11.py"))]
    #[test_case(
        Rule::IndentationWithInvalidMultipleComment,
        Path::new("cython/E114.pyx")
    )]
    #[test_case(Rule::MultipleLeadingHashesForBlockComment, Path::new("E26.py"))]
    #[test_case(
        Rule::MultipleLeadingHashesForBlockComment,
        Path::new("cython/E266.pyx")
    )]
    #[test_case(Rule::MultipleSpacesAfterComma, Path::new("E24.py"))]
    #[test_case(Rule::MultipleSpacesAfterComma, Path::new("cython/E241.pyx"))]
    #[test_case(Rule::MultipleSpacesAfterKeyword, Path::new("E27.py"))]
    #[test_case(Rule::MultipleSpacesAfterKeyword, Path::new("cython/E271.pyx"))]
    #[test_case(Rule::MultipleSpacesAfterOperator, Path::new("E22.py"))]
    #[test_case(Rule::MultipleSpacesAfterOperator, Path::new("cython/E222.pyx"))]
    #[test_case(Rule::MultipleSpacesBeforeKeyword, Path::new("E27.py"))]
    #[test_case(Rule::MultipleSpacesBeforeKeyword, Path::new("cython/E272.pyx"))]
    #[test_case(Rule::MissingWhitespaceAfterKeyword, Path::new("E27.py"))]
    #[test_case(Rule::MissingWhitespaceAfterKeyword, Path::new("cython/E275.pyx"))]
    #[test_case(Rule::MultipleSpacesBeforeOperator, Path::new("E22.py"))]
    #[test_case(Rule::MultipleSpacesBeforeOperator, Path::new("cython/E221.pyx"))]
    #[test_case(Rule::NoIndentedBlock, Path::new("E11.py"))]
    #[test_case(Rule::NoIndentedBlock, Path::new("cython/E112.pyx"))]
    #[test_case(Rule::NoIndentedBlockComment, Path::new("E11.py"))]
    #[test_case(Rule::NoIndentedBlockComment, Path::new("cython/E115.pyx"))]
    #[test_case(Rule::NoSpaceAfterBlockComment, Path::new("E26.py"))]
    #[test_case(Rule::NoSpaceAfterBlockComment, Path::new("cython/E265.pyx"))]
    #[test_case(Rule::NoSpaceAfterInlineComment, Path::new("E26.py"))]
    #[test_case(Rule::NoSpaceAfterInlineComment, Path::new("cython/E262.pyx"))]
    #[test_case(Rule::OverIndented, Path::new("E11.py"))]
    #[test_case(Rule::OverIndented, Path::new("cython/E117.pyx"))]
    #[test_case(Rule::TabAfterComma, Path::new("E24.py"))]
    #[test_case(Rule::TabAfterComma, Path::new("cython/E242.pyx"))]
    #[test_case(Rule::TabAfterKeyword, Path::new("E27.py"))]
    #[test_case(Rule::TabAfterKeyword, Path::new("cython/E273.pyx"))]
    #[test_case(Rule::TabAfterOperator, Path::new("E22.py"))]
    #[test_case(Rule::TabAfterOperator, Path::new("cython/E224.pyx"))]
    #[test_case(Rule::TabBeforeKeyword, Path::new("E27.py"))]
    #[test_case(Rule::TabBeforeKeyword, Path::new("cython/E274.pyx"))]
    #[test_case(Rule::TabBeforeOperator, Path::new("E22.py"))]
    #[test_case(Rule::TabBeforeOperator, Path::new("cython/E223.pyx"))]
    #[test_case(Rule::MissingWhitespaceAroundOperator, Path::new("E22.py"))]
    #[test_case(Rule::MissingWhitespaceAroundOperator, Path::new("cython/E225.pyx"))]
    #[test_case(Rule::MissingWhitespaceAroundArithmeticOperator, Path::new("E22.py"))]
    #[test_case(
        Rule::MissingWhitespaceAroundArithmeticOperator,
        Path::new("cython/E226.pyx")
    )]
    #[test_case(
        Rule::MissingWhitespaceAroundBitwiseOrShiftOperator,
        Path::new("E22.py")
    )]
    #[test_case(
        Rule::MissingWhitespaceAroundBitwiseOrShiftOperator,
        Path::new("cython/E227.pyx")
    )]
    #[test_case(Rule::MissingWhitespaceAroundModuloOperator, Path::new("E22.py"))]
    #[test_case(
        Rule::MissingWhitespaceAroundModuloOperator,
        Path::new("cython/E228.pyx")
    )]
    #[test_case(Rule::MissingWhitespace, Path::new("cython/E231.pyx"))]
    #[test_case(Rule::TooFewSpacesBeforeInlineComment, Path::new("E26.py"))]
    #[test_case(Rule::TooFewSpacesBeforeInlineComment, Path::new("cython/E261.pyx"))]
    #[test_case(Rule::UnexpectedIndentation, Path::new("E11.py"))]
    #[test_case(Rule::UnexpectedIndentation, Path::new("cython/E113.pyx"))]
    #[test_case(Rule::UnexpectedIndentationComment, Path::new("E11.py"))]
    #[test_case(Rule::UnexpectedIndentationComment, Path::new("cython/E116.pyx"))]
    #[test_case(Rule::WhitespaceAfterOpenBracket, Path::new("E20.py"))]
    #[test_case(Rule::WhitespaceAfterOpenBracket, Path::new("cython/E201.pyx"))]
    #[test_case(Rule::WhitespaceBeforeCloseBracket, Path::new("E20.py"))]
    #[test_case(Rule::WhitespaceBeforeCloseBracket, Path::new("cython/E202.pyx"))]
    #[test_case(Rule::WhitespaceBeforePunctuation, Path::new("E20.py"))]
    #[test_case(Rule::WhitespaceBeforePunctuation, Path::new("cython/E203.pyx"))]
    #[test_case(Rule::WhitespaceBeforeOpenBracket, Path::new("cython/E211.pyx"))]
    #[test_case(
        Rule::UnexpectedSpacesAroundArgumentOrParameterEquals,
        Path::new("E25.py")
    )]
    #[test_case(
        Rule::UnexpectedSpacesAroundArgumentOrParameterEquals,
        Path::new("cython/E251.pyx")
    )]
    #[test_case(Rule::MissingWhitespaceAroundParameterEquals, Path::new("E25.py"))]
    #[test_case(
        Rule::MissingWhitespaceAroundParameterEquals,
        Path::new("cython/E252.pyx")
    )]
    fn logical(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pycodestyle").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::MissingBlankLineBeforeMethod, Path::new("E30.py"))]
    #[test_case(Rule::MissingBlankLineBeforeMethod, Path::new("cython/E301.pyx"))]
    #[test_case(Rule::MissingBlankLinesBeforeTopLevelDefinition, Path::new("E30.py"))]
    #[test_case(
        Rule::MissingBlankLinesBeforeTopLevelDefinition,
        Path::new("cython/E302.pyx")
    )]
    #[test_case(Rule::TooManyBlankLines, Path::new("E30.py"))]
    #[test_case(Rule::TooManyBlankLines, Path::new("cython/E303.pyx"))]
    #[test_case(Rule::BlankLineAfterDecorator, Path::new("E30.py"))]
    #[test_case(Rule::BlankLineAfterDecorator, Path::new("cython/E304.pyx"))]
    #[test_case(Rule::MissingBlankLinesAfterTopLevelDefinition, Path::new("E30.py"))]
    #[test_case(
        Rule::MissingBlankLinesAfterTopLevelDefinition,
        Path::new("cython/E305.pyx")
    )]
    #[test_case(Rule::MissingBlankLineBeforeNestedDefinition, Path::new("E30.py"))]
    #[test_case(
        Rule::MissingBlankLineBeforeNestedDefinition,
        Path::new("cython/E306.pyx")
    )]
    #[test_case(Rule::MissingBlankLineBeforeMethod, Path::new("E30_syntax_error.py"))]
    #[test_case(
        Rule::MissingBlankLinesBeforeTopLevelDefinition,
        Path::new("E30_syntax_error.py")
    )]
    #[test_case(Rule::TooManyBlankLines, Path::new("E30_syntax_error.py"))]
    #[test_case(
        Rule::MissingBlankLinesAfterTopLevelDefinition,
        Path::new("E30_syntax_error.py")
    )]
    #[test_case(
        Rule::MissingBlankLineBeforeNestedDefinition,
        Path::new("E30_syntax_error.py")
    )]
    fn blank_lines(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pycodestyle").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Tests the compatibility of the blank line top level rule and isort.
    #[test_case(-1, 0)]
    #[test_case(1, 1)]
    #[test_case(0, 0)]
    #[test_case(4, 4)]
    fn missing_blank_lines_before_top_level_definition_isort_compatibility(
        lines_after_imports: isize,
        lines_between_types: usize,
    ) -> Result<()> {
        let snapshot = format!(
            "missing_blank_lines_before_top_level_definition_isort_compatibility-lines-after({lines_after_imports})-between({lines_between_types})"
        );
        let diagnostics = test_path(
            Path::new("pycodestyle").join("E30_isort.py"),
            &settings::LinterSettings {
                isort: isort::settings::Settings {
                    lines_after_imports,
                    lines_between_types,
                    ..isort::settings::Settings::default()
                },
                ..settings::LinterSettings::for_rules([
                    Rule::MissingBlankLinesBeforeTopLevelDefinition,
                    Rule::UnsortedImports,
                ])
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// Tests the compatibility of the blank line too many lines and isort.
    #[test_case(-1, 0)]
    #[test_case(1, 1)]
    #[test_case(0, 0)]
    #[test_case(4, 4)]
    fn too_many_blank_lines_isort_compatibility(
        lines_after_imports: isize,
        lines_between_types: usize,
    ) -> Result<()> {
        let snapshot = format!(
            "too_many_blank_lines_isort_compatibility-lines-after({lines_after_imports})-between({lines_between_types})"
        );
        let diagnostics = test_path(
            Path::new("pycodestyle").join("E30_isort.py"),
            &settings::LinterSettings {
                isort: isort::settings::Settings {
                    lines_after_imports,
                    lines_between_types,
                    ..isort::settings::Settings::default()
                },
                ..settings::LinterSettings::for_rules([
                    Rule::TooManyBlankLines,
                    Rule::UnsortedImports,
                ])
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::MissingBlankLineBeforeMethod)]
    #[test_case(Rule::MissingBlankLinesBeforeTopLevelDefinition)]
    #[test_case(Rule::TooManyBlankLines)]
    #[test_case(Rule::BlankLineAfterDecorator)]
    #[test_case(Rule::MissingBlankLinesAfterTopLevelDefinition)]
    #[test_case(Rule::MissingBlankLineBeforeNestedDefinition)]
    fn blank_lines_typing_stub(rule_code: Rule) -> Result<()> {
        let snapshot = format!("blank_lines_{}_typing_stub", rule_code.name());
        let diagnostics = test_path(
            Path::new("pycodestyle").join("E30.pyi"),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::MissingBlankLineBeforeMethod)]
    #[test_case(Rule::MissingBlankLinesBeforeTopLevelDefinition)]
    #[test_case(Rule::TooManyBlankLines)]
    #[test_case(Rule::BlankLineAfterDecorator)]
    #[test_case(Rule::MissingBlankLinesAfterTopLevelDefinition)]
    #[test_case(Rule::MissingBlankLineBeforeNestedDefinition)]
    fn blank_lines_notebook(rule_code: Rule) -> Result<()> {
        let snapshot = format!("blank_lines_{}_notebook", rule_code.name());
        let diagnostics = test_path(
            Path::new("pycodestyle").join("E30.ipynb"),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn blank_lines_typing_stub_isort() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pycodestyle").join("E30_isort.pyi"),
            &settings::LinterSettings {
                ..settings::LinterSettings::for_rules([
                    Rule::TooManyBlankLines,
                    Rule::MissingBlankLinesBeforeTopLevelDefinition,
                    Rule::UnsortedImports,
                ])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(false)]
    #[test_case(true)]
    fn task_tags(ignore_overlong_task_comments: bool) -> Result<()> {
        let snapshot = format!("task_tags_{ignore_overlong_task_comments}");
        let diagnostics = test_path(
            Path::new("pycodestyle/E501_1.py"),
            &settings::LinterSettings {
                pycodestyle: Settings {
                    ignore_overlong_task_comments,
                    ..Settings::default()
                },
                ..settings::LinterSettings::for_rule(Rule::LineTooLong)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    /// `doc-line-too-long` (W505) mixes tokens (for comments) with the AST (for docstrings).
    /// Cython sources reach both, so a long docstring on a `def`, a `cdef` function or an
    /// extension type is reported just as it is in Python.
    #[test]
    fn max_doc_length_cython() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pycodestyle/cython/W505_doc_lines.pyx"),
            &settings::LinterSettings {
                pycodestyle: Settings {
                    max_doc_length: Some(LineLength::try_from(50).unwrap()),
                    ..Settings::default()
                },
                ..settings::LinterSettings::for_rule(Rule::DocLineTooLong)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(1)]
    #[test_case(2)]
    #[test_case(4)]
    #[test_case(8)]
    fn tab_size(tab_size: u8) -> Result<()> {
        let snapshot = format!("tab_size_{tab_size}");
        let diagnostics = test_path(
            Path::new("pycodestyle/E501_2.py"),
            &settings::LinterSettings {
                tab_size: NonZeroU8::new(tab_size).unwrap().into(),
                pycodestyle: pycodestyle::settings::Settings {
                    max_line_length: LineLength::try_from(6).unwrap(),
                    ..pycodestyle::settings::Settings::default()
                },
                ..settings::LinterSettings::for_rule(Rule::LineTooLong)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(2)]
    #[test_case(4)]
    #[test_case(8)]
    fn indent_width(indent_width: u8) -> Result<()> {
        let snapshot = format!("indent_width_{indent_width}");
        let diagnostics = test_path(
            Path::new("pycodestyle/E11_indent_width.py"),
            &settings::LinterSettings {
                tab_size: NonZeroU8::new(indent_width).unwrap().into(),
                ..settings::LinterSettings::for_rules([
                    Rule::IndentationWithInvalidMultiple,
                    Rule::IndentationWithInvalidMultipleComment,
                ])
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
