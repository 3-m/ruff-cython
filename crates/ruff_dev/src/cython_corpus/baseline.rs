//! Reviewed membership for a single Cython revision. Baselines are inputs, never updated by a run.

use std::collections::BTreeMap;
use std::fs;
use std::marker::PhantomData;
use std::path::{Component, Path};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use ruff_python_ast::PySourceType;
use ruff_python_parser::{CythonLanguageLevelError, check_language_level};
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::parser::{POSITIVE_ROOTS, collect, is_language_level_two, source_type};

/// The revision is a full Git object ID. Every selected file, including exclusions, is listed.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Baseline {
    pub(super) revision: String,
    #[serde(deserialize_with = "unique_files")]
    pub(super) files: BTreeMap<String, Expectation>,
    /// Additional Python-3 compilation contexts; these do not rewrite the legacy exclusions.
    pub(super) mandatory: Option<MandatorySelection>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MandatorySelection {
    pub(super) language_level: u8,
    pub(super) include_dirs: Vec<String>,
    #[serde(deserialize_with = "unique_files")]
    pub(super) files: BTreeMap<String, CompilationContext>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CompilationContext {
    pub(super) entrypoint: String,
    pub(super) cpp: bool,
    pub(super) reason: String,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Expectation {
    Supported {
        /// Short failure kind and, when applicable, top-level statement index.
        codegen_failure: Option<String>,
    },
    Python2 {
        reason: String,
    },
    DefaultLanguageLevel {
        reason: String,
    },
    Encoding {
        reason: String,
    },
    IncompleteInclude {
        reason: String,
    },
    UnsupportedSyntax {
        reason: String,
    },
}

fn unique_files<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<BTreeMap<String, T>, D::Error> {
    struct UniqueFiles<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for UniqueFiles<T> {
        type Value = BTreeMap<String, T>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a map of unique corpus paths")
        }

        fn visit_map<M: MapAccess<'de>>(
            self,
            mut map: M,
        ) -> std::result::Result<Self::Value, M::Error> {
            let mut files = BTreeMap::new();
            while let Some((path, expectation)) = map.next_entry::<String, T>()? {
                if files.insert(path.clone(), expectation).is_some() {
                    return Err(M::Error::custom(format!("duplicate corpus path: {path}")));
                }
            }
            Ok(files)
        }
    }
    deserializer.deserialize_map(UniqueFiles(PhantomData))
}

impl Baseline {
    pub(super) fn read(path: &Path) -> Result<Self> {
        let baseline: Self = serde_json::from_slice(
            &fs::read(path).with_context(|| format!("failed to read {}", path.display()))?,
        )
        .with_context(|| format!("invalid corpus baseline {}", path.display()))?;
        baseline.validate()?;
        Ok(baseline)
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            self.revision.len() == 40 && self.revision.bytes().all(|b| b.is_ascii_hexdigit()),
            "the corpus baseline must pin a full Git revision"
        );
        ensure!(!self.files.is_empty(), "the corpus baseline is empty");
        ensure!(
            self.files
                .values()
                .any(|entry| matches!(entry, Expectation::Supported { .. })),
            "the corpus baseline has no supported files"
        );
        for (path, expectation) in &self.files {
            ensure!(
                !path.contains('\\')
                    && Path::new(path)
                        .components()
                        .all(|part| matches!(part, Component::Normal(_)))
                    && POSITIVE_ROOTS
                        .iter()
                        .any(|root| path.starts_with(&format!("{root}/")))
                    && source_type(Path::new(path)).is_some(),
                "invalid corpus baseline path: {path}"
            );
            if let Expectation::Python2 { reason }
            | Expectation::DefaultLanguageLevel { reason }
            | Expectation::Encoding { reason }
            | Expectation::IncompleteInclude { reason }
            | Expectation::UnsupportedSyntax { reason } = expectation
            {
                ensure!(
                    !reason.trim().is_empty(),
                    "{path}: exclusion needs a reason"
                );
            }
            if let Expectation::Supported {
                codegen_failure: Some(key),
            } = expectation
            {
                ensure!(
                    !key.trim().is_empty(),
                    "{path}: codegen_failure must not be empty"
                );
            }
        }
        if let Some(selection) = &self.mandatory {
            ensure!(
                selection.language_level == 3,
                "mandatory contexts require language level 3"
            );
            ensure!(!selection.files.is_empty(), "mandatory selection is empty");
            for directory in &selection.include_dirs {
                ensure!(
                    !directory.is_empty()
                        && !directory.contains('\\')
                        && Path::new(directory)
                            .components()
                            .all(|part| matches!(part, Component::Normal(_))),
                    "invalid include directory: {directory}"
                );
            }
            for (path, context) in &selection.files {
                ensure!(
                    self.files.contains_key(path),
                    "mandatory input is not listed: {path}"
                );
                ensure!(
                    self.files.contains_key(&context.entrypoint),
                    "{path}: entrypoint is not listed"
                );
                ensure!(
                    matches!(
                        source_type(Path::new(&context.entrypoint)),
                        Some(PySourceType::Cython | PySourceType::CythonPure)
                    ),
                    "{path}: compile a module, not a standalone declaration/include fragment"
                );
                ensure!(
                    !context.reason.trim().is_empty(),
                    "{path}: compilation context needs a reason"
                );
            }
        }
        Ok(())
    }

    pub(super) fn validate_checkout(&self, root: &Path) -> Result<()> {
        ensure!(
            git(root, &["rev-parse", "--show-prefix"])?
                .trim()
                .is_empty(),
            "the corpus path must be the Git checkout root"
        );
        let revision = git(root, &["rev-parse", "HEAD"])?;
        ensure!(
            revision.trim() == self.revision,
            "corpus revision mismatch: expected {}, found {}",
            self.revision,
            revision.trim()
        );
        let mut args = vec!["diff", "--exit-code", "HEAD", "--"];
        args.extend_from_slice(POSITIVE_ROOTS);
        git(root, &args).context("the pinned corpus has modified inputs")?;
        let mut args = vec!["ls-tree", "-z", "-r", "--name-only", "HEAD", "--"];
        args.extend_from_slice(POSITIVE_ROOTS);
        let tree = git(root, &args)?;
        let mut tracked: Vec<_> = tree
            .split_terminator('\0')
            .filter(|path| source_type(Path::new(path)).is_some())
            .collect();
        tracked.sort_unstable();
        ensure!(
            tracked == self.files.keys().map(String::as_str).collect::<Vec<_>>(),
            "baseline membership differs from the pinned Git tree"
        );
        self.validate_membership(root)?;
        println!("Cython corpus revision: {}", self.revision);
        Ok(())
    }

    pub(super) fn validate_membership(&self, root: &Path) -> Result<()> {
        let actual = collect(root, POSITIVE_ROOTS, &[])?;
        let expected: Vec<_> = self.files.keys().cloned().collect();
        if actual != expected {
            let missing: Vec<_> = expected
                .iter()
                .filter(|path| actual.binary_search(path).is_err())
                .collect();
            let added: Vec<_> = actual
                .iter()
                .filter(|path| !self.files.contains_key(*path))
                .collect();
            bail!("corpus membership changed; missing: {missing:?}; unlisted: {added:?}");
        }
        Ok(())
    }
}

pub(super) fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    ensure!(
        output.status.success(),
        "git {} failed: {}{}",
        args.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}

/// Exclusions stay explicit, and an improvement requires a reviewed membership change.
pub(super) fn validate_exclusion(
    path: &str,
    bytes: &[u8],
    expectation: &Expectation,
) -> Result<()> {
    let source_type = source_type(Path::new(path)).context("unsupported corpus extension")?;
    let source = std::str::from_utf8(bytes);
    let matches = match expectation {
        Expectation::Supported { .. } => false,
        Expectation::Encoding { .. } => source.is_err(),
        Expectation::Python2 { .. } => source.is_ok_and(|source| {
            matches!(
                check_language_level(source),
                Err(CythonLanguageLevelError::Python2)
            )
        }),
        Expectation::DefaultLanguageLevel { .. } => source.is_ok_and(|source| {
            check_language_level(source).is_ok() && is_language_level_two(path, source)
        }),
        Expectation::IncompleteInclude { .. } => {
            source_type == PySourceType::CythonInclude
                && source.is_ok_and(|source| {
                    !is_language_level_two(path, source)
                        && super::parser::supported_failure(source, source_type).is_some()
                })
        }
        Expectation::UnsupportedSyntax { .. } => source.is_ok_and(|source| {
            !is_language_level_two(path, source)
                && super::parser::supported_failure(source, source_type).is_some()
        }),
    };
    ensure!(
        matches,
        "{path}: exclusion no longer matches; review the baseline"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_rejects_unpinned_revision_and_escaping_paths() {
        let mut baseline = Baseline {
            revision: "main".into(),
            mandatory: None,
            files: BTreeMap::from([(
                "tests/run/example.pyx".into(),
                Expectation::Supported {
                    codegen_failure: None,
                },
            )]),
        };
        assert!(baseline.validate().is_err());
        baseline.revision = "0".repeat(40);
        assert!(baseline.validate().is_ok());
        baseline.files.insert(
            "tests/run/../../escape.pyx".into(),
            Expectation::Supported {
                codegen_failure: None,
            },
        );
        assert!(baseline.validate().is_err());
    }

    #[test]
    fn exclusions_keep_distinct_reasons() -> Result<()> {
        let default = Expectation::DefaultLanguageLevel {
            reason: "Suite default policy".into(),
        };
        validate_exclusion("tests/run/default.pyx", b"x = 1\n", &default)?;
        assert!(
            validate_exclusion(
                "tests/run/default.pyx",
                b"# cython: language_level=2\nx = 1\n",
                &default
            )
            .is_err()
        );
        assert!(
            validate_exclusion(
                "tests/run/default.pyx",
                b"# cython: language_level=3\nx = 1\n",
                &default
            )
            .is_err()
        );
        validate_exclusion(
            "tests/run/legacy.pyx",
            b"# cython: language_level=2\nprint 1\n",
            &Expectation::Python2 {
                reason: "Explicit directive".into(),
            },
        )?;
        assert!(
            validate_exclusion(
                "tests/run/legacy.pyx",
                b"# cython: language_level=42\nx = 1\n",
                &Expectation::Python2 {
                    reason: "Explicit directive".into()
                },
            )
            .is_err()
        );
        validate_exclusion(
            "tests/run/encoded.pyx",
            b"\xff",
            &Expectation::Encoding {
                reason: "Legacy encoding".into(),
            },
        )?;
        validate_exclusion(
            "Cython/Includes/fragment.pxi",
            b"else:\n    pass\n",
            &Expectation::IncompleteInclude {
                reason: "Included else branch".into(),
            },
        )?;
        assert!(
            validate_exclusion(
                "tests/run/supported.pyx",
                b"# cython: language_level=3\nx = 1\n",
                &Expectation::UnsupportedSyntax {
                    reason: "Previously unsupported".into()
                },
            )
            .is_err()
        );
        assert!(
            validate_exclusion(
                "tests/run/supported.pyx",
                b"# cython: language_level=3\nx = (\n",
                &Expectation::IncompleteInclude {
                    reason: "Not an include".into()
                },
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn pinned_checkout_validation() -> Result<()> {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        fs::create_dir_all(&target)?;
        let directory = tempfile::Builder::new()
            .prefix("corpus-git-")
            .tempdir_in(target)?;
        let root = directory.path();
        git(root, &["init", "--quiet"])?;
        for path in POSITIVE_ROOTS {
            fs::create_dir_all(root.join(path))?;
        }
        fs::write(
            root.join("tests/run/example.pyx"),
            "# cython: language_level=3\nx = 1\n",
        )?;
        // Windows forbids control characters in file names.
        let special = if cfg!(windows) {
            "tests/run/with spaces.py"
        } else {
            "tests/run/tab\tand\nnewline.py"
        };
        fs::write(root.join(special), "# cython: language_level=3\nx = 1\n")?;
        git(root, &["add", "."])?;
        git(
            root,
            &[
                "-c",
                "user.name=Corpus Test",
                "-c",
                "user.email=corpus@example.invalid",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "-m",
                "fixture",
            ],
        )?;
        let mut baseline = Baseline {
            revision: git(root, &["rev-parse", "HEAD"])?.trim().into(),
            mandatory: None,
            files: BTreeMap::from([
                (
                    "tests/run/example.pyx".into(),
                    Expectation::Supported {
                        codegen_failure: None,
                    },
                ),
                (
                    special.into(),
                    Expectation::Supported {
                        codegen_failure: None,
                    },
                ),
            ]),
        };
        baseline.validate_checkout(root)?;
        assert_eq!(
            baseline
                .validate_checkout(&root.join("tests"))
                .expect_err("nonroot path")
                .to_string(),
            "the corpus path must be the Git checkout root"
        );
        let revision = baseline.revision.clone();
        baseline.revision = "0".repeat(40);
        let error = baseline
            .validate_checkout(root)
            .expect_err("wrong revision must fail");
        assert!(error.to_string().contains("corpus revision mismatch"));
        baseline.revision = revision;
        fs::write(root.join("tests/run/example.pyx"), "changed\n")?;
        assert_eq!(
            baseline
                .validate_checkout(root)
                .expect_err("dirty input")
                .to_string(),
            "the pinned corpus has modified inputs"
        );
        fs::write(
            root.join("tests/run/example.pyx"),
            "# cython: language_level=3\nx = 1\n",
        )?;
        fs::write(root.join("tests/run/added.py"), "")?;
        let error = baseline
            .validate_checkout(root)
            .expect_err("unlisted input");
        assert!(
            error
                .to_string()
                .starts_with("corpus membership changed; missing: []; unlisted:")
        );
        assert!(error.to_string().contains("tests/run/added.py"));
        fs::remove_file(root.join("tests/run/added.py"))?;
        baseline.files.clear();
        assert_eq!(
            baseline
                .validate_checkout(root)
                .expect_err("incomplete baseline")
                .to_string(),
            "baseline membership differs from the pinned Git tree"
        );
        Ok(())
    }

    #[test]
    fn literal_json_schema() -> Result<()> {
        let supported = r#"{"revision":"0000000000000000000000000000000000000000","files":{"tests/run/a.py":{"status":"supported","codegen_failure":"statement_changed:1"}}}"#;
        let baseline: Baseline = serde_json::from_str(supported)?;
        baseline.validate()?;
        for invalid in [
            supported.replace("statement_changed:1", " "),
            supported.replace("\"status\":\"supported\"", "\"status\":\"unknown\""),
            supported.replace(
                "\"status\":\"supported\"",
                "\"status\":\"supported\",\"extra\":true",
            ),
            supported.replace("\"files\":", "\"extra\":true,\"files\":"),
            supported.replace(
                "\"files\":{",
                "\"files\":{\"tests/run/a.py\":{\"status\":\"supported\"},",
            ),
        ] {
            assert!(
                serde_json::from_str::<Baseline>(&invalid)
                    .map_err(anyhow::Error::from)
                    .and_then(|baseline| baseline.validate())
                    .is_err(),
                "{invalid}"
            );
        }
        for status in [
            "python2",
            "default_language_level",
            "encoding",
            "incomplete_include",
            "unsupported_syntax",
        ] {
            let json = format!(r#"{{"status":"{status}","reason":"Reviewed exclusion"}}"#);
            let _: Expectation = serde_json::from_str(&json)?;
            assert!(
                serde_json::from_str::<Expectation>(&format!(r#"{{"status":"{status}"}}"#))
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn mandatory_context_requires_membership_and_python_three() -> Result<()> {
        let json = r#"{
            "revision": "0000000000000000000000000000000000000000",
            "files": {
                "tests/run/include.pyx": {"status": "supported"},
                "tests/run/fragment.pxi": {
                    "status": "default_language_level", "reason": "Legacy suite default"
                }
            },
            "mandatory": {
                "language_level": 3,
                "include_dirs": ["tests/run"],
                "files": {
                    "tests/run/fragment.pxi": {
                        "entrypoint": "tests/run/include.pyx",
                        "cpp": false,
                        "reason": "Include fragment compiled through its real includer"
                    }
                }
            }
        }"#;
        let baseline: Baseline = serde_json::from_str(json)?;
        baseline.validate()?;
        for invalid in [
            json.replace("\"language_level\": 3", "\"language_level\": 2"),
            json.replace("\"tests/run\"]", "\"../outside\"]"),
            json.replace(
                "\"entrypoint\": \"tests/run/include.pyx\"",
                "\"entrypoint\": \"tests/run/missing.pyx\"",
            ),
            json.replace(
                "\"entrypoint\": \"tests/run/include.pyx\"",
                "\"entrypoint\": \"tests/run/fragment.pxi\"",
            ),
            json.replace("Include fragment compiled through its real includer", " "),
        ] {
            assert!(
                serde_json::from_str::<Baseline>(&invalid)
                    .map_err(anyhow::Error::from)
                    .and_then(|baseline| baseline.validate())
                    .is_err(),
                "{invalid}"
            );
        }
        Ok(())
    }

    #[test]
    fn committed_contexts_cover_every_cython_source_mode() -> Result<()> {
        let baseline = Baseline::read(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/cython_corpus/baseline.json"),
        )?;
        let selection = baseline.mandatory.context("missing mandatory selection")?;
        for expected in [
            PySourceType::Cython,
            PySourceType::CythonDefinition,
            PySourceType::CythonInclude,
            PySourceType::CythonPure,
        ] {
            assert!(
                selection
                    .files
                    .keys()
                    .any(|path| source_type(Path::new(path)) == Some(expected))
            );
        }
        Ok(())
    }

    #[test]
    fn source_types() {
        for (path, expected) in [
            ("a.py", PySourceType::CythonPure),
            ("a.pyx", PySourceType::Cython),
            ("a.pxd", PySourceType::CythonDefinition),
            ("a.pxi", PySourceType::CythonInclude),
        ] {
            assert_eq!(source_type(Path::new(path)), Some(expected));
        }
        assert_eq!(source_type(Path::new("a.txt")), None);
    }
}
