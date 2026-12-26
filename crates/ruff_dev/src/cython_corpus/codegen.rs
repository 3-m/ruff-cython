//! Checks that every Cython file Ruff targets survives parse, generate and reparse with an
//! unchanged tree, since autofixes are built on the generator.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use ruff_python_ast::comparable::ComparableStmt;
use ruff_python_ast::{Mod, PySourceType, PythonVersion, Stmt};
use ruff_python_codegen::{Generator, Stylist};
use ruff_python_parser::{ParseOptions, Parsed, parse_unchecked};

use super::baseline::{Baseline, Expectation, validate_exclusion};
use super::parser::{is_language_level_two, source_type, supported_failure};

fn parse(source: &str, source_type: PySourceType) -> Parsed<Mod> {
    let options =
        ParseOptions::from(source_type).with_target_version(PythonVersion::latest_preview());
    parse_unchecked(source, options)
}

/// Unparses a whole module, one top-level statement at a time.
pub(super) fn generate(module: &[Stmt], stylist: &Stylist) -> String {
    let mut generated = String::new();
    for stmt in module {
        generated.push_str(&Generator::from(stylist).stmt(stmt));
        generated.push_str(stylist.line_ending().as_str());
    }
    generated
}

/// Why a file did not round-trip, or `None` when it did.
pub(super) fn round_trip_failure(
    source: &str,
    source_type: PySourceType,
) -> Option<GenerationFailure> {
    let parsed = parse(source, source_type);
    let Mod::Module(module) = parsed.syntax() else {
        return Some(GenerationFailure::new(
            "input_module",
            "input did not parse as a module".into(),
        ));
    };

    let stylist = Stylist::from_tokens(parsed.tokens(), source);
    let generated = generate(&module.body, &stylist);

    let regenerated = parse(&generated, source_type);
    if let Some(error) = regenerated.errors().first() {
        return Some(GenerationFailure::new(
            "generated_parse",
            format!("the generated source does not parse: {}", error.error),
        ));
    }
    let Mod::Module(reparsed) = regenerated.syntax() else {
        return Some(GenerationFailure::new(
            "generated_module",
            "the generated source did not reparse as a module".into(),
        ));
    };

    let before: Vec<ComparableStmt> = module.body.iter().map(ComparableStmt::from).collect();
    let after: Vec<ComparableStmt> = reparsed.body.iter().map(ComparableStmt::from).collect();

    if before == after {
        return None;
    }

    // Report the first statement that differs rather than two whole trees: the trees are large and
    // the first difference is what identifies the construct that is unparsed wrongly.
    for (index, (original, round_tripped)) in before.iter().zip(&after).enumerate() {
        if original != round_tripped {
            let generated_stmt = Generator::from(&stylist).stmt(&module.body[index]);
            return Some(GenerationFailure::new(
                &format!("statement_changed:{index}"),
                format!(
                    "statement {index} changed; generated: {}",
                    generated_stmt.replace('\n', "\\n")
                ),
            ));
        }
    }

    Some(GenerationFailure::new(
        "module_shape",
        format!(
            "the module changed shape: {} statement(s) before, {} after",
            before.len(),
            after.len()
        ),
    ))
}

#[derive(Debug)]
pub(super) struct GenerationFailure {
    key: String,
    detail: String,
}

impl GenerationFailure {
    fn new(key: &str, detail: String) -> Self {
        Self {
            key: key.into(),
            detail,
        }
    }
}

#[derive(Debug)]
enum Failure {
    Input(String),
    Generation(GenerationFailure),
}

fn matches_expectation(expected: Option<&str>, failure: Option<&Failure>) -> bool {
    match failure {
        None => expected.is_none(),
        Some(Failure::Generation(failure)) => Some(failure.key.as_str()) == expected,
        Some(Failure::Input(_)) => false,
    }
}

/// Every supported member contributes an outcome, including files that no longer parse.
fn round_trip_all(root: &Path, baseline: &Baseline) -> Result<BTreeMap<String, Option<Failure>>> {
    let mut outcomes = BTreeMap::new();

    for (path, expectation) in &baseline.files {
        let absolute = root.join(path);
        let bytes = fs::read(&absolute)
            .with_context(|| format!("failed to read baseline input {}", absolute.display()))?;
        if !matches!(expectation, Expectation::Supported { .. }) {
            validate_exclusion(path, &bytes, expectation)?;
            continue;
        }
        let source_type = source_type(&absolute).context("unsupported baseline extension")?;
        let source = String::from_utf8(bytes)
            .with_context(|| format!("{path}: supported input is not UTF-8"))?;
        if is_language_level_two(path, &source) {
            outcomes.insert(
                path.clone(),
                Some(Failure::Input(
                    "supported input became Python 2".to_string(),
                )),
            );
            continue;
        }

        let failure = if let Some(error) = supported_failure(&source, source_type) {
            Some(Failure::Input(error))
        } else {
            round_trip_failure(&source, source_type).map(Failure::Generation)
        };
        outcomes.insert(path.clone(), failure);
    }

    Ok(outcomes)
}

/// Prints the fixed-denominator round-trip rate. Known generation failures must match the baseline's
/// failure key; they never excuse an input parse regression.
pub(super) fn report(root: &Path, baseline: &Baseline) -> Result<bool> {
    let outcomes = round_trip_all(root, baseline)?;
    let total = outcomes.len();
    let passing = outcomes
        .values()
        .filter(|failure| failure.is_none())
        .count();

    println!("legacy AST round-trip: {passing}/{total} files");
    println!(
        "excluded from the legacy AST selection: {} files",
        baseline.files.len() - total
    );
    let mut ok = true;
    for (path, failure) in &outcomes {
        let expected = match baseline.files.get(path) {
            Some(Expectation::Supported { codegen_failure }) => codegen_failure.as_deref(),
            _ => None,
        };
        match failure {
            Some(failure) => {
                let known = matches_expectation(expected, Some(failure));
                ok &= known;
                let marker = if known { " (known)" } else { "" };
                let (category, message) = match failure {
                    Failure::Input(message) => ("input", message),
                    Failure::Generation(failure) => ("generation", &failure.detail),
                };
                println!("  {path}{marker}: {category}: {message}");
                if !known {
                    let actual = match failure {
                        Failure::Input(_) => "input_failure",
                        Failure::Generation(failure) => &failure.key,
                    };
                    println!("    expected key: {expected:?}; actual key: {actual}");
                }
            }

            None if expected.is_some() => {
                ok = false;
                println!(
                    "  {path}: expected key: {expected:?}; actual: success; review the baseline"
                );
            }
            None => {}
        }
    }

    Ok(ok)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use anyhow::Result;
    use tempfile::TempDir;

    use super::*;
    use crate::cython_corpus::baseline::{Baseline, Expectation};
    use crate::cython_corpus::parser::POSITIVE_ROOTS;

    fn fixture(source: &[u8]) -> Result<(TempDir, Baseline)> {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        fs::create_dir_all(&target)?;
        let directory = tempfile::Builder::new()
            .prefix("cython-corpus-")
            .tempdir_in(target)?;
        for root in POSITIVE_ROOTS {
            fs::create_dir_all(directory.path().join(root))?;
        }
        fs::write(directory.path().join("tests/run/example.py"), source)?;
        let baseline = Baseline {
            revision: "0".repeat(40),
            mandatory: None,
            files: BTreeMap::from([(
                "tests/run/example.py".into(),
                Expectation::Supported {
                    codegen_failure: None,
                },
            )]),
        };
        Ok((directory, baseline))
    }

    #[test]
    fn supported_file_round_trips() -> Result<()> {
        let (directory, baseline) = fixture(b"# cython: language_level=3\nx = 1\n")?;
        assert!(report(directory.path(), &baseline)?);
        Ok(())
    }

    #[test]
    fn newly_failing_parse_does_not_shrink_denominator() -> Result<()> {
        let (directory, baseline) = fixture(b"# cython: language_level=3\nx = (\n")?;
        let outcomes = round_trip_all(directory.path(), &baseline)?;
        assert_eq!(outcomes.len(), 1);
        assert!(matches!(
            outcomes.get("tests/run/example.py"),
            Some(Some(Failure::Input(_)))
        ));
        assert!(!report(directory.path(), &baseline)?);
        Ok(())
    }

    #[test]
    fn missing_supported_file_fails() -> Result<()> {
        let (directory, baseline) = fixture(b"# cython: language_level=3\nx = 1\n")?;
        fs::remove_file(directory.path().join("tests/run/example.py"))?;
        assert!(baseline.validate_membership(directory.path()).is_err());
        assert!(report(directory.path(), &baseline).is_err());
        Ok(())
    }

    #[test]
    fn unreadable_supported_file_fails() -> Result<()> {
        let (directory, baseline) = fixture(b"# cython: language_level=3\nx = 1\n")?;
        let path = directory.path().join("tests/run/example.py");
        fs::remove_file(&path)?;
        // Reading a directory fails even when tests run with elevated permissions.
        fs::create_dir(path)?;
        assert!(report(directory.path(), &baseline).is_err());
        Ok(())
    }

    #[test]
    fn undecodable_supported_file_fails() -> Result<()> {
        let (directory, baseline) = fixture(b"\xff")?;
        assert!(report(directory.path(), &baseline).is_err());
        Ok(())
    }

    #[test]
    fn invalid_generated_output_fails() {
        let failure = Failure::Generation(GenerationFailure::new(
            "generated_parse",
            "invalid output".into(),
        ));
        assert!(!matches_expectation(None, Some(&failure)));
    }

    #[test]
    fn known_generator_failure_does_not_excuse_changed_failures() {
        let failure = Failure::Generation(GenerationFailure::new(
            "generated_parse",
            "invalid output".into(),
        ));
        assert!(matches_expectation(Some("generated_parse"), Some(&failure)));
        assert!(!matches_expectation(
            Some("generated_parse"),
            Some(&Failure::Input("parse error".into()))
        ));
        assert!(!matches_expectation(Some("generated_parse"), None));
    }

    #[test]
    fn changed_generator_diagnostic_requires_review() {
        let failure = Failure::Generation(GenerationFailure::new(
            "generated_parse",
            "invalid output".into(),
        ));
        assert!(!matches_expectation(
            Some("statement_changed:9"),
            Some(&failure)
        ));
    }

    #[test]
    fn invalid_cdef_in_python_input_fails() -> Result<()> {
        let (directory, baseline) = fixture(b"# cython: language_level=3\ncdef int x\n")?;
        assert!(!report(directory.path(), &baseline)?);
        Ok(())
    }

    #[test]
    fn supported_file_cannot_become_python_two() -> Result<()> {
        let (directory, baseline) = fixture(b"# cython: language_level=2\nx = 1\n")?;
        assert!(!report(directory.path(), &baseline)?);
        Ok(())
    }

    #[test]
    fn unlisted_file_fails() -> Result<()> {
        let (directory, baseline) = fixture(b"# cython: language_level=3\nx = 1\n")?;
        fs::write(directory.path().join("tests/run/added.pyx"), "")?;
        assert!(baseline.validate_membership(directory.path()).is_err());
        Ok(())
    }
}
