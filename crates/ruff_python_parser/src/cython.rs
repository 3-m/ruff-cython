use std::fmt;

/// An error found while scanning a leading Cython compiler directive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CythonLanguageLevelError {
    /// Ruff does not support Python 2 syntax or semantics.
    Python2,
    /// The requested language level is not supported.
    Unsupported(String),
}

impl fmt::Display for CythonLanguageLevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Python2 => f.write_str(
                "Cython `language_level=2` is not supported because Ruff does not support Python 2",
            ),
            Self::Unsupported(value) => write!(
                f,
                "unsupported Cython language level `{value}`; expected `3` or `3str`"
            ),
        }
    }
}

/// Checks the language level a leading `# cython: language_level=...` directive selects.
///
/// Levels `3` and `3str` are accepted; Ruff treats both as Python 3. The scan happens without
/// lexing. It accepts blank lines, a shebang, encoding comments, and other comments before the
/// first statement. Once a statement is encountered, later directives are ignored.
pub fn check_language_level(source: &str) -> Result<(), CythonLanguageLevelError> {
    for line in source.strip_prefix('\u{feff}').unwrap_or(source).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("#!") {
            continue;
        }

        let Some(comment) = trimmed.strip_prefix('#') else {
            break;
        };
        let comment = comment.trim_start();
        if let Some(directives) = comment
            .strip_prefix("cython")
            .and_then(|rest| rest.trim_start().strip_prefix(':'))
        {
            for directive in directives.split(',') {
                let Some((name, value)) = directive.split_once('=') else {
                    continue;
                };
                if name.trim() != "language_level" {
                    continue;
                }

                match value.trim() {
                    "3" | "3str" => {}
                    "2" | "2str" | "2.7" => return Err(CythonLanguageLevelError::Python2),
                    value => {
                        return Err(CythonLanguageLevelError::Unsupported(value.to_string()));
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CythonLanguageLevelError, check_language_level};

    #[test]
    fn accepts_a_file_without_a_directive() {
        assert_eq!(check_language_level("cdef int value\n"), Ok(()));
    }

    #[test]
    fn reads_the_leading_directive_before_code() {
        let source = "#!/usr/bin/env cython\n# cython: language_level=2\ncdef int value\n";
        assert_eq!(
            check_language_level(source),
            Err(CythonLanguageLevelError::Python2)
        );
        assert_eq!(
            check_language_level("\u{feff}# cython: language_level=2\n"),
            Err(CythonLanguageLevelError::Python2)
        );
    }

    #[test]
    fn ignores_directives_after_code() {
        let source = "value = 1\n# cython: language_level=2\n";
        assert_eq!(check_language_level(source), Ok(()));
    }

    #[test]
    fn accepts_python_three_levels() {
        assert_eq!(check_language_level("# cython: language_level=3\n"), Ok(()));
        assert_eq!(
            check_language_level("# cython: language_level=3str\n"),
            Ok(())
        );
    }

    #[test]
    fn rejects_unknown_level() {
        assert_eq!(
            check_language_level("# cython: language_level=3.1\n"),
            Err(CythonLanguageLevelError::Unsupported("3.1".to_string()))
        );
    }

    #[test]
    fn accepts_whitespace_before_colon() {
        assert_eq!(
            check_language_level("# cython : language_level=2\n"),
            Err(CythonLanguageLevelError::Python2)
        );
        assert_eq!(
            check_language_level("# cython : language_level=3\n"),
            Ok(())
        );
    }
}
