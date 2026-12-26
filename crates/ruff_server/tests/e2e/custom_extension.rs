use anyhow::Result;
use insta::assert_json_snapshot;
use lsp_types::{Position, Range};

use crate::TestServerBuilder;

const CUSTOM_EXTENSION_CONFIG: &str = r#"[tool.ruff]
extension = { thing = "markdown" }
"#;

const CUSTOM_EXTENSION_MARKDOWN: &str = "# title\n\n```python\nx='hi'\n```\n";

#[test]
fn format_custom_extension_mapped_to_markdown() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", CUSTOM_EXTENSION_CONFIG)?
        .build();

    server.open_text_document("test.thing", CUSTOM_EXTENSION_MARKDOWN, 1);

    let edits = server.format_request("test.thing");

    assert_json_snapshot!(
        edits,
        @r#"
    [
      {
        "range": {
          "start": {
            "line": 3,
            "character": 0
          },
          "end": {
            "line": 4,
            "character": 0
          }
        },
        "newText": "x = \"hi\"\n"
      }
    ]
    "#
    );

    Ok(())
}

#[test]
fn range_format_custom_extension_mapped_to_markdown_is_unsupported() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", CUSTOM_EXTENSION_CONFIG)?
        .build();

    server.open_text_document("test.thing", CUSTOM_EXTENSION_MARKDOWN, 1);

    let edits = server.format_range_request(
        "test.thing",
        Range {
            start: Position {
                line: 2,
                character: 0,
            },
            end: Position {
                line: 3,
                character: 6,
            },
        },
    );

    assert_json_snapshot!(edits, @"null");

    Ok(())
}

#[test]
fn lint_custom_extension_mapped_to_markdown_emits_no_diagnostics() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", CUSTOM_EXTENSION_CONFIG)?
        .build();

    server.open_text_document("test.thing", CUSTOM_EXTENSION_MARKDOWN, 1);

    let diagnostics = server.document_diagnostic_request("test.thing", None);

    assert_json_snapshot!(
        diagnostics,
        @r#"
    {
      "items": [],
      "kind": "full"
    }
    "#
    );

    Ok(())
}

const CYTHON_LINT_CONFIG: &str = r#"[tool.ruff.lint]
select = ["F401", "W291"]
"#;

/// The `cython` language ID maps the document to a Cython source type, so both the audited
/// AST-based unused-import rule and the token-based trailing-whitespace rule run.
#[test]
fn lint_cython_language_id() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("pyproject.toml", CYTHON_LINT_CONFIG)?
        .build();

    server.open_text_document_with_language_id("test.pyx", "cython", "import os   \n", 1);

    let diagnostics = server.document_diagnostic_request("test.pyx", None);

    assert_json_snapshot!(
        diagnostics,
        @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 0,
              "character": 7
            },
            "end": {
              "line": 0,
              "character": 9
            }
          },
          "severity": 2,
          "code": "unused-import",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/unused-import"
          },
          "source": "Ruff",
          "message": "`os` imported but unused\n\nhelp: Remove unused import: `os`",
          "tags": [
            1
          ],
          "data": {
            "code": "unused-import",
            "edits": [
              {
                "newText": "",
                "range": {
                  "end": {
                    "character": 0,
                    "line": 1
                  },
                  "start": {
                    "character": 0,
                    "line": 0
                  }
                }
              }
            ],
            "is_preferred": true,
            "noqa_edit": {
              "newText": "  # ruff: ignore[unused-import]\n",
              "range": {
                "end": {
                  "character": 0,
                  "line": 1
                },
                "start": {
                  "character": 9,
                  "line": 0
                }
              }
            },
            "title": "Remove unused import: `os`"
          }
        },
        {
          "range": {
            "start": {
              "line": 0,
              "character": 9
            },
            "end": {
              "line": 0,
              "character": 12
            }
          },
          "severity": 2,
          "code": "trailing-whitespace",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/trailing-whitespace"
          },
          "source": "Ruff",
          "message": "Trailing whitespace\n\nhelp: Remove trailing whitespace",
          "tags": [],
          "data": {
            "code": "trailing-whitespace",
            "edits": [
              {
                "newText": "",
                "range": {
                  "end": {
                    "character": 12,
                    "line": 0
                  },
                  "start": {
                    "character": 9,
                    "line": 0
                  }
                }
              }
            ],
            "is_preferred": true,
            "noqa_edit": {
              "newText": "  # ruff: ignore[trailing-whitespace]\n",
              "range": {
                "end": {
                  "character": 0,
                  "line": 1
                },
                "start": {
                  "character": 9,
                  "line": 0
                }
              }
            },
            "title": "Remove trailing whitespace"
          }
        }
      ],
      "kind": "full"
    }
    "#
    );

    Ok(())
}
