//! Helpers shared by the Cython rules that print a C or C++ definition: a `cdef extern from`
//! block, a `struct`, a `union`, an `enum`, a `fused` type or a `cppclass`.

use ruff_formatter::write;
use ruff_python_ast::CVisibility;
use ruff_python_trivia::{SimpleTokenKind, SimpleTokenizer};
use ruff_text_size::{Ranged, TextRange, TextSize, TextSlice};

use crate::comments::SourceComment;
use crate::prelude::*;

/// The keywords that may introduce a C or C++ definition.
const DEFINITION_KEYWORDS: [&str; 3] = ["cdef", "cpdef", "ctypedef"];

/// Comments on an enum or fused type whose `pass` has no AST node.
pub(crate) struct PassComments<'a> {
    pub(crate) header: &'a [SourceComment],
    pub(crate) leading: &'a [SourceComment],
    pub(crate) trailing: &'a [SourceComment],
    pub(crate) pass_start: Option<TextSize>,
}

impl<'a> PassComments<'a> {
    /// Splits dangling comments around a synthetic `pass`, if the body is empty.
    pub(crate) fn new(
        dangling: &'a [SourceComment],
        empty_body: Option<TextRange>,
        source: &str,
    ) -> Self {
        let Some(range) = empty_body else {
            return Self {
                header: dangling,
                leading: &[],
                trailing: &[],
                pass_start: None,
            };
        };
        let start = SimpleTokenizer::new(source, range)
            .skip_trivia()
            .find(|token| token.kind() == SimpleTokenKind::Pass)
            .map_or(range.start(), |token| token.range().start());
        let (header, body) = dangling.split_at(dangling.partition_point(|comment| {
            comment.line_position().is_end_of_line() && comment.start() < start
        }));
        let (leading, trailing) =
            body.split_at(body.partition_point(|comment| comment.start() < start));
        Self {
            header,
            leading,
            trailing,
            pass_start: Some(start),
        }
    }
}

/// A lone `pass` or docstring has no statement node. Its end-of-line comments
/// trail the definition itself, but must be printed inside the body.
pub(crate) fn body_trailing_comments(
    trailing: &[SourceComment],
    body_start: Option<TextSize>,
) -> &[SourceComment] {
    let Some(start) = body_start else {
        return &[];
    };
    let end = trailing.partition_point(|comment| {
        comment.start() > start && comment.line_position().is_end_of_line()
    });
    &trailing[..end]
}

/// The `cdef`, `cpdef` or `ctypedef` keyword that `start` begins with, if any.
///
/// Inside a `cdef extern from` block or a `cppclass` body a definition may omit its keyword, as
/// in `struct Point:`, and the tree is the same either way. Whether it was written depends on the
/// enclosing block, which a rule cannot see, so it is read from the statement's first token.
fn written_definition_keyword(start: TextSize, source: &str) -> Option<&'static str> {
    let token = SimpleTokenizer::starts_at(start, source)
        .skip_trivia()
        .next()?;

    if token.kind() != SimpleTokenKind::Name {
        return None;
    }

    let text = source.slice(token.range);
    DEFINITION_KEYWORDS
        .into_iter()
        .find(|keyword| *keyword == text)
}

/// Writes the keyword a definition was written with, followed by a space.
///
/// `expected` is what the tree says the keyword has to be: `ctypedef` for a definition whose
/// `is_ctypedef` flag is set, `cpdef` for an enum that creates a Python wrapper. When the tree
/// pins the keyword down the source is not consulted at all; when it does not, the keyword is
/// whatever the source wrote, which may be nothing.
pub(crate) fn format_definition_keyword(
    expected: Option<&'static str>,
    start: TextSize,
    f: &mut PyFormatter,
) -> FormatResult<()> {
    let keyword = match expected {
        Some(keyword) => Some(keyword),
        None => written_definition_keyword(start, f.context().source()),
    };

    if let Some(keyword) = keyword {
        write!(f, [token(keyword), space()])?;
    }

    Ok(())
}

/// Writes a visibility keyword and an `api` flag, each followed by a space.
///
/// ```cython
/// cdef public api struct Exported:
///     int field
/// ```
pub(crate) fn format_c_visibility(
    visibility: CVisibility,
    api: bool,
    f: &mut PyFormatter,
) -> FormatResult<()> {
    match visibility {
        CVisibility::Private => {}
        visibility => write!(f, [token(visibility.as_str()), space()])?,
    }

    if api {
        write!(f, [token("api"), space()])?;
    }

    Ok(())
}
