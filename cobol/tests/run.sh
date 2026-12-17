#!/usr/bin/env bash
# Build and test the COBOL binding. Run from the repository root after the release
# build of the C library. Output goes to target/cobol.
set -euo pipefail
ROOT=$PWD
OUT=$ROOT/target/cobol
mkdir -p "$OUT"
: > "$OUT/results.tsv"
for mode in "" --excel; do
  cargo run --offline --locked -j 2 --quiet -p ricemath-cosmo-wasm --example fixture_results -- $mode >> "$OUT/results.tsv"
done

cobc -x -free -Wall -I cobol/copy -o "$OUT/replay" cobol/tests/replay.cob
RMC_RESULTS="$OUT/results.tsv" COB_LIBRARY_PATH="$ROOT/target/release" \
  COB_PRE_LOAD=libricemath_cosmo_capi "$OUT/replay"

cobc -x -free -Wall -I cobol/copy -o "$OUT/example" cobol/examples/example.cob
COB_LIBRARY_PATH="$ROOT/target/release" COB_PRE_LOAD=libricemath_cosmo_capi "$OUT/example" > "$OUT/example.actual"
cat "$OUT/example.actual"
awk '$0 == "<!-- expected output of cobol/examples/example.cob -->" { m = 1; next }
     m && !b && $0 == "```text" { b = 1; next }
     b && $0 == "```" { exit }
     b' cobol/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected"
diff -u "$OUT/example.expected" "$OUT/example.actual"
