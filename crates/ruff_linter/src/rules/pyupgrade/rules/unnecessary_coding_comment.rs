use std::iter::FusedIterator;

use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_trivia::CommentRanges;
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::CythonSupport;
use crate::Locator;
use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::{AlwaysFixableViolation, Edit, Fix};

/// ## What it does
/// Checks for unnecessary UTF-8 encoding declarations.
///
/// ## Why is this bad?
/// [PEP 3120] makes UTF-8 the default encoding, so a UTF-8 encoding
/// declaration is unnecessary.
///
/// ## Example
/// ```python
/// # -*- coding: utf-8 -*-
/// print("Hello, world!")
/// ```
///
/// Use instead:
/// ```python
/// print("Hello, world!")
/// ```
///
/// [PEP 3120]: https://peps.python.org/pep-3120/
#[derive(ViolationMetadata)]
#[violation_metadata(
    stable_since = "v0.0.155",
    category = Category::Complexity,
    cython = CythonSupport::Supported
)]
pub(crate) struct UTF8EncodingDeclaration;

impl AlwaysFixableViolation for UTF8EncodingDeclaration {
    #[derive_message_formats]
    fn message(&self) -> String {
        "UTF-8 encoding declaration is unnecessary".to_string()
    }

    fn fix_title(&self) -> String {
        "Remove unnecessary coding comment".to_string()
    }
}

/// Extract the encoding name from a physical line using the PEP 263 grammar.
pub(crate) fn declared_encoding(line: &str) -> Option<&str> {
    let comment = line
        .trim_start_matches([' ', '\t', '\x0c'])
        .strip_prefix('#')?;
    comment.match_indices("coding").find_map(|(start, marker)| {
        let rest = comment[start + marker.len()..]
            .strip_prefix([':', '='])?
            .trim_start_matches([' ', '\t']);
        let end = rest
            .bytes()
            .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
            .count();
        (end > 0).then(|| &rest[..end])
    })
}

/// Returns `true` if `line` is a Cython compiler or distutils directive comment.
///
/// These look like comments to Python but are configuration to Cython, and they are written in
/// exactly the place a PEP 263 encoding declaration goes, the first lines of the file:
///
/// ```cython
/// # cython: language_level=3, c_string_encoding=utf-8
/// # distutils: language=c++
/// ```
///
/// The first of those lines is also accepted by [`declared_encoding`], because `c_string_encoding`
/// ends in `coding` and the PEP 263 grammar searches the whole comment for that word. Cython
/// itself refuses to read such a line as a file encoding (`detect_opened_file_encoding` in
/// `Cython/Utils.py` matches `c_string_encoding` and warns that it is a directive rather than an
/// encoding), so Ruff must not read it as one either. Deleting the line would drop every
/// directive on it, including `language_level`, which decides whether `print` is a statement and
/// whether `/` is true division.
///
/// The pattern follows Cython's own: `_match_compiler_directive_comment` in
/// `Cython/Compiler/Parsing.py` for `cython:`, and the `distutils:` prefix scan in
/// `Cython/Build/Dependencies.py`.
fn is_cython_directive_comment(line: &str) -> bool {
    let Some(comment) = line
        .trim_start_matches([' ', '\t', '\x0c'])
        .strip_prefix('#')
    else {
        return false;
    };
    let comment = comment.trim_start_matches([' ', '\t']);
    ["cython", "distutils"].into_iter().any(|prefix| {
        comment
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.trim_start_matches([' ', '\t']).starts_with(':'))
    })
}

#[derive(Debug)]
enum CodingComment {
    /// A UTF-8 encoding declaration.
    UTF8(CodingCommentRange),
    /// A declaration for any non utf8 encoding
    OtherEncoding,
    /// Any other comment
    NoEncoding,
}

#[derive(Debug)]
struct CodingCommentRange {
    comment: TextRange,
    line: TextRange,
}

/// UP009
pub(crate) fn unnecessary_coding_comment(
    context: &LintContext,
    locator: &Locator,
    comment_ranges: &CommentRanges,
    is_cython: bool,
) {
    let mut iter = CodingCommentIterator::new(locator, comment_ranges, is_cython)
        .skip_while(|comment| matches!(comment, CodingComment::NoEncoding));

    let Some(CodingComment::UTF8(range)) = iter.next() else {
        return;
    };

    let line_index = locator.count_lines(TextRange::up_to(range.comment.start()));

    // Comment must be on the first or second line
    if line_index > 1 {
        return;
    }

    // ```python
    // # -*- coding: utf-8 -*-
    // # -*- coding: latin-1 -*-
    // ```
    // or
    // ```python
    // # -*- coding: utf-8 -*-
    // # comment
    // # -*- coding: latin-1 -*-
    // ```
    if matches!(
        (iter.next(), iter.next()),
        (Some(CodingComment::OtherEncoding), _)
            | (
                Some(CodingComment::NoEncoding),
                Some(CodingComment::OtherEncoding)
            )
    ) {
        return;
    }

    let fix = Fix::safe_edit(Edit::range_deletion(range.line));
    if let Some(mut diagnostic) =
        context.report_diagnostic_if_enabled(UTF8EncodingDeclaration, range.comment)
    {
        diagnostic.set_fix(fix);
    }
}

struct CodingCommentIterator<'a> {
    /// End offset of the last comment trivia or `None` if there
    /// was any non-comment comment since the iterator started (e.g. a print statement)
    last_trivia_end: Option<TextSize>,
    locator: &'a Locator<'a>,
    comments: std::slice::Iter<'a, TextRange>,
    /// Whether to skip over Cython directive comments, which share the place and the spelling of
    /// a PEP 263 declaration but mean something else entirely.
    is_cython: bool,
}

impl<'a> CodingCommentIterator<'a> {
    fn new(locator: &'a Locator<'a>, comments: &'a CommentRanges, is_cython: bool) -> Self {
        Self {
            last_trivia_end: Some(locator.bom_start_offset()),
            locator,
            comments: comments.iter(),
            is_cython,
        }
    }
}

impl Iterator for CodingCommentIterator<'_> {
    type Item = CodingComment;

    fn next(&mut self) -> Option<Self::Item> {
        let comment = self.comments.next()?;
        let line_range = self.locator.full_line_range(comment.start());

        // If leading content is not whitespace then it's not a valid coding comment e.g.
        // ```py
        // print(x) # coding=utf8
        // ```
        // or
        // ```python
        // print(test)
        // # -*- coding: utf-8 -*-
        // ```
        let last_trivia_end = self.last_trivia_end.take()?;
        let before_hash_sign = self
            .locator
            .slice(TextRange::new(last_trivia_end, comment.start()));

        if !before_hash_sign.trim().is_empty() {
            return None;
        }

        self.last_trivia_end = Some(comment.end());

        let line = self.locator.slice(line_range);

        // A Cython directive comment is an ordinary comment as far as the file's encoding goes,
        // even when it happens to contain `c_string_encoding=utf-8`.
        if self.is_cython && is_cython_directive_comment(line) {
            return Some(CodingComment::NoEncoding);
        }

        let result = match declared_encoding(line) {
            Some("utf8" | "utf-8") => CodingComment::UTF8(CodingCommentRange {
                comment: comment.range(),
                line: line_range,
            }),
            Some(_) => CodingComment::OtherEncoding,
            None => CodingComment::NoEncoding,
        };

        Some(result)
    }
}

impl FusedIterator for CodingCommentIterator<'_> {}

#[cfg(test)]
mod tests {
    use super::declared_encoding;

    #[test]
    fn first_valid_encoding_declaration() {
        assert_eq!(
            declared_encoding("# coding:é encoding=\tutf-8"),
            Some("utf-8")
        );
        assert_eq!(
            declared_encoding("# coding:latin.1 coding:utf8"),
            Some("latin.1")
        );
        assert_eq!(declared_encoding("# coding:\x0cutf8"), None);
    }
}
