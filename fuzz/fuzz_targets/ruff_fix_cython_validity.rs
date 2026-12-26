//! Checks default safe fixes for parse validity and convergence in every Cython source mode.

#![no_main]

use std::borrow::Cow;
use std::io;
use std::path::Path;
use std::sync::OnceLock;

use libfuzzer_sys::{Corpus, fuzz_target};
use ruff_linter::cython_companion::CompanionSource;
use ruff_linter::linter::lint_fix;
use ruff_linter::settings::LinterSettings;
use ruff_linter::settings::flags::Noqa;
use ruff_linter::settings::types::UnsafeFixes;
use ruff_linter::source_kind::SourceKind;
use ruff_python_ast::PySourceType;
use ruff_python_parser::{ParseOptions, parse};

static SETTINGS: OnceLock<LinterSettings> = OnceLock::new();

struct NoCompanions;

impl CompanionSource for NoCompanions {
    fn read(&self, _: &Path) -> io::Result<Cow<'_, str>> {
        Err(io::ErrorKind::NotFound.into())
    }
}

fuzz_target!(|case: &[u8]| -> Corpus {
    let Ok(code) = std::str::from_utf8(case) else {
        return Corpus::Reject;
    };
    let settings = SETTINGS.get_or_init(LinterSettings::default);
    for (source_type, filename) in [
        (PySourceType::Cython, "fuzzed-source.pyx"),
        (PySourceType::CythonDefinition, "fuzzed-source.pxd"),
        (PySourceType::CythonInclude, "fuzzed-source.pxi"),
        (PySourceType::CythonPure, "fuzzed-source.py"),
    ] {
        if parse(code, ParseOptions::from(source_type)).is_err() {
            continue;
        }
        let source = SourceKind::Python {
            code: code.to_string(),
            source_type,
        };
        let fixed = lint_fix(
            Path::new(filename),
            None,
            Noqa::Enabled,
            UnsafeFixes::Disabled,
            settings,
            &source,
            source_type,
            &NoCompanions,
        )
        .expect("fixing valid Cython failed");
        assert!(
            parse(
                fixed.transformed.source_code(),
                ParseOptions::from(source_type)
            )
            .is_ok()
        );
        let repeated = lint_fix(
            Path::new(filename),
            None,
            Noqa::Enabled,
            UnsafeFixes::Disabled,
            settings,
            &fixed.transformed,
            source_type,
            &NoCompanions,
        )
        .expect("fixing fixed Cython failed");
        assert_eq!(
            fixed.transformed.source_code(),
            repeated.transformed.source_code()
        );
    }
    Corpus::Keep
});
