use crate::CythonSupport;
use ruff_macros::{ViolationMetadata, derive_message_formats};

use crate::Violation;
use crate::codes::Category;

/// ## What it does
/// Checks for function definitions that include too many positional parameters.
///
/// By default, this rule allows up to five positional parameters, as configured by the
/// [`lint.pylint.max-positional-args`] option.
///
/// ## Why is this bad?
/// Functions with many parameters are harder to understand, maintain, and call.
/// This is especially true for functions with many positional parameters, as
/// providing arguments positionally is more error-prone and less clear to
/// readers than providing arguments by name.
///
/// Consider refactoring functions with many parameters into smaller functions
/// with fewer parameters, using objects to group related values, or migrating to
/// [keyword-only parameters](https://docs.python.org/3/tutorial/controlflow.html#special-parameters).
///
/// This rule exempts methods decorated with [`@typing.override`][override].
/// Changing the signature of a subclass method may cause type checkers to
/// complain about a violation of the Liskov Substitution Principle if it
/// means that the method now incompatibly overrides a method defined on a
/// superclass. Explicitly decorating an overriding method with `@override`
/// signals to Ruff that the method is intended to override a superclass
/// method and that a type checker will enforce that it does so; Ruff
/// therefore knows that it should not enforce rules about methods having
/// too many positional parameters.
///
/// ## Example
///
/// ```python
/// def plot(x, y, z, color, mark, add_trendline): ...
///
///
/// plot(1, 2, 3, "r", "*", True)
/// ```
///
/// Use instead:
///
/// ```python
/// def plot(x, y, z, *, color, mark, add_trendline): ...
///
///
/// plot(1, 2, 3, color="r", mark="*", add_trendline=True)
/// ```
///
/// ## Options
/// - `lint.pylint.max-positional-args`
///
/// [override]: https://docs.python.org/3/library/typing.html#typing.override
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "0.16.0",
    category = Category::Restriction,
    cython = CythonSupport::Supported
)]
pub(crate) struct TooManyPositionalParameters {
    pub(super) c_pos: usize,
    pub(super) max_pos: usize,
}

impl Violation for TooManyPositionalParameters {
    #[derive_message_formats]
    fn message(&self) -> String {
        let TooManyPositionalParameters { c_pos, max_pos } = self;
        format!("Too many positional parameters ({c_pos} > {max_pos})")
    }
}
