//! The Cython-compiler stages: translation of every `.pyx` and comparison of Cython's parse trees.
//!
//! Both stages read the variant copies that `ruff_stages` leaves under
//! `<output>/work/<variant>/<project>`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use rayon::prelude::*;
use serde::Serialize;

use super::{Project, git};
use crate::cython_corpus::{CYTHON_TREE, pinned_cython};

pub(super) const VARIANTS: [&str; 3] = ["format", "fix-safe", "fix-unsafe"];
/// The variant whose Cython parse trees must equal the original's. Fixes may change meaning
/// deliberately (for example, removing an unused import), so only formatting is held to it.
const TREE_VARIANT: &str = "format";

pub(super) struct Compiler {
    /// The Cython checkout, at the manifest's pinned revision.
    root: PathBuf,
    /// Python packages that Cython resolves `cimport numpy` and similar against.
    deps: PathBuf,
    python: PathBuf,
    tree_script: PathBuf,
}

impl Compiler {
    pub(super) fn new(root: &Path, deps: &Path, python: &Path, output: &Path) -> Result<Self> {
        let tree_script = output.join("cython_tree.py");
        fs::write(&tree_script, CYTHON_TREE)?;
        Ok(Self {
            root: fs::canonicalize(root)?,
            deps: fs::canonicalize(deps)?,
            python: python.to_path_buf(),
            tree_script,
        })
    }
}

/// Verifies that `root` is a Cython checkout at the pinned revision.
pub(super) fn verify_checkout(root: &Path, rev: &str) -> Result<()> {
    if !root.join("Cython/Compiler").is_dir() {
        bail!("{} is not a checkout of Cython", root.display());
    }
    let head = git(root, &["rev-parse", "HEAD"])?;
    if head.trim() != rev {
        bail!(
            "{}: HEAD is {} but the manifest pins Cython {rev}",
            root.display(),
            head.trim()
        );
    }
    // Untracked files (for example `.codegraph/`) are allowed on purpose; only edits to the
    // pinned sources would change what Cython does.
    let status = git(root, &["status", "--porcelain", "--untracked-files=no"])?;
    if !status.trim().is_empty() {
        bail!(
            "{}: tracked files differ from the pinned revision:\n{status}",
            root.display()
        );
    }
    Ok(())
}

/// The command that installs the pinned Python dependencies into `deps`.
pub(super) fn install_command(deps: &Path, pins: &BTreeMap<String, String>) -> String {
    let packages: Vec<String> = pins
        .iter()
        .map(|(name, version)| format!("{name}=={version}"))
        .collect();
    format!(
        "uv pip install --target {} {}",
        deps.display(),
        packages.join(" ")
    )
}

/// Whether `source` needs `--cplus`: a `# distutils: language = c++` directive or C++ imports.
fn needs_cplus(source: &str) -> bool {
    source.contains("libcpp")
        || source.contains("cppclass")
        || source.match_indices("language").any(|(index, word)| {
            source[index + word.len()..]
                .trim_start()
                .strip_prefix('=')
                .is_some_and(|rest| rest.trim_start().starts_with("c++"))
        })
}

#[derive(Serialize, Default)]
pub(super) struct CompilerReport {
    pyx: usize,
    translated_originals: usize,
    /// `.pyx` files that the original checkout does not translate, with Cython's last error line.
    original_failures: BTreeMap<String, String>,
    /// Files that translate in the original but not in the variant.
    regressions: BTreeMap<&'static str, BTreeMap<String, String>>,
    trees_compared: usize,
    tree_differences: BTreeMap<String, String>,
    /// Files Cython cannot parse in the original; they are not compared.
    original_unparsable: BTreeMap<String, String>,
    pub(super) failures: Vec<String>,
}

impl CompilerReport {
    pub(super) fn summary(&self) -> String {
        let regressions: Vec<String> = VARIANTS
            .iter()
            .map(|variant| {
                let count = self.regressions.get(variant).map_or(0, BTreeMap::len);
                format!("{variant}={count}")
            })
            .collect();
        format!(
            "translated={}/{} regressions({}) trees={} tree-differences={}",
            self.translated_originals,
            self.pyx,
            regressions.join(" "),
            self.trees_compared,
            self.tree_differences.len()
        )
    }
}

enum Tree {
    Same,
    Different(String),
    OriginalUnparsable(String),
    VariantUnparsable(String),
    /// The helper script failed for a reason other than Cython rejecting a source.
    HelperFailed(String),
}

pub(super) fn run(
    compiler: &Compiler,
    project: &Project,
    checkout: &Path,
    output: &Path,
    files: &[String],
) -> Result<CompilerReport> {
    let variant_root = |variant: &str| output.join("work").join(variant).join(&project.name);
    let pyx: Vec<&String> = files
        .iter()
        .filter(|f| Path::new(f).extension().is_some_and(|e| e == "pyx"))
        .collect();
    let mut report = CompilerReport {
        pyx: pyx.len(),
        ..CompilerReport::default()
    };

    let roots: Vec<(&str, PathBuf)> = std::iter::once(("original", checkout.to_path_buf()))
        .chain(VARIANTS.iter().map(|v| (*v, variant_root(v))))
        .collect();
    let translations = roots
        .iter()
        .flat_map(|(variant, root)| pyx.iter().map(move |rel| (*variant, root, rel.as_str())))
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|(variant, root, rel)| {
            translate(compiler, project, root, rel, output)
                .map(|error| (variant, rel.to_string(), error))
        })
        .collect::<Result<Vec<_>>>()?;

    let failed_originals: BTreeMap<&str, &str> = translations
        .iter()
        .filter(|(variant, _, _)| *variant == "original")
        .filter_map(|(_, rel, error)| Some((rel.as_str(), error.as_deref()?)))
        .collect();
    report.translated_originals = pyx.len() - failed_originals.len();
    for (rel, error) in &failed_originals {
        report
            .original_failures
            .insert((*rel).to_string(), (*error).to_string());
    }
    for variant in VARIANTS {
        let regressions = translations
            .iter()
            .filter(|(v, rel, _)| *v == variant && !failed_originals.contains_key(rel.as_str()))
            .filter_map(|(_, rel, error)| Some((rel.clone(), error.clone()?)))
            .collect();
        report.regressions.insert(variant, regressions);
    }

    let original_root = checkout;
    let formatted_root = variant_root(TREE_VARIANT);
    let trees = files
        .par_iter()
        .map(|rel| {
            compare_trees(
                compiler,
                &original_root.join(rel),
                &formatted_root.join(rel),
            )
            .map(|tree| (rel, tree))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut variant_unparsable = BTreeMap::new();
    let mut helper_failures = BTreeMap::new();
    for (rel, tree) in trees {
        match tree {
            Tree::Same => report.trees_compared += 1,
            Tree::Different(detail) => {
                report.trees_compared += 1;
                report.tree_differences.insert(rel.clone(), detail);
            }
            Tree::OriginalUnparsable(error) => {
                report.original_unparsable.insert(rel.clone(), error);
            }
            Tree::VariantUnparsable(error) => {
                report.trees_compared += 1;
                variant_unparsable.insert(rel.clone(), error);
            }
            Tree::HelperFailed(error) => {
                helper_failures.insert(rel.clone(), error);
            }
        }
    }

    report.failures = failures(project, &report, &variant_unparsable);
    report.failures.extend(
        helper_failures
            .into_iter()
            .map(|(path, error)| format!("{path}: tree comparison helper failed: {error}")),
    );
    Ok(report)
}

fn failures(
    project: &Project,
    report: &CompilerReport,
    variant_unparsable: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut failures = Vec::new();
    // `files` are already slash-separated, like the manifest's entries.
    let expected = &project.expected_original_failures;
    for path in report.original_failures.keys() {
        if !expected.contains(path) {
            failures.push(format!(
                "{path}: original does not translate but the manifest does not expect that"
            ));
        }
    }
    for path in expected {
        if !report.original_failures.contains_key(path) {
            failures.push(format!(
                "{path}: the manifest expects the original to fail, but it translates"
            ));
        }
    }
    for (variant, regressions) in &report.regressions {
        for (path, error) in regressions {
            failures.push(format!("{variant}: {path}: no longer translates: {error}"));
        }
    }
    for (path, detail) in &report.tree_differences {
        failures.push(format!(
            "{path}: formatting changed Cython's tree:\n{detail}"
        ));
    }
    for (path, error) in variant_unparsable {
        failures.push(format!(
            "{path}: Cython cannot parse the formatted file: {error}"
        ));
    }
    // A file that Cython cannot parse is not compared, so each one must be accounted for.
    for path in report.original_unparsable.keys() {
        if !expected.contains(path) && !project.expected_unparsable_originals.contains(path) {
            failures.push(format!(
                "{path}: Cython cannot parse the original, so its tree was not compared"
            ));
        }
    }
    for path in &project.expected_unparsable_originals {
        if !report.original_unparsable.contains_key(path) {
            failures.push(format!(
                "{path}: the manifest expects Cython to reject the original, but it parses"
            ));
        }
    }
    failures
}

/// Translates `rel` in `root`, returning Cython's last error line if it fails.
fn translate(
    compiler: &Compiler,
    project: &Project,
    root: &Path,
    rel: &str,
    output: &Path,
) -> Result<Option<String>> {
    let source = String::from_utf8_lossy(&fs::read(root.join(rel))?).into_owned();
    let scratch = tempfile::tempdir_in(output)?;
    let out = scratch.path().join("out.c");
    let mut command = pinned_cython(&compiler.python, &compiler.root);
    command
        .current_dir(root)
        .arg(compiler.root.join("cython.py"));
    if needs_cplus(&source) {
        command.arg("--cplus");
    }
    for dir in &project.include_dirs {
        command.arg("-I").arg(root.join(dir));
    }
    command.arg("-I").arg(&compiler.deps);
    command.args(&project.cython_args);
    let result = command
        .arg("-o")
        .arg(&out)
        .arg(rel)
        .output()
        .with_context(|| format!("failed to run Cython on {}", root.join(rel).display()))?;
    if result.status.success() && out.exists() {
        return Ok(None);
    }
    Ok(Some(last_line(&result.stderr)))
}

/// Compares the Cython parse trees of `original` and `variant`, in C++ mode when the original
/// needs it. The exit statuses of `cython_tree.py` are documented at the top of that script.
fn compare_trees(compiler: &Compiler, original: &Path, variant: &Path) -> Result<Tree> {
    let extension = original.extension().and_then(|e| e.to_str());
    if !matches!(extension, Some("pyx" | "pxd" | "pxi")) {
        bail!("not a Cython file: {}", original.display());
    }
    let source = String::from_utf8_lossy(&fs::read(original)?).into_owned();
    let mut command = pinned_cython(&compiler.python, &compiler.root);
    command
        .arg(&compiler.tree_script)
        .arg(original)
        .arg(variant);
    if needs_cplus(&source) {
        command.arg("--cplus");
    }
    let compared = command
        .output()
        .with_context(|| format!("failed to compare {}", original.display()))?;
    let error = last_line(&compared.stderr);
    Ok(match compared.status.code() {
        Some(0) => Tree::Same,
        Some(1) => Tree::Different(
            String::from_utf8_lossy(&compared.stdout)
                .trim_end()
                .to_string(),
        ),
        Some(2) => Tree::OriginalUnparsable(error),
        Some(3) => Tree::VariantUnparsable(error),
        status => Tree::HelperFailed(format!("exit status {status:?}: {error}")),
    })
}

fn last_line(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .rfind(|line| !line.trim().is_empty())
        .unwrap_or("no error output")
        .chars()
        .take(300)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cplus_is_detected_from_directives_and_imports() {
        assert!(needs_cplus("# distutils: language = c++\n"));
        assert!(needs_cplus("# distutils: language=c++\n"));
        assert!(needs_cplus("from libcpp.vector cimport vector\n"));
        assert!(!needs_cplus("# distutils: language = c\n"));
        assert!(!needs_cplus("language = 'python'\n"));
    }

    #[test]
    fn unaccounted_unparsable_originals_fail_the_report() -> Result<()> {
        let manifest: super::super::Manifest = serde_json::from_str(include_str!("projects.json"))?;
        let pandas = manifest
            .projects
            .iter()
            .find(|project| project.name == "pandas")
            .context("pandas is in the manifest")?;
        let mut report = CompilerReport::default();
        for path in &pandas.expected_original_failures {
            report.original_failures.insert(path.clone(), String::new());
        }
        report
            .original_unparsable
            .insert("pandas/_libs/khash.pxd".to_string(), String::new());
        assert_eq!(
            failures(pandas, &report, &BTreeMap::new()),
            Vec::<String>::new()
        );

        report
            .original_unparsable
            .insert("pandas/_libs/new.pxd".to_string(), String::new());
        report.original_unparsable.remove("pandas/_libs/khash.pxd");
        let messages = failures(pandas, &report, &BTreeMap::new());
        assert_eq!(messages.len(), 2, "{messages:?}");
        Ok(())
    }

    #[test]
    fn install_command_lists_every_pin() {
        let pins = BTreeMap::from([
            ("numpy".to_string(), "2.5.4".to_string()),
            ("cymem".to_string(), "2.0.13".to_string()),
        ]);
        assert_eq!(
            install_command(Path::new("deps"), &pins),
            "uv pip install --target deps cymem==2.0.13 numpy==2.5.4"
        );
    }

    #[test]
    #[ignore = "requires CYTHON_SOURCE_ROOT pointing to the pinned Cython checkout"]
    fn tree_comparison_detects_a_change_of_meaning() -> Result<()> {
        let root = fs::canonicalize(std::env::var("CYTHON_SOURCE_ROOT")?)?;
        let scratch = tempfile::tempdir()?;
        let compiler = Compiler::new(&root, scratch.path(), Path::new("python3"), scratch.path())?;
        let write = |name: &str, source: &str| -> Result<PathBuf> {
            let path = scratch.path().join(name);
            fs::write(&path, source)?;
            Ok(path)
        };
        let original = write("a.pyx", "def f(x):\n    return x + 1\n")?;
        let reformatted = write("b.pyx", "def f( x ):\n    return x+1\n")?;
        let edited = write("c.pyx", "def f(x):\n    return x - 1\n")?;
        let broken = write("d.pyx", "def f(:\n")?;
        assert!(matches!(
            compare_trees(&compiler, &original, &reformatted)?,
            Tree::Same
        ));
        assert!(matches!(
            compare_trees(&compiler, &original, &edited)?,
            Tree::Different(_)
        ));
        assert!(matches!(
            compare_trees(&compiler, &original, &broken)?,
            Tree::VariantUnparsable(_)
        ));
        assert!(matches!(
            compare_trees(&compiler, &broken, &original)?,
            Tree::OriginalUnparsable(_)
        ));
        assert!(matches!(
            compare_trees(&compiler, &original, &scratch.path().join("missing.pyx"))?,
            Tree::HelperFailed(_)
        ));
        Ok(())
    }
}
