use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::token::TokenKind;
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::CythonSupport;
use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::rules::pycodestyle::rules::logical_lines::LogicalLine;
use crate::{AlwaysFixableViolation, Edit, Fix};

/// ## What it does
/// Checks for extraneous whitespace immediately preceding an open parenthesis
/// or bracket.
///
/// ## Why is this bad?
/// According to [PEP 8], open parentheses and brackets should not be preceded
/// by any trailing whitespace.
///
/// ## Example
/// ```python
/// spam (1)
/// ```
///
/// Use instead:
/// ```python
/// spam(1)
/// ```
///
/// [PEP 8]: https://peps.python.org/pep-0008/#pet-peeves
#[derive(ViolationMetadata)]
#[violation_metadata(
    preview_since = "v0.0.269",
    category = Category::Formatting,
    cython = CythonSupport::Supported
)]
pub(crate) struct WhitespaceBeforeOpenBracket {
    bracket: TokenKind,
}

impl WhitespaceBeforeOpenBracket {
    fn bracket_text(&self) -> char {
        match self.bracket {
            TokenKind::Lpar => '(',
            TokenKind::Lsqb => '[',
            _ => unreachable!(),
        }
    }
}

impl AlwaysFixableViolation for WhitespaceBeforeOpenBracket {
    #[derive_message_formats]
    fn message(&self) -> String {
        let bracket = self.bracket_text();
        format!("Whitespace before '{bracket}'")
    }

    fn fix_title(&self) -> String {
        let bracket = self.bracket_text();
        format!("Removed whitespace before '{bracket}'")
    }
}

/// E211
pub(crate) fn whitespace_before_open_bracket(line: &LogicalLine, context: &LintContext) {
    let previous = line.tokens().first().unwrap();

    let mut pre_pre_kind: Option<TokenKind> = None;
    let mut prev_token = previous.kind();
    let mut prev_end = previous.end();
    let mut prev_is_c_syntax = previous.is_c_syntax();

    for token in line.tokens() {
        let kind = token.kind();

        if line.is_in_debug_expression(token.range()) {
            pre_pre_kind = Some(prev_token);
            prev_token = kind;
            prev_end = token.end();
            prev_is_c_syntax = token.is_c_syntax();
            continue;
        }

        // Several Cython spellings put a bracket after a name without calling or subscripting it:
        //
        // ```cython
        // ctypedef object (*unaryfunc)(object)
        // from libc.time cimport (clock_t, time_t)
        // ```
        //
        // `cimport` is a soft keyword, so the lexer reports it as an identifier; the painter marks
        // it as C syntax precisely so that this rule does not mistake it for a callee.
        if matches!(kind, TokenKind::Lpar | TokenKind::Lsqb)
            && !token.is_c_syntax()
            && !prev_is_c_syntax
            && matches!(
                prev_token,
                TokenKind::Identifier | TokenKind::Rpar | TokenKind::Rsqb | TokenKind::Rbrace
            )
            && (pre_pre_kind != Some(TokenKind::Class))
            && token.start() != prev_end
        {
            let start = prev_end;
            let end = token.end() - TextSize::from(1);
            let kind: WhitespaceBeforeOpenBracket = WhitespaceBeforeOpenBracket { bracket: kind };

            if let Some(mut diagnostic) =
                context.report_diagnostic_if_enabled(kind, TextRange::new(start, end))
            {
                diagnostic.set_fix(Fix::safe_edit(Edit::deletion(start, end)));
            }
        }
        pre_pre_kind = Some(prev_token);
        prev_token = kind;
        prev_end = token.end();
        prev_is_c_syntax = token.is_c_syntax();
    }
}
