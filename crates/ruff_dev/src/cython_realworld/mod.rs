//! Runs Ruff's Cython lint, format and fix modes over pinned real-world projects.
//!
//! Every mutating stage works on its own copy of the checkout under
//! `<output>/work/<variant>/<project>`. The copies are left in place so that later stages (for
//! example comparing Cython compiler output across variants) can reuse them. With `--cython`, the
//! [`compiler`] stages then check that every variant still translates and that formatting kept
//! Cython's parse trees.

mod compiler;

use std::collections::BTreeMap;
use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};

use anyhow::{Context, Result, bail};
use clap::Parser;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

const EXTENSIONS: [&str; 3] = ["pyx", "pxd", "pxi"];
const BASE_ARGS: [&str; 3] = ["--preview", "--isolated", "--no-cache"];
const TOP_CODES: usize = 25;

#[derive(Debug, Parser)]
pub(crate) struct Args {
    /// Directory containing one checkout per project, named after the project.
    #[arg(long)]
    checkouts: PathBuf,
    /// The `ruff` binary to test. Defaults to the one next to this executable.
    #[arg(long)]
    ruff: Option<PathBuf>,
    /// Directory for the variant copies and `report.json`. Must not exist.
    #[arg(long)]
    output: PathBuf,
    /// Only run the named project.
    #[arg(long)]
    project: Option<String>,
    /// Fetch missing checkouts at their pinned revision.
    #[arg(long)]
    clone: bool,
    /// A Cython checkout at the manifest's pinned revision. Without it, the compiler stages are
    /// skipped.
    #[arg(long)]
    cython: Option<PathBuf>,
    /// Directory holding the manifest's Python dependencies, which Cython resolves `cimport numpy`
    /// and similar against. Required with `--cython`; this command never installs anything.
    #[arg(long)]
    deps: Option<PathBuf>,
    /// The Python interpreter that runs Cython.
    #[arg(long, default_value = "python3")]
    python: PathBuf,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    cython: Pin,
    dependencies: BTreeMap<String, String>,
    projects: Vec<Project>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    url: String,
    rev: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    name: String,
    url: String,
    rev: String,
    include_dirs: Vec<String>,
    cython_args: Vec<String>,
    /// Files, relative to the checkout, that Ruff is expected to reject.
    expected_invalid_syntax: Vec<String>,
    expected_original_failures: Vec<String>,
    /// Files, relative to the checkout, that the Cython parser rejects in the original (for
    /// example because they include a file generated at build time) and that are not `.pyx`
    /// files covered by `expected_original_failures`.
    #[serde(default)]
    expected_unparsable_originals: Vec<String>,
}

#[derive(Serialize, Default)]
struct Stage {
    summary: Vec<String>,
    panics: Vec<String>,
    unexpected_invalid_syntax: Vec<String>,
    unstable_format: Vec<String>,
    fix_syntax_errors: Vec<String>,
    nonconverged: Vec<String>,
    errors: Vec<String>,
}

impl Stage {
    fn failures(&self) -> impl Iterator<Item = String> + '_ {
        [
            ("panic", &self.panics),
            ("unexpected invalid-syntax", &self.unexpected_invalid_syntax),
            ("unstable format", &self.unstable_format),
            ("fix introduced a syntax error", &self.fix_syntax_errors),
            ("fix did not converge", &self.nonconverged),
            ("error", &self.errors),
        ]
        .into_iter()
        .flat_map(|(kind, lines)| lines.iter().map(move |line| format!("{kind}: {line}")))
    }

    /// Records an error unless Ruff exited with one of the `allowed` statuses.
    fn check_exit(&mut self, command: &str, output: &Output, allowed: &[i32]) {
        match output.status.code() {
            Some(code) if allowed.contains(&code) => {}
            status => self.errors.push(format!(
                "`ruff {command}` exited with status {status:?}, expected one of {allowed:?}"
            )),
        }
    }

    /// Classifies Ruff's stderr.
    fn scan_stderr(&mut self, stderr: &str, expected: &[String]) {
        for line in stderr.lines() {
            let lower = line.to_lowercase();
            if lower.contains("panic") {
                self.panics.push(line.to_string());
            } else if lower.contains("introduced a syntax error") {
                self.fix_syntax_errors.push(line.to_string());
            } else if lower.contains("converge") {
                self.nonconverged.push(line.to_string());
            } else if line.starts_with("error") && !is_expected_parse_failure(line, expected) {
                self.errors.push(line.to_string());
            }
        }
    }
}

#[derive(Serialize)]
struct ProjectReport {
    name: String,
    rev: String,
    files: usize,
    diagnostics: usize,
    fixable: usize,
    top_codes: Vec<(String, usize)>,
    stages: BTreeMap<&'static str, Stage>,
    compiler: Option<compiler::CompilerReport>,
    failures: Vec<String>,
}

#[derive(Serialize)]
struct Report<'a> {
    manifest: &'a Manifest,
    note: Option<&'static str>,
    projects: &'a [ProjectReport],
}

#[derive(Deserialize)]
struct Diagnostic {
    code: Option<String>,
    message: String,
    filename: String,
    location: Option<Location>,
    fix: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Location {
    row: usize,
    column: usize,
}

pub(crate) fn main(args: &Args) -> Result<ExitCode> {
    let manifest: Manifest = serde_json::from_str(include_str!("projects.json"))?;
    let ruff = match &args.ruff {
        Some(ruff) => ruff.clone(),
        None => std::env::current_exe()?
            .parent()
            .context("the current executable has no parent directory")?
            .join(format!("ruff{EXE_SUFFIX}")),
    };
    let ruff = fs::canonicalize(&ruff)
        .with_context(|| format!("Ruff binary not found: {}", ruff.display()))?;

    let projects: Vec<&Project> = manifest
        .projects
        .iter()
        .filter(|project| {
            args.project
                .as_ref()
                .is_none_or(|name| *name == project.name)
        })
        .collect();
    if projects.is_empty() {
        bail!("no project matches {:?}", args.project);
    }

    if args.output.exists() {
        bail!(
            "{} already exists; refusing to overwrite",
            args.output.display()
        );
    }
    if let Some(cython) = &args.cython {
        compiler::verify_checkout(cython, &manifest.cython.rev)?;
        if !args.deps.as_deref().is_some_and(Path::is_dir) {
            let target = args.deps.as_deref().unwrap_or(Path::new("deps"));
            eprintln!(
                "missing Python dependencies; install them with:\n  {}",
                compiler::install_command(target, &manifest.dependencies)
            );
            return Ok(ExitCode::FAILURE);
        }
    }
    let checkouts = projects
        .iter()
        .map(|project| prepare_checkout(&args.checkouts.join(&project.name), project, args.clone))
        .collect::<Result<Vec<_>>>()?;

    fs::create_dir_all(&args.output)?;
    let output = fs::canonicalize(&args.output)?;

    let compiler = match (&args.cython, &args.deps) {
        (Some(cython), Some(deps)) => Some(compiler::Compiler::new(
            cython,
            deps,
            &args.python,
            &output,
        )?),
        _ => None,
    };
    let note = compiler.is_none().then_some(
        "compiler stages skipped: pass --cython and --deps to check translation and parse trees",
    );

    let reports = projects
        .par_iter()
        .zip(checkouts.par_iter())
        .map(|(project, checkout)| {
            run_project(&ruff, compiler.as_ref(), project, checkout, &output)
        })
        .collect::<Result<Vec<_>>>()?;

    let json = serde_json::to_string_pretty(&Report {
        manifest: &manifest,
        note,
        projects: &reports,
    })?;
    fs::write(output.join("report.json"), json)?;

    let mut failed = false;
    for report in &reports {
        println!(
            "{}: files={} diagnostics={} fixable={} failures={}",
            report.name,
            report.files,
            report.diagnostics,
            report.fixable,
            report.failures.len()
        );
        if let Some(compiler) = &report.compiler {
            println!("  {}", compiler.summary());
        }
        for failure in &report.failures {
            failed = true;
            println!("  FAIL {failure}");
        }
    }
    if let Some(note) = note {
        println!("note: {note}");
    }
    println!("report: {}", output.join("report.json").display());
    Ok(if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

/// Verifies (and with `--clone`, creates) the checkout, without ever modifying an existing one.
fn prepare_checkout(path: &Path, project: &Project, clone: bool) -> Result<PathBuf> {
    if !path.exists() {
        if !clone {
            bail!(
                "missing checkout {} (pass --clone to fetch it)",
                path.display()
            );
        }
        fs::create_dir_all(path)?;
        git(path, &["init", "--quiet"])?;
        git(
            path,
            &[
                "fetch",
                "--quiet",
                "--depth",
                "1",
                &project.url,
                &project.rev,
            ],
        )?;
        git(path, &["checkout", "--quiet", "--detach", "FETCH_HEAD"])?;
    }
    let head = git(path, &["rev-parse", "HEAD"])?;
    if head.trim() != project.rev {
        bail!(
            "{}: HEAD is {} but the manifest pins {}",
            path.display(),
            head.trim(),
            project.rev
        );
    }
    if !git(path, &["status", "--porcelain"])?.trim().is_empty() {
        bail!("{}: checkout has uncommitted changes", path.display());
    }
    Ok(fs::canonicalize(path)?)
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").arg("-C").arg(dir).args(args).output()?;
    if !output.status.success() {
        bail!(
            "git {} failed in {}: {}",
            args.join(" "),
            dir.display(),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn run_project(
    ruff: &Path,
    compiler: Option<&compiler::Compiler>,
    project: &Project,
    checkout: &Path,
    output: &Path,
) -> Result<ProjectReport> {
    let files = cython_files(checkout)?;
    let mut report = ProjectReport {
        name: project.name.clone(),
        rev: project.rev.clone(),
        files: files.len(),
        diagnostics: 0,
        fixable: 0,
        top_codes: Vec::new(),
        stages: BTreeMap::new(),
        compiler: None,
        failures: Vec::new(),
    };
    ruff_stages(ruff, project, checkout, &files, output, &mut report)?;
    if let Some(compiler) = compiler {
        report.compiler = Some(compiler::run(compiler, project, checkout, output, &files)?);
    }
    report.failures = report
        .stages
        .iter()
        .flat_map(|(name, stage)| {
            stage
                .failures()
                .map(move |failure| format!("{}/{name}: {failure}", project.name))
        })
        .chain(
            report
                .compiler
                .iter()
                .flat_map(|compiler| compiler.failures.iter())
                .map(|failure| format!("{}/compiler: {failure}", project.name)),
        )
        .collect();
    Ok(report)
}

fn ruff_stages(
    ruff: &Path,
    project: &Project,
    checkout: &Path,
    files: &[String],
    output: &Path,
    report: &mut ProjectReport,
) -> Result<()> {
    let expected = &project.expected_invalid_syntax;
    let variant = |name: &str| -> Result<PathBuf> {
        let root = output.join("work").join(name).join(&project.name);
        copy_tree(checkout, &root)?;
        Ok(root)
    };

    let stage = lint(ruff, checkout, files, expected, report)?;
    report.stages.insert("lint", stage);

    let stage = format_stage(ruff, &variant("format")?, files, expected)?;
    report.stages.insert("format", stage);

    for (name, extra) in [
        ("fix-safe", &[][..]),
        ("fix-unsafe", &["--unsafe-fixes"][..]),
    ] {
        let root = variant(name)?;
        let mut stage = Stage::default();
        let mut args = vec![
            "--select",
            "ALL",
            "--fix",
            "--exit-zero",
            "--output-format",
            "concise",
        ];
        args.extend(extra);
        let fixed = run_ruff(ruff, &root, "check", &args, files)?;
        stage.check_exit("check --fix", &fixed, &[0]);
        stage.scan_stderr(&String::from_utf8_lossy(&fixed.stderr), expected);
        stage.summary = String::from_utf8_lossy(&fixed.stdout)
            .lines()
            .filter(|line| line.starts_with("Found"))
            .map(str::to_string)
            .collect();
        recheck_syntax(ruff, &root, files, expected, &mut stage)?;
        report.stages.insert(name, stage);
    }
    Ok(())
}

/// Formats the files, then checks that a second pass would change nothing.
fn format_stage(ruff: &Path, root: &Path, files: &[String], expected: &[String]) -> Result<Stage> {
    // Exit status 2 is how `ruff format` reports files it cannot parse.
    let first_exits: &[i32] = if expected.is_empty() { &[0] } else { &[0, 2] };
    let second_exits: &[i32] = if expected.is_empty() {
        &[0, 1]
    } else {
        &[0, 1, 2]
    };
    let mut stage = Stage::default();
    let first = run_ruff(ruff, root, "format", &[], files)?;
    stage.check_exit("format", &first, first_exits);
    stage.scan_stderr(&String::from_utf8_lossy(&first.stderr), expected);
    stage.summary = last_line(&first.stdout);
    let second = run_ruff(
        ruff,
        root,
        "format",
        &["--check", "--output-format", "concise"],
        files,
    )?;
    stage.check_exit("format --check", &second, second_exits);
    stage.scan_stderr(&String::from_utf8_lossy(&second.stderr), expected);
    stage.unstable_format = unformatted_lines(&String::from_utf8_lossy(&second.stdout));
    if second.status.code() == Some(1) && stage.unstable_format.is_empty() {
        stage
            .errors
            .push("`ruff format --check` exited with 1 but listed no unformatted file".to_string());
    }
    recheck_syntax(ruff, root, files, expected, &mut stage)?;
    Ok(stage)
}

/// The `path:row:col: unformatted: ...` lines of `ruff format --check --output-format concise`.
fn unformatted_lines(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|line| line.contains(": unformatted: "))
        .map(str::to_string)
        .collect()
}

fn lint(
    ruff: &Path,
    root: &Path,
    files: &[String],
    expected: &[String],
    report: &mut ProjectReport,
) -> Result<Stage> {
    let output = run_ruff(
        ruff,
        root,
        "check",
        &["--select", "ALL", "--output-format", "json", "--exit-zero"],
        files,
    )?;
    let diagnostics: Vec<Diagnostic> =
        serde_json::from_slice(&output.stdout).with_context(|| {
            format!(
                "invalid JSON from `ruff check` in {}: {}",
                root.display(),
                String::from_utf8_lossy(&output.stderr)
            )
        })?;

    let mut stage = Stage::default();
    stage.check_exit("check", &output, &[0]);
    stage.scan_stderr(&String::from_utf8_lossy(&output.stderr), expected);
    let mut by_code: BTreeMap<&str, usize> = BTreeMap::new();
    for diagnostic in &diagnostics {
        let code = diagnostic.code.as_deref().unwrap_or("invalid-syntax");
        *by_code.entry(code).or_default() += 1;
        if diagnostic.code.is_some() {
            continue;
        }
        let path = slash_separated(
            &Path::new(&diagnostic.filename)
                .strip_prefix(root)
                .unwrap_or(Path::new(&diagnostic.filename))
                .to_string_lossy(),
        );
        let (row, column) = diagnostic
            .location
            .as_ref()
            .map_or((0, 0), |location| (location.row, location.column));
        let line = format!("{path}:{row}:{column}: {}", diagnostic.message);
        if diagnostic.message.to_lowercase().contains("panic") {
            stage.panics.push(line);
        } else if !expected.contains(&path) {
            stage.unexpected_invalid_syntax.push(line);
        }
    }
    report.diagnostics = diagnostics.len();
    report.fixable = diagnostics.iter().filter(|d| d.fix.is_some()).count();
    report.top_codes = by_code
        .into_iter()
        .map(|(code, count)| (code.to_string(), count))
        .collect();
    report
        .top_codes
        .sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    report.top_codes.truncate(TOP_CODES);
    stage.summary = vec![format!("{} diagnostics", diagnostics.len())];
    Ok(stage)
}

/// Re-parses the files after a mutating stage, to catch changes that produce invalid syntax.
fn recheck_syntax(
    ruff: &Path,
    root: &Path,
    files: &[String],
    expected: &[String],
    stage: &mut Stage,
) -> Result<()> {
    let output = run_ruff(
        ruff,
        root,
        "check",
        &[
            "--select",
            "E9",
            "--output-format",
            "concise",
            "--exit-zero",
        ],
        files,
    )?;
    stage.check_exit("check", &output, &[0]);
    stage.scan_stderr(&String::from_utf8_lossy(&output.stderr), expected);
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let path = slash_separated(line.split(':').next().unwrap_or(line));
        if line.contains("invalid-syntax") && !expected.contains(&path) {
            stage.unexpected_invalid_syntax.push(line.to_string());
        }
    }
    Ok(())
}

fn run_ruff(
    ruff: &Path,
    cwd: &Path,
    subcommand: &str,
    args: &[&str],
    files: &[String],
) -> Result<Output> {
    Command::new(ruff)
        .current_dir(cwd)
        .arg(subcommand)
        .args(BASE_ARGS)
        .args(args)
        .args(files)
        .output()
        .with_context(|| format!("failed to run {}", ruff.display()))
}

fn last_line(stdout: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stdout)
        .lines()
        .last()
        .map(str::to_string)
        .into_iter()
        .collect()
}

/// Matches `error: Failed to parse <path>:<row>:<column>: ...` for a file Ruff is expected to reject.
fn is_expected_parse_failure(line: &str, expected: &[String]) -> bool {
    line.strip_prefix("error: Failed to parse ")
        .and_then(|rest| rest.split(':').next())
        .is_some_and(|path| expected.iter().any(|e| *e == slash_separated(path)))
}

/// Rewrites the platform's path separator to `/`, the form used by the manifest's expected paths.
fn slash_separated(path: &str) -> String {
    path.replace(std::path::MAIN_SEPARATOR, "/")
}

fn cython_files(root: &Path) -> Result<Vec<String>> {
    let mut files = Vec::new();
    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| e.file_name() != ".git")
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| EXTENSIONS.contains(&extension))
        {
            files.push(slash_separated(&path.strip_prefix(root)?.to_string_lossy()));
        }
    }
    files.sort();
    Ok(files)
}

/// Copies `src` to `dst` without `.git`, preserving symlinks.
fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    for entry in WalkDir::new(src)
        .into_iter()
        .filter_entry(|e| e.file_name() != ".git")
    {
        let entry = entry?;
        let target = dst.join(entry.path().strip_prefix(src)?);
        let file_type = entry.file_type();
        if file_type.is_dir() {
            fs::create_dir_all(&target)?;
        } else if file_type.is_symlink() {
            copy_symlink(&fs::read_link(entry.path())?, &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn copy_symlink(link: &Path, target: &Path) -> Result<()> {
    Ok(std::os::unix::fs::symlink(link, target)?)
}

#[cfg(not(unix))]
fn copy_symlink(link: &Path, _target: &Path) -> Result<()> {
    bail!(
        "cannot copy symlink to {}: unsupported platform",
        link.display()
    )
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn manifest_pins_every_project() -> Result<()> {
        let manifest: Manifest = serde_json::from_str(include_str!("projects.json"))?;
        assert_eq!(manifest.projects.len(), 5);
        for project in &manifest.projects {
            assert_eq!(project.rev.len(), 40, "{}", project.name);
        }
        Ok(())
    }

    #[test]
    fn paths_are_slash_separated() {
        let native = ["src", "lxml", "sax.pxd"].join(std::path::MAIN_SEPARATOR_STR);
        assert_eq!(slash_separated(&native), "src/lxml/sax.pxd");
        assert_eq!(slash_separated("src/lxml/sax.pxd"), "src/lxml/sax.pxd");
    }

    #[cfg(unix)]
    #[test]
    fn unstable_formatting_is_detected_from_the_check_exit_status() -> Result<()> {
        // Mimics the real output shape of `ruff format --check --output-format concise`.
        let script = "#!/bin/sh\n\
            case \"$*\" in\n\
            *--check*) echo 'a.pyx:1:3: unformatted: File would be reformatted'; \
                echo '1 file would be reformatted'; exit 1;;\n\
            esac\n";
        let scratch = tempfile::tempdir()?;
        let ruff = scratch.path().join("ruff");
        fs::write(&ruff, script)?;
        fs::set_permissions(&ruff, fs::Permissions::from_mode(0o755))?;

        let stage = format_stage(&ruff, scratch.path(), &["a.pyx".to_string()], &[])?;
        assert_eq!(
            stage.unstable_format,
            ["a.pyx:1:3: unformatted: File would be reformatted"]
        );
        assert!(stage.failures().any(|f| f.starts_with("unstable format")));
        Ok(())
    }

    #[test]
    fn unexpected_exit_status_is_an_error() -> Result<()> {
        let output = Command::new("sh").args(["-c", "exit 2"]).output()?;
        let mut stage = Stage::default();
        stage.check_exit("format", &output, &[0, 1]);
        assert_eq!(stage.errors.len(), 1);
        stage.check_exit("format", &output, &[0, 2]);
        assert_eq!(stage.errors.len(), 1);
        Ok(())
    }

    #[test]
    fn unformatted_lines_match_the_concise_output() {
        let stdout = "a.pyx:1:3: unformatted: File would be reformatted\n\
            b.pyx:1:5: invalid-syntax: Expected an identifier\n\
            1 file would be reformatted\n";
        assert_eq!(
            unformatted_lines(stdout),
            ["a.pyx:1:3: unformatted: File would be reformatted"]
        );
    }

    #[test]
    fn expected_parse_failures_are_matched_by_path() {
        let expected = vec!["src/a.pxd".to_string()];
        assert!(is_expected_parse_failure(
            "error: Failed to parse src/a.pxd:1:1: bad",
            &expected
        ));
        assert!(!is_expected_parse_failure(
            "error: Failed to parse src/b.pxd:1:1: bad",
            &expected
        ));
    }
}
