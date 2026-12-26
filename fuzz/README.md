# ruff-fuzz

Fuzzers and associated utilities for automatic testing of Ruff.

## Usage

To use the fuzzers provided in this directory, start by invoking:

```bash
./fuzz/init-fuzzer.sh
```

This will install [`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz) and optionally download a
[dataset](https://zenodo.org/record/3628784) which improves the efficacy of the testing.

> [!NOTE]
>
> Most fuzzers share `corpus/common`. The Cython targets share `corpus/cython`, seeded from repository
> fixtures. Use `./fuzz/init-fuzzer.sh --cython-only` to initialise them without downloads.

The dataset may take several hours to download and clean, so if you're just looking to try out the
fuzzers, skip the dataset download, though be warned that some features simply cannot be tested
without it (very unlikely for the fuzzer to generate valid python code from "thin air").

Once you have initialised the fuzzers, you can then execute any fuzzer with:

```bash
uv run --only-dev cargo fuzz run -s none name_of_fuzzer -- -timeout=1
```

> [!NOTE]
>
> Users using Apple M1 devices must use a nightly compiler and omit the `-s none` portion of this
> command, as this architecture does not support fuzzing without a sanitizer.
>
> ```shell
> uv run --only-dev cargo +nightly fuzz run name_of_fuzzer -- -timeout=1
> ```

You can view the names of the available fuzzers with `uv run --only-dev cargo fuzz list`.
For specific details about how each fuzzer works, please read this document in its entirety.

> [!NOTE]
>
> Re-run `./init-fuzzer.sh` (say no to the dataset download) after adding more file-based test cases
> to the repository. This will make sure that the corpus is up to date with any new Python code
> added to the repository.

### Debugging a crash

Once you've found a crash, you'll need to debug it.
The easiest first step in this process is to minimise the input such that the crash is still
triggered with a smaller input.
`cargo-fuzz` supports this out of the box with:

```bash
uv run --only-dev cargo fuzz tmin -s none name_of_fuzzer artifacts/name_of_fuzzer/crash-...
```

From here, you will need to analyse the input and potentially the behaviour of the program.
The debugging process from here is unfortunately less well-defined, so you will need to apply some
expertise here.
Happy hunting!

## A brief introduction to fuzzers

Fuzzing, or fuzz testing, is the process of providing generated data to a program under test.
The most common variety of fuzzers are mutational fuzzers; given a set of existing inputs (a
"corpus"), it will attempt to slightly change (or "mutate") these inputs into new inputs that cover
parts of the code that haven't yet been observed.
Using this strategy, we can quite efficiently generate testcases which cover significant portions of
the program, both with expected and unexpected data.
[This is really quite effective for finding bugs.](https://github.com/rust-fuzz/trophy-case)

The fuzzers here use [`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz), a utility which allows
Rust to integrate with [libFuzzer](https://llvm.org/docs/LibFuzzer.html), the fuzzer library built
into LLVM.
Each source file present in [`fuzz_targets`](fuzz_targets) is a harness, which is, in effect, a unit
test which can handle different inputs.
When an input is provided to a harness, the harness processes this data and libFuzzer observes the
code coverage and any special values used in comparisons over the course of the run.
Special values are preserved for future mutations and inputs which cover new regions of code are
added to the corpus.

## Each fuzzer harness in detail

Each fuzzer harness in [`fuzz_targets`](fuzz_targets) targets a different aspect of Ruff and tests
them in different ways. While there is implementation-specific documentation in the source code
itself, each harness is briefly described below.

### `ty_check_invalid_syntax`

This fuzz harness checks that the type checker (ty) does not panic when checking a source
file with invalid syntax. This rejects any corpus entries that is already valid Python code.
Currently, this is limited to syntax errors that's produced by Ruff's Python parser which means
that it does not cover all possible syntax errors (<https://github.com/astral-sh/ruff/issues/11934>).
A possible workaround for now would be to bypass the parser and run the type checker on all inputs
regardless of syntax errors.

### `ruff_parse_simple`

This fuzz harness does not perform any "smart" testing of Ruff; it merely checks that the parsing
and unparsing of a particular input (what would normally be a source code file) does not crash.
It also attempts to verify that the locations of tokens and errors identified do not fall in the
middle of a UTF-8 code point, which may cause downstream panics.
While this is unlikely to find any issues on its own, it executes very quickly and covers a large
and diverse code region that may speed up the generation of inputs and therefore make a more
valuable corpus quickly.
It is particularly useful if you skip the dataset generation.

### `ruff_parse_idempotency`

This fuzz harness checks that Ruff's parser is idempotent in order to check that it is not
incorrectly parsing or unparsing an input.
It can be built in two modes: default (where it is only checked that the parser does not enter an
unstable state) or full idempotency (the parser is checked to ensure that it will _always_ produce
the same output after the first unparsing).
Full idempotency mode can be used by enabling the `full-idempotency` feature when running the
fuzzer, but this may be too strict of a restriction for initial testing.

### `ruff_fix_validity`

This fuzz harness checks that fixes applied by Ruff do not introduce new errors using the existing
[`ruff_linter::test::test_snippet`](../crates/ruff_linter/src/test.rs) testing utility.
It currently is only configured to use default settings, but may be extended in future versions to
test non-default linter settings.

### Cython targets

`ruff_parse_cython` checks token and diagnostic UTF-8 boundaries, including recovery trees, and
exercises code generation on valid inputs. `ruff_formatter_cython_idempotency` checks that formatting
preserves parse validity and converges. `ruff_fix_cython_validity` checks default safe fixes for parse
validity and convergence. Each target exercises `.pyx`, `.pxd`, `.pxi`, and pure-Python Cython modes.
The fix target treats companions as unresolved rather than reading arbitrary filesystem paths from
fuzz inputs. These are same-parser invariants, not compiler or runtime equivalence checks.

For a bounded smoke run:

```sh
./fuzz/init-fuzzer.sh --cython-only
uv run --only-dev cargo fuzz run --dev -s none ruff_parse_cython -- -runs=64 -timeout=5
```

#### Long runs

Run long sessions on Linux with AddressSanitizer. Instrumented (`-s address`) builds do not currently
link on macOS with the nightly toolchain. Run each target for about three hours:

```sh
./fuzz/init-fuzzer.sh --cython-only
for target in ruff_parse_cython ruff_formatter_cython_idempotency ruff_fix_cython_validity; do
  uv run --only-dev cargo fuzz run -s address "$target" -- -max_total_time=10800 -max_len=4096 -timeout=5
done
```

Building all nine targets with `-s address` peaked at roughly 14 GB of memory with four jobs, so
use `--jobs` to limit parallelism on smaller machines. Building only the Cython targets needs less.

Run these targets before each release that changes Cython parsing, formatting, or fixes, and after
large parser or formatter changes. An occasional (for example monthly) long run is also useful. The
`daily_fuzz` workflow only exercises the Python fuzzing script, not these targets.

To triage a crash, first reproduce the input on a build without the Cython changes (for example
with `ruff_parse_simple` or the Python targets) to check that it is not an upstream issue.
Then minimise it with `cargo fuzz tmin -s address <target> <artifact>` and add it as a parser or
formatter fixture.

The pinned compiler gate is separate:

```sh
cargo dev cython-corpus path/to/cython \
  --baseline crates/ruff_dev/src/cython_corpus/baseline.json \
  --validation-output target/cython-corpus
```

Use a clean checkout at the baseline revision. The output directory must not already exist.
The legacy 189/1322 AST selection and its three reviewed generator exceptions are unchanged.
An additional fixed 18-file selection uses explicit language level 3, real C/C++ consumers, and
include paths; absent language directives do not exclude these inputs. Every selected original,
formatted, generated, and safely fixed source must translate successfully with the pinned Cython
compiler. `.pxi` fragments and `.pxd` declarations are compiled through their recorded consumers.
Compiler output and convergence evidence are retained in `report.json` and per-input artifacts.
Translation to C/C++ does not establish native build success or unchanged runtime meaning; unselected
files remain unmeasured by this compiler gate, not classified as broken.

### `ruff_formatter_idempotency`

This fuzz harness ensures that the formatter is [idempotent](https://en.wikipedia.org/wiki/Idempotence)
which detects possible unsteady states of Ruff's formatter.

### `ruff_formatter_validity`

This fuzz harness checks that Ruff's formatter does not introduce new linter errors/warnings by
linting once, counting the number of each error type, then formatting, then linting again and
ensuring that the number of each error type does not increase across formats. This has the
beneficial side effect of discovering cases where the linter does not discover a lint error when
it should have due to a formatting inconsistency.
