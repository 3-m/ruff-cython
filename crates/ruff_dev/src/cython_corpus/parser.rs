//! Parses Cython's own sources and tests, and reports the parse rate, the opaque nodes in files
//! Ruff targets, and the most frequent parse errors.

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use ruff_python_ast::visitor::source_order::{SourceOrderVisitor, walk_stmt};
use ruff_python_ast::{Mod, PySourceType, PythonVersion, Stmt};
use ruff_python_parser::{ParseOptions, check_language_level, parse_unchecked};
use ruff_text_size::TextRange;
use walkdir::WalkDir;

/// Directories whose files Cython compiles successfully, and which Ruff must eventually parse
/// without any syntax error.
pub(super) const POSITIVE_ROOTS: &[&str] = &[
    "Cython/Includes",
    "tests/compile",
    "tests/memoryview",
    "tests/run",
];

/// Cython's negative tests. Cython rejects every file here, but mostly during semantic analysis,
/// so they are reported separately. See [`report_error_tests`].
const ERROR_ROOT: &str = "tests/errors";

/// Directories whose files Cython's own test runner compiles at `language_level=2` unless the file
/// says otherwise.
///
/// `runtests.py` passes `language_level=2` by default (see `CythonCompileTestCase.__init__`).
/// This is the legacy selection policy, not proof that the files require Python 2: the runner also
/// supports `-3`, which the separate mandatory compilation selection uses explicitly.
/// `Cython/Includes` is not listed: those are declaration files that the test runner never
/// compiles, and they contain no Python 2 syntax.
const LANGUAGE_LEVEL_TWO_ROOTS: &[&str] = &["tests/compile", "tests/memoryview", "tests/run"];

/// Extensions of files that must parse on their own.
const POSITIVE_EXTENSIONS: &[&str] = &["py", "pxd", "pyx"];

/// `.pxi` files are pasted into an including file by `include "x.pxi"`, so some of them are not
/// valid on their own (a bare `else:` branch, a continued argument list, and so on).
const INCLUDE_EXTENSIONS: &[&str] = &["pxi"];

/// Substrings of the diagnostics Cython's own parser (`Cython/Compiler/Parsing.py` and
/// `Cython/Compiler/Scanning.py`) produces. Cython does not tag its diagnostics with the phase
/// that raised them, so classifying a negative test as a *syntax* test means recognising the
/// wording its parser uses. Anything unrecognised is reported as a later (semantic) error.
const CYTHON_SYNTAX_DIAGNOSTICS: &[&str] = &[
    "Argument expansion not allowed here",
    "Decorators can only be followed by functions or classes",
    "Expected ",
    "Failed to match literal",
    "Got zero positional-only arguments",
    "Left-hand side of assignment expression must be an identifier",
    "Need at least one type",
    "Non-keyword arg following keyword arg",
    "Qualified class name not allowed",
    "Syntax error",
    "Unclosed string literal",
    "Unexpected token",
    "Unmatched ",
    "Unnamed scoped enum not allowed",
    "a starred assignment target must be in a list or tuple",
    "from __future__ imports must occur at the beginning of the file",
    "illegal integer literal syntax",
    "invalid character literal",
    "invalid syntax",
    "keyword is only allowed in Cython files",
    "not allowed here",
    "not allowed with this statement",
    "not allowed with variable declaration",
    "with gil/nogil cannot be async",
];

/// How a corpus file is handed to the parser.
///
/// Cython compiles `.py` files too, with the same grammar minus the `cdef`-only spellings, so the
/// `.py` files in the corpus are parsed in Cython mode rather than plain Python mode.
pub(super) fn source_type(path: &Path) -> Option<PySourceType> {
    match path.extension().and_then(OsStr::to_str)? {
        "pyx" => Some(PySourceType::Cython),
        "py" => Some(PySourceType::CythonPure),
        "pxd" => Some(PySourceType::CythonDefinition),
        "pxi" => Some(PySourceType::CythonInclude),
        _ => None,
    }
}

/// Collects corpus-relative paths, sorted, using `/` separators on every platform.
pub(super) fn collect(
    root: &Path,
    directories: &[&str],
    extensions: &[&str],
) -> Result<Vec<String>> {
    let mut paths = Vec::new();

    for directory in directories {
        let absolute = root.join(directory);
        if !absolute.is_dir() {
            bail!(
                "the Cython corpus at {} is missing the `{directory}` directory",
                root.display()
            );
        }

        for entry in WalkDir::new(&absolute).sort_by_file_name() {
            let entry = entry.with_context(|| format!("failed to walk {}", absolute.display()))?;
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
            let Some(extension) = path.extension().and_then(OsStr::to_str) else {
                continue;
            };
            if (!extensions.is_empty() && !extensions.contains(&extension))
                || source_type(path).is_none()
            {
                continue;
            }

            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            let Some(relative) = relative.to_str() else {
                continue;
            };
            paths.push(relative.replace('\\', "/"));
        }
    }

    paths.sort_unstable();
    Ok(paths)
}

/// The first syntax error reported for a corpus file, or `None` if it parses cleanly.
///
/// The Cython language level comes from each file's own leading `# cython: language_level=...`
/// directive, which the parser scans for itself. Files without a directive fall back to level 3.
/// The upstream test runner's default is level 2, but its `-3` option supplies a different context.
/// This descriptive parse pass does not infer that context from the absence of a directive.
fn first_parse_error(source: &str, source_type: PySourceType) -> Option<String> {
    let options =
        ParseOptions::from(source_type).with_target_version(PythonVersion::latest_preview());

    parse_unchecked(source, options)
        .errors()
        .first()
        .map(|error| error.error.to_string())
}

/// Counts the `StmtCOpaque` nodes a parse produced.
///
/// The node keeps Python 2 syntax as source text, so none may appear in a file Ruff targets.
struct OpaqueCounter<'a> {
    source: &'a str,
    count: usize,
    /// How often each kind of construct was swallowed, keyed by the opening words of the
    /// swallowed line. This says which grammar gap to close next.
    kinds: BTreeMap<String, usize>,
}

impl<'a> OpaqueCounter<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            count: 0,
            kinds: BTreeMap::new(),
        }
    }

    /// Names the construct an opaque node stands for, using the first two words of the line it
    /// swallowed. Two words are enough to tell `cdef class` from `cdef extern` from a plain
    /// `cdef`, while still collapsing the thousands of distinct declarations into a few buckets.
    fn kind(&self, range: TextRange) -> String {
        let text = self
            .source
            .get(range.start().to_usize()..range.end().to_usize());
        let line = text.unwrap_or("").lines().next().unwrap_or("");

        let mut words = line.split_whitespace();
        let mut kind = words.next().unwrap_or("?").to_string();
        if let Some(second) = words.next()
            && second.chars().all(|c| c.is_alphanumeric() || c == '_')
        {
            kind.push(' ');
            kind.push_str(second);
        }
        kind
    }
}

impl<'a> SourceOrderVisitor<'a> for OpaqueCounter<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let Stmt::COpaque(opaque) = stmt {
            self.count += 1;
            *self.kinds.entry(self.kind(opaque.range)).or_default() += 1;
        }
        walk_stmt(self, stmt);
    }
}

/// Counts the opaque nodes in `source`, bucketed by the construct each one swallowed.
fn opaque_nodes(source: &str, source_type: PySourceType) -> (usize, BTreeMap<String, usize>) {
    let options =
        ParseOptions::from(source_type).with_target_version(PythonVersion::latest_preview());

    let parsed = parse_unchecked(source, options);
    let Mod::Module(module) = parsed.syntax() else {
        return (0, BTreeMap::new());
    };

    let mut counter = OpaqueCounter::new(source);
    for stmt in &module.body {
        counter.visit_stmt(stmt);
    }
    (counter.count, counter.kinds)
}

/// Supported inputs must parse without errors or opaque fallback nodes.
pub(super) fn supported_failure(source: &str, source_type: PySourceType) -> Option<String> {
    first_parse_error(source, source_type).or_else(|| {
        let (count, _) = opaque_nodes(source, source_type);
        (count > 0).then(|| format!("{count} opaque node(s)"))
    })
}

/// Returns `true` if `source` is Cython source that Ruff does not target, because Cython itself
/// reads it as Python 2.
///
/// A leading `# cython: language_level=` directive settles it. Without one, the file inherits the
/// default of whichever Cython test suite it belongs to.
pub(super) fn is_language_level_two(path: &str, source: &str) -> bool {
    // An explicit `language_level=2` is the only level this parser rejects outright.
    if check_language_level(source).is_err() {
        return true;
    }

    // `check_language_level` accepts both a file that asked for level 3 and a file that asked for
    // nothing, and only the second inherits the suite default.
    let declares_level = source
        .lines()
        .take_while(|line| line.trim_start().starts_with('#') || line.trim().is_empty())
        .any(|line| line.contains("language_level"));

    !declares_level
        && LANGUAGE_LEVEL_TWO_ROOTS
            .iter()
            .any(|root| path.starts_with(root))
}

/// The outcome of parsing every file in a corpus selection, keyed by corpus-relative path.
type Outcomes = BTreeMap<String, Option<String>>;

fn parse_all(root: &Path, paths: &[String]) -> Result<Outcomes> {
    let mut outcomes = Outcomes::new();

    for path in paths {
        let absolute = root.join(path);
        let Some(source_type) = source_type(&absolute) else {
            continue;
        };

        let bytes = fs::read(&absolute)
            .with_context(|| format!("failed to read {}", absolute.display()))?;

        // A handful of Cython test files are stored in legacy encodings. Ruff only parses UTF-8,
        // so a decoding failure is recorded like any other failure instead of aborting the run.
        let outcome = match String::from_utf8(bytes) {
            Ok(source) => first_parse_error(&source, source_type),
            Err(_) => Some("source is not valid UTF-8".to_string()),
        };

        outcomes.insert(path.clone(), outcome);
    }

    Ok(outcomes)
}

/// An expected diagnostic recorded in a `tests/errors` file's trailing `_ERRORS` string.
struct ExpectedDiagnostic {
    message: String,
}

impl ExpectedDiagnostic {
    fn is_syntax(&self) -> bool {
        CYTHON_SYNTAX_DIAGNOSTICS
            .iter()
            .any(|pattern| self.message.contains(pattern))
    }
}

/// Extracts the `line:column: message` entries from the `_ERRORS` string that Cython's negative
/// tests end with.
fn expected_diagnostics(source: &str) -> Vec<ExpectedDiagnostic> {
    let Some(start) = source.find("_ERRORS") else {
        return Vec::new();
    };

    source[start..]
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let (line_number, rest) = line.split_once(':')?;
            let (column, message) = rest.split_once(':')?;
            if line_number.is_empty() || !line_number.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            if column.is_empty() || !column.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            Some(ExpectedDiagnostic {
                message: message.trim().to_string(),
            })
        })
        .collect()
}

/// Prints, for Cython's negative tests, how Cython rejects each file (while parsing or later,
/// judged from the wording of its expected diagnostics) against whether Ruff reports a parse
/// error.
fn report_error_tests(root: &Path) -> Result<()> {
    let paths = collect(root, &[ERROR_ROOT], POSITIVE_EXTENSIONS)?;

    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for path in &paths {
        let absolute = root.join(path);
        let Some(source_type) = source_type(&absolute) else {
            continue;
        };
        let Ok(source) = fs::read_to_string(&absolute) else {
            continue;
        };

        let diagnostics = expected_diagnostics(&source);
        let cython = if diagnostics.is_empty() {
            "none"
        } else if diagnostics.iter().any(ExpectedDiagnostic::is_syntax) {
            "syntax"
        } else {
            "semantic"
        };
        let ruff = if first_parse_error(&source, source_type).is_some() {
            "error"
        } else {
            "ok"
        };
        *counts.entry((cython, ruff)).or_default() += 1;
    }

    println!();
    println!("negative tests ({ERROR_ROOT}), by how Cython and Ruff reject them:");
    for ((cython, ruff), count) in &counts {
        println!("{count:>6}  cython={cython} ruff={ruff}");
    }

    Ok(())
}

/// Prints pass rates, opaque nodes and the most frequent parse errors, including baseline exclusions.
/// The baseline gate checks supported files separately.
pub(super) fn report(root: &Path) -> Result<()> {
    let mut extension_totals: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut messages: HashMap<String, usize> = HashMap::new();
    let mut total = 0usize;
    let mut parsed = 0usize;

    println!(
        "{:<24} {:>7} {:>7} {:>9}",
        "directory", "parsed", "total", "rate"
    );

    let mut directories: Vec<&str> = POSITIVE_ROOTS.to_vec();
    directories.push(ERROR_ROOT);

    for directory in directories {
        let extensions: Vec<&str> = POSITIVE_EXTENSIONS
            .iter()
            .chain(INCLUDE_EXTENSIONS)
            .copied()
            .collect();
        let paths = collect(root, &[directory], &extensions)?;
        let outcomes = parse_all(root, &paths)?;

        let directory_total = outcomes.len();
        let mut directory_parsed = 0usize;

        for (path, outcome) in &outcomes {
            let extension = Path::new(path)
                .extension()
                .and_then(OsStr::to_str)
                .unwrap_or("");
            let entry = extension_totals.entry(extension.to_string()).or_default();
            entry.1 += 1;

            match outcome {
                Some(message) => *messages.entry(message.clone()).or_default() += 1,
                None => {
                    entry.0 += 1;
                    directory_parsed += 1;
                }
            }
        }

        // `tests/errors` is reported for context but excluded from the headline rate: its files
        // are supposed to be rejected by Cython, so a parse failure there is not necessarily a bug.
        if directory != ERROR_ROOT {
            total += directory_total;
            parsed += directory_parsed;
        }

        println!(
            "{directory:<24} {directory_parsed:>7} {directory_total:>7} {:>8.1}%{}",
            rate(directory_parsed, directory_total),
            if directory == ERROR_ROOT {
                "  (negative tests, excluded from the total)"
            } else {
                ""
            }
        );
    }

    println!();
    println!(
        "{:<24} {:>7} {:>7} {:>9}",
        "extension", "parsed", "total", "rate"
    );
    for (extension, (extension_parsed, extension_total)) in &extension_totals {
        println!(
            "{:<24} {extension_parsed:>7} {extension_total:>7} {:>8.1}%",
            format!(".{extension}"),
            rate(*extension_parsed, *extension_total)
        );
    }

    println!();
    println!(
        "positive corpus: {parsed}/{total} parsed ({:.1}%)",
        rate(parsed, total)
    );

    let mut opaque_total = 0usize;
    let mut opaque_files = 0usize;
    let mut opaque_level_two = 0usize;
    let mut opaque_level_two_files = 0usize;
    let mut opaque_kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut opaque_paths: Vec<(String, usize)> = Vec::new();
    let extensions: Vec<&str> = POSITIVE_EXTENSIONS
        .iter()
        .chain(INCLUDE_EXTENSIONS)
        .copied()
        .collect();
    for path in collect(root, POSITIVE_ROOTS, &extensions)? {
        let absolute = root.join(&path);
        let Some(source_type) = source_type(&absolute) else {
            continue;
        };
        let Ok(source) = fs::read_to_string(&absolute) else {
            continue;
        };

        let (count, kinds) = opaque_nodes(&source, source_type);
        if count == 0 {
            continue;
        }

        if is_language_level_two(&path, &source) {
            opaque_level_two += count;
            opaque_level_two_files += 1;
            continue;
        }

        opaque_total += count;
        opaque_files += 1;
        opaque_paths.push((path, count));
        for (kind, kind_count) in kinds {
            *opaque_kinds.entry(kind).or_default() += kind_count;
        }
    }

    println!("opaque nodes: {opaque_total} in {opaque_files} file(s)");
    println!(
        "excluded: {opaque_level_two} opaque node(s) in {opaque_level_two_files} file(s) \
         under the explicit-Python-2 or default-language-level eligibility policy"
    );

    if !opaque_paths.is_empty() {
        println!();
        println!("files with opaque nodes:");
        for (path, count) in &opaque_paths {
            println!("{count:>6}  {path}");
        }
    }

    let mut ranked_kinds: Vec<(&String, &usize)> = opaque_kinds.iter().collect();
    ranked_kinds.sort_by(|(left_kind, left_count), (right_kind, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_kind.cmp(right_kind))
    });

    println!();
    println!("statements kept as opaque nodes:");
    for (kind, count) in ranked_kinds.iter().take(15) {
        println!("{count:>6}  {kind}");
    }

    let mut ranked: Vec<(&String, &usize)> = messages.iter().collect();
    ranked.sort_by(|(left_message, left_count), (right_message, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_message.cmp(right_message))
    });

    println!();
    println!("most frequent first parse errors:");
    for (message, count) in ranked.iter().take(25) {
        println!("{count:>6}  {message}");
    }

    report_error_tests(root)?;

    Ok(())
}

fn rate(parsed: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "corpus sizes are far below the precision limit of `f64`"
    )]
    {
        parsed as f64 * 100.0 / total as f64
    }
}
