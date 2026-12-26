//! Checks token and error ranges in every Cython source mode, including recovery trees.

#![no_main]

use libfuzzer_sys::{Corpus, fuzz_target};
use ruff_python_ast::PySourceType;
use ruff_python_codegen::{Generator, Stylist};
use ruff_python_parser::{ParseOptions, parse_unchecked};
use ruff_text_size::Ranged;

fuzz_target!(|case: &[u8]| -> Corpus {
    let Ok(code) = std::str::from_utf8(case) else {
        return Corpus::Reject;
    };
    for source_type in [
        PySourceType::Cython,
        PySourceType::CythonDefinition,
        PySourceType::CythonInclude,
        PySourceType::CythonPure,
    ] {
        let parsed = parse_unchecked(code, ParseOptions::from(source_type));
        for range in parsed
            .tokens()
            .iter()
            .map(Ranged::range)
            .chain(parsed.errors().iter().map(|error| error.location))
        {
            assert!(code.is_char_boundary(range.start().to_usize()));
            assert!(code.is_char_boundary(range.end().to_usize()));
        }
        if !parsed.has_valid_syntax() {
            continue;
        }
        let Some(module) = parsed.try_into_module() else {
            continue;
        };
        let stylist = Stylist::from_tokens(module.tokens(), code);
        Generator::from(&stylist).unparse_suite(module.suite());
    }
    Corpus::Keep
});
