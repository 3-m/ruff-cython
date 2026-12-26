use crate::shared::{ensure_stability_when_formatting_twice, ensure_unchanged_ast};
use anyhow::{Context, anyhow, ensure};
use datatest_stable::Utf8Path;
use insta::assert_snapshot;
use ruff_db::diagnostic::render::{FullRenderer, Renderer};
use ruff_db::diagnostic::{DisplayDiagnosticConfig, DummyFileResolver};
use ruff_python_formatter::{PreviewMode, PyFormatOptions, format_module_source, format_range};
use ruff_python_parser::{ParseOptions, parse};
use ruff_source_file::{LineIndex, OneIndexed};
use ruff_text_size::{Ranged, TextRange};
use similar::TextDiff;
use std::collections::HashSet;
use std::fmt::{Formatter, Write};
use std::fs;
use std::io::BufReader;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

mod shared;

fn snapshot_input_file_for_test(root: &str, test_name: &str) -> String {
    format!(
        "crates/ruff_python_formatter/{}/{}",
        root.trim_start_matches("./"),
        test_name
    )
}

/// Parses Black's repeated `--line-ranges=START-END` and `--line-ranges START-END` flags.
fn black_line_ranges(content: &str) -> anyhow::Result<Vec<TextRange>> {
    let first_line = content.lines().next().unwrap_or_default();
    let Some(flags) = first_line.strip_prefix("# flags:") else {
        return Ok(Vec::new());
    };

    let line_index = LineIndex::from_source_text(content);
    let mut ranges = Vec::new();
    let mut flags = flags.split_ascii_whitespace();
    while let Some(flag) = flags.next() {
        let lines = if flag == "--line-ranges" {
            flags
                .next()
                .context("Expected START-END after --line-ranges")?
        } else if let Some(lines) = flag.strip_prefix("--line-ranges=") {
            lines
        } else {
            continue;
        };

        let (lower, upper) = lines
            .split_once('-')
            .context("Expected START-END for --line-ranges")?;
        let lower = lower.parse::<OneIndexed>()?;
        let upper = upper.parse::<OneIndexed>()?;
        ensure!(lower <= upper, "Reversed line range: {lines}");
        ensure!(
            lower.get() <= line_index.line_count(),
            "Line range starts past the end of the file: {lines}"
        );
        ranges.push(TextRange::new(
            line_index.line_start(lower, content),
            line_index.line_end(upper, content),
        ));
    }
    Ok(ranges)
}

#[expect(clippy::needless_pass_by_value)]
fn black_compatibility(input_path: &Utf8Path, content: String) -> datatest_stable::Result<()> {
    let root = "./resources/test/fixtures/black";
    let test_name = input_path.strip_prefix(root).unwrap_or(input_path).as_str();
    let snapshot_input_file = snapshot_input_file_for_test(root, test_name);

    let options_path = input_path.with_extension("options.json");

    let options: PyFormatOptions = if let Ok(options_file) = fs::File::open(&options_path) {
        let reader = BufReader::new(options_file);
        serde_json::from_reader(reader).map_err(|err| {
            anyhow!("Expected option file {options_path:?} to be a valid Json file: {err}")
        })?
    } else {
        PyFormatOptions::from_extension(input_path.as_std_path())
    };

    let mut ranges = black_line_ranges(&content)?;
    let formatted_code = if ranges.is_empty() {
        let printed = format_module_source(&content, options.clone())
            .map_err(|err| anyhow!("Formatting to succeed but encountered error {err}"))?;
        let formatted_code = printed.into_code();
        ensure_stability_when_formatting_twice(&formatted_code, &options, input_path);
        formatted_code
    } else {
        let mut formatted_code = content.clone();
        // Flags can appear in any order. Apply edits from the end to keep earlier offsets valid.
        ranges.sort_unstable_by_key(Ranged::start);
        for range in ranges.into_iter().rev() {
            let formatted = format_range(&content, range, options.clone()).map_err(|err| {
                anyhow!("Range-formatting to succeed but encountered error {err}")
            })?;
            formatted_code.replace_range(
                Range::<usize>::from(formatted.source_range()),
                formatted.as_code(),
            );
        }

        // We can't check stability because we don't know the updated ranges.
        formatted_code
    };

    let extension = input_path
        .extension()
        .expect("Test file to have py or pyi extension");
    let expected_path = input_path.with_extension(format!("{extension}.expect"));
    let expected_output = fs::read_to_string(&expected_path)
        .unwrap_or_else(|_| panic!("Expected Black output file '{expected_path:?}' to exist"));

    let unsupported_syntax_errors =
        ensure_unchanged_ast(&content, &formatted_code, &options, input_path);

    // Black and Ruff formatting matches. Delete any existing snapshot files because the Black output
    // already perfectly captures the expected output.
    // The following code mimics insta's logic generating the snapshot name for a test.
    let workspace_path = std::env::var("CARGO_MANIFEST_DIR").unwrap();

    let suffix = test_name.replace(['/', '\\'], "__");
    let full_snapshot_name = format!("black_compatibility@{suffix}.snap");

    let snapshot_path = Path::new(&workspace_path)
        .join("tests/snapshots")
        .join(full_snapshot_name);

    if formatted_code == expected_output {
        if snapshot_path.exists() && snapshot_path.is_file() {
            // SAFETY: This is a convenience feature. That's why we don't want to abort
            // when deleting a no longer needed snapshot fails.
            fs::remove_file(&snapshot_path).ok();
        }

        let new_snapshot_path = snapshot_path.with_extension("snap.new");
        if new_snapshot_path.exists() && new_snapshot_path.is_file() {
            // SAFETY: This is a convenience feature. That's why we don't want to abort
            // when deleting a no longer needed snapshot fails.
            fs::remove_file(&new_snapshot_path).ok();
        }
    } else {
        // Black and Ruff have different formatting. Write out a snapshot that covers the differences
        // today.
        let mut snapshot = String::new();
        write!(snapshot, "{}", Header::new("Input")).unwrap();
        write!(snapshot, "{}", CodeFrame::new("python", &content)).unwrap();

        write!(snapshot, "{}", Header::new("Black Differences")).unwrap();

        let diff = TextDiff::from_lines(expected_output.as_str(), &formatted_code)
            .unified_diff()
            .header("Black", "Ruff")
            .to_string();

        write!(snapshot, "{}", CodeFrame::new("diff", &diff)).unwrap();

        write!(snapshot, "{}", Header::new("Ruff Output")).unwrap();
        write!(snapshot, "{}", CodeFrame::new("python", &formatted_code)).unwrap();

        write!(snapshot, "{}", Header::new("Black Output")).unwrap();
        write!(snapshot, "{}", CodeFrame::new("python", &expected_output)).unwrap();

        if !unsupported_syntax_errors.is_empty() {
            write!(snapshot, "{}", Header::new("New Unsupported Syntax Errors")).unwrap();
            writeln!(
                snapshot,
                "{}",
                FullRenderer::new(&DummyFileResolver, &DisplayDiagnosticConfig::new("ruff"))
                    .display(&unsupported_syntax_errors)
            )
            .unwrap();
        }

        let mut settings = insta::Settings::clone_current();
        settings.set_omit_expression(true);
        settings.set_input_file(snapshot_input_file);
        settings.set_prepend_module_to_snapshot(false);
        settings.set_snapshot_suffix(test_name);
        let _settings = settings.bind_to_scope();

        assert_snapshot!(snapshot);
    }
    Ok(())
}

/// Format a Cython fixture (`.pyx`, `.pxd` or `.pxi`).
///
/// Cython formatting is only available under preview, so these fixtures are always formatted with
/// preview enabled and there is no stable-versus-preview diff to capture. The harness still
/// performs the idempotence and AST-equivalence checks that the Python fixtures rely on.
#[expect(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
fn format_cython(input_path: &Utf8Path, content: String) -> datatest_stable::Result<()> {
    let root = "./resources/test/fixtures/ruff";
    let test_name = input_path.strip_prefix(root).unwrap_or(input_path).as_str();
    let snapshot_input_file = snapshot_input_file_for_test(root, test_name);

    let options = PyFormatOptions::from_extension(input_path.as_std_path())
        .with_preview(PreviewMode::Enabled);
    let formatted_code = format_file(&content, &options, input_path);

    let snapshot = format!(
        "## Input\n{}## Output\n{}",
        CodeFrame::new("python", &content),
        CodeFrame::new("python", &formatted_code)
    );

    let mut settings = insta::Settings::clone_current();
    settings.set_omit_expression(true);
    settings.set_input_file(snapshot_input_file);
    settings.set_prepend_module_to_snapshot(false);
    settings.set_snapshot_suffix(test_name);
    let _settings = settings.bind_to_scope();

    assert_snapshot!(snapshot);

    Ok(())
}

/// A Cython alignment probe from `cython/alignment/*.txt`.
struct AlignmentProbe {
    /// `<area>/<path>`; the extension selects the Cython source type.
    id: String,
    ruff_accepts: bool,
    source: String,
}

/// Parses an alignment data file (the format is documented in the file's header).
///
/// Everything is validated eagerly so that a malformed or truncated data file fails loudly instead
/// of silently dropping probes. `cython=`, `mode=`, `formatted=` and `mismatch=` are validated but otherwise
/// unused: they describe the Cython compiler test, not Ruff's parser and formatter.
fn parse_alignment_data(input_path: &Utf8Path, content: &str) -> Vec<AlignmentProbe> {
    let area = input_path.file_stem().unwrap_or_default();
    let mut probes: Vec<AlignmentProbe> = Vec::new();
    let mut ids = HashSet::new();
    let mut declared_count = None;
    // Whether the current section is a `case` (as opposed to a `support` file or the header).
    let mut in_case = false;

    for (index, line) in content
        .replace("\r\n", "\n")
        .split_inclusive('\n')
        .enumerate()
    {
        let location = format!("{input_path}:{}", index + 1);
        let Some(marker) = line.strip_prefix("#@ ") else {
            if in_case && let Some(probe) = probes.last_mut() {
                probe.source.push_str(line);
            }
            continue;
        };
        let mut tokens = marker.split_whitespace();
        match (tokens.next(), tokens.next()) {
            (Some("cases"), Some(count)) => {
                assert!(
                    tokens.next().is_none() && declared_count.is_none(),
                    "{location}: malformed or repeated `#@ cases` marker"
                );
                let count: usize = count
                    .parse()
                    .unwrap_or_else(|_| panic!("{location}: invalid case count `{count}`"));
                declared_count = Some(count);
                in_case = false;
            }
            (Some("support"), Some(id)) => {
                assert!(
                    tokens.next().is_none() && id.starts_with(&format!("{area}/")),
                    "{location}: malformed `#@ support` marker"
                );
                in_case = false;
            }
            (Some("case"), Some(id)) => {
                assert!(
                    id.starts_with(&format!("{area}/"))
                        && matches!(Utf8Path::new(id).extension(), Some("pyx" | "pxd" | "pxi")),
                    "{location}: case id `{id}` must be `{area}/<path>` with a .pyx, .pxd or .pxi extension"
                );
                assert!(
                    ids.insert(id.to_string()),
                    "{location}: duplicate case id `{id}`"
                );

                let (mut ruff, mut cython, mut mode) = (None, None, None);
                let mut formatted_accepted = false;
                for token in tokens {
                    let (key, value) = token.split_once('=').unwrap_or_else(|| {
                        panic!("{location}: expected `key=value`, got `{token}`")
                    });
                    let slot = match key {
                        "ruff" => &mut ruff,
                        "cython" => &mut cython,
                        "mode" => &mut mode,
                        "mismatch" => {
                            assert!(
                                matches!(value, "ruff-permissive" | "pxd-companion")
                                    || value.starts_with("unsupported-"),
                                "{location}: unknown mismatch `{value}`"
                            );
                            continue;
                        }
                        "formatted" => {
                            assert!(
                                value == "accept" && !formatted_accepted,
                                "{location}: invalid or repeated `formatted={value}`"
                            );
                            formatted_accepted = true;
                            continue;
                        }
                        _ => panic!("{location}: unknown key `{key}`"),
                    };
                    let allowed: &[&str] = if key == "mode" {
                        &["c", "cpp"]
                    } else {
                        &["accept", "reject"]
                    };
                    assert!(
                        allowed.contains(&value) && slot.replace(value).is_none(),
                        "{location}: invalid or repeated `{key}={value}`"
                    );
                }
                let (Some(ruff), Some(cython), Some(_)) = (ruff, cython, mode) else {
                    panic!("{location}: `ruff=`, `cython=` and `mode=` are all required");
                };
                assert!(
                    !formatted_accepted || (ruff == "accept" && cython == "reject"),
                    "{location}: `formatted=accept` requires `ruff=accept cython=reject`"
                );
                probes.push(AlignmentProbe {
                    id: id.to_string(),
                    ruff_accepts: ruff == "accept",
                    source: String::new(),
                });
                in_case = true;
            }
            _ => panic!("{location}: malformed marker `#@ {}`", marker.trim_end()),
        }
    }

    let declared_count =
        declared_count.unwrap_or_else(|| panic!("{input_path}: missing `#@ cases <N>` marker"));
    assert_eq!(
        probes.len(),
        declared_count,
        "{input_path}: found {} cases but `#@ cases` declares {declared_count}",
        probes.len()
    );
    probes
}

fn format_file(source: &str, options: &PyFormatOptions, path: &Utf8Path) -> String {
    let formatted = format_module_source(source, options.clone())
        .unwrap_or_else(|err| panic!("Formatting `{path}` failed: {err}"))
        .into_code();
    ensure_stability_when_formatting_twice(&formatted, options, path);
    ensure_unchanged_ast(source, &formatted, options, path);
    formatted
}

/// Checks one probe against its recorded Ruff outcome and, if Ruff accepts it, that formatting
/// it is successful, idempotent and AST-preserving.
fn check_alignment_probe(probe: &AlignmentProbe) -> Result<(), String> {
    let id = Utf8Path::new(&probe.id);
    let options =
        PyFormatOptions::from_extension(id.as_std_path()).with_preview(PreviewMode::Enabled);
    let parsed = parse(
        &probe.source,
        ParseOptions::from(options.source_type()).with_target_version(options.target_version()),
    );

    match (probe.ruff_accepts, parsed) {
        (true, Err(err)) => {
            return Err(format!(
                "recorded ruff=accept but the parser rejects it: {err}"
            ));
        }
        (false, Ok(_)) => return Err("recorded ruff=reject but the parser accepts it".to_string()),
        (false, Err(_)) => return Ok(()),
        (true, Ok(_)) => {}
    }

    // `format_file` reports every failure (formatting error, instability, invalid or non-equivalent
    // output) by panicking, so convert the panic into a failure for this probe only.
    catch_unwind(AssertUnwindSafe(|| {
        format_file(&probe.source, &options, id);
    }))
    .map_err(|payload| {
        payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("formatting panicked")
            .to_string()
    })
}

/// Checks every probe of one alignment data file, reporting all failures together.
#[expect(clippy::needless_pass_by_value)]
fn cython_alignment(input_path: &Utf8Path, content: String) -> datatest_stable::Result<()> {
    let probes = parse_alignment_data(input_path, &content);
    let failures: Vec<String> = probes
        .iter()
        .filter_map(|probe| {
            check_alignment_probe(probe)
                .err()
                .map(|message| format!("{}: {message}", probe.id))
        })
        .collect();

    if failures.is_empty() {
        Ok(())
    } else {
        Err(anyhow!(
            "{} of {} probes in {input_path} failed:\n\n{}",
            failures.len(),
            probes.len(),
            failures.join("\n\n")
        )
        .into())
    }
}

datatest_stable::harness! {
    { test = black_compatibility, root = "./resources/test/fixtures/black", pattern = r".+\.pyi?$" },
    { test = format_cython, root="./resources/test/fixtures/ruff/cython", pattern = r".+\.(pyx|pxd|pxi)$" },
    { test = cython_alignment, root="./resources/test/fixtures/ruff/cython/alignment", pattern = r"^(decl|defs|stmts)\.txt$" }
}

struct Header<'a> {
    title: &'a str,
}

impl<'a> Header<'a> {
    fn new(title: &'a str) -> Self {
        Self { title }
    }
}

impl std::fmt::Display for Header<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "## {}", self.title)?;
        writeln!(f)
    }
}

struct CodeFrame<'a> {
    language: &'a str,
    code: &'a dyn std::fmt::Display,
}

impl<'a> CodeFrame<'a> {
    fn new(language: &'a str, code: &'a dyn std::fmt::Display) -> Self {
        Self { language, code }
    }
}

impl std::fmt::Display for CodeFrame<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "```{}", self.language)?;
        write!(f, "{}", self.code)?;
        writeln!(f, "```")?;
        writeln!(f)
    }
}
