#!/usr/bin/env bash
# Visual Basic gate: build the projects, run the tests and the example of the page.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(readlink -f "$0")")")"
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
out=target/vb
lib="$PWD/target/release/libricemath_cosmo_capi.so"
cargo build --release --offline --locked -p ricemath-cosmo-capi
test -f "$lib"
# The replay data are the committed files of tests/fixtures and tests/data, the same files that the C# step reads.
for f in tests/fixtures/values_f32.tsv tests/fixtures/models_f32.tsv tests/fixtures/models.tsv \
  tests/data/transfer_eh98.tsv tests/data/uncertain_reference.tsv; do
  test -f "$f" || { echo "ERROR: Visual Basic: replay file $f is missing" >&2; exit 1; }
done
rm -rf "$out/nosrc" "$out/example"
mkdir -p "$out/nosrc" "$out/example"
for proj in vb/tests/RiceMath.Cosmo.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/$out/nosrc"
  dotnet build "$proj" --no-restore -c Release -warnaserror -nodeReuse:false
done
RICEMATH_COSMO_LIB="$lib" timeout 120 dotnet "$out/bin/RiceMath.Cosmo.Vb.Tests/Release/net10.0/RiceMath.Cosmo.Vb.Tests.dll"
# The code and the output of the example come from the page.
python3 -I - "$out/example/expected.txt" <<'PY'
import re
import sys
from pathlib import Path

text = Path("vb/README.md").read_text(encoding="utf-8")
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
code = re.search(r"```vb\n(.*?)```", text, re.DOTALL)
if not want or not code:
    sys.exit("vb/README.md: no example or no output block")
src = Path("vb/example/Program.vb").read_text(encoding="utf-8").replace("\r\n", "\n")
if src != code.group(1):
    sys.exit("vb/README.md: the example on the page is not vb/example/Program.vb")
Path(sys.argv[1]).write_text(want.group(1), encoding="utf-8")
PY
RICEMATH_COSMO_LIB="$lib" timeout 60 dotnet "$out/bin/Example/Release/net10.0/Example.dll" | diff -u "$out/example/expected.txt" -
echo "Visual Basic: all tests and the example of the page passed"
