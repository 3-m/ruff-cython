use anyhow::Result;
use insta::assert_json_snapshot;
use lsp_types::{
    Code, DiagnosticRefreshRequest, DidChangeWatchedFilesRegistrationOptions,
    DocumentDiagnosticReport, FileChangeType, FileEvent, GlobPattern, RegistrationRequest,
    TextDocumentContentChangeEvent, TextDocumentContentChangeWholeDocument, UnregistrationRequest,
};
use ruff_python_trivia::textwrap::dedent;
use test_case::test_case;

use crate::{TestServer, TestServerBuilder};

#[test]
fn invalid_script_configuration_blocks_edits() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_server_preview(true)
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # tool.ruff.line-length = 'wide'
            # ///
            import os
            x= 1
            ",
        ),
        1,
    );
    let diagnostics = server.document_diagnostic_request("script.py", None);
    assert_json_snapshot!(diagnostics, @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 2,
              "character": 26
            },
            "end": {
              "line": 2,
              "character": 32
            }
          },
          "severity": 1,
          "code": "invalid-script-metadata",
          "source": "Ruff",
          "message": "invalid type: string \"wide\", expected i64",
          "tags": []
        }
      ],
      "kind": "full"
    }
    "#);
    assert_json_snapshot!(server.code_action_request("script.py", vec![]), @"[]");
    assert_json_snapshot!(server.format_request("script.py"), @"null");
    Ok(())
}

#[test]
fn inline_script_preserves_project_exclusions() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_server_preview(true)
        .with_file("ruff.toml", "exclude = ['script.py']")?
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # [tool.ruff]
            # ///
            import os
            ",
        ),
        1,
    );
    assert_json_snapshot!(server.document_diagnostic_request("script.py", None), @r#"
    {
      "items": [],
      "kind": "full"
    }
    "#);
    Ok(())
}

#[test]
fn inline_script_configuration_in_open_document() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("ruff.toml", "lint.ignore = ['F401']")?
        .with_server_preview(true)
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # [tool.ruff]
            # ///
            import os
            ",
        ),
        1,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @r#"
    [
      "unused-import"
    ]
    "#);

    server.change_text_document(
        "script.py",
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "import os".into(),
                },
            ),
        ],
        2,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @"[]");
    Ok(())
}

#[test]
fn script_diagnostic_names_use_project_preview() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("ruff.toml", "preview = true")?
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # [tool.ruff]
            # ///
            import os
            ",
        ),
        1,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @r#"
    [
      "unused-import"
    ]
    "#);
    Ok(())
}

#[test]
fn script_requires_python_in_open_document() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file(
            "ruff.toml",
            dedent(
                r"
                preview = true
                per-file-target-version = { 'script.py' = 'py39' }
                lint.select = ['UP045']
                ",
            ),
        )?
        .build();
    server.open_text_document(
        "script.py",
        dedent(
            r"
            # /// script
            # requires-python = '>=3.10'
            # ///
            from typing import Optional
            x: Optional[int]
            ",
        ),
        1,
    );
    assert_json_snapshot!(script_diagnostic_codes(&mut server)?, @r#"
    [
      "non-pep604-annotation-optional"
    ]
    "#);
    Ok(())
}

fn script_diagnostic_codes(server: &mut TestServer) -> Result<Vec<Option<lsp_types::Code>>> {
    let DocumentDiagnosticReport::RelatedFullDocumentDiagnosticReport(report) =
        server.document_diagnostic_request("script.py", None)
    else {
        anyhow::bail!("expected a full diagnostic report");
    };
    Ok(report
        .full_document_diagnostic_report
        .items
        .into_iter()
        .map(|diagnostic| diagnostic.code)
        .collect())
}

fn diagnostic_codes(report: DocumentDiagnosticReport) -> Vec<String> {
    let DocumentDiagnosticReport::RelatedFullDocumentDiagnosticReport(report) = report else {
        panic!("expected a full diagnostic report");
    };
    report
        .full_document_diagnostic_report
        .items
        .into_iter()
        .filter_map(|diagnostic| match diagnostic.code {
            Some(Code::String(code)) => Some(code),
            Some(_) | None => None,
        })
        .collect()
}

fn diagnostic_code(diagnostic: &lsp_types::Diagnostic) -> Option<&str> {
    match diagnostic.code.as_ref() {
        Some(Code::String(code)) => Some(code),
        Some(_) | None => None,
    }
}

#[test]
fn uses_human_readable_names_in_preview() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("pyproject.toml", "tool.ruff.preview = true")?
        .build();

    server.open_text_document("test.py", "import os\n", 1);

    let diagnostics = server.document_diagnostic_request("test.py", None);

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
        }
      ],
      "kind": "full"
    }
    "#
    );

    Ok(())
}

#[test]
fn toml_diagnostics() -> Result<()> {
    let source = r#"
[lint]
preview = true
select = ["rule-codes-in-selectors"]
extend-select = ["F401"]
"#;
    let mut server = TestServerBuilder::new()?
        .with_workspace(".")?
        .with_file("ruff.toml", source)?
        .build();

    server.open_text_document_with_language_id("ruff.toml", "toml", source, 1);

    let diagnostics = server.document_diagnostic_request("ruff.toml", None);

    assert_json_snapshot!(diagnostics, @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 4,
              "character": 18
            },
            "end": {
              "line": 4,
              "character": 22
            }
          },
          "severity": 2,
          "code": "rule-codes-in-selectors",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/rule-codes-in-selectors"
          },
          "source": "Ruff",
          "message": "Rule code used instead of name in `lint.extend-select`\n\nhelp: Replace rule code with `unused-import`",
          "tags": [],
          "data": {
            "code": "rule-codes-in-selectors",
            "edits": [
              {
                "newText": "unused-import",
                "range": {
                  "end": {
                    "character": 22,
                    "line": 4
                  },
                  "start": {
                    "character": 18,
                    "line": 4
                  }
                }
              }
            ],
            "is_preferred": true,
            "noqa_edit": null,
            "title": "Replace rule code with `unused-import`"
          }
        }
      ],
      "kind": "full"
    }
    "#);

    Ok(())
}

#[test]
fn invalid_pyproject_toml_diagnostic() -> Result<()> {
    let source = "[project]\nname = 1\n";
    let mut server = TestServerBuilder::new()?.with_workspace(".")?.build();

    server.open_text_document_with_language_id("pyproject.toml", "toml", source, 1);

    let diagnostics = server.document_diagnostic_request("pyproject.toml", None);

    assert_json_snapshot!(diagnostics, @r#"
    {
      "items": [
        {
          "range": {
            "start": {
              "line": 1,
              "character": 7
            },
            "end": {
              "line": 1,
              "character": 8
            }
          },
          "severity": 2,
          "code": "RUF200",
          "codeDescription": {
            "href": "https://docs.astral.sh/ruff/rules/invalid-pyproject-toml"
          },
          "source": "Ruff",
          "message": "Failed to parse pyproject.toml: invalid type: integer `1`, expected a string",
          "tags": []
        }
      ],
      "kind": "full"
    }
    "#);

    Ok(())
}

#[test]
fn cython_companion_uses_open_document_and_refreshes_push_diagnostics() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("module.pyx", "def f():\n    return declared\n")?
        .with_file("module.pxd", "")?
        .enable_pull_diagnostics(false)
        .build();

    server.open_text_document_with_language_id(
        "module.pyx",
        "cython",
        "def f():\n    return declared\n",
        1,
    );
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );

    server.open_text_document_with_language_id("module.pxd", "cython", "cdef int declared\n", 1);
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());

    server.change_text_document(
        "module.pxd",
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: String::new(),
                },
            ),
        ],
        2,
    );
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );

    server.change_text_document(
        "module.pxd",
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "cdef int declared\n".to_string(),
                },
            ),
        ],
        3,
    );
    server.collect_publish_diagnostic_notifications(2);

    server.save_text_document("module.pxd");
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());

    server.close_text_document("module.pxd");
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );

    Ok(())
}

#[test_case("module.pxd", "def f():\n    return declared\n")]
#[test_case(
    "helpers.pyx",
    "include \"helpers.pyx\"\n\ndef f():\n    return declared\n"
)]
fn cython_companion_changes_refresh_pull_diagnostics(companion: &str, source: &str) -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("module.pyx", source)?
        .with_file(companion, "")?
        .enable_diagnostic_refresh(true)
        .build();

    server.open_text_document_with_language_id("module.pyx", "cython", source, 1);
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request("module.pyx", None)),
        ["undefined-name"]
    );

    server.open_text_document_with_language_id(companion, "cython", "cdef int declared\n", 1);
    let (request_id, ()) = server.await_request::<DiagnosticRefreshRequest>();
    server.respond(request_id, ());
    assert!(diagnostic_codes(server.document_diagnostic_request("module.pyx", None)).is_empty());

    server.change_text_document(
        companion,
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: String::new(),
                },
            ),
        ],
        2,
    );
    let (request_id, ()) = server.await_request::<DiagnosticRefreshRequest>();
    server.respond(request_id, ());
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request("module.pyx", None)),
        ["undefined-name"]
    );

    Ok(())
}

#[test_case("helpers.pxi")]
#[test_case("helpers.pyx")]
#[test_case("helpers.custom")]
fn cython_include_uses_unsaved_open_document(companion: &str) -> Result<()> {
    let source = format!("include \"./{companion}\"\n\ndef f():\n    return declared\n");
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file(
            "pyproject.toml",
            "[tool.ruff]\nextension = { custom = \"cython\" }\n",
        )?
        .with_file("module.pyx", &source)?
        .with_file(companion, "")?
        .enable_pull_diagnostics(false)
        .build();

    server.open_text_document_with_language_id("module.pyx", "cython", &source, 1);
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );

    server.open_text_document_with_language_id(companion, "cython", "cdef int declared\n", 1);
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());

    server.change_text_document(
        companion,
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: String::new(),
                },
            ),
        ],
        2,
    );
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );

    server.change_text_document(
        companion,
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "cdef int declared\n".to_string(),
                },
            ),
        ],
        3,
    );
    server.collect_publish_diagnostic_notifications(2);

    server.save_text_document(companion);
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());

    server.close_text_document(companion);
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );

    Ok(())
}

#[test_case("module.pyx")]
#[test_case("module.custom")]
fn cython_includer_changes_refresh_push_diagnostics(includer: &str) -> Result<()> {
    let source = "cdef int declared\ninclude \"helpers.pyx\"\n";
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file(
            "pyproject.toml",
            "[tool.ruff]\nextension = { custom = \"cython\" }\n",
        )?
        .with_file(includer, source)?
        .with_file("helpers.pyx", "print(declared)\n")?
        .enable_pull_diagnostics(false)
        .build();

    server.open_text_document_with_language_id("helpers.pyx", "cython", "print(declared)\n", 1);
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("helpers.pyx")][0]),
        Some("undefined-name")
    );

    server.open_text_document_with_language_id(includer, "cython", source, 1);
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("helpers.pyx")].is_empty());

    server.change_text_document(
        includer,
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "include \"helpers.pyx\"\n".to_string(),
                },
            ),
        ],
        2,
    );
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("helpers.pyx")][0]),
        Some("undefined-name")
    );

    server.change_text_document(
        includer,
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: source.to_string(),
                },
            ),
        ],
        3,
    );
    server.collect_publish_diagnostic_notifications(2);

    server.close_text_document(includer);
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("helpers.pyx")][0]),
        Some("undefined-name")
    );

    Ok(())
}

#[test_case("module.py")]
#[test_case("module.pyx")]
fn python_changes_do_not_refresh_cython_diagnostics(document: &str) -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file(
            "pyproject.toml",
            "[tool.ruff]\nextension = { pyx = \"python\", custom = \"cython\" }\n",
        )?
        .enable_diagnostic_refresh(true)
        .build();

    server.open_text_document_with_language_id("other.custom", "cython", "cdef int value\n", 1);
    assert!(diagnostic_codes(server.document_diagnostic_request("other.custom", None)).is_empty());

    server.open_text_document(document, "import os\n", 1);
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request(document, None)),
        ["unused-import"]
    );
    server.change_text_document(
        document,
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "import os\n\nprint(os.name)\n".to_string(),
                },
            ),
        ],
        2,
    );
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request(document, None)),
        Vec::<String>::new()
    );
    server.save_text_document(document);
    server.close_text_document(document);
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert!(diagnostics[&server.file_uri(document)].is_empty());

    // The harness rejects unconsumed requests, including any Cython diagnostic refresh.
    Ok(())
}

#[test]
fn cython_disk_companion_refreshes_only_dependents() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("module.pyx", "print(declared)\n")?
        .enable_pull_diagnostics(false)
        .build();

    server.open_text_document_with_language_id("module.pyx", "cython", "print(declared)\n", 1);
    server.collect_publish_diagnostic_notifications(1);
    server.open_text_document("unrelated.py", "print(missing)\n", 1);
    server.collect_publish_diagnostic_notifications(1);

    for (kind, contents, expected) in [
        (FileChangeType::Created, Some("cdef int declared\n"), None),
        (FileChangeType::Changed, Some(""), Some("undefined-name")),
        (FileChangeType::Deleted, None, Some("undefined-name")),
    ] {
        if let Some(contents) = contents {
            server.write_file("module.pxd", contents)?;
        } else {
            std::fs::remove_file(server.file_path("module.pxd"))?;
        }
        server.did_change_watched_files(vec![FileEvent {
            uri: server.file_uri("module.pxd"),
            kind,
        }]);
        let diagnostics = server.collect_publish_diagnostic_notifications(1);
        let actual = &diagnostics[&server.file_uri("module.pyx")];
        assert_eq!(actual.first().and_then(diagnostic_code), expected);
        assert_eq!(actual.len(), usize::from(expected.is_some()));
    }

    // Unregistered paths must not reload configuration or refresh Python documents.
    server.write_file("unrelated.pxd", "cdef int unrelated\n")?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri("unrelated.pxd"),
        kind: FileChangeType::Created,
    }]);
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request("unrelated.py", None)),
        ["undefined-name"]
    );
    Ok(())
}

#[test]
fn cython_unrelated_documents_do_not_refresh() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .enable_diagnostic_refresh(true)
        .build();
    server.open_text_document_with_language_id("first.pyx", "cython", "cdef int first\n", 1);
    assert!(diagnostic_codes(server.document_diagnostic_request("first.pyx", None)).is_empty());
    server.open_text_document_with_language_id("second.pyx", "cython", "cdef int second\n", 1);
    assert!(diagnostic_codes(server.document_diagnostic_request("second.pyx", None)).is_empty());
    server.change_text_document(
        "second.pyx",
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: "cdef int updated\n".to_string(),
                },
            ),
        ],
        2,
    );
    server.save_text_document("second.pyx");
    server.close_text_document("second.pyx");
    server.collect_publish_diagnostic_notifications(1);
    Ok(())
}

#[test]
fn cython_removing_include_refreshes_fragment_fixes() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("pyproject.toml", "[tool.ruff.lint]\nselect = [\"F401\"]\n")?
        .with_file("module.pyx", "include \"fragment.pyx\"\n")?
        .with_file("fragment.pyx", "import os\n")?
        .enable_pull_diagnostics(false)
        .build();

    server.open_text_document_with_language_id("fragment.pyx", "cython", "import os\n", 1);
    server.collect_publish_diagnostic_notifications(1);
    server.open_text_document_with_language_id(
        "module.pyx",
        "cython",
        "include \"fragment.pyx\"\n",
        1,
    );
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("fragment.pyx")].is_empty());

    server.change_text_document(
        "module.pyx",
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: String::new(),
                },
            ),
        ],
        2,
    );
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    let fragment = &diagnostics[&server.file_uri("fragment.pyx")];
    assert_eq!(fragment.len(), 1);
    assert_eq!(diagnostic_code(&fragment[0]), Some("unused-import"));
    assert!(
        !fragment[0].data.as_ref().unwrap()["edits"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    // Once detached, the fragment no longer depends on edits to the old includer.
    server.save_text_document("module.pyx");
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request("fragment.pyx", None)),
        ["unused-import"]
    );
    Ok(())
}

#[test]
fn cython_disk_companion_refreshes_pull_and_fixes() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("pyproject.toml", "[tool.ruff.lint]\nselect = [\"UP003\"]\n")?
        .with_file("module.pyx", "result = type(1)\n")?
        .enable_diagnostic_refresh(true)
        .build();

    server.open_text_document_with_language_id("module.pyx", "cython", "result = type(1)\n", 1);
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request("module.pyx", None)),
        ["type-of-primitive"]
    );

    for (kind, contents, has_fix) in [
        (FileChangeType::Created, Some("cdef object type\n"), false),
        (FileChangeType::Changed, Some(""), true),
        (FileChangeType::Deleted, None, true),
    ] {
        if let Some(contents) = contents {
            server.write_file("module.pxd", contents)?;
        } else {
            std::fs::remove_file(server.file_path("module.pxd"))?;
        }
        server.did_change_watched_files(vec![FileEvent {
            uri: server.file_uri("module.pxd"),
            kind,
        }]);
        let (request_id, ()) = server.await_request::<DiagnosticRefreshRequest>();
        server.respond(request_id, ());
        assert_eq!(
            diagnostic_codes(server.document_diagnostic_request("module.pyx", None)),
            if has_fix {
                vec!["type-of-primitive"]
            } else {
                vec![]
            }
        );
        let actions = server.code_action_request("module.pyx", vec![]).unwrap();
        let fix_all = serde_json::to_value(actions)?;
        let edits = &fix_all[0]["edit"]["changes"];
        assert_eq!(
            edits.as_object().is_some_and(|changes| !changes.is_empty()),
            has_fix
        );
    }
    Ok(())
}

fn registered_cython_paths(server: &mut TestServer) -> Result<Vec<String>> {
    let (id, params) = server.await_request::<RegistrationRequest>();
    let mut paths = Vec::new();
    for registration in params.registrations {
        assert_eq!(registration.method, "workspace/didChangeWatchedFiles");
        let options: DidChangeWatchedFilesRegistrationOptions =
            serde_json::from_value(registration.register_options.unwrap())?;
        for watcher in options.watchers {
            assert_eq!(watcher.kind, None);
            let GlobPattern::Pattern(pattern) = watcher.glob_pattern else {
                panic!("Expected an absolute dependency glob");
            };
            paths.push(pattern);
        }
    }
    server.respond(id, ());
    paths.sort();
    Ok(paths)
}

fn watcher_path(server: &TestServer, path: &str) -> String {
    server
        .file_path(path)
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/")
}

fn unregistered_cython_paths(server: &mut TestServer) -> Vec<String> {
    let (id, params) = server.await_request::<UnregistrationRequest>();
    let mut paths = params
        .unregisterations
        .into_iter()
        .map(|registration| {
            assert_eq!(registration.method, "workspace/didChangeWatchedFiles");
            registration.id.replace(std::path::MAIN_SEPARATOR, "/")
        })
        .collect::<Vec<_>>();
    server.respond(id, ());
    paths.sort();
    paths
}

#[test]
fn cython_dynamic_watches_follow_dirty_transitive_includes() -> Result<()> {
    let source = "include \"middle.pxi\"\nprint(declared)\n";
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file(
            "pyproject.toml",
            "[tool.ruff]\nextension = { custom = \"cython\" }\n",
        )?
        .with_file("module.custom", source)?
        .with_file("middle.pxi", "")?
        .enable_file_watcher_dynamic_registration()
        .enable_pull_diagnostics(false)
        .build();

    // The configuration watcher is independent of the exact companion watchers.
    let (id, params) = server.await_request::<RegistrationRequest>();
    assert_eq!(params.registrations[0].id, "ruff-server-watch");
    server.respond(id, ());
    server.open_text_document_with_language_id("module.custom", "cython", source, 1);
    assert_eq!(
        registered_cython_paths(&mut server)?,
        ["middle.pxi", "module.pxd"].map(|path| watcher_path(&server, path))
    );
    server.collect_publish_diagnostic_notifications(1);

    server.open_text_document_with_language_id("middle.pxi", "cython", "include \"leaf.pxi\"\n", 1);
    let registered = registered_cython_paths(&mut server)?;
    assert_eq!(
        registered,
        ["leaf.pxi", "module.custom"]
            .into_iter()
            .map(|path| watcher_path(&server, path))
            .collect::<Vec<_>>()
    );
    server.collect_publish_diagnostic_notifications(2);

    // The disk file has no include: only the dirty transitive overlay discovers leaf.pxi.
    server.write_file("leaf.pxi", "cdef int declared\n")?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri("leaf.pxi"),
        kind: FileChangeType::Created,
    }]);
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("module.custom")].is_empty());

    server.change_text_document(
        "middle.pxi",
        vec![
            TextDocumentContentChangeEvent::TextDocumentContentChangeWholeDocument(
                TextDocumentContentChangeWholeDocument {
                    text: String::new(),
                },
            ),
        ],
        2,
    );
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("/leaf.pxi"));
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.custom")][0]),
        Some("undefined-name")
    );

    // Events for removed dependencies do not refresh either document.
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri("leaf.pxi"),
        kind: FileChangeType::Changed,
    }]);
    server.close_text_document("middle.pxi");
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("/module.custom"));
    server.collect_publish_diagnostic_notifications(2);
    server.close_text_document("module.custom");
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 2);
    assert!(removed.iter().any(|path| path.ends_with("/middle.pxi")));
    assert!(removed.iter().any(|path| path.ends_with("/module.pxd")));
    server.collect_publish_diagnostic_notifications(1);
    Ok(())
}

#[test]
fn cython_dependency_events_do_not_reload_settings() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("ruff.toml", "[lint]\nselect = [\"F821\"]\n")?
        .with_file("module.pyx", "print(declared)\n")?
        .enable_pull_diagnostics(false)
        .build();
    server.open_text_document_with_language_id("module.pyx", "cython", "print(declared)\n", 1);
    server.collect_publish_diagnostic_notifications(1);
    server.open_text_document("other.py", "print(missing)\n", 1);
    server.collect_publish_diagnostic_notifications(1);

    server.write_file("ruff.toml", "[lint]\nselect = []\n")?;
    server.write_file("module.pxd", "cdef int declared\n")?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri("module.pxd"),
        kind: FileChangeType::Created,
    }]);
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request("other.py", None)),
        ["undefined-name"]
    );
    // Configuration events still reload settings and refresh ordinary Python documents.
    server.did_change_watched_files(vec![
        FileEvent {
            uri: server.file_uri("ruff.toml"),
            kind: FileChangeType::Changed,
        },
        FileEvent {
            uri: server.file_uri("module.pxd"),
            kind: FileChangeType::Changed,
        },
    ]);
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("other.py")].is_empty());
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());
    Ok(())
}

#[test]
#[cfg(unix)]
fn cython_deleting_companion_symlink_refreshes_dependents() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("module.pyx", "print(declared)\n")?
        .with_file("declarations.pxd", "cdef int declared\n")?
        .enable_pull_diagnostics(false)
        .build();
    std::os::unix::fs::symlink(
        server.file_path("declarations.pxd"),
        server.file_path("module.pxd"),
    )?;
    server.open_text_document_with_language_id("module.pyx", "cython", "print(declared)\n", 1);
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());
    assert!(diagnostic_codes(server.document_diagnostic_request("module.pyx", None)).is_empty());
    std::fs::remove_file(server.file_path("module.pxd"))?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri("module.pxd"),
        kind: FileChangeType::Deleted,
    }]);
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );
    Ok(())
}

#[test]
fn cython_shared_dependency_watch_lives_until_last_root_closes() -> Result<()> {
    let source = "include \"shared.pxi\"\n";
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("shared.pxi", "")?
        .enable_file_watcher_dynamic_registration()
        .enable_diagnostic_refresh(true)
        .build();
    let (id, _) = server.await_request::<RegistrationRequest>();
    server.respond(id, ());
    server.open_text_document_with_language_id("first.pyx", "cython", source, 1);
    assert_eq!(
        registered_cython_paths(&mut server)?,
        ["first.pxd", "shared.pxi"].map(|path| watcher_path(&server, path))
    );
    server.save_text_document("first.pyx");
    server.open_text_document_with_language_id("second.pyx", "cython", source, 1);
    assert_eq!(
        registered_cython_paths(&mut server)?,
        [watcher_path(&server, "second.pxd")]
    );
    server.close_text_document("first.pyx");
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("/first.pxd"));
    server.collect_publish_diagnostic_notifications(1);
    server.close_text_document("second.pyx");
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 2);
    assert!(removed.iter().any(|path| path.ends_with("/second.pxd")));
    assert!(removed.iter().any(|path| path.ends_with("/shared.pxi")));
    server.collect_publish_diagnostic_notifications(1);
    // Independent includers sharing a fragment do not refresh one another.
    Ok(())
}

#[test_case("middle.pxi", "cython")]
#[test_case("middle.inc", "plaintext")]
fn cython_closing_dirty_transitive_include_restores_disk_watches(
    middle: &str,
    language: &str,
) -> Result<()> {
    let source = format!("include \"{middle}\"\nprint(declared)\n");
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file(middle, "include \"disk.pxi\"\n")?
        .with_file("disk.pxi", "cdef int declared\n")?
        .with_file("dirty.pxi", "")?
        .enable_file_watcher_dynamic_registration()
        .enable_pull_diagnostics(false)
        .build();
    let (id, _) = server.await_request::<RegistrationRequest>();
    server.respond(id, ());
    server.open_text_document_with_language_id("module.pyx", "cython", &source, 1);
    let paths = registered_cython_paths(&mut server)?;
    assert_eq!(paths.len(), 3);
    assert!(paths.iter().any(|path| path.ends_with("/disk.pxi")));
    server.collect_publish_diagnostic_notifications(1);

    server.open_text_document_with_language_id(middle, language, "include \"dirty.pxi\"\n", 1);
    let paths = registered_cython_paths(&mut server)?;
    assert!(paths.iter().any(|path| path.ends_with("/dirty.pxi")));
    assert_eq!(paths.len(), if language == "cython" { 2 } else { 1 });
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("/disk.pxi"));
    let diagnostics =
        server.collect_publish_diagnostic_notifications(if language == "cython" { 2 } else { 1 });
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("module.pyx")][0]),
        Some("undefined-name")
    );

    server.close_text_document(middle);
    assert_eq!(
        registered_cython_paths(&mut server)?,
        [watcher_path(&server, "disk.pxi")]
    );
    let removed = unregistered_cython_paths(&mut server);
    assert!(removed.iter().any(|path| path.ends_with("/dirty.pxi")));
    assert_eq!(removed.len(), if language == "cython" { 2 } else { 1 });
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("module.pyx")].is_empty());
    Ok(())
}

#[test]
fn cython_disk_companion_updates_dynamic_watches() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(".")?
        .with_file("module.pyx", "print(declared)\n")?
        .with_file("include[1]/{leaf}.pxi", "cdef int declared\n")?
        .enable_file_watcher_dynamic_registration()
        .enable_diagnostic_refresh(true)
        .build();
    let (id, _) = server.await_request::<RegistrationRequest>();
    server.respond(id, ());
    server.open_text_document_with_language_id("module.pyx", "cython", "print(declared)\n", 1);
    assert_eq!(
        registered_cython_paths(&mut server)?,
        [watcher_path(&server, "module.pxd")]
    );

    server.write_file("module.pxd", "include \"include[1]/{leaf}.pxi\"\n")?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri("module.pxd"),
        kind: FileChangeType::Created,
    }]);
    let registered = registered_cython_paths(&mut server)?;
    assert_eq!(registered.len(), 1);
    assert!(registered[0].ends_with("/include[[]1[]]/[{]leaf[}].pxi"));
    let (id, ()) = server.await_request::<DiagnosticRefreshRequest>();
    server.respond(id, ());
    assert!(diagnostic_codes(server.document_diagnostic_request("module.pyx", None)).is_empty());

    std::fs::remove_file(server.file_path("module.pxd"))?;
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri("module.pxd"),
        kind: FileChangeType::Deleted,
    }]);
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("/include[1]/{leaf}.pxi"));
    let (id, ()) = server.await_request::<DiagnosticRefreshRequest>();
    server.respond(id, ());
    assert_eq!(
        diagnostic_codes(server.document_diagnostic_request("module.pyx", None)),
        ["undefined-name"]
    );
    server.close_text_document("module.pyx");
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("/module.pxd"));
    server.collect_publish_diagnostic_notifications(1);
    Ok(())
}

#[test]
fn cython_workspace_addition_reclassifies_open_document() -> Result<()> {
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_file("project/ruff.toml", "extension = { pyx = \"python\" }\n")?
        .with_file("project/module.pxd", "cdef int declared\n")?
        .enable_file_watcher_dynamic_registration()
        .enable_pull_diagnostics(false)
        .build();
    let (id, _) = server.await_request::<RegistrationRequest>();
    server.respond(id, ());
    server.open_text_document_with_language_id(
        "project/module.pyx",
        "cython",
        "print(declared)\n",
        1,
    );
    let registered = registered_cython_paths(&mut server)?;
    assert_eq!(registered.len(), 1);
    assert!(registered[0].ends_with("/project/module.pxd"));
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert!(diagnostics[&server.file_uri("project/module.pyx")].is_empty());

    server.change_workspace_folders(["project"], []);
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 1);
    assert!(removed[0].ends_with("/project/module.pxd"));
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("project/module.pyx")][0]),
        Some("undefined-name")
    );
    Ok(())
}

#[test_case("parent")]
#[test_case("parent space")]
fn cython_workspace_removal_updates_fragment_context(parent: &str) -> Result<()> {
    let source = "cdef int declared\ninclude \"../fragment/part.pyx\"\n";
    let module = format!("{parent}/module.pyx");
    let mut server = TestServerBuilder::new()?
        .with_preview()
        .with_workspace(parent)?
        .with_workspace("fragment")?
        .with_file(&module, source)?
        .with_file("fragment/part.pyx", "print(declared)\n")?
        .enable_file_watcher_dynamic_registration()
        .enable_pull_diagnostics(false)
        .build();
    let (id, _) = server.await_request::<RegistrationRequest>();
    server.respond(id, ());
    server.open_text_document_with_language_id(
        "fragment/part.pyx",
        "cython",
        "print(declared)\n",
        1,
    );
    registered_cython_paths(&mut server)?;
    server.collect_publish_diagnostic_notifications(1);
    server.open_text_document_with_language_id(&module, "cython", source, 1);
    registered_cython_paths(&mut server)?;
    let diagnostics = server.collect_publish_diagnostic_notifications(2);
    assert!(diagnostics[&server.file_uri("fragment/part.pyx")].is_empty());

    server.change_workspace_folders([], [parent]);
    let removed = unregistered_cython_paths(&mut server);
    assert_eq!(removed.len(), 3);
    assert!(
        removed
            .iter()
            .any(|path| path.ends_with(&format!("/{module}")))
    );
    assert!(
        removed
            .iter()
            .any(|path| path.ends_with(&format!("/{parent}/module.pxd")))
    );
    assert!(
        removed
            .iter()
            .any(|path| path.ends_with("/fragment/part.pyx"))
    );
    let diagnostics = server.collect_publish_diagnostic_notifications(1);
    assert_eq!(
        diagnostic_code(&diagnostics[&server.file_uri("fragment/part.pyx")][0]),
        Some("undefined-name")
    );
    server.did_change_watched_files(vec![FileEvent {
        uri: server.file_uri(&module),
        kind: FileChangeType::Changed,
    }]);
    Ok(())
}
