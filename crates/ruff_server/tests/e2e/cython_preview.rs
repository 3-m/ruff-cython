//! Cython documents are treated as Python unless the tool's preview mode is enabled.

use anyhow::Result;
use lsp_types::{Code, DocumentDiagnosticReport, Position, Range, TextEdit};
use serde_json::json;
use test_case::test_case;

use crate::TestServerBuilder;

const CYTHON_SYNTAX: &str = "cdef int x=1\n";

fn has_syntax_error(report: DocumentDiagnosticReport) -> bool {
    let DocumentDiagnosticReport::RelatedFullDocumentDiagnosticReport(report) = report else {
        panic!("expected a full diagnostic report");
    };
    report
        .full_document_diagnostic_report
        .items
        .iter()
        .any(|diagnostic| {
            matches!(&diagnostic.code, Some(Code::String(code)) if code == "invalid-syntax")
        })
}

fn new_text(edits: Option<Vec<TextEdit>>) -> Option<String> {
    edits?.into_iter().next().map(|edit| edit.new_text)
}

fn lint_preview(preview: bool) -> serde_json::Value {
    json!({"settings": {"lint": {"preview": preview}}})
}

fn format_preview(preview: bool) -> serde_json::Value {
    json!({"settings": {"format": {"preview": preview}}})
}

/// Outside preview a document is linted as Python; a document opened with the `cython` language
/// ID is not admitted at all, as before Cython support existed.
#[test_case("python", true; "python language ID")]
#[test_case("cython", false; "cython language ID")]
fn lint_without_preview(language_id: &str, expected: bool) -> Result<()> {
    let mut server = TestServerBuilder::new()?.with_workspace(".")?.build();

    server.open_text_document_with_language_id("test.pyx", language_id, CYTHON_SYNTAX, 1);

    assert_eq!(
        has_syntax_error(server.document_diagnostic_request("test.pyx", None)),
        expected
    );
    Ok(())
}

#[test_case("test.pyx")]
#[test_case("untitled")]
#[test_case("test.custom")]
fn lint_language_id_with_lint_preview(path: &str) -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_initialization_options(lint_preview(true))
        .build();

    server.open_text_document_with_language_id(path, "cython", CYTHON_SYNTAX, 1);

    assert!(!has_syntax_error(
        server.document_diagnostic_request(path, None)
    ));
    Ok(())
}

#[test_case(false, true; "without preview")]
#[test_case(true, false; "with lint preview")]
fn lint_custom_extension_follows_lint_preview(preview: bool, expected: bool) -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file(
            "pyproject.toml",
            "[tool.ruff]\nextension = { thing = \"cython\" }\n",
        )?
        .with_initialization_options(lint_preview(preview))
        .build();

    server.open_text_document("test.thing", CYTHON_SYNTAX, 1);

    assert_eq!(
        has_syntax_error(server.document_diagnostic_request("test.thing", None)),
        expected
    );
    Ok(())
}

#[test_case("test.pyx"; "pyx")]
#[test_case("test.pxd"; "pxd")]
#[test_case("test.pxi"; "pxi")]
fn format_python_syntax_without_preview(path: &str) -> Result<()> {
    let mut server = TestServerBuilder::new()?.with_workspace(".")?.build();

    server.open_text_document_with_language_id(path, "python", "x='hi'\n", 1);

    assert_eq!(
        new_text(server.format_request(path)).as_deref(),
        Some("x = \"hi\"\n")
    );
    Ok(())
}

#[test]
fn format_cython_syntax_fails_without_preview() -> Result<()> {
    let mut server = TestServerBuilder::new()?.with_workspace(".")?.build();

    server.open_text_document_with_language_id("test.pyx", "python", CYTHON_SYNTAX, 1);

    assert!(server.format_request("test.pyx").is_none());
    Ok(())
}

#[test_case("test.pyx")]
#[test_case("untitled")]
#[test_case("test.custom")]
fn format_cython_syntax_with_format_preview(path: &str) -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_initialization_options(format_preview(true))
        .build();

    server.open_text_document_with_language_id(path, "cython", CYTHON_SYNTAX, 1);

    assert_eq!(
        new_text(server.format_request(path)).as_deref(),
        Some("cdef int x = 1\n")
    );
    Ok(())
}

#[test]
fn format_custom_extension_follows_format_preview() -> Result<()> {
    let config = "[tool.ruff]\nextension = { thing = \"cython\" }\n";
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", config)?
        .build();
    server.open_text_document("test.thing", CYTHON_SYNTAX, 1);
    assert!(server.format_request("test.thing").is_none());

    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", config)?
        .with_initialization_options(format_preview(true))
        .build();
    server.open_text_document("test.thing", CYTHON_SYNTAX, 1);
    assert_eq!(
        new_text(server.format_request("test.thing")).as_deref(),
        Some("cdef int x = 1\n")
    );
    Ok(())
}

fn second_line() -> Range {
    Range {
        start: Position {
            line: 1,
            character: 0,
        },
        end: Position {
            line: 1,
            character: 100,
        },
    }
}

/// Outside preview, a `.pyx` document is range-formatted as Python.
#[test]
fn range_format_python_syntax_without_preview() -> Result<()> {
    let mut server = TestServerBuilder::new()?.with_workspace(".")?.build();

    server.open_text_document_with_language_id("test.pyx", "python", "x=1\ny=2\n", 1);

    let edits = new_text(server.format_range_request("test.pyx", second_line()));
    assert!(edits.is_some_and(|text| text.contains("y = 2")));
    Ok(())
}

#[test]
fn range_format_cython_syntax_with_format_preview() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_initialization_options(format_preview(true))
        .build();

    server.open_text_document_with_language_id("test.pyx", "cython", "x=1\ncdef int  y=2\n", 1);

    let edits = new_text(server.format_range_request("test.pyx", second_line()));
    assert!(edits.is_some_and(|text| text.contains("cdef int y = 2")));
    Ok(())
}

#[test]
fn lint_and_format_preview_are_independent() -> Result<()> {
    let mut lint_only = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_initialization_options(lint_preview(true))
        .build();
    lint_only.open_text_document_with_language_id("test.pyx", "python", CYTHON_SYNTAX, 1);
    assert!(!has_syntax_error(
        lint_only.document_diagnostic_request("test.pyx", None)
    ));
    assert!(lint_only.format_request("test.pyx").is_none());

    let mut format_only = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_initialization_options(format_preview(true))
        .build();
    format_only.open_text_document_with_language_id("test.pyx", "python", CYTHON_SYNTAX, 1);
    assert!(has_syntax_error(
        format_only.document_diagnostic_request("test.pyx", None)
    ));
    assert_eq!(
        new_text(format_only.format_request("test.pyx")).as_deref(),
        Some("cdef int x = 1\n")
    );
    Ok(())
}
