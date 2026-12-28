#!/usr/bin/env bash
# Gate of the Swift package: generator check, build with warnings as errors, XCTest tests, and
# the example of the page. Run from anywhere: bash swift/gate.sh
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."
ROOT="$PWD"
OUT="$ROOT/target/swift"
LIB_DIR="$ROOT/target/release"
fail() { echo "swift gate: ERROR: $*" >&2; exit 1; }
for tool in cargo cc python3; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done

echo "== Swift: the generated files and the function table match the headers"
python3 -I tools/gen_swift.py --check

echo "== Swift: the C library"
cargo build --release --offline --locked -p ricemath-cosmo-capi
test -f "$LIB_DIR/libricemath_cosmo_capi.so" || fail "target/release/libricemath_cosmo_capi.so was not made"
test -f "$LIB_DIR/libricemath_cosmo_capi.a" || fail "target/release/libricemath_cosmo_capi.a was not made"

echo "== Swift: the replay data (the command of the Java step, with its output in target/swift)"
mkdir -p "$OUT"
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/native_reference.c \
  "$LIB_DIR/libricemath_cosmo_capi.a" -ldl -lpthread -lm -o "$OUT/native-reference"
"$OUT/native-reference" > "$OUT/reference.tsv"
test -s "$OUT/reference.tsv" || fail "the reference data is empty"
export RICEMATH_SWIFT_REFERENCE="$OUT/reference.tsv"

LINK=(-Xlinker "-L$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")
WARN=(-Xswiftc -warnings-as-errors)

echo "== Swift: build with warnings as errors"
swift build --package-path swift --scratch-path "$OUT" "${WARN[@]}" "${LINK[@]}"

echo "== Swift: XCTest tests"
swift test --package-path swift --scratch-path "$OUT" "${WARN[@]}" "${LINK[@]}" 2>&1 | tee "$OUT/test-output.txt"
executed=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with.*/\1/p' "$OUT/test-output.txt" | tail -n 1)
test -n "$executed" || fail "no XCTest line 'Executed N tests' in the test output"
test "$executed" -gt 0 || fail "no test was executed"
if grep -q -i "skipped" "$OUT/test-output.txt"; then fail "a test was skipped"; fi
if grep -q "with [1-9][0-9]* failure" "$OUT/test-output.txt"; then fail "a test failed"; fi
echo "Swift: $executed tests executed"

echo "== Swift: the example of the page"
page_block() {
  awk -v want="$1" '/^## Complete example/ {on = 1; next}
    on && !inside && $0 == "```" want {inside = 1; next}
    inside && $0 == "```" {exit}
    inside {print}' swift/README.md
}
page_block swift > "$OUT/example-page.swift"
page_block text > "$OUT/example-page.txt"
test -s "$OUT/example-page.swift" || fail "swift/README.md has no example in the section Complete example"
test -s "$OUT/example-page.txt" || fail "swift/README.md has no output of the example"
cmp "$OUT/example-page.swift" swift/Sources/RiceMathCosmoExample/main.swift \
  || fail "the example of the page is not swift/Sources/RiceMathCosmoExample/main.swift"
swift run --skip-build --package-path swift --scratch-path "$OUT" RiceMathCosmoExample > "$OUT/example-run.txt"
diff "$OUT/example-page.txt" "$OUT/example-run.txt" || fail "the output of the example differs from the page"
echo "Swift: the example runs and its output equals the page"
