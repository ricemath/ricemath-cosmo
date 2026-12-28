#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN". A tool or a Rust target that a step needs and that is missing is an error, never a skip.
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
# Every tool folder of this gate goes on PATH once, here.
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
GATE_DIR="${0%/*}"
if [ "$GATE_DIR" = "$0" ]; then GATE_DIR=.; fi

fail() { echo "gate: ERROR: $*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed 2>/dev/null) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

# Prerequisites: checked before any build.
for tool in aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint \
  maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 R Rscript \
  qemu-aarch64 qemu-riscv64 riscv64-linux-gnu-gcc ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu riscv64gc-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])' 2>/dev/null) || PY_INC=""
[ -n "$PY_INC" ] && [ -f "$PY_INC/Python.h" ] || fail "required Python header Python.h is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
[ -d /usr/aarch64-linux-gnu ] || fail "required sysroot /usr/aarch64-linux-gnu is missing"
[ -d /usr/riscv64-linux-gnu ] || fail "required sysroot /usr/riscv64-linux-gnu is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"
for tool in javac java javadoc jar; do
  require_tool "$tool"
done
# The C# steps need the .NET SDK. It is not installed by the gate: when it is missing, the gate stops here.
for tool in dotnet; do
  require_tool "$tool"
done

cd "$GATE_DIR/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "the checked copy of the shared number crate matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "NOTICE has the licence texts of the crates that compiled packages contain (standard-library check of the current workspace)"
python3 -I tools/third_party_notices.py --check

step "licence files of the wheel, npm package and C archive are the root files"
bash tools/python/stage_licences.sh
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$f" "python/$f" || fail "python/$f is not the root $f"; done
python3 -I - <<'PY_NOTICE'
import json, pathlib, re
root = pathlib.Path(".")
pkg = json.loads((root / "wasm/js/package.json").read_text())
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    assert name in pkg["files"], "wasm/js/package.json files lacks " + name
    assert name in (root / "wasm/build-npm.sh").read_text(), "wasm/build-npm.sh does not copy " + name
text = (root / ".github/workflows/c-release.yml").read_text()
assert re.search(r"cp LICENSE-MIT LICENSE-APACHE NOTICE", text), "c-release.yml does not copy NOTICE"
print("npm and C archive carry LICENSE-MIT, LICENSE-APACHE and NOTICE")
PY_NOTICE
cmp NOTICE python/NOTICE >/dev/null && echo "python/ copies equal the root files"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
bash .github/workflows/check-pins.sh .github/workflows

step "wheels.yml publish job: py-v trigger, pypi environment, id-token only in publish, no retired macOS runner (standard-library check)"
python3 -I tools/release/check_wheels_publish.py --self-test
python3 -I tools/release/check_wheels_publish.py .github/workflows/wheels.yml
python3 -I tools/release/check_wheels_publish.py --runners .github/workflows

step "npm.yml publish: tag npm-v* only, environment npm, dry run on manual run, pinned actions (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "python/pyproject.toml has the version of the root Cargo.toml (standard-library check)"
python3 -I tools/release/check_wheels_publish.py --version .

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
import sys
from pathlib import Path

LICENSE = "MIT OR Apache-2.0"
ORCID_FILLED = re.compile(
    r"^\s*(-\s+)?orcid:[ \t]*([^\s\"'#]|[\"'][^\"'])", re.MULTILINE
)


def cff_value(text, key):
    """Top-level scalar `key: value` of the CFF text; None when absent."""
    m = re.search(rf"^{re.escape(key)}:[ \t]*(.*?)[ \t]*$", text, re.MULTILINE)
    if m is None:
        return None
    v = m.group(1)
    if len(v) >= 2 and v[0] == v[-1] and v[0] in "\"'":
        v = v[1:-1]
    return v


def check_cff(cff):
    """Return (errors, title) for the CITATION.cff text."""
    errors = []
    if cff_value(cff, "cff-version") != "1.2.0":
        errors.append("CITATION.cff: cff-version must be 1.2.0")
    title = cff_value(cff, "title")
    if not title:
        errors.append("CITATION.cff: title is missing")
    if cff_value(cff, "license") != LICENSE:
        errors.append(f"CITATION.cff: license must be {LICENSE}")
    errors += [
        f"CITATION.cff: {key} must be absent or empty"
        for key in ("doi", "date-released")
        if cff_value(cff, key) not in (None, "")
    ]
    if ORCID_FILLED.search(cff):
        errors.append("CITATION.cff: orcid must be absent or empty")
    return errors, title


def check_zenodo(z, title):
    """Return the errors of the parsed .zenodo.json value."""
    if not isinstance(z, dict):
        return [".zenodo.json: top level must be an object"]
    errors = []
    if z.get("title") != title:
        errors.append(".zenodo.json: title must equal the title of CITATION.cff")
    if z.get("license") != LICENSE:
        errors.append(f".zenodo.json: license must be {LICENSE}")
    errors += [
        f".zenodo.json: {key} must be empty"
        for key in ("doi", "publication_date")
        if z.get(key, "") != ""
    ]
    if any(c.get("orcid", "") != "" for c in z.get("creators", [])):
        errors.append(".zenodo.json: creator orcid must be empty")
    return errors


def main():
    root = Path.cwd()
    errors, title = check_cff((root / "CITATION.cff").read_text(encoding="utf-8"))
    try:
        z = json.loads((root / ".zenodo.json").read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        errors.append(f".zenodo.json: does not parse as JSON: {e}")
    else:
        errors += check_zenodo(z, title)
    for e in errors:
        print(f"gate: ERROR: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Paths outside the include list of Cargo.toml that a test or the build reads; empty for none.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    print(f"gate: ERROR: crates.io package: {message}", file=sys.stderr)
    sys.exit(1)


def main():
    r = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    if r.returncode != 0:
        fail(f"cargo package --list failed (exit {r.returncode}): {r.stderr.strip()}")
    paths = [p for p in r.stdout.splitlines() if p.strip()]
    for p in paths:
        if p not in ALLOWED and not p.startswith(FOLDERS) and p not in EXTRA:
            fail(f"path not allowed in the package: {p}")
    for p in REQUIRED:
        if p not in paths:
            fail(f"required path missing from the package: {p}")
    fd, name = tempfile.mkstemp(suffix=".tar.gz")
    os.close(fd)
    try:
        with tarfile.open(name, "w:gz") as tar:
            for p in paths:
                if Path(p).is_file():
                    tar.add(p)
        size = os.path.getsize(name)
    finally:
        os.remove(name)
    if size > LIMIT:
        fail(f"archive is {size} bytes, more than {LIMIT}")
    print(f"crates.io package: {len(paths)} files, archive {size} bytes")


main()
PY_PACKAGE

step "crates.io package: unpack it and run its own tests (no python3, node or git on PATH)"
# The test of a user who downloads the crate. The core crate is not on crates.io yet, and cargo does not
# use [patch.crates-io] of a packaged manifest: the patch comes from --config, and the copy of
# vendor/generated/num-core in the unpacked folder exists only for this test.
repo_root="$(cd "$GATE_DIR/.." && pwd)"
core_patch='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
rm -f "$repo_root"/target/package/ricemath-cosmo-[0-9]*.crate
(cd "$repo_root" && cargo package --no-verify --allow-dirty --offline --config "$core_patch")
crate_files=("$repo_root"/target/package/ricemath-cosmo-[0-9]*.crate)
[ "${#crate_files[@]}" -eq 1 ] && [ -f "${crate_files[0]}" ] || fail "expected exactly one ricemath-cosmo .crate file"
unpack_dir="$(mktemp -d "${TMPDIR:-/tmp}/ricemath-package-test.XXXXXX")"
tool_dir="$(mktemp -d "${TMPDIR:-/tmp}/ricemath-package-tools.XXXXXX")"
tar -xzf "${crate_files[0]}" -C "$unpack_dir"
package_dir=("$unpack_dir"/ricemath-cosmo-[0-9]*)
[ "${#package_dir[@]}" -eq 1 ] && [ -d "${package_dir[0]}" ] || fail "the unpacked package folder is missing"
mkdir -p "${package_dir[0]}/vendor/generated"
cp -R "$repo_root/vendor/generated/num-core" "${package_dir[0]}/vendor/generated/num-core"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path="$(command -v "$tool")" || fail "required tool $tool is not installed"
  ln -s "$tool_path" "$tool_dir/$tool"
done
package_log="$unpack_dir/test.log"
(cd "${package_dir[0]}" && env -u RICEMATH_REPO_TESTS PATH="$tool_dir" CARGO_TARGET_DIR="$repo_root/target/package-test" \
  cargo test --offline --config "$core_patch") 2>&1 | tee "$package_log"
package_tests=$(grep -E '^test result: ok\. [0-9]+ passed' "$package_log" | awk '{n += $4} END {print n + 0}')
[ "$package_tests" -gt 0 ] || fail "the unpacked package ran no test"
echo "unpacked package: $package_tests tests passed"
rm -rf "$unpack_dir" "$tool_dir"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "register of sources and methods (standard-library check)"
python3 -I tools/bibliography.py --check

step "each uncertainty form of the C header has an Excel XLL form (standard-library check)"
python3 -I tools/check_excel_xll_coverage.py --self-test

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user text: no plan row, no task name in pages, citations, doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "exact numbers: no rounded decimal text in the files of tools/exact_scope.txt (standard-library check)"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
# These directories are optional until the corresponding bindings exist.
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -d wasm/js ] && [ -n "$(find wasm/js -name '*.js')" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-cosmo --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-cosmo --features simd
cargo build --offline --locked $J -p ricemath-cosmo --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_COSMO_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-cosmo --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-cosmo --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-cosmo --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64)
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-cosmo --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels

step "riscv64gc: crate tests under qemu-user, release build"
# Release build on purpose: the debug build of the fixture replays under qemu-user is too slow for the
# time limit of a cross run. The other targets keep their own profile.
QEMU_RV=$(command -v qemu-riscv64-static || command -v qemu-riscv64)
CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_GNU_LINKER=riscv64-linux-gnu-gcc CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_GNU_RUNNER="$QEMU_RV -L /usr/riscv64-linux-gnu" cargo test --offline --locked $J --release -p ricemath-cosmo --target riscv64gc-unknown-linux-gnu

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-cosmo-capi
mkdir -p target/capi

step "C library: header equals exports"
python3 -I tools/test_check_c_exports.py
python3 -I tools/check_c_exports.py target/release/libricemath_cosmo_capi.a capi/include/ricemath_cosmo.h capi/include/ricemath_cosmo_uncertain.h

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: header is valid C++11"
printf '#include "ricemath_cosmo.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_cosmo_capi -lm -o target/capi/example-shared
awk '$0 == "<!-- expected output of capi/examples/example.c -->" { m = 1; next }
     m && !b && $0 == "```text" { b = 1; next }
     b && $0 == "```" { exit }
     b' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example | diff -u target/capi/example.expected -
LD_LIBRARY_PATH=target/release target/capi/example-shared | diff -u target/capi/example.expected -

step "Java: release 22, all compiler warnings are errors"
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/cosmo/*.java java/src/test/java/com/ricemath/cosmo/*.java
step "Java: header coverage, oracle replay, error recovery, four threads and loader"
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/native_reference.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/java/native-reference
target/java/native-reference > target/java/reference.tsv
for test in CoverageTest SettingsTest HaloTest ReplayTest BehaviorTest LoaderTest PageTest NativeReferenceTest StructureTest UncertainTypesTest UncertainPropagateTest CompatibilityTest; do
  timeout 60 java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -Dricemath.cosmo.lib="$PWD/target/release/libricemath_cosmo_capi.so" -cp target/java/classes "com.ricemath.cosmo.$test"
done
step "Java: javadoc with full doclint and warnings as errors"
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc java/src/main/java/com/ricemath/cosmo/*.java

step "Java: jar with the library of this platform, replay from the jar with no library property and no library path; pom.xml fields and version"
case "$(uname -s)" in Linux) jos=linux ;; Darwin) jos=macos ;; *) jos=windows ;; esac
case "$(uname -m)" in x86_64|amd64) jarch=x86_64 ;; *) jarch=aarch64 ;; esac
jlib=$(basename "$(ls target/release/libricemath_cosmo_capi.so target/release/libricemath_cosmo_capi.dylib target/release/ricemath_cosmo_capi.dll 2>/dev/null | head -n 1)")
rm -rf target/java/jar
mkdir -p "target/java/jar/native/$jos-$jarch"
cp -R target/java/classes/. target/java/jar/
cp "target/release/$jlib" "target/java/jar/native/$jos-$jarch/"
jar --create --file target/java/ricemath-cosmo-all.jar -C target/java/jar .
env -u RICEMATH_COSMO_LIB -u LD_LIBRARY_PATH timeout 60 java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/java/ricemath-cosmo-all.jar com.ricemath.cosmo.ReplayTest
python3 -I - <<'PY'
import re, xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def text(path):
    node = root.find(path, ns)
    return (node.text or "").strip() if node is not None else ""
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url", "m:scm/m:url",
             "m:scm/m:connection", "m:developers/m:developer/m:name"):
    assert text(path), "pom.xml lacks " + path
assert text("m:groupId") == "com.ricemath" and text("m:artifactId") == "ricemath-cosmo"
assert len(root.findall("m:licenses/m:license", ns)) == 2, "pom.xml needs the MIT and Apache-2.0 licences"
assert root.find("m:dependencies", ns) is None, "pom.xml must have no dependency"
cargo = re.search(r'^version = "([^"]*)"', open("Cargo.toml").read(), re.M).group(1)
assert text("m:version") == cargo, "pom.xml version %s is not Cargo.toml version %s" % (text("m:version"), cargo)
PY

step "C#: restore with no package source, build with warnings as errors (output under target/csharp)"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet restore csharp/tests/RiceMath.Cosmo.Tests.csproj --configfile csharp/nuget.config
dotnet build csharp/tests/RiceMath.Cosmo.Tests.csproj --no-restore -c Release -nodeReuse:false
step "C#: dotnet format verifies no change"
dotnet format csharp/src/RiceMath.Cosmo.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Cosmo.Tests.csproj --verify-no-changes --no-restore
step "C#: header coverage, replay, errors, four threads, loader and page"
RICEMATH_COSMO_LIB="$PWD/target/release/libricemath_cosmo_capi.so" timeout 60 dotnet target/csharp/bin/RiceMath.Cosmo.Tests/Release/net10.0/RiceMath.Cosmo.Tests.dll

step "C#: pack the NuGet package for this platform, check its metadata, replay from the local package folder"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) cs_rid=linux-x64; cs_lib=libricemath_cosmo_capi.so ;;
  Linux-aarch64) cs_rid=linux-arm64; cs_lib=libricemath_cosmo_capi.so ;;
  Darwin-x86_64) cs_rid=osx-x64; cs_lib=libricemath_cosmo_capi.dylib ;;
  Darwin-arm64) cs_rid=osx-arm64; cs_lib=libricemath_cosmo_capi.dylib ;;
  *) fail "no C# runtime id for $(uname -s)-$(uname -m)" ;;
esac
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$cs_version" ] || fail "Cargo.toml has no version"
rm -rf target/csharp/native target/csharp/nupkg target/csharp/packages
mkdir -p "target/csharp/native/$cs_rid/native" target/csharp/nupkg
cp "target/release/$cs_lib" "target/csharp/native/$cs_rid/native/"
dotnet restore csharp/src/RiceMath.Cosmo.csproj --configfile csharp/nuget.config
dotnet pack csharp/src/RiceMath.Cosmo.csproj --no-restore -c Release -nodeReuse:false -p:Version="$cs_version" -o target/csharp/nupkg
python3 -I - "$cs_version" "$cs_rid" "$cs_lib" <<'PY'
import re, sys, zipfile
version, rid, lib = sys.argv[1:4]
z = zipfile.ZipFile("target/csharp/nupkg/RiceMath.Cosmo.%s.nupkg" % version)
names = z.namelist()
nuspec = z.read("RiceMath.Cosmo.nuspec").decode()
def tag(name):
    m = re.search(r"<%s[^>]*>([^<]*)</%s>" % (name, name), nuspec)
    assert m, "nuspec lacks " + name
    return m.group(1)
assert tag("id") == "RiceMath.Cosmo"
assert tag("version") == version, "package version %s is not Cargo.toml version %s" % (tag("version"), version)
assert tag("license") == "MIT OR Apache-2.0"
assert tag("readme") == "README.md" and "README.md" in names
assert tag("projectUrl").rstrip("/") == "https://ricemath.com"
assert re.search(r'<repository [^>]*url="https://[^"]+"', nuspec), "nuspec lacks the repository url"
assert "<dependencies" not in nuspec or re.search(r"<dependencies>\s*<group [^>]*/>\s*</dependencies>|<dependencies\s*/>", nuspec), "package must have no dependency"
assert "runtimes/%s/native/%s" % (rid, lib) in names, "package lacks the C library for " + rid
assert any(n.startswith("lib/net10.0/RiceMath.Cosmo.") and n.endswith(".xml") for n in names), "package lacks the XML documentation"
PY
test "$(sed -n 's/.*<Version>\(.*\)<\/Version>.*/\1/p' csharp/src/RiceMath.Cosmo.csproj)" = "$cs_version" || fail "csharp/src/RiceMath.Cosmo.csproj version is not the Cargo.toml version"
dotnet restore csharp/package-tests/RiceMath.Cosmo.PackageTests.csproj --source "$PWD/target/csharp/nupkg" --packages "$PWD/target/csharp/packages" -p:CosmoPackageVersion="$cs_version"
dotnet build csharp/package-tests/RiceMath.Cosmo.PackageTests.csproj --no-restore -c Release -nodeReuse:false -p:CosmoPackageVersion="$cs_version"
env -u RICEMATH_COSMO_LIB LD_LIBRARY_PATH= timeout 60 dotnet target/csharp/bin/RiceMath.Cosmo.PackageTests/Release/net10.0/RiceMath.Cosmo.PackageTests.dll

step "nuget.yml: publish on a v* tag only, environment nuget, pinned actions, no foreign workflow (standard-library check)"
python3 -I - <<'PY'
import re
text = open(".github/workflows/nuget.yml").read()
assert re.search(r"^  push:\n    tags: \['v\*'\]\n  workflow_dispatch:", text, re.M), "nuget.yml must start on a v* tag or by hand"
assert text.count("environment: nuget\n") == 1, "only the publish job uses the environment nuget"
publish = text[text.index("\n  publish:"):]
assert "startsWith(github.ref, 'refs/tags/v')" in publish, "the publish job must run on a v* tag only"
assert "dotnet nuget push" not in text[:text.index("\n  publish:")], "only the publish job pushes"
assert "NUGET_API_KEY" in publish and "is not set" in publish, "the publish job must stop with a message when its secret is not set"
assert "already on NuGet" in publish, "the publish job must do nothing when the version is on NuGet"
uses = re.findall(r"^\s*(?:-\s+)?uses:\s*(\S+)(.*)$", text, re.M)
assert uses, "nuget.yml has no uses line"
for ref, rest in uses:
    assert re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[0-9a-f]{40}", ref), "action not pinned by full commit id: " + ref
    assert not ref.startswith("ricemath/"), "uses must not name a workflow of another repository: " + ref
PY
step "C#: dotnet format of the package tests"
dotnet format csharp/package-tests/RiceMath.Cosmo.PackageTests.csproj --verify-no-changes --no-restore

step "COBOL: build and fixture replay (cobol/)"
cobc --version | head -n 1 | grep -Eq ' ([3-9]|[1-9][0-9]+)\.' || fail "cobc is older than GnuCOBOL 3"
cargo build --offline --locked $J --release -p ricemath-cosmo-capi
bash cobol/tests/run.sh

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-cosmo-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_cosmo_wasm.wasm target/wasm/ricemath_cosmo_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_cosmo_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_cosmo_wasm.wasm < target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node wasm/tests/spectrum.mjs target/wasm/ricemath_cosmo_wasm.wasm
node wasm/tests/uncertain.mjs target/wasm/ricemath_cosmo_wasm.wasm
node wasm/tests/settings.mjs target/wasm/ricemath_cosmo_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_cosmo_wasm.wasm > target/wasm/example.actual
awk '$0 == "<!-- expected output of wasm/js/example.mjs -->" { m = 1; next }
     m && !b && $0 == "```text" { b = 1; next }
     b && $0 == "```" { exit }
     b' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Go: build, vet, standard library only (go/)"
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/${copy##*/}"
  cmp -s "$original" "$copy" || fail "fixture copies differ: $original and $copy"
done
test ! -e go/go.sum
! grep -q '^require' go/go.mod || { echo "go/go.mod has a require line"; exit 1; }
(
  cd go
  go build ./...
  go vet -tags ricemath_capi ./...
)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s -l:\n%s\n' "$tool" "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(
  cd go
  staticcheck -tags ricemath_capi ./...
)
(
  cd go
  golangci-lint run --build-tags ricemath_capi ./...
)

step "Go: tests with the race detector, benchmarks once"
(
  cd go
  CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./...
  CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...
)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (
    cd go
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
  )
done
(
  cd go
  CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
)

step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar --output="$tmp/go.tar" HEAD go
  tar -xf "$tmp/go.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/cosmo
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

# Ada steps (ada/): a step whose tool is missing prints one SKIPPED line. The build goes to target/ada.
export RICEMATH_ADA_BUILD="$PWD/target/ada"
# The gnatcheck tool may be in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
# The installed AUnit project file is in /usr/share/gpr.
if [ -d /usr/share/gpr ]; then
  export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
fi
ada_have() {
  if command -v "$1" >/dev/null 2>&1; then return 0; fi
  echo "SKIPPED: $1"
  return 1
}

step "Ada: uncertainty coverage (C header against ada/src)"
cargo test --offline --test ada_uncertain_coverage

step "Ada: build with warnings as errors (ada/)"
if ada_have gprbuild; then
  gprbuild -P ada/ricemath_cosmo.gpr -p -q
fi

step "Ada: gnatformat --check"
if ada_have gnatformat; then
  gnatformat --check -P ada/ricemath_cosmo.gpr
fi

step "Ada: gnatcheck"
if ada_have gnatcheck; then
  # gnatcheck -q prints nothing on a finding; its findings are in gnatcheck.out in the object folder.
  # Remove an old file first, so that this run prints only its own findings.
  gnatcheck_out="$RICEMATH_ADA_BUILD/obj/gnatcheck.out"
  rm -f "$gnatcheck_out"
  gnatcheck_rc=0
  gnatcheck_text=$(gnatcheck -q -P ada/ricemath_cosmo.gpr -rules -from="$PWD/ada/gnatcheck.rules" 2>&1) || gnatcheck_rc=$?
  if [ "$gnatcheck_rc" -ne 0 ]; then
    findings=""
    if [ -f "$gnatcheck_out" ]; then
      findings=$(grep -E '^[^:]+:[0-9]+:[0-9]+:' "$gnatcheck_out" || true)
    fi
    if [ -n "$findings" ]; then
      printf 'gnatcheck findings (file:line:column: rule text):\n%s\n' "$findings"
    else
      echo "gnatcheck failed (exit $gnatcheck_rc) with no finding that names a file, line and column."
      echo "gnatcheck looked for findings in: $gnatcheck_out"
      echo "gnatcheck output:"
      printf '%s\n' "$gnatcheck_text"
    fi
    exit 1
  fi
fi

step "Ada: gnatprove level 2 on the SPARK units"
if ada_have gnatprove; then
  gnatprove -P ada/ricemath_cosmo.gpr --level=2 -j0 --warnings=error
fi

step "Ada: AUnit tests (Float and Long_Float)"
if ada_have gprbuild; then
  if ! gprls -P aunit >/dev/null 2>&1; then
    echo "ERROR: gprbuild is installed but AUnit (aunit.gpr) was not found; install AUnit or set GPR_PROJECT_PATH."
    exit 1
  fi
  gprbuild -P ada/tests.gpr -p -q -XRICEMATH_ADA_BUILD="$RICEMATH_ADA_BUILD"
  (cd ada && "$RICEMATH_ADA_BUILD/bin/run_tests" | tee "$RICEMATH_ADA_BUILD/aunit.txt")
  grep -q 'Failed Assertions: 0' "$RICEMATH_ADA_BUILD/aunit.txt"
  grep -q 'Unexpected Errors: 0' "$RICEMATH_ADA_BUILD/aunit.txt"
fi

step "Python: strict ruff lint and format"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: native reference results and pytest"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_COSMO_TRANSCRIPT=target/python/fixture_results.tsv PYTHONPATH=python python3 -m pytest -q python/tests

step "Python: wheel build (maturin, pyo3 module inside), install and replay"
ROOT=$PWD
wheel_dir=target/wheels
wheel_venv=target/wheel-venv
wheel_run=target/wheel-run
[ ! -d target/wheels ] || rm -r target/wheels
(cd python && CARGO_TARGET_DIR="$ROOT/target/pyo3" maturin build --offline --locked --release -i python3 -o "$ROOT/$wheel_dir")
python3 -I tools/python/check_wheel_licences.py "$wheel_dir"
shopt -s nullglob
wheels=("$wheel_dir"/*.whl)
shopt -u nullglob
[ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one wheel in $wheel_dir, found ${#wheels[@]}"
wheel_file=${wheels[0]}
case "$(basename "$wheel_file")" in
  pyrmathcosmo-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "unexpected wheel name: $wheel_file" ;;
esac
python3 -I -m zipfile -l "$wheel_file" | grep -q 'pyrmathcosmo/_native_pyo3\.' || fail "the wheel holds no pyrmathcosmo/_native_pyo3"
python3 -I -m zipfile -l "$wheel_file" | grep -q 'pyrmathcosmo/_functions\.py' || fail "the wheel holds no ctypes layer"
python3 -I - "$wheel_file" <<'PY_WHEEL_NOTICES'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = set(wheel.namelist())
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [path for path in names if path == name or path.endswith("/" + name)]
        assert matches, f"wheel is missing {name}"
        assert any(wheel.read(path) == Path(name).read_bytes() for path in matches), (
            f"wheel {name} does not match the root file"
        )
print("wheel licence files match the root files")
PY_WHEEL_NOTICES
python3 -m venv --clear --system-site-packages "$wheel_venv"
"$wheel_venv/bin/python" -m pip install -q --no-deps --no-index "$wheel_file"
mkdir -p "$wheel_run"
(
  cd "$wheel_run"
  unset RICEMATH_COSMO_LIB PYTHONPATH
  installed=$("$ROOT/$wheel_venv/bin/python" -c 'import pyrmathcosmo; assert pyrmathcosmo.Cosmology.__module__ == "pyrmathcosmo._native_pyo3"; print(pyrmathcosmo._native_pyo3.__file__)')
  case "$installed" in
    "$ROOT/$wheel_venv"/*) ;;
    *) fail "pyrmathcosmo._native_pyo3 was imported from $installed, not from the wheel" ;;
  esac
  RICEMATH_COSMO_TRANSCRIPT="$ROOT/target/python/fixture_results.tsv" PYTHONDONTWRITEBYTECODE=1 \
    "$ROOT/$wheel_venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir "$ROOT/$wheel_run" \
    "$ROOT/python/pyo3/tests/test_replay.py"
  RICEMATH_COSMO_LIB="$ROOT/target/release/libricemath_cosmo_capi.so" PYTHONDONTWRITEBYTECODE=1 \
    "$ROOT/$wheel_venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir "$ROOT/$wheel_run" \
    "$ROOT/python/pyo3/tests/test_parity.py"
)
# The ctypes layer of the source tree (no compiled module) still replays with RICEMATH_COSMO_LIB set.
RICEMATH_COSMO_LIB="$ROOT/target/release/libricemath_cosmo_capi.so" RICEMATH_COSMO_TRANSCRIPT="$ROOT/target/python/fixture_results.tsv" \
  PYTHONPATH="$ROOT/python" PYTHONDONTWRITEBYTECODE=1 python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py

step "Python: source package (no built C library), keep list, free-threaded check"
python3 -I tools/gen_keep.py --check
sdist_dir=target/sdist
mkdir -p "$sdist_dir"
find "$sdist_dir" -maxdepth 1 -name '*.tar.gz' -delete
# maturin finds the root licence files itself; a copy in python/ would be added twice to the source package.
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do rm -f "python/$f"; done
(cd python && CARGO_TARGET_DIR="$ROOT/target/pyo3" maturin sdist -o "$ROOT/$sdist_dir")
python3 -I - "$sdist_dir" <<'PY_SDIST'
import glob
import re
import sys
import tarfile

archives = glob.glob(sys.argv[1] + "/*.tar.gz")
if len(archives) != 1:
    sys.exit(f"expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
bad = [n for n in names if re.search(r"\.(so|dylib|dll|a|lib|pyd)$", n)]
if bad:
    sys.exit(f"the source package holds built files: {bad}")
for needed in ("Cargo.lock", "LICENSE-APACHE", "LICENSE-MIT", "python/pyo3/Cargo.toml"):
    if needed not in names:
        sys.exit(f"the source package misses {needed}")
for folder in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(n.startswith(folder) and n.endswith(".rs") for n in names):
        sys.exit(f"the source package has no Rust source under {folder}")
PY_SDIST
CARGO_TARGET_DIR="$ROOT/target/pyo3" bash tools/python/sdist_install_check.sh "$sdist_dir" "$ROOT/target/python/fixture_results.tsv"
(cd python/pyo3 && CARGO_TARGET_DIR="$ROOT/target/pyo3" cargo check --offline --locked --no-default-features --features free-threaded)

perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
perl_pms=$(find perl -type f -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $perl_files; do
  perl -Iperl/lib -c "$f"
done
for f in $perl_pms; do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  case "$out" in *"*** WARNING"*|*"*** ERROR"*) printf '%s\n' "$out"; exit 1 ;; esac
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $perl_files; do perlcritic --profile perl/.perlcriticrc "$f"; done
bad=$(grep -rn '## *no critic' perl | grep -Ev '## *no critic *\([A-Za-z0-9_:]+\) -- .+' || true)
if [ -n "$bad" ]; then printf 'no critic without policy and reason:\n%s\n' "$bad"; exit 1; fi

step "Perl: perltidy -st shows no change"
for f in $perl_files; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-cosmo-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_COSMO_LIB="$PWD/target/release/libricemath_cosmo_capi.so" RICEMATH_COSMO_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and tests outside the repository"
perl_work=$(mktemp -d)
trap 'rm -rf "$perl_work"' EXIT
mkdir "$perl_work/src" "$perl_work/unpacked"
cp -R perl/. "$perl_work/src/"
(cd "$perl_work/src" && perl Makefile.PL && make distcheck && make dist && make distmeta)
tar -xzf "$perl_work/src/Math-RiceMath-Cosmo-v0.1.2.tar.gz" -C "$perl_work/unpacked"
(cd "$perl_work/unpacked/Math-RiceMath-Cosmo-v0.1.2" && perl Makefile.PL && RICEMATH_COSMO_LIB="$ROOT/target/release/libricemath_cosmo_capi.so" make test)

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
pyo3_started=$SECONDS
export CARGO_TARGET_DIR="$PWD/target/pyo3"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
rm -rf target/pyo3/wheels target/pyo3/site
(cd python && maturin build --offline --locked --release -i python3 -o "$CARGO_TARGET_DIR/wheels")
python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
PYTHONPATH="$PWD/target/pyo3/site" PYTHONDONTWRITEBYTECODE=1 RICEMATH_COSMO_LIB="$PWD/target/release/libricemath_cosmo_capi.so" RICEMATH_COSMO_TRANSCRIPT="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
unset CARGO_TARGET_DIR
echo "pyo3 step seconds: $((SECONDS - pyo3_started))"

step "Fortran: fpm build and tests (fortran/), results of the native library"
cargo build --offline --locked $J --release -p ricemath-cosmo-capi
rm -rf target/fortran
mkdir -p target/fortran/package
cp -R fortran/. target/fortran/package/
rm -rf target/fortran/package/build
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/fortran/results.tsv
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results -- --excel > target/fortran/more.tsv
cat target/fortran/more.tsv >> target/fortran/results.tsv
F_FLAGS="-Wall -Wextra -Werror -std=f2018"
F_LINK_DIR="$PWD/target/release"
F_LINK="-L$F_LINK_DIR"
(
  cd target/fortran/package
  export OMP_NUM_THREADS=2 LD_LIBRARY_PATH="$F_LINK_DIR" RICEMATH_COSMO_DATA="$OLDPWD/tests/data"
  RICEMATH_COSMO_RESULTS="$PWD/../results.tsv" fpm test --flag "$F_FLAGS" --link-flag "$F_LINK"
  fpm run --example distances --flag "$F_FLAGS" --link-flag "$F_LINK" | tail -n 4 > ../example.actual
)
awk '$0 == "<!-- expected output of fortran/example/distances.f90 -->" { m = 1; next }
     m && !b && $0 == "```text" { b = 1; next }
     b && $0 == "```" { exit }
     b' fortran/README.md > target/fortran/example.expected
test -s target/fortran/example.expected
diff -u target/fortran/example.expected target/fortran/example.actual

matlab_started=$SECONDS
step "R: package build, install and testthat replay (r/)"
r_work=$(mktemp -d)
trap 'rm -rf "$r_work"' EXIT
mkdir "$r_work/lib" "$r_work/src"
cp -R r/. "$r_work/src/"
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/r/fixture_results.tsv
RICEMATH_COSMO_INCLUDE_DIR="$PWD/capi/include" RICEMATH_COSMO_LIB_DIR="$PWD/target/release" \
  R CMD INSTALL --no-docs --library="$r_work/lib" "$r_work/src"
(
  cd r/tests
  R_LIBS="$r_work/lib" RICEMATH_COSMO_RESULTS="$PWD/../../target/r/fixture_results.tsv" RICEMATH_UNCERTAIN_REFERENCE="$PWD/../../tests/data/uncertain_reference.tsv" Rscript testthat.R
)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style *$|mh:ignore_style *[^ -]|mh:ignore_style *-- *$|pragma Justify *\( *[a-z_]+ *, *"[^"]*" *\) *;' matlab --include='*.m' --exclude-dir=generated | grep -vE 'mh:ignore_style -- [^ ]|pragma Justify\([a-z_]+, "[a-z_]+", "[^"]+"\)'; then
  echo "lint exception without a reason"; exit 1
fi
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-cosmo-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cosmo_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_COSMO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-history --no-gui --no-window-system --norc --quiet --eval "pkg('local_list', fullfile(pwd, 'target', 'matlab', 'octave_packages')); addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps seconds: $((SECONDS - matlab_started))"

excel_started=$SECONDS
# The Office.js tools are required: they are on PATH through $JS_TOOLS (see the top of this file).
require_js_tool() { [ -x "$JS_TOOLS/node_modules/.bin/$1" ] || command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is missing; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required package @types/node is not installed"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --target ES2022 --module NodeNext --moduleResolution NodeNext --strict \
  --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax \
  --noUncheckedIndexedAccess --skipLibCheck --types node \
  --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- [^ ]'; then
  echo "lint exception without a rule or a reason"; exit 1
fi
require_js_tool eslint
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required package typescript-eslint is not installed"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_js_tool prettier
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is missing; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
[ -f target/wasm/ricemath_cosmo_wasm.wasm ] || fail "target/wasm/ricemath_cosmo_wasm.wasm was not built by the WebAssembly step"
RICEMATH_COSMO_WASM="$PWD/target/wasm/ricemath_cosmo_wasm.wasm" RICEMATH_COSMO_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is missing; add-in build"
fi
echo "Excel steps seconds: $((SECONDS - excel_started))"

xll_started=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cosmo-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cosmo-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_cosmo_capi.a"
# Keep the compiler runtime in each artifact; no MinGW runtime DLL is shipped with them.
$XLL_CC $XLL_FLAGS -static -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_cosmo.xll
$XLL_CC $XLL_FLAGS -static excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$($XLL_CC -print-sysroot)/include
if [ ! -f "$XLL_INCLUDE/windows.h" ]; then XLL_INCLUDE=/usr/$($XLL_CC -dumpmachine)/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" timeout 900 wine target/xll/harness.exe target/xll/ricemath_cosmo.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL steps seconds: $((SECONDS - xll_started))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
