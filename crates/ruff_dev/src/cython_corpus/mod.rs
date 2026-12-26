//! Parses and round-trips the supported members of a pinned Cython checkout, then independently
//! compiles the mandatory contextual selection before and after formatting, codegen, and safe fixes.
//!
//! Run `cargo dev cython-corpus <checkout> --baseline <baseline.json>`. A baseline is reviewed JSON;
//! this membership excerpt omits the mandatory compilation contexts described below:
//!
//! ```json
//! {
//!   "revision": "<full Cython Git commit ID>",
//!   "files": {
//!     "Cython/Includes/libc/stdio.pxd": {"status": "supported"},
//!     "tests/run/legacy.pyx": {"status": "python2", "reason": "Explicit language_level=2"}
//!   }
//! }
//! ```
//!
//! List every `.py`, `.pyx`, `.pxd`, and `.pxi` under `Cython/Includes`, `tests/compile`,
//! `tests/memoryview`, and `tests/run`. Exclusions require a reason and one of `python2` (explicit
//! directive), `default_language_level` (inherited no-directive eligibility policy), `encoding`,
//! `incomplete_include` (standalone `.pxi` fragments), or `unsupported_syntax`. The command never
//! creates or updates a baseline. To change the pinned revision or promote an exclusion, review the
//! membership and exclusion changes explicitly. The checkout must have unmodified selected inputs.
//! A supported entry can include `codegen_failure` with a short reviewed failure key:
//! `generated_parse`, `generated_module`, `input_module`, `module_shape`, or
//! `statement_changed:<zero-based top-level index>`. Details are console-only. Keys distinguish
//! failure kinds and statement locations, not every semantic difference: another regression in the
//! same statement can match an existing key. A changed key or newly passing entry requires review;
//! known generator keys never excuse input parse failures.
//! The three retained exceptions concern changed debug-f-string text (`test_fstring.pyx`), lost
//! tuple grouping in assignment expressions (`test_named_expressions.py`), and missing parentheses
//! around AS patterns within OR patterns (`test_patma.py`). These remain preservation failures,
//! not evidence of compiler or runtime equivalence.
//!
//! Excluded files are checked for their category, not an exact error: changes within an excluded
//! category do not fail the gate, while becoming supported or changing category requests review.
//! This asymmetry keeps unsupported syntax outside the mandatory selection.
//!
//! The committed baseline covers 190 of 1328 discovered inputs: `.pyx` 40/1028, `.py` 17/109,
//! `.pxd` 133/183, and `.pxi` 0/8. It preserves the previous eligibility policy: 1129 inputs without
//! a leading language-level directive are excluded separately from seven explicit Python-2 inputs
//! and two non-UTF-8 inputs. This policy is not proof that every include/header runs in Python 2.
//! Separate probing found parse or opaque-fallback gaps in 152 excluded `.pyx` inputs. Passing this
//! gate establishes regression coverage for the supported selection, not whole-corpus readiness.
//!
//! The additional `mandatory` selection does not inherit this eligibility filter. Its 18 inputs
//! explicitly use language level 3 (the upstream test runner supports `-3`), C/C++ mode, and include
//! search paths. Declaration files and include fragments compile through real upstream consumers.
//! The counted-loop inputs cover Python and C loop variables, loop `else` clauses, and counted
//! comprehensions; descending counted loops are not covered by this upstream selection.
//! Each successful translation must list the selected input in Cython's dependency output, including
//! transitive includes, cimports, and augmenting declarations. Generated modules retain their leading
//! comments so file-level compiler directives apply to every stage.
//! Original and transformed inputs must all compile; no known codegen keys excuse mandatory
//! failures. This is Cython translation to C/C++, not native compilation or runtime equivalence.
//! The output directory contains transformed sources, compiler logs, diagnostics/fix applicability,
//! dependency files, convergence failures, and a JSON report with discovered/selected/processed counts.
//!
//! The opt-in `pinned_compiler_context_fidelity` test exercises these compiler contracts on small
//! fixtures. The opt-in `pinned_compiler_formatter_fixtures` test compiles every formatter fixture
//! in `ruff_python_formatter/resources/test/fixtures/ruff/cython/compiled` before and after
//! formatting and safe fixes, and checks that Cython parses the formatted file to the same tree.
//! Set `CYTHON_SOURCE_ROOT` to the absolute path of the pinned checkout and run
//! `cargo test -p ruff_dev pinned_compiler -- --ignored`.

use std::path::PathBuf;

use anyhow::{Result, bail};

mod baseline;
pub(crate) mod builtin_collisions;
mod codegen;
mod parser;
mod validation;

pub(crate) use validation::pinned_cython;

/// Script that compares the trees Cython parses from two files; run it with [`pinned_cython`].
pub(crate) const CYTHON_TREE: &str = include_str!("cython_tree.py");

#[derive(clap::Args)]
pub(crate) struct Args {
    /// The root of a checkout of <https://github.com/cython/cython>.
    path: PathBuf,
    /// Reviewed JSON baseline containing the pinned revision and every positive corpus file.
    #[arg(long)]
    baseline: PathBuf,
    /// Python 3.9+ executable used to run the pinned checkout's compiler without installation.
    #[arg(long, default_value = "python3")]
    python: PathBuf,
    /// New directory for compilation evidence. Refuses to overwrite a previous run.
    #[arg(long, default_value = "target/cython-corpus")]
    validation_output: PathBuf,
}

pub(crate) fn main(args: &Args) -> Result<()> {
    let root = &args.path;
    if !root.join("Cython/Compiler").is_dir() {
        bail!("{} is not a checkout of Cython", root.display());
    }

    let baseline = baseline::Baseline::read(&args.baseline)?;
    baseline.validate_checkout(root)?;
    println!("Code generation\n");
    let round_tripped = codegen::report(root, &baseline)?;
    println!("\nParser (descriptive, including excluded inputs)\n");
    parser::report(root)?;
    println!("\nMandatory contextual compilation\n");
    let compiled = validation::report(root, &baseline, &args.python, &args.validation_output)?;

    if !round_tripped || !compiled {
        bail!("the Cython corpus check failed");
    }
    Ok(())
}
