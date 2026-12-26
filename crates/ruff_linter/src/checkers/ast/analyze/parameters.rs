use ruff_python_ast::{CParameter, Parameters};
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Rule;
use crate::rules::{flake8_bugbear, flake8_pyi, pycodestyle, ruff};

/// Run lint rules over a [`Parameters`] syntax node.
pub(crate) fn parameters(parameters: &Parameters, checker: &Checker) {
    if checker.is_rule_enabled(Rule::FunctionCallInParameterDefault) {
        flake8_bugbear::rules::function_call_in_parameter_default(checker, parameters);
    }
    if checker.is_rule_enabled(Rule::ImplicitOptional) {
        ruff::rules::implicit_optional(checker, parameters);
    }
    if checker.source_type.is_stub() {
        if checker.is_rule_enabled(Rule::ComplexDefaultForAnnotatedParameterInStub) {
            flake8_pyi::rules::typed_argument_simple_defaults(checker, parameters);
        }
        if checker.is_rule_enabled(Rule::ComplexDefaultForUnannotatedParameterInStub) {
            flake8_pyi::rules::argument_simple_defaults(checker, parameters);
        }
    }
}

/// Run lint rules over the parameters of a Cython function declarator.
pub(crate) fn c_parameters(parameters: &[CParameter], checker: &Checker) {
    if checker.is_rule_enabled(Rule::FunctionCallInParameterDefault) {
        flake8_bugbear::rules::function_call_in_c_argument_default(checker, parameters);
    }
    if checker.is_rule_enabled(Rule::ImplicitOptional) {
        ruff::rules::implicit_optional_c_parameters(checker, parameters);
    }
    if checker.is_rule_enabled(Rule::AmbiguousVariableName) {
        for name in parameters.iter().filter_map(CParameter::name) {
            pycodestyle::rules::ambiguous_variable_name(checker, name, name.range());
        }
    }
}
