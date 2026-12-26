//! Checks parse validity and formatter convergence in every Cython source mode.

#![no_main]

use libfuzzer_sys::{Corpus, fuzz_target};
use ruff_python_ast::PySourceType;
use ruff_python_formatter::{PyFormatOptions, format_module_source};
use ruff_python_parser::{ParseOptions, parse};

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
        let options = PyFormatOptions::from_source_type(source_type);
        let Ok(formatted) = format_module_source(code, options.clone()) else {
            continue;
        };
        assert!(
            parse(formatted.as_code(), ParseOptions::from(source_type)).is_ok(),
            "formatter output does not parse: {source_type:?}"
        );
        let reformatted = format_module_source(formatted.as_code(), options)
            .expect("valid formatter output must format");
        assert_eq!(
            formatted.as_code(),
            reformatted.as_code(),
            "{source_type:?}"
        );
    }
    Corpus::Keep
});
