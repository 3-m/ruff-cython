//! Parsing of string literals, bytes literals, and implicit string concatenation.

use bstr::ByteSlice;
use std::fmt;

use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{self as ast, AnyStringFlags, AtomicNodeIndex, Expr, StringFlags};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::error::{LexicalError, LexicalErrorType};

/// The code points represented by one parsed string literal.
///
/// A parsed `StringLiteral` and `parsed_source` must come from the same source
/// text. The AST stores ordinary strings directly, but replaces surrogate
/// escapes with U+FFFD. This function consults the source only when that
/// replacement makes the AST value ambiguous.
#[derive(Debug, PartialEq, Eq)]
pub enum LiteralCodePoints<'a> {
    /// An exact string that can be represented as UTF-8.
    Exact(&'a str),
    /// Exact code points for a string containing one or more surrogate escapes.
    WithSurrogates(Box<[u32]>),
}

/// Returns the exact code points for a parsed string literal, if they can be recovered.
///
/// `part` must originate from parsing `parsed_source`. Invalid or unclosed
/// literals, and source text that does not match the literal's recorded range
/// and flags, return `None`.
///
/// The AST does not retain a source fingerprint. The caller must therefore pair
/// the node with the exact source text used to parse it; structurally similar
/// source that decodes to the same lossy AST value cannot always be distinguished.
/// Ordinary values use the AST fast path after literal-shape validation; a value
/// containing U+FFFD is decoded again and must round-trip to the AST value.
pub fn string_literal_code_points<'a>(
    part: &'a ast::StringLiteral,
    parsed_source: &str,
) -> Option<LiteralCodePoints<'a>> {
    let flags = part.flags;
    if flags.is_invalid() || flags.is_unclosed() {
        return None;
    }

    let token = parsed_source.get(part.range.start().to_usize()..part.range.end().to_usize())?;
    let prefix = flags.prefix();
    let prefix_len = prefix.text_len().to_usize();
    let opener_len = flags.opener_len().to_usize();
    let closer_len = flags.closer_len().to_usize();
    if !source_prefix_matches(token.get(..prefix_len)?, prefix.as_str())
        || token.get(prefix_len..opener_len)? != flags.quote_str()
        || !token.ends_with(flags.quote_str())
    {
        return None;
    }

    let content_end = token.len().checked_sub(closer_len)?;
    let token_content = token.get(opener_len..content_end)?;
    let content_range = part.content_range();
    let content =
        parsed_source.get(content_range.start().to_usize()..content_range.end().to_usize())?;
    if token_content != content {
        return None;
    }

    if prefix.is_raw() {
        return (content == part.value.as_ref()).then_some(LiteralCodePoints::Exact(&part.value));
    }

    if !part.value.contains(std::char::REPLACEMENT_CHARACTER) {
        return Some(LiteralCodePoints::Exact(&part.value));
    }

    let code_points = StringParser::new(
        content,
        flags.as_any_string_flags(),
        content_range.start(),
        part.range,
    )
    .parse_code_points()
    .ok()?;

    let mut lossy_value = String::with_capacity(part.value.len());
    let mut has_surrogate = false;
    for code_point in &code_points {
        match *code_point {
            0xD800..=0xDFFF => {
                has_surrogate = true;
                lossy_value.push(std::char::REPLACEMENT_CHARACTER);
            }
            scalar => lossy_value.push(char::from_u32(scalar)?),
        }
    }
    if lossy_value != part.value.as_ref() {
        return None;
    }

    if has_surrogate {
        Some(LiteralCodePoints::WithSurrogates(
            code_points.into_boxed_slice(),
        ))
    } else {
        Some(LiteralCodePoints::Exact(&part.value))
    }
}

fn source_prefix_matches(source: &str, expected: &str) -> bool {
    source.len() == expected.len()
        && source
            .bytes()
            .zip(expected.bytes())
            .all(|(actual, expected)| {
                if expected == b'u' {
                    actual.eq_ignore_ascii_case(&expected)
                } else {
                    actual == expected
                }
            })
}

#[derive(Debug)]
pub(crate) enum StringType {
    Str(ast::StringLiteral),
    Bytes(ast::BytesLiteral),
    FString(ast::FString),
    TString(ast::TString),
}

impl Ranged for StringType {
    fn range(&self) -> TextRange {
        match self {
            Self::Str(node) => node.range(),
            Self::Bytes(node) => node.range(),
            Self::FString(node) => node.range(),
            Self::TString(node) => node.range(),
        }
    }
}

impl From<StringType> for Expr {
    fn from(string: StringType) -> Self {
        match string {
            StringType::Str(node) => Expr::from(node),
            StringType::Bytes(node) => Expr::from(node),
            StringType::FString(node) => Expr::from(node),
            StringType::TString(node) => Expr::from(node),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InterpolatedStringKind {
    FString,
    TString,
}

impl InterpolatedStringKind {
    #[inline]
    pub(crate) const fn start_token(self) -> TokenKind {
        match self {
            InterpolatedStringKind::FString => TokenKind::FStringStart,
            InterpolatedStringKind::TString => TokenKind::TStringStart,
        }
    }

    #[inline]
    pub(crate) const fn middle_token(self) -> TokenKind {
        match self {
            InterpolatedStringKind::FString => TokenKind::FStringMiddle,
            InterpolatedStringKind::TString => TokenKind::TStringMiddle,
        }
    }

    #[inline]
    pub(crate) const fn end_token(self) -> TokenKind {
        match self {
            InterpolatedStringKind::FString => TokenKind::FStringEnd,
            InterpolatedStringKind::TString => TokenKind::TStringEnd,
        }
    }
}

impl fmt::Display for InterpolatedStringKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InterpolatedStringKind::FString => f.write_str("f-string"),
            InterpolatedStringKind::TString => f.write_str("t-string"),
        }
    }
}

enum EscapedChar {
    Literal(char),
    Surrogate(u32),
    Escape(char),
}

/// Returns source ranges of recognized backslash escapes in a string or bytes
/// literal, or a literal part of an f-string or t-string.
/// Skips malformed escapes.
pub fn escape_sequence_ranges(
    source: &str,
    range: TextRange,
    flags: AnyStringFlags,
) -> impl Iterator<Item = TextRange> + '_ {
    let text = &source[range];
    let mut backslashes = text
        .bytes()
        .enumerate()
        .filter_map(|(index, byte)| (byte == b'\\').then_some(index))
        .peekable();

    std::iter::from_fn(move || {
        if flags.is_raw_string() {
            return None;
        }

        while let Some(index) = backslashes.next() {
            // Only \\ can contain a second backslash. Bound the parser at the
            // next candidate so even an unfinished \N{... stops there.
            backslashes.next_if_eq(&(index + 1));
            let end = backslashes.peek().copied().unwrap_or(text.len());

            let mut parser = StringParser::new(&text[..end], flags, range.start(), range);
            parser.skip_bytes(index + 1);

            // A line continuation consumes the escape without producing a character.
            if let Ok(Some(EscapedChar::Literal(_) | EscapedChar::Surrogate(_)) | None) =
                parser.parse_escaped_char()
            {
                return Some(TextRange::new(
                    parser.compute_position(index),
                    parser.position(),
                ));
            }
        }

        None
    })
}

impl EscapedChar {
    fn from_code_point(code_point: u32) -> Self {
        char::from_u32(code_point).map_or(Self::Surrogate(code_point), Self::Literal)
    }
}

trait StringLiteralSink {
    type Output;

    fn push_str(&mut self, value: &str);

    fn push_char(&mut self, value: char);

    fn push_surrogate(&mut self, value: u32);

    fn finish(self) -> Self::Output;
}

struct Utf8StringSink(String);

impl StringLiteralSink for Utf8StringSink {
    type Output = String;

    fn push_str(&mut self, value: &str) {
        self.0.push_str(value);
    }

    fn push_char(&mut self, value: char) {
        self.0.push(value);
    }

    fn push_surrogate(&mut self, _value: u32) {
        self.0.push(std::char::REPLACEMENT_CHARACTER);
    }

    fn finish(self) -> Self::Output {
        self.0
    }
}

#[derive(Default)]
struct CodePointSink(Vec<u32>);

impl StringLiteralSink for CodePointSink {
    type Output = Vec<u32>;

    fn push_str(&mut self, value: &str) {
        self.0.extend(value.chars().map(u32::from));
    }

    fn push_char(&mut self, value: char) {
        self.0.push(u32::from(value));
    }

    fn push_surrogate(&mut self, value: u32) {
        self.0.push(value);
    }

    fn finish(self) -> Self::Output {
        self.0
    }
}

struct StringParser<'src> {
    /// The raw content of the string e.g., the `foo` part in `"foo"`.
    source: &'src str,
    /// Current position of the parser in the source.
    cursor: usize,
    /// Flags that can be used to query information about the string.
    flags: AnyStringFlags,
    /// The location of the first character in the source from the start of the file.
    offset: TextSize,
    /// The range of the string literal.
    range: TextRange,
}

impl<'src> StringParser<'src> {
    fn new(source: &'src str, flags: AnyStringFlags, offset: TextSize, range: TextRange) -> Self {
        Self {
            source,
            cursor: 0,
            flags,
            offset,
            range,
        }
    }

    #[inline]
    fn skip_bytes(&mut self, bytes: usize) -> &str {
        let skipped_str = &self.source[self.cursor..self.cursor + bytes];
        self.cursor += bytes;
        skipped_str
    }

    /// Returns the current position of the parser considering the offset.
    #[inline]
    fn position(&self) -> TextSize {
        self.compute_position(self.cursor)
    }

    /// Computes the position of the cursor considering the offset.
    #[inline]
    fn compute_position(&self, cursor: usize) -> TextSize {
        self.offset + TextSize::try_from(cursor).unwrap()
    }

    /// Returns the next byte in the string, if there is one.
    ///
    /// # Panics
    ///
    /// When the next byte is a part of a multi-byte character.
    #[inline]
    fn next_byte(&mut self) -> Option<u8> {
        self.source.as_bytes()[self.cursor..].first().map(|&byte| {
            self.cursor += 1;
            byte
        })
    }

    #[inline]
    fn next_char(&mut self) -> Option<char> {
        self.source[self.cursor..].chars().next().inspect(|c| {
            self.cursor += c.len_utf8();
        })
    }

    #[inline]
    fn peek_byte(&self) -> Option<u8> {
        self.source.as_bytes()[self.cursor..].first().copied()
    }

    fn parse_unicode_literal<const N: usize>(&mut self) -> Result<u32, LexicalError> {
        let mut value = 0;
        for _ in 0..N {
            let Some(digit) = self
                .peek_byte()
                .and_then(|byte| char::from(byte).to_digit(16))
            else {
                let start = self.position();
                self.next_char();
                return Err(LexicalError::new(
                    LexicalErrorType::UnicodeError,
                    TextRange::new(start, self.position()),
                ));
            };
            self.cursor += 1;
            value = (value << 4) | digit;
        }
        // Surrogates are kept as code points; the caller decides how to represent them.
        if value <= 0x10_FFFF {
            Ok(value)
        } else {
            Err(LexicalError::new(
                LexicalErrorType::UnicodeError,
                TextRange::empty(self.position()),
            ))
        }
    }

    fn parse_octet(&mut self, o: u8) -> char {
        let mut radix_bytes = [o, 0, 0];
        let mut len = 1;

        while len < 3 {
            let Some(b'0'..=b'7') = self.peek_byte() else {
                break;
            };

            radix_bytes[len] = self.next_byte().unwrap();
            len += 1;
        }

        // OK because radix_bytes is always going to be in the ASCII range.
        let radix_str = std::str::from_utf8(&radix_bytes[..len]).expect("ASCII bytes");
        let value = u32::from_str_radix(radix_str, 8).unwrap();
        char::from_u32(value).unwrap()
    }

    fn parse_unicode_name(&mut self) -> Result<char, LexicalError> {
        let start_pos = self.position();
        let Some('{') = self.next_char() else {
            return Err(LexicalError::new(
                LexicalErrorType::MissingUnicodeLbrace,
                TextRange::empty(start_pos),
            ));
        };

        let start_pos = self.position();
        let Some(close_idx) = self.source[self.cursor..].find('}') else {
            return Err(LexicalError::new(
                LexicalErrorType::MissingUnicodeRbrace,
                TextRange::empty(self.compute_position(self.source.len())),
            ));
        };

        let name_and_ending = self.skip_bytes(close_idx + 1);
        let name = &name_and_ending[..name_and_ending.len() - 1];

        unicode_names2::character(name).ok_or_else(|| {
            LexicalError::new(
                LexicalErrorType::UnicodeError,
                // The cursor is right after the `}` character, so we subtract 1 to get the correct
                // range of the unicode name.
                TextRange::new(
                    start_pos,
                    self.compute_position(self.cursor - '}'.len_utf8()),
                ),
            )
        })
    }

    /// Parse an escaped character, returning the new character.
    fn parse_escaped_char(&mut self) -> Result<Option<EscapedChar>, LexicalError> {
        let Some(first_char) = self.next_char() else {
            // TODO: check when this error case happens
            return Err(LexicalError::new(
                LexicalErrorType::StringError,
                TextRange::empty(self.position()),
            ));
        };

        let new_char = match first_char {
            '\\' => '\\',
            '\'' => '\'',
            '\"' => '"',
            'a' => '\x07',
            'b' => '\x08',
            'f' => '\x0c',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'v' => '\x0b',
            o @ '0'..='7' => self.parse_octet(o as u8),
            'x' => {
                return self
                    .parse_unicode_literal::<2>()
                    .map(|code_point| Some(EscapedChar::from_code_point(code_point)));
            }
            'u' if !self.flags.is_byte_string() => {
                return self
                    .parse_unicode_literal::<4>()
                    .map(|code_point| Some(EscapedChar::from_code_point(code_point)));
            }
            'U' if !self.flags.is_byte_string() => {
                return self
                    .parse_unicode_literal::<8>()
                    .map(|code_point| Some(EscapedChar::from_code_point(code_point)));
            }
            'N' if !self.flags.is_byte_string() => self.parse_unicode_name()?,
            // Special cases where the escape sequence is not a single character
            '\n' => return Ok(None),
            '\r' => {
                if self.peek_byte() == Some(b'\n') {
                    self.next_byte();
                }

                return Ok(None);
            }
            _ => return Ok(Some(EscapedChar::Escape(first_char))),
        };

        Ok(Some(EscapedChar::Literal(new_char)))
    }

    fn parse_string_into<S: StringLiteralSink>(
        mut self,
        mut sink: S,
    ) -> Result<S::Output, LexicalError> {
        let Some(mut escape) = memchr::memchr(b'\\', self.source.as_bytes()) else {
            sink.push_str(self.source);
            return Ok(sink.finish());
        };

        loop {
            let before_with_slash = self.skip_bytes(escape + 1);
            let before = &before_with_slash[..before_with_slash.len() - 1];
            sink.push_str(before);

            match self.parse_escaped_char()? {
                None => {}
                Some(EscapedChar::Literal(c)) => sink.push_char(c),
                Some(EscapedChar::Surrogate(code_point)) => sink.push_surrogate(code_point),
                Some(EscapedChar::Escape(c)) => {
                    sink.push_char('\\');
                    sink.push_char(c);
                }
            }

            let Some(next_escape) = self.source[self.cursor..].find('\\') else {
                sink.push_str(&self.source[self.cursor..]);
                break;
            };
            escape = next_escape;
        }

        Ok(sink.finish())
    }

    fn parse_code_points(self) -> Result<Vec<u32>, LexicalError> {
        self.parse_string_into(CodePointSink::default())
    }

    fn parse_interpolated_string_middle(
        mut self,
    ) -> Result<ast::InterpolatedStringLiteralElement, LexicalError> {
        // Fast-path: if the f-string or t-string doesn't contain any escape sequences, return the literal.
        let Some(mut index) = memchr::memchr3(b'{', b'}', b'\\', self.source.as_bytes()) else {
            return Ok(ast::InterpolatedStringLiteralElement {
                value: self.source.into(),
                range: self.range,
                node_index: AtomicNodeIndex::NONE,
            });
        };

        let mut value = String::with_capacity(self.source.len());
        loop {
            // Add the characters before the escape sequence (or curly brace) to the string.
            let before_with_slash_or_brace = self.skip_bytes(index + 1);
            let before = &before_with_slash_or_brace[..before_with_slash_or_brace.len() - 1];
            value.push_str(before);

            // Add the escaped character to the string.
            match self.source.as_bytes()[self.cursor - 1] {
                // If there are any curly braces inside a `F/TStringMiddle` token,
                // then they were escaped (i.e. `{{` or `}}`). This means that
                // the raw source contains a doubled brace, but the literal value only
                // contains one brace.
                brace @ (b'{' | b'}') => {
                    if self.peek_byte() == Some(brace) {
                        self.next_byte();
                    }
                    value.push(char::from(brace));
                }
                // We can encounter a `\` as the last character in a `F/TStringMiddle`
                // token which is valid in this context. For example,
                //
                // ```python
                // f"\{foo} \{bar:\}"
                // # ^     ^^     ^
                // ```
                //
                // Here, the `F/TStringMiddle` token content will be "\" and " \"
                // which is invalid if we look at the content in isolation:
                //
                // ```python
                // "\"
                // ```
                //
                // However, the content is syntactically valid in the context of
                // the f/t-string because it's a substring of the entire f/t-string.
                // This is still an invalid escape sequence, but we don't want to
                // raise a syntax error as is done by the CPython parser. It might
                // be supported in the future, refer to point 3: https://peps.python.org/pep-0701/#rejected-ideas
                b'\\' => {
                    if !self.flags.is_raw_string() && self.peek_byte().is_some() {
                        if let Some(brace @ (b'{' | b'}')) = self.peek_byte()
                            && self.source.as_bytes().get(self.cursor + 1).copied() == Some(brace)
                        {
                            // Leave the doubled brace for the next iteration to collapse.
                            value.push('\\');
                        } else {
                            match self.parse_escaped_char()? {
                                None => {}
                                Some(EscapedChar::Literal(c)) => value.push(c),
                                Some(EscapedChar::Surrogate(_)) => {
                                    value.push(std::char::REPLACEMENT_CHARACTER);
                                }
                                Some(EscapedChar::Escape(c)) => {
                                    value.push('\\');
                                    value.push(c);
                                }
                            }
                        }
                    } else {
                        value.push('\\');
                    }
                }
                ch => {
                    unreachable!("Expected '{{', '}}', or '\\' but got {:?}", ch);
                }
            }

            let Some(next_index) =
                memchr::memchr3(b'{', b'}', b'\\', &self.source.as_bytes()[self.cursor..])
            else {
                // Add the rest of the string to the value.
                let rest = &self.source[self.cursor..];
                value.push_str(rest);
                break;
            };

            index = next_index;
        }

        Ok(ast::InterpolatedStringLiteralElement {
            value: value.into_boxed_str(),
            range: self.range,
            node_index: AtomicNodeIndex::NONE,
        })
    }

    fn parse_bytes(mut self) -> Result<StringType, LexicalError> {
        if let Some(index) = self.source.as_bytes().find_non_ascii_byte() {
            let ch = self.source.chars().nth(index).unwrap();
            return Err(LexicalError::new(
                LexicalErrorType::InvalidByteLiteral,
                TextRange::at(
                    self.compute_position(index),
                    TextSize::try_from(ch.len_utf8()).unwrap(),
                ),
            ));
        }

        let bytes = self.source.as_bytes();
        let mut next_escape = if self.flags.is_raw_string() {
            None
        } else {
            memchr::memchr(b'\\', bytes)
        };
        if next_escape.is_none() {
            return Ok(StringType::Bytes(ast::BytesLiteral {
                value: bytes.into(),
                range: self.range,
                flags: self.flags.into(),
                node_index: AtomicNodeIndex::NONE,
            }));
        }

        let mut value = Vec::with_capacity(bytes.len());
        while let Some(offset) = next_escape {
            let escape = self.cursor + offset;
            value.extend_from_slice(&bytes[self.cursor..escape]);
            self.cursor = escape;

            // Binary data often contains long runs of adjacent escapes. Only
            // search for the next backslash when there's literal text to copy.
            while self.peek_byte() == Some(b'\\') {
                self.cursor += 1;
                match self.parse_escaped_char()? {
                    None => {}
                    Some(EscapedChar::Literal(c)) => value.push(c as u8),
                    Some(EscapedChar::Surrogate(_)) => {
                        return Err(LexicalError::new(
                            LexicalErrorType::UnicodeError,
                            TextRange::empty(self.position()),
                        ));
                    }
                    Some(EscapedChar::Escape(c)) => {
                        value.push(b'\\');
                        value.push(c as u8);
                    }
                }
            }
            next_escape = memchr::memchr(b'\\', &bytes[self.cursor..]);
        }
        value.extend_from_slice(&bytes[self.cursor..]);

        Ok(StringType::Bytes(ast::BytesLiteral {
            value: value.into_boxed_slice(),
            range: self.range,
            flags: self.flags.into(),
            node_index: AtomicNodeIndex::NONE,
        }))
    }

    fn parse_string(self) -> Result<StringType, LexicalError> {
        if self.flags.is_raw_string() {
            // For raw strings, no escaping is necessary.
            return Ok(StringType::Str(ast::StringLiteral {
                value: self.source.into(),
                range: self.range,
                flags: self.flags.into(),
                node_index: AtomicNodeIndex::NONE,
            }));
        }

        if !self.source.as_bytes().contains(&b'\\') {
            // If the string doesn't contain any escape sequences, return the owned string.
            return Ok(StringType::Str(ast::StringLiteral {
                value: self.source.into(),
                range: self.range,
                flags: self.flags.into(),
                node_index: AtomicNodeIndex::NONE,
            }));
        }

        let range = self.range;
        let flags = self.flags.into();
        let capacity = self.source.len();
        let value = self.parse_string_into(Utf8StringSink(String::with_capacity(capacity)))?;
        Ok(StringType::Str(ast::StringLiteral {
            value: value.into_boxed_str(),
            range,
            flags,
            node_index: AtomicNodeIndex::NONE,
        }))
    }

    fn parse(self) -> Result<StringType, LexicalError> {
        if self.flags.is_byte_string() {
            self.parse_bytes()
        } else {
            self.parse_string()
        }
    }
}

pub(crate) fn parse_string_literal(
    source: &str,
    flags: AnyStringFlags,
    range: TextRange,
) -> Result<StringType, LexicalError> {
    StringParser::new(source, flags, range.start() + flags.opener_len(), range).parse()
}

pub(crate) fn parse_interpolated_string_literal_element(
    source: &str,
    flags: AnyStringFlags,
    range: TextRange,
) -> Result<ast::InterpolatedStringLiteralElement, LexicalError> {
    StringParser::new(source, flags, range.start(), range).parse_interpolated_string_middle()
}

#[cfg(test)]
mod tests {
    use ruff_python_ast::{self as ast, AtomicNodeIndex, StringLiteralFlags, Suite};
    use ruff_text_size::{TextRange, TextSize};

    use crate::error::LexicalErrorType;
    use crate::{InterpolatedStringErrorType, ParseError, ParseErrorType, Parsed, parse_module};

    use super::{LiteralCodePoints, string_literal_code_points};

    const WINDOWS_EOL: &str = "\r\n";
    const MAC_EOL: &str = "\r";
    const UNIX_EOL: &str = "\n";

    fn parse_suite(source: &str) -> Result<Suite, ParseError> {
        parse_module(source).map(Parsed::into_suite)
    }

    fn parse_string_parts(source: &str) -> Vec<ast::StringLiteral> {
        let suite = parse_suite(source).unwrap();
        let [ast::Stmt::Expr(ast::StmtExpr { value, .. })] = suite.as_slice() else {
            panic!("expected a single string expression");
        };
        let ast::Expr::StringLiteral(expression) = value.as_ref() else {
            panic!("expected a string literal expression");
        };
        expression.value.iter().cloned().collect()
    }

    #[test]
    fn string_literal_code_points_preserves_surrogate_escapes() {
        for (source, expected) in [
            (r#""\uD800""#, vec![0xD800]),
            (r#""\U0000DFFF""#, vec![0xDFFF]),
        ] {
            let part = &parse_string_parts(source)[0];
            assert_eq!(part.value.as_ref(), "\u{FFFD}");
            assert_eq!(
                string_literal_code_points(part, source),
                Some(LiteralCodePoints::WithSurrogates(
                    expected.into_boxed_slice()
                ))
            );
        }
    }

    #[test]
    fn string_literal_code_points_distinguishes_surrogate_pairs_from_scalars() {
        let pair_source = r#""\uD83D\ude00""#;
        let pair = &parse_string_parts(pair_source)[0];
        assert_eq!(
            string_literal_code_points(pair, pair_source),
            Some(LiteralCodePoints::WithSurrogates(
                vec![0xD83D, 0xDE00].into_boxed_slice()
            ))
        );

        let scalar_source = r#""\U0001F600""#;
        let scalar = &parse_string_parts(scalar_source)[0];
        assert!(matches!(
            string_literal_code_points(scalar, scalar_source),
            Some(LiteralCodePoints::Exact("😀"))
        ));

        let mixed_source = r#""\ud800\ufffd""#;
        let mixed = &parse_string_parts(mixed_source)[0];
        assert_eq!(
            string_literal_code_points(mixed, mixed_source),
            Some(LiteralCodePoints::WithSurrogates(
                vec![0xD800, 0xFFFD].into_boxed_slice()
            ))
        );
    }

    #[test]
    fn string_literal_code_points_keeps_replacement_characters_and_raw_text_exact() {
        let replacement_source = "\"\u{FFFD}\"";
        let replacement = &parse_string_parts(replacement_source)[0];
        assert!(matches!(
            string_literal_code_points(replacement, replacement_source),
            Some(LiteralCodePoints::Exact("\u{FFFD}"))
        ));

        let escaped_replacement_source = r#""\ufffd""#;
        let escaped_replacement = &parse_string_parts(escaped_replacement_source)[0];
        assert!(matches!(
            string_literal_code_points(escaped_replacement, escaped_replacement_source),
            Some(LiteralCodePoints::Exact("\u{FFFD}"))
        ));

        for source in [r#"r"\ud800""#, r#"r"�""#] {
            let raw = &parse_string_parts(source)[0];
            assert!(matches!(
                string_literal_code_points(raw, source),
                Some(LiteralCodePoints::Exact(value)) if value == raw.value.as_ref()
            ));
        }
    }

    #[test]
    fn string_literal_code_points_supports_triple_quoted_and_implicitly_concatenated_parts() {
        let triple_source = r#"'''\uD800'''"#;
        let triple = &parse_string_parts(triple_source)[0];
        assert_eq!(
            string_literal_code_points(triple, triple_source),
            Some(LiteralCodePoints::WithSurrogates(
                vec![0xD800].into_boxed_slice()
            ))
        );

        let concatenated_source = r#""\ud800" "suffix""#;
        let parts = parse_string_parts(concatenated_source);
        assert_eq!(parts.len(), 2);
        assert_eq!(
            string_literal_code_points(&parts[0], concatenated_source),
            Some(LiteralCodePoints::WithSurrogates(
                vec![0xD800].into_boxed_slice()
            ))
        );
        assert!(matches!(
            string_literal_code_points(&parts[1], concatenated_source),
            Some(LiteralCodePoints::Exact("suffix"))
        ));
    }

    #[test]
    fn string_literal_code_points_rejects_mismatched_or_invalid_source() {
        let source = r#""\ud800""#;
        let part = &parse_string_parts(source)[0];
        assert_eq!(string_literal_code_points(part, r#""\u0061""#), None);
        assert_eq!(string_literal_code_points(part, r#"r"\ud800""#), None);
        assert_eq!(string_literal_code_points(part, r#"'\ud800'"#), None);
        assert_eq!(string_literal_code_points(part, ""), None);

        let invalid = ast::StringLiteral::invalid(TextRange::new(
            TextSize::new(0),
            TextSize::try_from(source.len()).unwrap(),
        ));
        assert_eq!(string_literal_code_points(&invalid, source), None);

        let unclosed_source = r#""\ud800"#;
        let unclosed = ast::StringLiteral {
            range: TextRange::new(
                TextSize::new(0),
                TextSize::try_from(unclosed_source.len()).unwrap(),
            ),
            node_index: AtomicNodeIndex::NONE,
            value: "\u{FFFD}".into(),
            flags: StringLiteralFlags::empty().with_unclosed(true),
        };
        assert_eq!(string_literal_code_points(&unclosed, unclosed_source), None);
    }

    fn nested_format_spec(prefix: char, depth: usize) -> String {
        let mut replacement_field = String::from("{spec}");
        for _ in 0..depth {
            replacement_field = format!("{{foo:{replacement_field}}}");
        }
        format!(r#"{prefix}"{replacement_field}""#)
    }

    fn string_parser_escaped_eol(eol: &str) -> Suite {
        let source = format!(r"'text \{eol}more text'");
        parse_suite(&source).unwrap()
    }

    #[test]
    fn test_string_parser_escaped_unix_eol() {
        let suite = string_parser_escaped_eol(UNIX_EOL);
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_string_parser_escaped_mac_eol() {
        let suite = string_parser_escaped_eol(MAC_EOL);
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_string_parser_escaped_windows_eol() {
        let suite = string_parser_escaped_eol(WINDOWS_EOL);
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring() {
        let source = r#"f"{a}{ b }{{foo}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring_nested_spec() {
        let source = r#"f"{foo:{spec}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn parse_fstring_nested_spec_grows_stack() {
        assert!(parse_suite(&nested_format_spec('f', 200)).is_ok());
    }

    #[test]
    fn test_parse_fstring_not_nested_spec() {
        let source = r#"f"{foo:spec}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_empty_fstring() {
        let source = r#"f"""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_parse_self_documenting_base() {
        let source = r#"f"{user=}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_parse_self_documenting_base_more() {
        let source = r#"f"mix {user=} with text and {second=}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_parse_self_documenting_format() {
        let source = r#"f"{user=:>10}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    fn parse_fstring_error(source: &str) -> InterpolatedStringErrorType {
        parse_suite(source)
            .map_err(|e| match e.error {
                ParseErrorType::Lexical(LexicalErrorType::FStringError(e)) => e,
                ParseErrorType::FStringError(e) => e,
                e => unreachable!("Expected FStringError: {:?}", e),
            })
            .expect_err("Expected error")
    }

    #[test]
    fn test_parse_invalid_fstring() {
        use InterpolatedStringErrorType::{InvalidConversionFlag, LambdaWithoutParentheses};

        assert_eq!(parse_fstring_error(r#"f"{5!x}""#), InvalidConversionFlag);
        assert_eq!(
            parse_fstring_error("f'{lambda x:{x}}'"),
            LambdaWithoutParentheses
        );
        // NOTE: The parser produces the `LambdaWithoutParentheses` for this case, but
        // since the parser only return the first error to maintain compatibility with
        // the rest of the codebase, this test case fails. The `LambdaWithoutParentheses`
        // error appears after the unexpected `FStringMiddle` token, which is between the
        // `:` and the `{`.
        // assert_eq!(parse_fstring_error("f'{lambda x: {x}}'"), LambdaWithoutParentheses);
        assert!(parse_suite(r#"f"{class}""#).is_err());
    }

    #[test]
    fn test_parse_fstring_not_equals() {
        let source = r#"f"{1 != 2}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring_equals() {
        let source = r#"f"{42 == 42}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring_self_doc_prec_space() {
        let source = r#"f"{x   =}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring_self_doc_trailing_space() {
        let source = r#"f"{x=   }""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring_yield_expr() {
        let source = r#"f"{yield}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring() {
        let source = r#"t"{a}{ b }{{foo}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring_nested_spec() {
        let source = r#"t"{foo:{spec}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn parse_tstring_nested_spec_grows_stack() {
        assert!(parse_suite(&nested_format_spec('t', 200)).is_ok());
    }

    #[test]
    fn test_parse_tstring_not_nested_spec() {
        let source = r#"t"{foo:spec}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_empty_tstring() {
        let source = r#"t"""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_parse_self_documenting_base() {
        let source = r#"t"{user=}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_parse_self_documenting_base_more() {
        let source = r#"t"mix {user=} with text and {second=}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_parse_self_documenting_format() {
        let source = r#"t"{user=:>10}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    fn parse_tstring_error(source: &str) -> InterpolatedStringErrorType {
        parse_suite(source)
            .map_err(|e| match e.error {
                ParseErrorType::Lexical(LexicalErrorType::TStringError(e)) => e,
                ParseErrorType::TStringError(e) => e,
                e => unreachable!("Expected TStringError: {:?}", e),
            })
            .expect_err("Expected error")
    }

    #[test]
    fn test_parse_invalid_tstring() {
        use InterpolatedStringErrorType::{InvalidConversionFlag, LambdaWithoutParentheses};

        assert_eq!(parse_tstring_error(r#"t"{5!x}""#), InvalidConversionFlag);
        assert_eq!(
            parse_tstring_error("t'{lambda x:{x}}'"),
            LambdaWithoutParentheses
        );
        // NOTE: The parser produces the `LambdaWithoutParentheses` for this case, but
        // since the parser only return the first error to maintain compatibility with
        // the rest of the codebase, this test case fails. The `LambdaWithoutParentheses`
        // error appears after the unexpected `tStringMiddle` token, which is between the
        // `:` and the `{`.
        // assert_eq!(parse_tstring_error("f'{lambda x: {x}}'"), LambdaWithoutParentheses);
        assert!(parse_suite(r#"t"{class}""#).is_err());
    }

    #[test]
    fn test_parse_tstring_not_equals() {
        let source = r#"t"{1 != 2}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring_equals() {
        let source = r#"t"{42 == 42}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring_self_doc_prec_space() {
        let source = r#"t"{x   =}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring_self_doc_trailing_space() {
        let source = r#"t"{x=   }""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring_yield_expr() {
        let source = r#"t"{yield}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_string_concat() {
        let source = "'Hello ' 'world'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_u_string_concat_1() {
        let source = "'Hello ' u'world'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_u_string_concat_2() {
        let source = "u'Hello ' 'world'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_f_string_concat_1() {
        let source = "'Hello ' f'world'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_f_string_concat_2() {
        let source = "'Hello ' f'world'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_f_string_concat_3() {
        let source = "'Hello ' f'world{\"!\"}'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_f_string_concat_4() {
        let source = "'Hello ' f'world{\"!\"}' 'again!'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_u_f_string_concat_1() {
        let source = "u'Hello ' f'world'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_u_f_string_concat_2() {
        let source = "u'Hello ' f'world' '!'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_t_string_concat_1_error() {
        let source = "'Hello ' t'world'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_t_string_concat_2_error() {
        let source = "'Hello ' t'world'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_t_string_concat_3_error() {
        let source = "'Hello ' t'world{\"!\"}'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_t_string_concat_4_error() {
        let source = "'Hello ' t'world{\"!\"}' 'again!'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_u_t_string_concat_1_error() {
        let source = "u'Hello ' t'world'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_u_t_string_concat_2_error() {
        let source = "u'Hello ' t'world' '!'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_f_t_string_concat_1_error() {
        let source = "f'Hello ' t'world'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_f_t_string_concat_2_error() {
        let source = "f'Hello ' t'world' '!'";
        let suite = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_string_triple_quotes_with_kind() {
        let source = "u'''Hello, world!'''";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_single_quoted_byte() {
        // single quote
        let source = r##"b'\x00\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f !"#$%&\'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\x7f\x80\x81\x82\x83\x84\x85\x86\x87\x88\x89\x8a\x8b\x8c\x8d\x8e\x8f\x90\x91\x92\x93\x94\x95\x96\x97\x98\x99\x9a\x9b\x9c\x9d\x9e\x9f\xa0\xa1\xa2\xa3\xa4\xa5\xa6\xa7\xa8\xa9\xaa\xab\xac\xad\xae\xaf\xb0\xb1\xb2\xb3\xb4\xb5\xb6\xb7\xb8\xb9\xba\xbb\xbc\xbd\xbe\xbf\xc0\xc1\xc2\xc3\xc4\xc5\xc6\xc7\xc8\xc9\xca\xcb\xcc\xcd\xce\xcf\xd0\xd1\xd2\xd3\xd4\xd5\xd6\xd7\xd8\xd9\xda\xdb\xdc\xdd\xde\xdf\xe0\xe1\xe2\xe3\xe4\xe5\xe6\xe7\xe8\xe9\xea\xeb\xec\xed\xee\xef\xf0\xf1\xf2\xf3\xf4\xf5\xf6\xf7\xf8\xf9\xfa\xfb\xfc\xfd\xfe\xff'"##;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_double_quoted_byte() {
        // double quote
        let source = r##"b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\x7f\x80\x81\x82\x83\x84\x85\x86\x87\x88\x89\x8a\x8b\x8c\x8d\x8e\x8f\x90\x91\x92\x93\x94\x95\x96\x97\x98\x99\x9a\x9b\x9c\x9d\x9e\x9f\xa0\xa1\xa2\xa3\xa4\xa5\xa6\xa7\xa8\xa9\xaa\xab\xac\xad\xae\xaf\xb0\xb1\xb2\xb3\xb4\xb5\xb6\xb7\xb8\xb9\xba\xbb\xbc\xbd\xbe\xbf\xc0\xc1\xc2\xc3\xc4\xc5\xc6\xc7\xc8\xc9\xca\xcb\xcc\xcd\xce\xcf\xd0\xd1\xd2\xd3\xd4\xd5\xd6\xd7\xd8\xd9\xda\xdb\xdc\xdd\xde\xdf\xe0\xe1\xe2\xe3\xe4\xe5\xe6\xe7\xe8\xe9\xea\xeb\xec\xed\xee\xef\xf0\xf1\xf2\xf3\xf4\xf5\xf6\xf7\xf8\xf9\xfa\xfb\xfc\xfd\xfe\xff""##;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_escape_char_in_byte_literal() {
        // backslash does not escape
        let source = r#"b"omkmok\Xaa""#; // spell-checker:ignore omkmok
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_raw_byte_literal_1() {
        let source = r"rb'\x1z'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_raw_byte_literal_2() {
        let source = r"rb'\\'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_escape_octet() {
        let source = r"b'\43a\4\1234'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_escaped_newline() {
        let source = r#"f"\n{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_constant_range() {
        let source = r#"f"aaa{bbb}ccc{ddd}eee""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_unescaped_newline() {
        let source = r#"f"""
{x}""""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_escaped_character() {
        let source = r#"f"\\{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_raw_fstring() {
        let source = r#"rf"{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_triple_quoted_raw_fstring() {
        let source = r#"rf"""{x}""""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_fstring_line_continuation() {
        let source = r#"rf"\
{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring_nested_string_spec() {
        let source = r#"f"{foo:{''}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_fstring_nested_concatenation_string_spec() {
        let source = r#"f"{foo:{'' ''}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_escaped_newline() {
        let source = r#"t"\n{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_constant_range() {
        let source = r#"t"aaa{bbb}ccc{ddd}eee""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_unescaped_newline() {
        let source = r#"t"""
{x}""""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_escaped_character() {
        let source = r#"t"\\{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_raw_tstring() {
        let source = r#"rt"{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_triple_quoted_raw_tstring() {
        let source = r#"rt"""{x}""""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_tstring_line_continuation() {
        let source = r#"rt"\
{x}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring_nested_string_spec() {
        let source = r#"t"{foo:{''}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_parse_tstring_nested_concatenation_string_spec() {
        let source = r#"t"{foo:{'' ''}}""#;
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    /// <https://github.com/astral-sh/ruff/issues/8355>
    #[test]
    fn test_dont_panic_on_8_in_octal_escape() {
        let source = r"bold = '\038[1m'";
        let suite = parse_suite(source).unwrap();
        insta::assert_debug_snapshot!(suite);
    }

    #[test]
    fn test_invalid_unicode_literal() {
        let source = r"'\x1ó34'";
        let error = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(error);
    }

    #[test]
    fn test_missing_unicode_lbrace_error() {
        let source = r"'\N '";
        let error = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(error);
    }

    #[test]
    fn test_missing_unicode_rbrace_error() {
        let source = r"'\N{SPACE'";
        let error = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(error);
    }

    #[test]
    fn test_invalid_unicode_name_error() {
        let source = r"'\N{INVALID}'";
        let error = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(error);
    }

    #[test]
    fn test_invalid_byte_literal_error() {
        let source = r"b'123a𝐁c'";
        let error = parse_suite(source).unwrap_err();
        insta::assert_debug_snapshot!(error);
    }

    macro_rules! test_aliases_parse {
        ($($name:ident: $alias:expr,)*) => {
        $(
            #[test]
            fn $name() {
                let source = format!(r#""\N{{{0}}}""#, $alias);
                let suite = parse_suite(&source).unwrap();
                insta::assert_debug_snapshot!(suite);
            }
        )*
        }
    }

    test_aliases_parse! {
        test_backspace_alias: "BACKSPACE",
        test_bell_alias: "BEL",
        test_carriage_return_alias: "CARRIAGE RETURN",
        test_delete_alias: "DELETE",
        test_escape_alias: "ESCAPE",
        test_form_feed_alias: "FORM FEED",
        test_hts_alias: "HTS",
        test_character_tabulation_with_justification_alias: "CHARACTER TABULATION WITH JUSTIFICATION",
    }
}
