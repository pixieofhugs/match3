#!/usr/bin/env bash
# Mutation-test only the lines this branch changed: each "MISSED" line is a
# change the tests would not notice. Usage: tools/mutants_diff.sh [base] [cargo-mutants args...]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
base="${1:-origin/master}"; shift || true
target="${CARGO_TARGET_DIR:-$PWD/target}"
# cargo-mutants copies the tree into TMPDIR; keep it off the /tmp RAM disk.
export TMPDIR="$target/mutants-tmp"
mkdir -p "$TMPDIR"
git diff --src-prefix=a/ --dst-prefix=b/ "$(git merge-base "$base" HEAD)" -- '*.rs' > "$target/mutants.diff"
if [ ! -s "$target/mutants.diff" ]; then echo "no .rs changes vs $base"; exit 0; fi
cargo mutants --in-diff "$target/mutants.diff" --no-shuffle -j "${MUTANTS_JOBS:-4}" -o "$target" "$@"
