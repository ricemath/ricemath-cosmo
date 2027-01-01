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

cobc -x -free -Wall -fstatic-call -A "-I$ROOT/capi/include" -I cobol/copy -I cobol/tests -o "$OUT/replay" cobol/tests/replay.cob cobol/c/rmcosmo_f32.c \
  -L target/release -lricemath_cosmo_capi
RMC_RESULTS="$OUT/results.tsv" LD_LIBRARY_PATH="$ROOT/target/release" "$OUT/replay"

cobc -x -free -Wall -fstatic-call -A "-I$ROOT/capi/include" -I cobol/copy -I cobol/tests -o "$OUT/example" cobol/examples/example.cob \
  -L target/release -lricemath_cosmo_capi
LD_LIBRARY_PATH="$ROOT/target/release" "$OUT/example" > "$OUT/example.actual"
cat "$OUT/example.actual"
awk '$0 == "<!-- expected output of cobol/examples/example.cob -->" { m = 1; next }
     m && !b && $0 == "```text" { b = 1; next }
     b && $0 == "```" { exit }
     b' cobol/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected"
diff -u "$OUT/example.expected" "$OUT/example.actual"

cobc -x -free -Wall -fstatic-call -A "-I$ROOT/capi/include" -I cobol/copy -I cobol/tests -o "$OUT/structure" cobol/tests/structure.cob cobol/tests/parse.c cobol/c/rmcosmo_f32.c \
  -L target/release -lricemath_cosmo_capi
RMC_DATA="$ROOT/tests/data" LD_LIBRARY_PATH="$ROOT/target/release" "$OUT/structure"

cobc -x -free -Wall -fstatic-call -A "-I$ROOT/capi/include" -I cobol/copy -I cobol/tests -o "$OUT/halo" cobol/tests/halo.cob cobol/tests/parse.c cobol/c/rmcosmo_f32.c \
  -L target/release -lricemath_cosmo_capi
RMC_DATA="$ROOT/tests/data" LD_LIBRARY_PATH="$ROOT/target/release" "$OUT/halo"

# Settings copybooks: metadata, configuration, errors and recovery.
cobc -x -free -Wall -fstatic-call -I cobol/copy -o "$OUT/settings" cobol/tests/settings.cob \
  -L target/release -lricemath_cosmo_capi
LD_LIBRARY_PATH="$ROOT/target/release" "$OUT/settings"
