//! Rules from [Pylint](https://pypi.org/project/pylint/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use regex::Regex;
    use ruff_python_ast::PythonVersion;
    use rustc_hash::FxHashSet;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::rules::pylint;

    use crate::assert_diagnostics;
    use crate::settings::LinterSettings;
    use crate::test::test_path;

    #[test_case(
        Rule::BooleanChainedComparison,
        Path::new("boolean_chained_comparison.py")
    )]
    #[test_case(Rule::EmptyComment, Path::new("empty_comment.py"))]
    #[test_case(Rule::EmptyComment, Path::new("empty_comment_line_continuation.py"))]
    #[test_case(Rule::IfStmtMinMax, Path::new("cython/if_stmt_min_max.pyx"))]
    #[test_case(Rule::IfStmtMinMax, Path::new("cython/companion_if_stmt_min_max.pyx"))]
    #[test_case(Rule::ContinueInFinally, Path::new("continue_in_finally.py"))]
    #[test_case(
        Rule::ImportPrivateName,
        Path::new("import_private_name/submodule/__main__.py")
    )]
    #[test_case(Rule::ImportSelf, Path::new("import_self/module.py"))]
    #[test_case(Rule::DuplicateBases, Path::new("duplicate_bases.py"))]
    #[test_case(Rule::UnescapedBackspaceCharacter, Path::new("invalid_characters.py"))]
    #[test_case(Rule::UnescapedEscapeCharacter, Path::new("invalid_characters.py"))]
    #[test_case(Rule::UnescapedNullCharacter, Path::new("invalid_characters.py"))]
    #[test_case(Rule::UnescapedSubstituteCharacter, Path::new("invalid_characters.py"))]
    #[test_case(
        Rule::UnescapedZeroWidthSpaceCharacter,
        Path::new("invalid_characters.py")
    )]
    #[test_case(Rule::MagicValueComparison, Path::new("magic_value_comparison.py"))]
    #[test_case(Rule::UselessImportAlias, Path::new("import_aliasing_2/__init__.py"))]
    #[test_case(Rule::NonDecoratorClassmethod, Path::new("non_decorator_methods.py"))]
    #[test_case(Rule::NonDecoratorStaticmethod, Path::new("non_decorator_methods.py"))]
    #[test_case(
        Rule::SingledispatchMethod,
        Path::new("cython/singledispatch_method.pyx")
    )]
    #[test_case(
        Rule::SingledispatchmethodFunction,
        Path::new("cython/singledispatchmethod_function.pyx")
    )]
    #[test_case(
        Rule::AssertStringLiteral,
        Path::new("cython/assert_on_string_literal.pyx")
    )]
    #[test_case(Rule::BadOpenMode, Path::new("cython/bad_open_mode.pyx"))]
    #[test_case(
        Rule::BadStringFormatCharacter,
        Path::new("cython/bad_string_format_character.pyx")
    )]
    #[test_case(Rule::BadStrStripCall, Path::new("cython/bad_str_strip_call.pyx"))]
    #[test_case(
        Rule::BadStringFormatType,
        Path::new("cython/bad_string_format_type.pyx")
    )]
    #[test_case(
        Rule::BidirectionalUnicode,
        Path::new("cython/bidirectional_unicode.pyx")
    )]
    #[test_case(Rule::BinaryOpException, Path::new("cython/binary_op_exception.pyx"))]
    #[test_case(
        Rule::BooleanChainedComparison,
        Path::new("cython/boolean_chained_comparison.pyx")
    )]
    #[test_case(Rule::CollapsibleElseIf, Path::new("cython/collapsible_else_if.pyx"))]
    #[test_case(
        Rule::CompareToEmptyString,
        Path::new("cython/compare_to_empty_string.pyx")
    )]
    #[test_case(
        Rule::ComparisonOfConstant,
        Path::new("cython/comparison_of_constant.pyx")
    )]
    #[test_case(
        Rule::ComparisonWithItself,
        Path::new("cython/comparison_with_itself.pyx")
    )]
    #[test_case(
        Rule::SwapWithTemporaryVariable,
        Path::new("cython/swap_with_temporary_variable.pyx")
    )]
    #[test_case(Rule::EqWithoutHash, Path::new("cython/eq_without_hash.pyx"))]
    #[test_case(Rule::ManualFromImport, Path::new("cython/PLR0402.pyx"))]
    #[test_case(Rule::IfStmtMinMax, Path::new("cython/if_stmt_min_max.pyx"))]
    #[test_case(Rule::SingleStringSlots, Path::new("cython/single_string_slots.pyx"))]
    #[test_case(
        Rule::RaiseStopIterationInGenerator,
        Path::new("cython/stop_iteration_return.pyx")
    )]
    #[test_case(Rule::SysExitAlias, Path::new("cython/sys_exit_alias_0.pyx"))]
    #[test_case(Rule::GlobalStatement, Path::new("cython/global_statement.pyx"))]
    #[test_case(
        Rule::GlobalVariableNotAssigned,
        Path::new("cython/global_variable_not_assigned.pyx")
    )]
    #[test_case(
        Rule::ImportOutsideTopLevel,
        Path::new("cython/import_outside_top_level.pyx")
    )]
    #[test_case(
        Rule::ImportPrivateName,
        Path::new("cython/import_private_name/submodule/__main__.pyx")
    )]
    #[test_case(Rule::ImportSelf, Path::new("cython/import_self/module.pyx"))]
    #[test_case(Rule::InvalidAllFormat, Path::new("cython/invalid_all_format.pyx"))]
    #[test_case(Rule::InvalidAllObject, Path::new("cython/invalid_all_object.pyx"))]
    #[test_case(
        Rule::InvalidBoolReturnType,
        Path::new("cython/invalid_return_type_bool.pyx")
    )]
    #[test_case(
        Rule::InvalidBytesReturnType,
        Path::new("cython/invalid_return_type_bytes.pyx")
    )]
    #[test_case(
        Rule::InvalidIndexReturnType,
        Path::new("cython/invalid_return_type_index.pyx")
    )]
    #[test_case(
        Rule::InvalidHashReturnType,
        Path::new("cython/invalid_return_type_hash.pyx")
    )]
    #[test_case(
        Rule::InvalidLengthReturnType,
        Path::new("cython/invalid_return_type_length.pyx")
    )]
    #[test_case(
        Rule::InvalidStrReturnType,
        Path::new("cython/invalid_return_type_str.pyx")
    )]
    #[test_case(Rule::DuplicateBases, Path::new("cython/duplicate_bases.pyx"))]
    #[test_case(Rule::UnescapedBackspaceCharacter, Path::new("cython/PLE2510.pyx"))]
    #[test_case(Rule::UnescapedEscapeCharacter, Path::new("cython/PLE2513.pyx"))]
    #[test_case(Rule::UnescapedNullCharacter, Path::new("cython/PLE2514.pyx"))]
    #[test_case(Rule::UnescapedSubstituteCharacter, Path::new("cython/PLE2512.pyx"))]
    #[test_case(
        Rule::UnescapedZeroWidthSpaceCharacter,
        Path::new("cython/PLE2515.pyx")
    )]
    #[test_case(Rule::ShallowCopyEnviron, Path::new("cython/shallow_copy_environ.pyx"))]
    #[test_case(
        Rule::InvalidEnvvarDefault,
        Path::new("cython/invalid_envvar_default.pyx")
    )]
    #[test_case(Rule::InvalidGetenvKey, Path::new("cython/invalid_envvar_value.pyx"))]
    #[test_case(Rule::IterationOverSet, Path::new("cython/iteration_over_set.pyx"))]
    #[test_case(
        Rule::LoggingTooFewArguments,
        Path::new("cython/logging_too_few_args.pyx")
    )]
    #[test_case(
        Rule::LoggingTooManyArguments,
        Path::new("cython/logging_too_many_args.pyx")
    )]
    #[test_case(
        Rule::MagicValueComparison,
        Path::new("cython/magic_value_comparison.pyx")
    )]
    #[test_case(
        Rule::ModifiedIteratingSet,
        Path::new("cython/modified_iterating_set.pyx")
    )]
    #[test_case(
        Rule::NamedExprWithoutContext,
        Path::new("cython/named_expr_without_context.pyx")
    )]
    #[test_case(Rule::NonlocalAndGlobal, Path::new("cython/nonlocal_and_global.pyx"))]
    #[test_case(
        Rule::RedefinedSlotsInSubclass,
        Path::new("cython/redefined_slots_in_subclass.pyx")
    )]
    #[test_case(
        Rule::NonlocalWithoutBinding,
        Path::new("cython/nonlocal_without_binding.pyx")
    )]
    #[test_case(Rule::NonSlotAssignment, Path::new("cython/non_slot_assignment.pyx"))]
    #[test_case(
        Rule::PropertyWithParameters,
        Path::new("cython/property_with_parameters.pyx")
    )]
    #[test_case(
        Rule::RedeclaredAssignedName,
        Path::new("cython/redeclared_assigned_name.pyx")
    )]
    #[test_case(
        Rule::RedefinedParameterFromLocal,
        Path::new("cython/redefined_argument_from_local.pyx")
    )]
    #[test_case(
        Rule::RedefinedForOrWithTarget,
        Path::new("cython/redefined_loop_name.pyx")
    )]
    #[test_case(Rule::ReturnInInit, Path::new("cython/return_in_init.pyx"))]
    #[test_case(Rule::TooManyParameters, Path::new("cython/too_many_arguments.pyx"))]
    #[test_case(
        Rule::TooManyPositionalParameters,
        Path::new("cython/too_many_positional_arguments.pyx")
    )]
    #[test_case(Rule::TooManyBranches, Path::new("cython/too_many_branches.pyx"))]
    #[test_case(
        Rule::TooManyReturnStatements,
        Path::new("cython/too_many_return_statements.pyx")
    )]
    #[test_case(
        Rule::TooManyStatementsInTryClause,
        Path::new("cython/too_many_try_statements.pyx")
    )]
    #[test_case(Rule::TooManyStatements, Path::new("cython/too_many_statements.pyx"))]
    #[test_case(Rule::TypeBivariance, Path::new("cython/type_bivariance.pyx"))]
    #[test_case(
        Rule::TypeNameIncorrectVariance,
        Path::new("cython/type_name_incorrect_variance.pyx")
    )]
    #[test_case(
        Rule::TypeParamNameMismatch,
        Path::new("cython/type_param_name_mismatch.pyx")
    )]
    #[test_case(
        Rule::UnexpectedSpecialMethodSignature,
        Path::new("cython/unexpected_special_method_signature.pyx")
    )]
    #[test_case(
        Rule::UnnecessaryDirectLambdaCall,
        Path::new("cython/unnecessary_direct_lambda_call.pyx")
    )]
    #[test_case(
        Rule::LoadBeforeGlobalDeclaration,
        Path::new("cython/load_before_global_declaration.pyx")
    )]
    #[test_case(Rule::UselessElseOnLoop, Path::new("cython/useless_else_on_loop.pyx"))]
    #[test_case(Rule::UselessImportAlias, Path::new("cython/PLC0414.pyx"))]
    #[test_case(Rule::UselessReturn, Path::new("cython/useless_return.pyx"))]
    #[test_case(Rule::UselessWithLock, Path::new("cython/useless_with_lock.pyx"))]
    #[test_case(
        Rule::YieldFromInAsyncFunction,
        Path::new("cython/yield_from_in_async_function.pyx")
    )]
    #[test_case(Rule::YieldInInit, Path::new("cython/yield_in_init.pyx"))]
    #[test_case(Rule::NestedMinMax, Path::new("cython/nested_min_max.pyx"))]
    #[test_case(
        Rule::RepeatedEqualityComparison,
        Path::new("cython/repeated_equality_comparison.pyx")
    )]
    #[test_case(
        Rule::SelfAssigningVariable,
        Path::new("cython/self_assigning_variable.pyx")
    )]
    #[test_case(
        Rule::SubprocessPopenPreexecFn,
        Path::new("cython/subprocess_popen_preexec_fn.pyx")
    )]
    #[test_case(
        Rule::SubprocessRunWithoutCheck,
        Path::new("cython/subprocess_run_without_check.pyx")
    )]
    #[test_case(
        Rule::BadDunderMethodName,
        Path::new("cython/bad_dunder_method_name.pyx")
    )]
    #[test_case(Rule::UnusedSelf, Path::new("cython/no_self_use.pyx"))]
    #[test_case(Rule::MisplacedBareRaise, Path::new("cython/misplaced_bare_raise.pyx"))]
    #[test_case(Rule::LiteralMembership, Path::new("cython/literal_membership.pyx"))]
    #[test_case(
        Rule::GlobalAtModuleLevel,
        Path::new("cython/global_at_module_level.pyx")
    )]
    #[test_case(Rule::UnnecessaryLambda, Path::new("cython/unnecessary_lambda.pyx"))]
    #[test_case(Rule::NonAsciiImportName, Path::new("cython/PLC2403.pyx"))]
    #[test_case(Rule::NonAsciiName, Path::new("cython/non_ascii_name.pyx"))]
    #[test_case(
        Rule::RepeatedKeywordArgument,
        Path::new("cython/repeated_keyword_argument.pyx")
    )]
    #[test_case(
        Rule::UnnecessaryListIndexLookup,
        Path::new("cython/unnecessary_list_index_lookup.pyx")
    )]
    #[test_case(
        Rule::UnnecessaryListIndexLookup,
        Path::new("cython/companion_declaration_guard.pyx")
    )]
    #[test_case(
        Rule::UnnecessaryListIndexLookup,
        Path::new("cython/cython_locals.pyx")
    )]
    #[test_case(Rule::NonDecoratorClassmethod, Path::new("cython/PLR0202.pyx"))]
    #[test_case(
        Rule::UnnecessaryDunderCall,
        Path::new("cython/unnecessary_dunder_call.pyx")
    )]
    #[test_case(Rule::NonDecoratorStaticmethod, Path::new("cython/PLR0203.pyx"))]
    #[test_case(
        Rule::PotentialIndexError,
        Path::new("cython/potential_index_error.pyx")
    )]
    #[test_case(
        Rule::SuperWithoutBrackets,
        Path::new("cython/super_without_brackets.pyx")
    )]
    #[test_case(
        Rule::SelfOrClsAssignment,
        Path::new("cython/self_or_cls_assignment.pyx")
    )]
    #[test_case(
        Rule::TooManyNestedBlocks,
        Path::new("cython/too_many_nested_blocks.pyx")
    )]
    #[test_case(
        Rule::DictIndexMissingItems,
        Path::new("cython/dict_index_missing_items.pyx")
    )]
    #[test_case(
        Rule::DictIterMissingItems,
        Path::new("cython/dict_iter_missing_items.pyx")
    )]
    #[test_case(
        Rule::UnnecessaryDictIndexLookup,
        Path::new("cython/unnecessary_dict_index_lookup.pyx")
    )]
    #[test_case(
        Rule::UnnecessaryDictIndexLookup,
        Path::new("cython/companion_dict_declaration_guard.pyx")
    )]
    #[test_case(
        Rule::NonAugmentedAssignment,
        Path::new("cython/non_augmented_assignment.pyx")
    )]
    #[test_case(
        Rule::UselessExceptionStatement,
        Path::new("cython/useless_exception_statement.pyx")
    )]
    #[test_case(
        Rule::PointlessStringStatement,
        Path::new("pointless_string_statement.py")
    )]
    #[test_case(
        Rule::PointlessStringStatement,
        Path::new("cython/pointless_string_statement.pyx")
    )]
    #[test_case(Rule::RedefinedOuterName, Path::new("redefined_outer_name.py"))]
    #[test_case(Rule::RedefinedOuterName, Path::new("cython/redefined_outer_name.pyx"))]
    #[test_case(Rule::NanComparison, Path::new("cython/nan_comparison.pyx"))]
    #[test_case(
        Rule::BadStaticmethodParameter,
        Path::new("cython/bad_staticmethod_argument.pyx")
    )]
    #[test_case(Rule::LenTest, Path::new("cython/len_as_condition.pyx"))]
    #[test_case(Rule::MissingMaxsplitArg, Path::new("cython/missing_maxsplit_arg.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pylint").join(path).as_path(),
            &LinterSettings {
                pylint: pylint::settings::Settings {
                    allow_dunder_method_names: FxHashSet::from_iter([
                        "__special_custom_magic__".to_string()
                    ]),
                    ..pylint::settings::Settings::default()
                },
                ..LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn unspecified_encoding_cython() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pylint/cython/unspecified_encoding.pyx"),
            &LinterSettings::for_rule(Rule::UnspecifiedEncoding)
                .with_target_version(PythonVersion::PY314),
        )?;
        assert_diagnostics!(
            "unspecified-encoding_cython__unspecified_encoding.pyx",
            diagnostics
        );
        Ok(())
    }

    #[test]
    fn continue_in_finally() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pylint/continue_in_finally.py"),
            &LinterSettings::for_rule(Rule::ContinueInFinally)
                .with_target_version(PythonVersion::PY37),
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn continue_in_finally_python_38() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pylint/continue_in_finally.py"),
            &LinterSettings::for_rule(Rule::ContinueInFinally)
                .with_target_version(PythonVersion::PY38),
        )?;
        assert!(diagnostics.is_empty());
        Ok(())
    }

    #[test]
    fn allow_magic_value_types() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pylint/magic_value_comparison.py"),
            &LinterSettings {
                pylint: pylint::settings::Settings {
                    allow_magic_value_types: vec![pylint::settings::ConstantType::Int],
                    ..pylint::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::MagicValueComparison)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn max_args() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pylint/too_many_parameters_settings.py"),
            &LinterSettings {
                pylint: pylint::settings::Settings {
                    max_args: 4,
                    ..pylint::settings::Settings::default()
                },
                ..LinterSettings::for_rule(Rule::TooManyParameters)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn max_args_with_dummy_variables() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pylint/too_many_parameters_settings.py"),
            &LinterSettings {
                dummy_variable_rgx: Regex::new(r"skip_.*").unwrap(),
                ..LinterSettings::for_rule(Rule::TooManyParameters)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Rule::TooManyPublicMethods, Path::new("PLR0904.pyx"))]
    #[test_case(Rule::TooManyLocals, Path::new("PLR0914.pyx"))]
    #[test_case(Rule::TooManyBooleanExpressions, Path::new("PLR0916.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pylint/cython").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
