#!/bin/bash
set -eu

# https://stackoverflow.com/a/246128/3549270
SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )

cd "$SCRIPT_DIR"

case "${1:-}" in
  ""|--cython-only) ;;
  *) echo "Usage: $0 [--cython-only]" >&2; exit 2 ;;
esac

mkdir -p corpus/cython
for target in ruff_parse_cython ruff_formatter_cython_idempotency ruff_fix_cython_validity; do
  if [ ! -e "corpus/$target" ]; then
    ln -s ./cython "corpus/$target"
  fi
done

# Keep relative paths so same-named fixtures do not overwrite one another.
while IFS= read -r -d '' fixture; do
  destination="corpus/cython/${fixture#../}"
  mkdir -p "$(dirname "$destination")"
  cp "$fixture" "$destination"
done < <(find ../crates/ruff_python_parser/resources \
  ../crates/ruff_python_formatter/resources ../crates/ruff_linter/resources \
  -type f \( -name "*.pyx" -o -name "*.pxd" -o -name "*.pxi" -o -path "*/cython/*.py" \) -print0)

if [ "${1:-}" = "--cython-only" ]; then
  echo "Cython corpus ready (repository fixtures only; no downloads)."
  exit 0
fi

if [ ! -d corpus/common ]; then
  mkdir -p corpus/common

  echo "Creating symlinks for fuzz targets to the common corpus directory..."
  for target in fuzz_targets/*; do
    corpus_dir="$(basename "$target" .rs)"
    if [ ! -e "corpus/$corpus_dir" ]; then
      ln -vs "./common" "corpus/$corpus_dir"
    fi
  done

  (
    cd corpus/common

    read -p "Would you like to build a corpus from a python source code dataset? (this will take a long time!) [Y/n] " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
      echo "Downloading the Python source code dataset..."
      curl -L 'https://zenodo.org/record/3628784/files/python-corpus.tar.gz?download=1' | tar xz
    fi

    # Build a smaller corpus in addition to the (optional) larger corpus
    echo "Building a smaller corpus dataset..."
    curl -L 'https://github.com/python/cpython/archive/refs/tags/v3.13.0.tar.gz' | tar xz
    cp -r "../../../crates/ty_python_semantic/resources/corpus" "ty_python_semantic"
    cp -r "../../../crates/ruff_linter/resources/test/fixtures" "ruff_linter"
    cp -r "../../../crates/ruff_python_formatter/resources/test/fixtures" "ruff_python_formatter"
    cp -r "../../../crates/ruff_python_parser/resources" "ruff_python_parser"

    # Delete all non-Python files
    find . -type f -not -name "*.py" -delete
  )

  echo "Minifying the corpus dataset..."
  if [[ "$OSTYPE" == "darwin"* ]]; then
    uv run --only-dev cargo +nightly fuzz cmin ruff_fix_validity corpus/common -- -timeout=5
  else
    uv run --only-dev cargo fuzz cmin -s none ruff_fix_validity corpus/common -- -timeout=5
  fi
fi

echo "Done! You are ready to fuzz"
