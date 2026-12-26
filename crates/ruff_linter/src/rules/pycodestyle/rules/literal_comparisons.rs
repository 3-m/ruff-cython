use ruff_python_ast::token::{Tokens, parenthesized_range};
use rustc_hash::FxHashMap;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::helpers::{self, generate_comparison};
use ruff_python_ast::{self as ast, CmpOp, Expr, Stmt};
use ruff_python_semantic::BindingKind;
use ruff_python_semantic::analyze::cython::{
    binding_has_declared_c_type, binding_is_bint, is_bint_c_type, is_python_object_c_type,
    name_has_declared_bint_type, name_has_declared_c_type,
};
use ruff_text_size::Ranged;

use crate::CythonSupport;
use crate::checkers::ast::Checker;
use crate::codes::{Category, Rule};
use crate::fix::snippet::SourceCodeSnippet;
use crate::{AlwaysFixableViolation, Edit, Fix};

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum EqCmpOp {
    Eq,
    NotEq,
}

impl EqCmpOp {
    fn try_from(value: CmpOp) -> Option<EqCmpOp> {
        match value {
            CmpOp::Eq => Some(EqCmpOp::Eq),
            CmpOp::NotEq => Some(EqCmpOp::NotEq),
            CmpOp::Lt
            | CmpOp::LtE
            | CmpOp::Gt
            | CmpOp::GtE
            | CmpOp::Is
            | CmpOp::IsNot
            | CmpOp::In
            | CmpOp::NotIn => None,
        }
    }
}

/// ## What it does
/// Checks for comparisons to `None` which are not using the `is` operator.
///
/// ## Why is this bad?
/// According to [PEP 8], "Comparisons to singletons like None should always be done with
/// `is` or `is not`, never the equality operators."
///
/// ## Example
/// ```python
/// if arg != None:
///     pass
/// if None == arg:
///     pass
/// ```
///
/// Use instead:
/// ```python
/// if arg is not None:
///     pass
/// ```
///
/// ## Fix safety
///
/// This rule's fix is marked as unsafe, as it may alter runtime behavior when
/// used with libraries that override the `==`/`__eq__` or `!=`/`__ne__` operators.
/// In these cases, `is`/`is not` may not be equivalent to `==`/`!=`. For more
/// information, see [this issue].
///
/// [PEP 8]: https://peps.python.org/pep-0008/#programming-recommendations
/// [this issue]: https://github.com/astral-sh/ruff/issues/4560
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.28",
    category = Category::Pedantic,
    cython = CythonSupport::Supported
)]
pub(crate) struct NoneComparison(EqCmpOp);

impl AlwaysFixableViolation for NoneComparison {
    #[derive_message_formats]
    fn message(&self) -> String {
        let NoneComparison(op) = self;
        match op {
            EqCmpOp::Eq => "Comparison to `None` should be `cond is None`".to_string(),
            EqCmpOp::NotEq => "Comparison to `None` should be `cond is not None`".to_string(),
        }
    }

    fn fix_title(&self) -> String {
        let NoneComparison(op) = self;
        let title = match op {
            EqCmpOp::Eq => "Replace with `cond is None`",
            EqCmpOp::NotEq => "Replace with `cond is not None`",
        };
        title.to_string()
    }
}

/// ## What it does
/// Checks for equality comparisons to boolean literals.
///
/// ## Why is this bad?
/// [PEP 8] recommends against using the equality operators `==` and `!=` to
/// compare values to `True` or `False`.
///
/// Instead, use `if cond:` or `if not cond:` to check for truth values.
///
/// If you intend to check if a value is the boolean literal `True` or `False`,
/// consider using `is` or `is not` to check for identity instead.
///
/// ## Example
/// ```python
/// if foo == True:
///     ...
///
/// if bar == False:
///     ...
/// ```
///
/// Use instead:
/// ```python
/// if foo:
///     ...
///
/// if not bar:
///     ...
/// ```
///
/// ## Fix safety
///
/// This rule's fix is marked as unsafe, as it may alter runtime behavior when
/// used with libraries that override the `==`/`__eq__` or `!=`/`__ne__` operators.
/// In these cases, `is`/`is not` may not be equivalent to `==`/`!=`. For more
/// information, see [this issue].
///
/// [PEP 8]: https://peps.python.org/pep-0008/#programming-recommendations
/// [this issue]: https://github.com/astral-sh/ruff/issues/4560
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.28",
    category = Category::Pedantic,
    cython = CythonSupport::Supported
)]
pub(crate) struct TrueFalseComparison {
    value: bool,
    op: EqCmpOp,
    cond: Option<SourceCodeSnippet>,
}

impl AlwaysFixableViolation for TrueFalseComparison {
    #[derive_message_formats]
    fn message(&self) -> String {
        let TrueFalseComparison { value, op, cond } = self;
        let Some(cond) = cond else {
            return "Avoid equality comparisons to `True` or `False`".to_string();
        };
        let cond = cond.truncated_display();
        match (value, op) {
            (true, EqCmpOp::Eq) => {
                format!("Avoid equality comparisons to `True`; use `{cond}:` for truth checks")
            }
            (true, EqCmpOp::NotEq) => {
                format!(
                    "Avoid inequality comparisons to `True`; use `not {cond}:` for false checks"
                )
            }
            (false, EqCmpOp::Eq) => {
                format!("Avoid equality comparisons to `False`; use `not {cond}:` for false checks")
            }
            (false, EqCmpOp::NotEq) => {
                format!("Avoid inequality comparisons to `False`; use `{cond}:` for truth checks")
            }
        }
    }

    fn fix_title(&self) -> String {
        let TrueFalseComparison { value, op, cond } = self;
        let Some(cond) = cond.as_ref().and_then(|cond| cond.full_display()) else {
            return "Replace comparison".to_string();
        };
        match (value, op) {
            (true, EqCmpOp::Eq) => format!("Replace with `{cond}`"),
            (true, EqCmpOp::NotEq) => format!("Replace with `not {cond}`"),
            (false, EqCmpOp::Eq) => format!("Replace with `not {cond}`"),
            (false, EqCmpOp::NotEq) => format!("Replace with `{cond}`"),
        }
    }
}

fn is_redundant_boolean_comparison(op: CmpOp, comparator: &Expr) -> Option<bool> {
    let value = comparator.as_boolean_literal_expr()?.value;
    match op {
        CmpOp::Is | CmpOp::Eq => Some(value),
        CmpOp::IsNot | CmpOp::NotEq => Some(!value),
        _ => None,
    }
}

fn generate_redundant_comparison(
    compare: &ast::ExprCompare,
    tokens: &Tokens,
    source: &str,
    comparator: &Expr,
    kind: bool,
    needs_wrap: bool,
) -> String {
    let comparator_range = parenthesized_range(comparator.into(), compare.into(), tokens)
        .unwrap_or(comparator.range());

    let comparator_str = &source[comparator_range];

    let result = if kind {
        comparator_str.to_string()
    } else {
        format!("not {comparator_str}")
    };

    if needs_wrap {
        format!("({result})")
    } else {
        result
    }
}

fn is_non_bint_c_value(checker: &Checker, expression: &Expr) -> bool {
    if !checker.source_type.is_cython() {
        return false;
    }

    match expression {
        Expr::Name(name) => {
            let semantic = checker.semantic();
            let symbol = semantic.lookup_symbol(&name.id);
            let has_non_bint_c_binding = semantic
                .current_scope()
                .get_all(&name.id)
                .chain(symbol.binding_id())
                .any(|binding_id| {
                    let binding = semantic.binding(binding_id);
                    binding_has_declared_c_type(binding, semantic)
                        && !binding_is_bint(binding, semantic)
                });
            let has_bint_binding = semantic
                .current_scope()
                .get_all(&name.id)
                .chain(symbol.binding_id())
                .any(|binding_id| binding_is_bint(semantic.binding(binding_id), semantic))
                || name_has_declared_bint_type(semantic, &name.id);

            has_non_bint_c_binding
                || (name_has_declared_c_type(semantic, &name.id) && !has_bint_binding)
        }
        Expr::Attribute(attribute) => {
            if let Some(binding_id) = checker.semantic().lookup_attribute(expression) {
                let binding = checker.semantic().binding(binding_id);
                return binding_has_declared_c_type(binding, checker.semantic())
                    && !binding_is_bint(binding, checker.semantic());
            }

            let Some(base) = attribute.value.as_name_expr() else {
                return false;
            };
            let Some(binding_id) = checker.semantic().resolve_name(base) else {
                return false;
            };
            let binding = checker.semantic().binding(binding_id);
            match binding.kind {
                BindingKind::CClassDefinition(scope_id) => {
                    let Some(attribute_id) =
                        checker.semantic().scopes[scope_id].get(&attribute.attr)
                    else {
                        // If the extension type's attribute declaration is unavailable, retain
                        // E712 rather than assuming that the attribute is a non-boolean C value.
                        return false;
                    };
                    let attribute_binding = checker.semantic().binding(attribute_id);
                    binding_has_declared_c_type(attribute_binding, checker.semantic())
                        && !binding_is_bint(attribute_binding, checker.semantic())
                }
                BindingKind::CDeclaration => {
                    let Some(Stmt::CDecl(declaration)) = binding.statement(checker.semantic())
                    else {
                        return false;
                    };
                    let Some(c_type) = declaration.payload.base_type.as_deref() else {
                        return false;
                    };
                    if !is_python_object_c_type(checker.semantic(), c_type) {
                        return true;
                    }
                    let Some(name) = c_type
                        .as_name_c_type()
                        .and_then(|name| name.name.as_deref())
                    else {
                        return false;
                    };
                    checker
                        .semantic()
                        .lookup_symbol(name)
                        .binding_id()
                        .and_then(|binding_id| {
                            let BindingKind::CClassDefinition(scope_id) =
                                checker.semantic().binding(binding_id).kind
                            else {
                                return None;
                            };
                            checker.semantic().scopes[scope_id]
                                .get(&attribute.attr)
                                .map(|attribute_id| checker.semantic().binding(attribute_id))
                        })
                        .is_some_and(|attribute_binding| {
                            binding_has_declared_c_type(attribute_binding, checker.semantic())
                                && !binding_is_bint(attribute_binding, checker.semantic())
                        })
                }
                _ => false,
            }
        }
        Expr::Call(call) => {
            let Some(func) = call.func.as_name_expr() else {
                return false;
            };
            let Some(binding_id) = checker.semantic().resolve_name(func) else {
                return false;
            };
            let binding = checker.semantic().binding(binding_id);
            match binding.kind {
                BindingKind::CFunctionDefinition(_) => {
                    let Some(Stmt::CFunctionDef(function)) = binding.statement(checker.semantic())
                    else {
                        return false;
                    };
                    let Some(return_type) = function.payload.return_type.as_deref() else {
                        return false;
                    };
                    !is_python_object_c_type(checker.semantic(), return_type)
                        && !is_bint_c_type(return_type, checker.semantic())
                }
                BindingKind::CDeclaration => {
                    binding_has_declared_c_type(binding, checker.semantic())
                        && !binding_is_bint(binding, checker.semantic())
                }
                _ => false,
            }
        }
        // Unknown expressions are treated like ordinary Python expressions. This keeps E712
        // diagnostics for values whose C type cannot be established.
        _ => false,
    }
}

/// E711, E712
pub(crate) fn literal_comparisons(checker: &Checker, compare: &ast::ExprCompare) {
    // Mapping from (bad operator index) to (replacement operator). As we iterate
    // through the list of operators, we apply "dummy" fixes for each error,
    // then replace the entire expression at the end with one "real" fix, to
    // avoid conflicts.
    let mut bad_ops: FxHashMap<usize, CmpOp> = FxHashMap::default();
    let mut diagnostics = vec![];

    // Check `left`.
    let left = compare.first_operand();
    let comparators = compare.comparators();
    let mut comparator = left;
    let op = compare.first_operator();
    let next = compare.second_operand();

    if !helpers::is_constant_non_singleton(next) {
        if let Some(op) = EqCmpOp::try_from(op) {
            if checker.is_rule_enabled(Rule::NoneComparison) && comparator.is_none_literal_expr() {
                match op {
                    EqCmpOp::Eq => {
                        let diagnostic =
                            checker.report_diagnostic(NoneComparison(op), comparator.range());
                        bad_ops.insert(0, CmpOp::Is);
                        diagnostics.push(diagnostic);
                    }
                    EqCmpOp::NotEq => {
                        let diagnostic =
                            checker.report_diagnostic(NoneComparison(op), comparator.range());
                        bad_ops.insert(0, CmpOp::IsNot);
                        diagnostics.push(diagnostic);
                    }
                }
            }

            if checker.is_rule_enabled(Rule::TrueFalseComparison)
                && !is_non_bint_c_value(checker, next)
            {
                if let Expr::BooleanLiteral(ast::ExprBooleanLiteral { value, .. }) = comparator {
                    match op {
                        EqCmpOp::Eq => {
                            let cond = if compare.ops.len() == 1 {
                                Some(SourceCodeSnippet::from_str(checker.locator().slice(next)))
                            } else {
                                None
                            };
                            let diagnostic = checker.report_diagnostic(
                                TrueFalseComparison {
                                    value: *value,
                                    op,
                                    cond,
                                },
                                compare.range(),
                            );
                            bad_ops.insert(0, CmpOp::Is);
                            diagnostics.push(diagnostic);
                        }
                        EqCmpOp::NotEq => {
                            let cond = if compare.ops.len() == 1 {
                                Some(SourceCodeSnippet::from_str(checker.locator().slice(next)))
                            } else {
                                None
                            };
                            let diagnostic = checker.report_diagnostic(
                                TrueFalseComparison {
                                    value: *value,
                                    op,
                                    cond,
                                },
                                compare.range(),
                            );
                            bad_ops.insert(0, CmpOp::IsNot);
                            diagnostics.push(diagnostic);
                        }
                    }
                }
            }
        }
    }

    // Check each comparator in order.
    for (index, (op, next)) in compare.ops.iter().zip(comparators).enumerate() {
        if helpers::is_constant_non_singleton(comparator) {
            comparator = next;
            continue;
        }

        if let Some(op) = EqCmpOp::try_from(*op) {
            if checker.is_rule_enabled(Rule::NoneComparison) && next.is_none_literal_expr() {
                match op {
                    EqCmpOp::Eq => {
                        let diagnostic =
                            checker.report_diagnostic(NoneComparison(op), next.range());
                        bad_ops.insert(index, CmpOp::Is);
                        diagnostics.push(diagnostic);
                    }
                    EqCmpOp::NotEq => {
                        let diagnostic =
                            checker.report_diagnostic(NoneComparison(op), next.range());
                        bad_ops.insert(index, CmpOp::IsNot);
                        diagnostics.push(diagnostic);
                    }
                }
            }

            if checker.is_rule_enabled(Rule::TrueFalseComparison)
                && !is_non_bint_c_value(checker, comparator)
            {
                if let Expr::BooleanLiteral(ast::ExprBooleanLiteral { value, .. }) = next {
                    match op {
                        EqCmpOp::Eq => {
                            if let Expr::BooleanLiteral(ast::ExprBooleanLiteral {
                                value: comparator_value,
                                ..
                            }) = comparator
                            {
                                if value == comparator_value {
                                    continue;
                                }
                            }

                            let cond = if compare.ops.len() == 1 {
                                Some(SourceCodeSnippet::from_str(
                                    checker.locator().slice(comparator),
                                ))
                            } else {
                                None
                            };
                            let diagnostic = checker.report_diagnostic(
                                TrueFalseComparison {
                                    value: *value,
                                    op,
                                    cond,
                                },
                                compare.range(),
                            );
                            bad_ops.insert(index, CmpOp::Is);
                            diagnostics.push(diagnostic);
                        }
                        EqCmpOp::NotEq => {
                            let cond = if compare.ops.len() == 1 {
                                Some(SourceCodeSnippet::from_str(
                                    checker.locator().slice(comparator),
                                ))
                            } else {
                                None
                            };
                            let diagnostic = checker.report_diagnostic(
                                TrueFalseComparison {
                                    value: *value,
                                    op,
                                    cond,
                                },
                                compare.range(),
                            );
                            bad_ops.insert(index, CmpOp::IsNot);
                            diagnostics.push(diagnostic);
                        }
                    }
                }
            }
        }

        comparator = next;
    }

    // TODO(charlie): Respect `noqa` directives. If one of the operators has a
    // `noqa`, but another doesn't, both will be removed here.
    if !bad_ops.is_empty() {
        let ops = compare
            .ops
            .iter()
            .enumerate()
            .map(|(idx, op)| bad_ops.get(&idx).unwrap_or(op))
            .copied()
            .collect::<Vec<_>>();

        let tokens = checker.tokens();
        let source = checker.source();

        let content = match (&*compare.ops, comparators) {
            ([op], [comparator]) => {
                if let Some(kind) = is_redundant_boolean_comparison(*op, left) {
                    let needs_wrap = left.range().start() != compare.range().start();
                    generate_redundant_comparison(
                        compare, tokens, source, comparator, kind, needs_wrap,
                    )
                } else if let Some(kind) = is_redundant_boolean_comparison(*op, comparator) {
                    let needs_wrap = comparator.range().end() != compare.range().end();
                    generate_redundant_comparison(compare, tokens, source, left, kind, needs_wrap)
                } else {
                    generate_comparison(left, &ops, comparators, compare.into(), tokens, source)
                }
            }
            _ => generate_comparison(left, &ops, comparators, compare.into(), tokens, source),
        };

        for diagnostic in &mut diagnostics {
            diagnostic.set_fix(Fix::unsafe_edit(Edit::range_replacement(
                content.clone(),
                compare.range(),
            )));
        }
    }
}
