//! Independent Cython compilation of a fixed, contextual selection, before and after transforms.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use ruff_linter::cython_companion::{
    CompanionSource, ContextualCompanionSource, CythonIncluderMap, DISK_COMPANION_SOURCE,
};
use ruff_linter::linter::{ParseSource, lint_fix, lint_only};
use ruff_linter::settings::LinterSettings;
use ruff_linter::settings::flags::Noqa;
use ruff_linter::settings::types::UnsafeFixes;
use ruff_linter::source_kind::SourceKind;
use ruff_python_ast::{Mod, PySourceType};
use ruff_python_codegen::Stylist;
use ruff_python_formatter::{PyFormatOptions, format_module_source};
use ruff_python_parser::{ParseOptions, parse};
use ruff_text_size::Ranged;
use serde::Serialize;
use serde_json::{Value, json};

use super::baseline::{Baseline, git};
use super::codegen::{generate, round_trip_failure};
use super::parser::{POSITIVE_ROOTS, source_type, supported_failure};

#[derive(Debug, Default, Serialize)]
struct Counts {
    discovered: usize,
    selected: usize,
    processed: usize,
}

fn transform(
    source: &str,
    source_type: PySourceType,
    path: &Path,
    stage: &str,
    companion_source: &dyn CompanionSource,
) -> Result<String> {
    if let Some(error) = supported_failure(source, source_type) {
        bail!("input parse: {error}");
    }
    let output = match stage {
        "formatted" => {
            let options = PyFormatOptions::from_source_type(source_type);
            let formatted = format_module_source(source, options.clone())?;
            let repeated = format_module_source(formatted.as_code(), options)?;
            ensure!(
                formatted.as_code() == repeated.as_code(),
                "formatting did not converge"
            );
            formatted.into_code()
        }
        "generated" => {
            if let Some(failure) = round_trip_failure(source, source_type) {
                bail!("generator AST round-trip failed: {failure:?}");
            }
            let parsed = parse(source, ParseOptions::from(source_type))?;
            let Mod::Module(module) = parsed.syntax() else {
                bail!("input is not a module");
            };
            // File-level Cython directives are comments, not part of the generated AST.
            let prefix = module
                .body
                .first()
                .map_or(source, |statement| &source[..statement.start().to_usize()]);
            let generated = generate(&module.body, &Stylist::from_tokens(parsed.tokens(), source));
            format!("{prefix}{generated}")
        }
        "fixed" => {
            let settings = LinterSettings::default();
            let source = SourceKind::Python {
                code: source.into(),
                source_type,
            };
            let fixed = lint_fix(
                path,
                None,
                Noqa::Enabled,
                UnsafeFixes::Disabled,
                &settings,
                &source,
                source_type,
                companion_source,
            )?;
            let repeated = lint_fix(
                path,
                None,
                Noqa::Enabled,
                UnsafeFixes::Disabled,
                &settings,
                &fixed.transformed,
                source_type,
                companion_source,
            )?;
            ensure!(
                fixed.transformed.source_code() == repeated.transformed.source_code(),
                "safe fixes did not converge"
            );
            fixed.transformed.source_code().to_string()
        }
        _ => bail!("unknown transform: {stage}"),
    };
    if let Some(error) = supported_failure(&output, source_type) {
        bail!("transformed parse: {error}");
    }
    Ok(output)
}

fn verify_dependency(depfile: &Path, source: &Path, directory: &Path) -> Result<()> {
    let dependencies = fs::read_to_string(depfile)
        .with_context(|| format!("cannot read compiler dependencies: {}", depfile.display()))?;
    // Cython's pinned write_depfile emits one path per continuation line and escapes spaces.
    let mut dependencies = dependencies.lines();
    ensure!(
        dependencies
            .next()
            .is_some_and(|header| header.ends_with(": \\")),
        "invalid Cython dependency file"
    );
    let source = fs::canonicalize(source)?;
    for dependency in dependencies {
        let dependency = dependency
            .strip_prefix("  ")
            .context("invalid Cython dependency entry")?;
        let dependency = dependency
            .strip_suffix(" \\")
            .unwrap_or(dependency)
            .replace("\\ ", " ");
        let path = directory.join(dependency);
        if fs::canonicalize(&path)
            .with_context(|| format!("cannot resolve compiler dependency: {}", path.display()))?
            == source
        {
            return Ok(());
        }
    }
    bail!(
        "selected input {} is not used by the compiler entrypoint",
        source.display()
    )
}

/// Never run setup.py or test modules. The pinned compiler translates source to C/C++; it does not
/// build extensions or establish runtime equivalence. Every stage uses the same include context.
pub(super) fn report(
    root: &Path,
    baseline: &Baseline,
    python: &Path,
    output: &Path,
) -> Result<bool> {
    let selection = baseline
        .mandatory
        .as_ref()
        .context("baseline has no mandatory selection")?;
    ensure!(
        git(root, &["status", "--porcelain", "--untracked-files=all"])?
            .trim()
            .is_empty(),
        "compiler checkout must be completely clean"
    );
    fs::create_dir(output).context("validation output directory must not already exist")?;
    let output = fs::canonicalize(output)?;
    let root = fs::canonicalize(root)?;
    let staged = output.join("sources");
    fs::create_dir(&staged)?;
    let mut roots = POSITIVE_ROOTS.to_vec();
    roots.extend(["tests/testsupport", "tests/buffers"]);
    let mut args = vec!["ls-tree", "-rz", "--name-only", "HEAD", "--"];
    args.extend_from_slice(&roots);
    for path in git(&root, &args)?.split_terminator('\0') {
        let from = root.join(path);
        ensure!(
            !fs::symlink_metadata(&from)?.file_type().is_symlink(),
            "symlink in corpus: {path}"
        );
        let to = staged.join(path);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from, to)?;
    }
    for include in &selection.include_dirs {
        ensure!(
            staged.join(include).is_dir(),
            "missing include directory: {include}"
        );
    }
    let mut outcomes = Vec::new();
    let mut counts: BTreeMap<String, Counts> = BTreeMap::new();
    for path in baseline.files.keys() {
        let extension = Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");
        let count = counts.entry(extension.into()).or_default();
        count.discovered += 1;
        count.selected += usize::from(selection.files.contains_key(path));
    }
    let mut passed = 0;
    for (index, (path, context)) in selection.files.iter().enumerate() {
        let source_type = source_type(Path::new(path)).context("unknown source type")?;
        let source_path = staged.join(path);
        let source = fs::read_to_string(&source_path)?;
        let extension = Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");
        let artifacts = output.join(index.to_string());
        fs::create_dir(&artifacts)?;
        let includers = CythonIncluderMap::from_paths(&[staged.join(&context.entrypoint)]);
        let companions = ContextualCompanionSource::new(&DISK_COMPANION_SOURCE, &includers);
        let lint = lint_only(
            &source_path,
            None,
            &LinterSettings::default(),
            Noqa::Enabled,
            &SourceKind::Python {
                code: source.clone(),
                source_type,
            },
            source_type,
            ParseSource::None,
            &companions,
        );
        let diagnostics: Vec<Value> = lint.diagnostics.iter().map(|diagnostic| json!({
            "rule": diagnostic.name(),
            "fix_applicability": diagnostic.fix().map(|fix| format!("{:?}", fix.applicability())),
        })).collect();
        let mut stages = BTreeMap::new();
        let mut ok = true;
        for stage in ["original", "formatted", "generated", "fixed"] {
            let transformed = if stage == "original" {
                Ok(source.clone())
            } else {
                transform(&source, source_type, &source_path, stage, &companions)
            };
            let transformed = match transformed {
                Ok(source) => source,
                Err(error) => {
                    ok = false;
                    println!("{path}: {stage}: {error:#}");
                    stages.insert(stage, json!({"transform_error": format!("{error:#}")}));
                    continue;
                }
            };
            fs::write(&source_path, &transformed)?;
            fs::write(artifacts.join(format!("{stage}.{extension}")), &transformed)?;
            let mut command = Command::new(python);
            command
                .env("PYTHONDONTWRITEBYTECODE", "1")
                .arg("-B")
                .arg(root.join("cython.py"))
                .arg("-3")
                .arg("--depfile")
                .current_dir(&staged);
            if context.cpp {
                command.arg("--cplus");
            }
            for directory in &selection.include_dirs {
                command.arg("-I").arg(staged.join(directory));
            }
            let generated_file =
                artifacts.join(format!("{stage}.{}", if context.cpp { "cpp" } else { "c" }));
            command
                .arg("--output-file")
                .arg(&generated_file)
                .arg(staged.join(&context.entrypoint));
            let invocation = format!("{command:?}");
            let compiled = command
                .output()
                .context("failed to start pinned Cython compiler")?;
            fs::write(artifacts.join(format!("{stage}.stdout")), &compiled.stdout)?;
            fs::write(artifacts.join(format!("{stage}.stderr")), &compiled.stderr)?;
            let success = compiled.status.success() && generated_file.is_file();
            let dependency_error = if success {
                verify_dependency(
                    &generated_file.with_extension(if context.cpp { "cpp.dep" } else { "c.dep" }),
                    &source_path,
                    &staged,
                )
                .err()
                .map(|error| format!("{error:#}"))
            } else {
                None
            };
            let selected_input_used = success && dependency_error.is_none();
            ok &= selected_input_used;
            println!(
                "{path}: {stage}: compiler {}",
                if success { "passed" } else { "FAILED" }
            );
            if let Some(error) = &dependency_error {
                println!("{path}: {stage}: {error}");
            }
            stages.insert(
                stage,
                json!({
                    "command": invocation,
                    "compiler_success": success,
                    "compiler_exit_code": compiled.status.code(),
                    "generated_file_exists": generated_file.is_file(),
                    "selected_input_used": selected_input_used,
                    "dependency_error": dependency_error,
                    "ruff_parse_error": supported_failure(&transformed, source_type),
                }),
            );
            fs::write(&source_path, &source)?;
        }
        passed += usize::from(ok);
        counts.entry(extension.into()).or_default().processed += 1;
        outcomes.push(json!({
            "path": path, "entrypoint": context.entrypoint, "cpp": context.cpp,
            "reason": context.reason, "diagnostics": diagnostics, "stages": stages,
            "passed": ok, "artifacts": index.to_string(),
        }));
    }
    let legacy_codegen_failures: BTreeMap<_, _> = baseline
        .files
        .iter()
        .filter_map(|(path, expectation)| {
            if let super::baseline::Expectation::Supported {
                codegen_failure: Some(key),
            } = expectation
            {
                Some((path, key))
            } else {
                None
            }
        })
        .collect();
    let not_selected: Vec<_> = baseline
        .files
        .keys()
        .filter(|path| !selection.files.contains_key(*path))
        .collect();
    fs::write(
        output.join("report.json"),
        serde_json::to_vec_pretty(&json!({
            "cython_revision": baseline.revision,
            "ruff_revision": git(Path::new("."), &["rev-parse", "HEAD"])?.trim(),
            "ruff_worktree_status": git(Path::new("."), &["status", "--porcelain"])?,
            "python_executable": python,
            "language_level": selection.language_level,
            "include_dirs": selection.include_dirs,
            "rules": "LinterSettings::default; safe fixes only",
            "compiler_scope": "Cython translation to C/C++; no native build or runtime equivalence claim",
            "counts_by_extension": counts,
            "selected": selection.files.len(), "processed": outcomes.len(), "passed": passed,
            "not_selected": not_selected, "outcomes": outcomes,
            "legacy_codegen_failure_keys": legacy_codegen_failures,
        }))?,
    )?;
    println!(
        "mandatory compilation: {passed}/{} files; counts: {counts:?}",
        selection.files.len()
    );
    Ok(passed == selection.files.len())
}

/// Runs the pinned Cython compiler, with the checkout on `PYTHONPATH`.
pub(crate) fn pinned_cython(python: &Path, compiler_root: &Path) -> Command {
    let mut command = Command::new(python);
    command.env("PYTHONPATH", compiler_root);
    command
}

#[cfg(test)]
mod tests {
    use rayon::prelude::*;

    use super::*;

    fn checkout(files: &[(&str, &str)], compiler: &str) -> Result<tempfile::TempDir> {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        fs::create_dir_all(&target)?;
        let directory = tempfile::Builder::new()
            .prefix("context-gate-")
            .tempdir_in(target)?;
        let root = directory.path().join("checkout");
        fs::create_dir(&root)?;
        for directory in POSITIVE_ROOTS {
            fs::create_dir_all(root.join(directory))?;
        }
        for (path, source) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().context("fixture has no parent")?)?;
            fs::write(path, source)?;
        }
        fs::write(root.join("cython.py"), compiler)?;
        git(&root, &["init", "--quiet"])?;
        git(&root, &["add", "."])?;
        git(
            &root,
            &[
                "-c",
                "user.name=Corpus Test",
                "-c",
                "user.email=corpus@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "-m",
                "fixture",
            ],
        )?;
        Ok(directory)
    }

    fn fragment_baseline(root: &Path, selected: &str, entrypoint: &str) -> Result<Baseline> {
        Ok(serde_json::from_value(json!({
            "revision": git(root, &["rev-parse", "HEAD"])?.trim(),
            "files": {
                entrypoint: {"status": "supported"},
                selected: {"status": "default_language_level", "reason": "Legacy suite policy"},
            },
            "mandatory": {
                "language_level": 3, "include_dirs": ["tests/run"],
                "files": {selected: {
                    "entrypoint": entrypoint, "cpp": false, "reason": "Context regression",
                }},
            },
        }))?)
    }

    #[test]
    fn dependency_evidence_is_required_and_path_exact() -> Result<()> {
        let directory = checkout(
            &[
                ("tests/run/fragment.pxi", "value=1\n"),
                ("tests/run/other_fragment.pxi", "value=1\n"),
            ],
            "",
        )?;
        let root = directory.path().join("checkout");
        let selected = root.join("tests/run/fragment.pxi");
        let depfile = directory.path().join("generated.c.dep");
        assert!(verify_dependency(&depfile, &selected, &root).is_err());
        for invalid in [
            "not a dependency file\n",
            "generated.c: \\\n  tests/run/other_fragment.pxi\n",
        ] {
            fs::write(&depfile, invalid)?;
            assert!(verify_dependency(&depfile, &selected, &root).is_err());
        }
        for valid in [
            "generated.c: \\\n  tests/run/fragment.pxi\n",
            "generated.c: \\\r\n  tests/run/other_fragment.pxi \\\r\n  tests/run/fragment.pxi\r\n",
        ] {
            fs::write(&depfile, valid)?;
            verify_dependency(&depfile, &selected, &root)?;
        }
        Ok(())
    }

    #[test]
    fn generated_source_preserves_leading_directive_context() -> Result<()> {
        let header = "# cython: binding=True, annotation_typing=False\n# Context\n\n";
        for body in ["value=1\n", "@decorator\ndef f(): pass\n", ""] {
            let output = transform(
                &format!("{header}{body}"),
                PySourceType::Cython,
                Path::new("example.pyx"),
                "generated",
                &DISK_COMPANION_SOURCE,
            )?;
            assert!(output.starts_with(header), "{output:?}");
            if body.is_empty() {
                assert_eq!(output, header);
            } else if body.starts_with('@') {
                assert_eq!(output.matches("@decorator").count(), 1);
            }
        }
        Ok(())
    }

    #[test]
    fn unused_fragment_fails_even_when_compiler_succeeds() -> Result<()> {
        let directory = checkout(
            &[
                (
                    "tests/run/module.pyx",
                    "# include \"fragment.pxi\"\nvalue=1\n",
                ),
                ("tests/run/fragment.pxi", "value=1\n"),
            ],
            r#"# /// script
# requires-python = ">=3.9"
# ///
import pathlib
import sys

output = pathlib.Path(sys.argv[sys.argv.index("--output-file") + 1])
output.write_text("/* compiled */\n")
pathlib.Path(str(output) + ".dep").write_text(
    str(output) + ": \\\n  tests/run/module.pyx\n"
)
"#,
        )?;
        let root = directory.path().join("checkout");
        let baseline = fragment_baseline(&root, "tests/run/fragment.pxi", "tests/run/module.pyx")?;
        let output = directory.path().join("evidence");
        assert!(!report(&root, &baseline, Path::new("python3"), &output)?);
        let evidence: Value = serde_json::from_slice(&fs::read(output.join("report.json"))?)?;
        assert_eq!(evidence["selected"], 1);
        assert_eq!(evidence["processed"], 1);
        assert_eq!(evidence["passed"], 0);
        for stage in ["original", "formatted", "generated", "fixed"] {
            let outcome = &evidence["outcomes"][0]["stages"][stage];
            assert_eq!(outcome["compiler_success"], true);
            assert_eq!(outcome["selected_input_used"], false);
            assert!(
                outcome["dependency_error"]
                    .as_str()
                    .is_some_and(|error| error.contains("fragment.pxi"))
            );
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires CYTHON_SOURCE_ROOT pointing to the pinned Cython checkout"]
    fn pinned_compiler_context_fidelity() -> Result<()> {
        let compiler_root = fs::canonicalize(std::env::var("CYTHON_SOURCE_ROOT")?)?;
        let baseline = Baseline::read(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/cython_corpus/baseline.json"),
        )?;
        ensure!(
            git(&compiler_root, &["rev-parse", "HEAD"])?.trim() == baseline.revision,
            "CYTHON_SOURCE_ROOT must use the baseline's pinned revision"
        );
        let compiler = format!(
            r#"# /// script
# requires-python = ">=3.9"
# ///
import sys

sys.path.insert(0, {})
from Cython.Compiler.Main import main
main(command_line=1)
"#,
            serde_json::to_string(&compiler_root)?
        );
        let directory = checkout(
            &[
                (
                    "tests/run/module.pyx",
                    "include \"middle.pxi\"\nfrom middle cimport Number\ncdef Number number\n",
                ),
                (
                    "tests/run/middle.pxi",
                    "include \"fragments/part with space.pxi\"\n",
                ),
                ("tests/run/fragments/part with space.pxi", "value=1\n"),
                ("tests/run/middle.pxd", "from declaration cimport Number\n"),
                ("tests/run/declaration.pxd", "ctypedef int Number\n"),
                (
                    "tests/run/unrelated.pyx",
                    "# include \"fragments/part with space.pxi\"\n# from declaration cimport Number\nvalue=1\n",
                ),
                (
                    "tests/run/directives.py",
                    "# cython: binding=True, annotation_typing=False\nimport cython\ndef f(value: cython.int):\n    value = 'not an integer'\n    return value\n",
                ),
                (
                    "tests/run/default_directives.py",
                    "import cython\ndef f(value: cython.int):\n    value = 'not an integer'\n    return value\n",
                ),
                (
                    "tests/run/augmented.py",
                    "def f(value):\n    return value\n",
                ),
                ("tests/run/augmented.pxd", "cpdef int f(int value)\n"),
            ],
            &compiler,
        )?;
        let root = directory.path().join("checkout");
        for (index, (selected, entrypoint, expected)) in [
            (
                "tests/run/fragments/part with space.pxi",
                "tests/run/module.pyx",
                true,
            ),
            ("tests/run/declaration.pxd", "tests/run/module.pyx", true),
            (
                "tests/run/fragments/part with space.pxi",
                "tests/run/unrelated.pyx",
                false,
            ),
            (
                "tests/run/declaration.pxd",
                "tests/run/unrelated.pyx",
                false,
            ),
            ("tests/run/directives.py", "tests/run/directives.py", true),
            (
                "tests/run/default_directives.py",
                "tests/run/default_directives.py",
                false,
            ),
            ("tests/run/augmented.pxd", "tests/run/augmented.py", true),
        ]
        .into_iter()
        .enumerate()
        {
            let baseline = fragment_baseline(&root, selected, entrypoint)?;
            let output = directory.path().join(format!("evidence-{index}"));
            assert_eq!(
                report(&root, &baseline, Path::new("python3"), &output)?,
                expected,
                "{selected} through {entrypoint}"
            );
        }
        Ok(())
    }

    #[test]
    fn transformations_preserve_python_and_cython_modes() -> Result<()> {
        for (source, source_type) in [
            ("x=1\n", PySourceType::Python),
            ("cdef int x=1\n", PySourceType::Cython),
            ("cdef int x\n", PySourceType::CythonDefinition),
            ("x=1\n", PySourceType::CythonInclude),
            ("import cython\nx: cython.int=1\n", PySourceType::CythonPure),
        ] {
            for stage in ["formatted", "generated", "fixed"] {
                let output = transform(
                    source,
                    source_type,
                    Path::new("example.pyx"),
                    stage,
                    &DISK_COMPANION_SOURCE,
                )?;
                assert!(supported_failure(&output, source_type).is_none());
                if stage != "generated" {
                    assert_eq!(
                        output,
                        transform(
                            &output,
                            source_type,
                            Path::new("example.pyx"),
                            stage,
                            &DISK_COMPANION_SOURCE
                        )?
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn malformed_mandatory_input_is_not_skipped() {
        for stage in ["formatted", "generated", "fixed"] {
            assert!(
                transform(
                    "cdef int =\n",
                    PySourceType::Cython,
                    Path::new("broken.pyx"),
                    stage,
                    &DISK_COMPANION_SOURCE,
                )
                .is_err()
            );
        }
    }

    #[test]
    fn python_only_mode_still_rejects_c_declarations() {
        assert!(
            transform(
                "cdef int x\n",
                PySourceType::Python,
                Path::new("example.py"),
                "formatted",
                &DISK_COMPANION_SOURCE,
            )
            .is_err()
        );
    }

    #[test]
    fn safe_fix_path_actually_applies_python_fixes() -> Result<()> {
        let output = transform(
            "import os\nvalue = 1\n",
            PySourceType::Python,
            Path::new("example.py"),
            "fixed",
            &DISK_COMPANION_SOURCE,
        )?;
        assert_eq!(output, "value = 1\n");
        Ok(())
    }

    #[test]
    fn compiler_failure_retains_fragment_and_denominator() -> Result<()> {
        // Reading relative to the entrypoint catches accidental standalone fragment compilation.
        // This compiler double accepts the original but rejects the formatted fragment.
        let directory = checkout(
            &[
                ("tests/run/module.pyx", "include \"fragment.pxi\"\n"),
                ("tests/run/fragment.pxi", "value=1\n"),
            ],
            r#"# /// script
# requires-python = ">=3.9"
# ///
import pathlib
import sys

entrypoint = pathlib.Path(sys.argv[-1])
assert entrypoint.name == "module.pyx"
assert "-3" in sys.argv
fragment = entrypoint.with_name("fragment.pxi").read_text()
print(fragment)
if fragment == "value=1\n":
    output = pathlib.Path(sys.argv[sys.argv.index("--output-file") + 1])
    output.write_text("/* compiled */\n")
    pathlib.Path(str(output) + ".dep").write_text(
        str(output) + ": \\\n  tests/run/module.pyx \\\n  tests/run/fragment.pxi\n"
    )
raise SystemExit(0 if fragment == "value=1\n" else 1)
"#,
        )?;
        let root = directory.path().join("checkout");
        let baseline = fragment_baseline(&root, "tests/run/fragment.pxi", "tests/run/module.pyx")?;
        let output = directory.path().join("evidence");
        assert!(!report(&root, &baseline, Path::new("python3"), &output)?);
        let evidence: Value = serde_json::from_slice(&fs::read(output.join("report.json"))?)?;
        assert_eq!(evidence["selected"], 1);
        assert_eq!(evidence["processed"], 1);
        assert_eq!(evidence["passed"], 0);
        assert_eq!(
            evidence["outcomes"][0]["stages"]["original"]["compiler_success"],
            true
        );
        assert_eq!(
            evidence["outcomes"][0]["stages"]["formatted"]["compiler_success"],
            false
        );
        assert_eq!(
            fs::read_to_string(output.join("sources/tests/run/fragment.pxi"))?,
            "value=1\n"
        );
        assert!(report(&root, &baseline, Path::new("python3"), &output).is_err());
        Ok(())
    }

    /// Every fixture in the formatter's `cython/compiled` directory must compile with the pinned
    /// Cython before formatting, after formatting, and after safe fixes. Cython must also parse the
    /// formatted file to the same tree as the original, which catches formatted code that compiles
    /// but means something else. Ruff's own fixture tests cannot see these differences, because
    /// Ruff's syntax tree does not record them.
    #[test]
    #[ignore = "requires CYTHON_SOURCE_ROOT pointing to the pinned Cython checkout"]
    fn pinned_compiler_formatter_fixtures() -> Result<()> {
        let compiler_root = fs::canonicalize(std::env::var("CYTHON_SOURCE_ROOT")?)?;
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ruff_python_formatter/resources/test/fixtures/ruff/cython/compiled");
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        fs::create_dir_all(&target)?;
        let scratch = tempfile::Builder::new()
            .prefix("formatter-fixtures-")
            .tempdir_in(target)?;
        let tree_script = scratch.path().join("cython_tree.py");
        fs::write(&tree_script, super::super::CYTHON_TREE)?;

        // The comparison must report a change of meaning, or the check below proves nothing.
        let pointer = scratch.path().join("pointer.pyx");
        let function = scratch.path().join("function.pyx");
        fs::write(&pointer, "cdef int (*f)(int)\n")?;
        fs::write(&function, "cdef int *f(int)\n")?;
        let lenient = pinned_cython(Path::new("python3"), &compiler_root)
            .arg(&tree_script)
            .arg(&pointer)
            .arg(&function)
            .output()?;
        ensure!(
            !lenient.status.success(),
            "cython_tree.py did not report a changed declarator"
        );

        let unicode = scratch.path().join("unicode.pyx");
        let unicode_without_prefix = scratch.path().join("unicode_without_prefix.pyx");
        fs::write(
            &unicode,
            "def example():\n    cdef const char *value = u\"\\u0061\"\n    return <bytes>value\n",
        )?;
        fs::write(
            &unicode_without_prefix,
            "def example():\n    cdef const char *value = \"\\u0061\"\n    return <bytes>value\n",
        )?;
        let unicode_semantics = pinned_cython(Path::new("python3"), &compiler_root)
            .arg(&tree_script)
            .arg(&unicode)
            .arg(&unicode_without_prefix)
            .output()?;
        ensure!(
            !unicode_semantics.status.success(),
            "cython_tree.py did not report changed Unicode literal coercion semantics"
        );

        let mut paths: Vec<_> = fs::read_dir(&fixtures)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<_, _>>()?;
        paths.retain(|path| path.extension().is_some_and(|extension| extension == "pyx"));
        paths.sort();
        ensure!(!paths.is_empty(), "no fixtures in {}", fixtures.display());

        let mut failures = Vec::new();
        for path in &paths {
            let name = path.file_name().context("fixture has no name")?;
            let source = fs::read_to_string(path)?;
            let cplus = source.starts_with("# distutils: language = c++");
            for stage in ["original", "formatted", "fixed"] {
                let transformed = if stage == "original" {
                    source.clone()
                } else {
                    match transform(
                        &source,
                        PySourceType::Cython,
                        path,
                        stage,
                        &DISK_COMPANION_SOURCE,
                    ) {
                        Ok(transformed) => transformed,
                        Err(error) => {
                            failures.push(format!("{}: {stage}: {error:#}", name.display()));
                            continue;
                        }
                    }
                };
                if name == "unicode_string_coercion.pyx" && stage == "formatted" {
                    ensure!(
                        transformed.contains(r#"value = u"\u0061""#)
                            && transformed.contains(r#"value = u"\u0061b""#),
                        "formatter removed the Unicode prefix from a coercible literal"
                    );
                }
                let directory = scratch.path().join(stage);
                fs::create_dir_all(&directory)?;
                let staged = directory.join(name);
                fs::write(&staged, &transformed)?;
                let mut command = pinned_cython(Path::new("python3"), &compiler_root);
                command
                    .arg(compiler_root.join("cython.py"))
                    .arg("-3")
                    .arg("-o")
                    .arg(staged.with_extension(if cplus { "cpp" } else { "c" }))
                    .arg(&staged);
                if cplus {
                    command.arg("--cplus");
                }
                let compiled = command.output()?;
                if !compiled.status.success() {
                    failures.push(format!(
                        "{}: {stage}: Cython rejected it:\n{}",
                        name.display(),
                        String::from_utf8_lossy(&compiled.stderr)
                    ));
                }
            }

            let formatted = scratch.path().join("formatted").join(name);
            if formatted.is_file() {
                let compared = pinned_cython(Path::new("python3"), &compiler_root)
                    .arg(&tree_script)
                    .arg(path)
                    .arg(&formatted)
                    .output()?;
                if !compared.status.success() {
                    failures.push(format!(
                        "{}: formatting changed Cython's tree:\n{}{}",
                        name.display(),
                        String::from_utf8_lossy(&compared.stdout),
                        String::from_utf8_lossy(&compared.stderr)
                    ));
                }
            }
        }

        ensure!(failures.is_empty(), "{}", failures.join("\n"));
        Ok(())
    }

    const PINNED_CYTHON_REVISION: &str = "418acffa8c56b1b8767ab9993a5cdfb81d9e766f";

    struct Probe {
        id: String,
        area: String,
        path: String,
        ruff_accepts: bool,
        cython_accepts: bool,
        /// Whether Cython must accept the formatted output: the original's verdict, unless the
        /// record says `formatted=accept`.
        formatted_cython_accepts: bool,
        compiler_args: &'static [&'static str],
        source: String,
    }

    struct Outcome {
        failures: Vec<String>,
        formatted_compiled: bool,
        tree_compared: bool,
        self_check: Option<(std::path::PathBuf, String)>,
    }

    /// `(<area>/<path>, body)` of each support file.
    type SupportFiles = Vec<(String, String)>;

    fn has_extension(path: &str, extension: &str) -> bool {
        Path::new(path)
            .extension()
            .is_some_and(|actual| actual == extension)
    }

    /// Splits an alignment file into its `case` probes and `support` files, both keyed by
    /// `<area>/<path>`.
    fn parse_alignment(text: &str) -> Result<(Vec<Probe>, SupportFiles)> {
        let mut probes = Vec::new();
        let mut support = Vec::new();
        let mut expected = 0;
        for section in text
            .split_inclusive('\n')
            .fold(Vec::<String>::new(), |mut acc, line| {
                if line.starts_with("#@ ") {
                    acc.push(String::new());
                }
                if let Some(last) = acc.last_mut() {
                    last.push_str(line);
                }
                acc
            })
        {
            let (marker, body) = section.split_once('\n').context("section without body")?;
            let mut tokens = marker.trim_start_matches("#@ ").split_whitespace();
            let kind = tokens.next().context("empty marker")?;
            if kind == "cases" {
                expected = tokens.next().context("cases without count")?.parse()?;
                continue;
            }
            let id = tokens.next().context("marker without id")?.to_string();
            let (area, path) = id.split_once('/').context("id without area")?;
            if kind == "support" {
                support.push((id.clone(), body.to_string()));
                continue;
            }
            ensure!(kind == "case", "unknown marker {marker}");
            let tokens: Vec<_> = tokens.collect();
            let value = |key: &str| {
                tokens
                    .iter()
                    .find_map(|token| token.strip_prefix(key)?.strip_prefix('='))
            };
            let ruff_accepts = value("ruff") == Some("accept");
            let cython_accepts = value("cython") == Some("accept");
            let formatted = value("formatted");
            ensure!(
                formatted.is_none()
                    || (formatted == Some("accept") && ruff_accepts && !cython_accepts),
                "{id}: `formatted=` must be `accept` on a `ruff=accept cython=reject` record"
            );
            probes.push(Probe {
                area: area.to_string(),
                path: path.to_string(),
                ruff_accepts,
                cython_accepts,
                formatted_cython_accepts: cython_accepts || formatted.is_some(),
                compiler_args: if value("mode") == Some("cpp") {
                    &["--cplus"]
                } else {
                    &[]
                },
                source: body.to_string(),
                id,
            });
        }
        ensure!(
            probes.len() == expected,
            "header lists {expected} cases, found {}",
            probes.len()
        );
        Ok((probes, support))
    }

    /// Compiles the probe (through its companion `.pyx` for a `.pxd`) in a fresh directory that
    /// holds the area's support files and `source` in place of the probe. Returns the staged probe
    /// path and the compiler's verdict, with its stderr when it rejects.
    fn compile_probe(
        compiler_root: &Path,
        directory: &Path,
        probe: &Probe,
        support: &[(String, String)],
        source: &str,
    ) -> Result<(std::path::PathBuf, Result<(), String>)> {
        let root = directory.join(&probe.area);
        let prefix = format!("{}/", probe.area);
        for (id, body) in support {
            if let Some(relative) = id.strip_prefix(&prefix) {
                let target = root.join(relative);
                fs::create_dir_all(target.parent().context("support without parent")?)?;
                fs::write(target, body)?;
            }
        }
        let staged = root.join(&probe.path);
        fs::create_dir_all(staged.parent().context("probe without parent")?)?;
        fs::write(&staged, source)?;
        let entry = if has_extension(&probe.path, "pxd") {
            Path::new(&probe.path).with_extension("pyx")
        } else {
            Path::new(&probe.path).to_path_buf()
        };
        let mut command = pinned_cython(Path::new("python3"), compiler_root);
        command
            .current_dir(&root)
            .arg(compiler_root.join("cython.py"))
            .arg("-3")
            .arg("-o")
            .arg(directory.join("out.c"))
            .arg(&entry)
            .args(probe.compiler_args);
        let output = command.output()?;
        let verdict = if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
        };
        Ok((staged, verdict))
    }

    /// Every alignment probe must compile with the pinned Cython as recorded. Formatting each probe
    /// that Ruff accepts must not change whether Cython accepts it, nor the tree Cython parses.
    #[test]
    #[ignore = "requires CYTHON_SOURCE_ROOT pointing to the pinned Cython checkout"]
    fn pinned_compiler_alignment() -> Result<()> {
        let compiler_root = fs::canonicalize(std::env::var("CYTHON_SOURCE_ROOT")?)?;
        let revision = Command::new("git")
            .arg("-C")
            .arg(&compiler_root)
            .args(["rev-parse", "HEAD"])
            .output()?;
        ensure!(
            String::from_utf8_lossy(&revision.stdout).trim() == PINNED_CYTHON_REVISION,
            "CYTHON_SOURCE_ROOT is not at {PINNED_CYTHON_REVISION}"
        );

        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ruff_python_formatter/resources/test/fixtures/ruff/cython/alignment");
        let (mut probes, mut support) = (Vec::new(), Vec::new());
        for name in ["decl", "defs", "stmts"] {
            let (more_probes, more_support) =
                parse_alignment(&fs::read_to_string(fixtures.join(format!("{name}.txt")))?)?;
            probes.extend(more_probes);
            support.extend(more_support);
        }
        ensure!(
            probes.len() == 468,
            "expected 468 probes, found {}",
            probes.len()
        );

        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        fs::create_dir_all(&target)?;
        let scratch = tempfile::Builder::new()
            .prefix("alignment-")
            .tempdir_in(target)?;
        let tree_script = scratch.path().join("cython_tree.py");
        fs::write(&tree_script, include_str!("cython_tree.py"))?;
        let tree_differs = |original: &Path, formatted: &Path, args: &[&str]| -> Result<_> {
            let mut command = pinned_cython(Path::new("python3"), &compiler_root);
            command
                .arg(&tree_script)
                .arg(original)
                .arg(formatted)
                .args(args);
            let compared = command.output()?;
            Ok((!compared.status.success()).then(|| {
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&compared.stdout),
                    String::from_utf8_lossy(&compared.stderr)
                )
            }))
        };

        let results: Vec<Outcome> = probes
            .par_iter()
            .enumerate()
            .map(|(index, probe)| -> Result<Outcome> {
                let mut result = Outcome {
                    failures: Vec::new(),
                    formatted_compiled: false,
                    tree_compared: false,
                    self_check: None,
                };
                let original_dir = scratch.path().join(format!("{index}-original"));
                let (original, verdict) = compile_probe(
                    &compiler_root,
                    &original_dir,
                    probe,
                    &support,
                    &probe.source,
                )?;
                let accepted = verdict.is_ok();
                if accepted != probe.cython_accepts {
                    result.failures.push(format!(
                        "{}: recorded cython={}, compiler {}: {}",
                        probe.id,
                        probe.cython_accepts,
                        if accepted { "accepted" } else { "rejected" },
                        verdict.err().unwrap_or_default()
                    ));
                    return Ok(result);
                }
                if !probe.ruff_accepts {
                    return Ok(result);
                }
                let source_type = source_type(Path::new(&probe.path))
                    .context("probe has an unknown extension")?;
                let formatted = match format_module_source(
                    &probe.source,
                    PyFormatOptions::from_source_type(source_type),
                ) {
                    Ok(formatted) => formatted.into_code(),
                    Err(error) => {
                        result
                            .failures
                            .push(format!("{}: Ruff failed: {error}", probe.id));
                        return Ok(result);
                    }
                };
                let formatted_dir = scratch.path().join(format!("{index}-formatted"));
                let (staged, verdict) =
                    compile_probe(&compiler_root, &formatted_dir, probe, &support, &formatted)?;
                result.formatted_compiled = true;
                if verdict.is_ok() != probe.formatted_cython_accepts {
                    result.failures.push(format!(
                        "{}: formatted output: expected Cython to {}, it {}: {}",
                        probe.id,
                        if probe.formatted_cython_accepts {
                            "accept"
                        } else {
                            "reject"
                        },
                        if verdict.is_ok() {
                            "accepted"
                        } else {
                            "rejected"
                        },
                        verdict.err().unwrap_or_default()
                    ));
                } else if accepted {
                    result.tree_compared = true;
                    if let Some(difference) = tree_differs(&original, &staged, probe.compiler_args)?
                    {
                        result.failures.push(format!(
                            "{}: formatting changed Cython's tree:\n{difference}",
                            probe.id
                        ));
                    }
                    if has_extension(&probe.path, "pyx") {
                        result.self_check = Some((original, formatted));
                    }
                }
                Ok(result)
            })
            .collect::<Result<_>>()?;

        // The comparison must report a change of meaning, or the checks above prove nothing.
        let (original, formatted) = results
            .iter()
            .find_map(|result| result.self_check.clone())
            .context("no probe was compared")?;
        let altered = scratch.path().join("altered.pyx");
        fs::write(
            &altered,
            format!("{formatted}\ncdef int altered_by_self_check\n"),
        )?;
        ensure!(
            tree_differs(&original, &altered, &[])?.is_some(),
            "cython_tree.py did not report an added declaration"
        );

        let failures: Vec<_> = results.iter().flat_map(|r| r.failures.iter()).collect();
        let count = |f: fn(&Outcome) -> bool| results.iter().filter(|r| f(r)).count();
        eprintln!(
            "probes compiled: {}, formatted compiled: {}, trees compared: {}, failures: {}",
            probes.len(),
            count(|r| r.formatted_compiled),
            count(|r| r.tree_compared),
            failures.len()
        );
        ensure!(
            failures.is_empty(),
            "{}",
            failures
                .iter()
                .map(|f| f.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        );
        Ok(())
    }
}
