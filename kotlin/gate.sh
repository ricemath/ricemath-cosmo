#!/usr/bin/env bash
# Kotlin package gate: generator check, compile, tests, and the example of the page.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(readlink -f "$0")")")"
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "ERROR: Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "ERROR: Kotlin: java is not installed" >&2; exit 1; }
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in ../lib beside kotlinc" >&2; exit 1; }
out=target/kotlin
lib="$PWD/target/release/libricemath_cosmo_capi.so"
python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-cosmo-capi
test -f "$lib"
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"
# The replay data of the Java step: the C reference values, written here.
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/native_reference.c \
  target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o "$out/native-reference"
"$out/native-reference" > "$out/reference.tsv"
javac --release 22 -Xlint:all -Werror -d "$out/java" java/src/main/java/com/ricemath/cosmo/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" \
  -d "$out/classes" kotlin/src/main/kotlin/com/ricemath/cosmo/kotlin/*.kt kotlin/src/test/kotlin/*.kt
cp="$out/java:$out/classes:$stdlib"
for test in coverage replay errors page; do
  timeout 120 java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
    -Dricemath.cosmo.lib="$lib" -Dricemath.reference="$out/reference.tsv" \
    -cp "$cp" com.ricemath.cosmo.kotlin.TestMain "$test"
done
# The example of the page: the code and the output come from the page.
python3 -I - "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("kotlin/README.md").read_text(encoding="utf-8")
code = re.search(r"Save this as `Example.kt`:\n\n```kotlin\n(.*?)```", text, re.DOTALL)
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
if not code or not want:
    sys.exit("kotlin/README.md: no example or no output block")
Path(sys.argv[1], "Example.kt").write_text(code.group(1), encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(want.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" "$out/example/Example.kt" -d "$out/example/classes"
java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -Dricemath.cosmo.lib="$lib" \
  -cp "$cp:$out/example/classes" ExampleKt | diff -u "$out/example/expected.txt" -
echo "Kotlin: all tests and the example of the page passed"
