#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
# These directories are optional until the corresponding bindings exist.
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -d wasm/js ] && [ -n "$(find wasm/js -name '*.js')" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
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
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-cosmo --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-cosmo --features simd
cargo build --offline --locked $J -p ricemath-cosmo --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_COSMO_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-cosmo --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
if rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J -p ricemath-cosmo --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
  cargo build --offline --locked $J -p ricemath-cosmo --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu
else
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed"
fi

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)
if ! rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed; aarch64 tests under qemu-user"
elif [ -z "$QEMU" ]; then
  echo "SKIPPED: qemu-aarch64 is not installed; aarch64 tests under qemu-user"
elif ! command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
  echo "SKIPPED: aarch64-linux-gnu-gcc is not installed; aarch64 tests under qemu-user"
elif [ ! -d /usr/aarch64-linux-gnu ]; then
  echo "SKIPPED: sysroot /usr/aarch64-linux-gnu is missing; aarch64 tests under qemu-user"
else
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-cosmo --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels
fi

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-cosmo-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: header is valid C++11"
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_cosmo.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -
else
  echo "SKIPPED: c++ is not installed; C library header check"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_cosmo_capi -lm -o target/capi/example-shared
  awk '$0 == "<!-- expected output of capi/examples/example.c -->" { m = 1; next }
       m && !b && $0 == "```text" { b = 1; next }
       b && $0 == "```" { exit }
       b' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example | diff -u target/capi/example.expected -
  LD_LIBRARY_PATH=target/release target/capi/example-shared | diff -u target/capi/example.expected -
else
  echo "SKIPPED: cc is not installed; C library example"
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly checks"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly checks"
else
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-cosmo-wasm
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_cosmo_wasm.wasm target/wasm/ricemath_cosmo_wasm.wasm
  node wasm/tests/check-types.mjs target/wasm/ricemath_cosmo_wasm.wasm
  cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/ricemath_cosmo_wasm.wasm < target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/ricemath_cosmo_wasm.wasm > target/wasm/example.actual
  awk '$0 == "<!-- expected output of wasm/js/example.mjs -->" { m = 1; next }
       m && !b && $0 == "```text" { b = 1; next }
       b && $0 == "```" { exit }
       b' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "Go build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || { echo "go/go.mod has a require line"; exit 1; }
  (
    cd go
    go build ./...
    go vet ./...
  )
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "Go format check"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s -l:\n%s\n' "$tool" "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "Go lint"; then
  if have staticcheck; then
    (
      cd go
      staticcheck ./...
    )
  fi
  if have golangci-lint; then
    (
      cd go
      golangci-lint run ./...
    )
  fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "Go tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (
      cd go
      CGO_ENABLED=1 go test -race -count=1 ./...
      CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
    )
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (
      cd go
      CGO_ENABLED=0 go test -count=1 ./...
      CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...
    )
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "Go cross builds"; then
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
fi

step "Python: strict ruff lint and format"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi

step "Python: native reference results and pytest"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/python/fixture_results.tsv
if python3 -c 'import pytest' >/dev/null 2>&1; then
  RICEMATH_COSMO_TRANSCRIPT=target/python/fixture_results.tsv PYTHONPATH=python python3 -m pytest -q python/tests
else
  echo "SKIPPED: pytest is not installed; Python tests"
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
perl_pms=$(find perl -type f -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $perl_files; do
  case "$f" in
    *.t)
      if ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
        echo "SKIPPED: Test2::V0 is not installed; Perl test syntax ($f)"
        continue
      fi
      ;;
  esac
  if grep -qE 'FFI::Platypus|Math::RiceMath::Cosmo( |;|::FFI)|^use Replay' "$f" && ! perl -MFFI::Platypus=2.00 -e1 >/dev/null 2>&1; then
    echo "SKIPPED: FFI::Platypus is not installed; Perl syntax ($f)"
    continue
  fi
  perl -Iperl/lib -c "$f"
done
if have podchecker; then
  for f in $perl_pms; do
    out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
    case "$out" in *"*** WARNING"*|*"*** ERROR"*) printf '%s\n' "$out"; exit 1 ;; esac
  done
fi

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if have perlcritic; then
  for f in $perl_files; do perlcritic --profile perl/.perlcriticrc "$f"; done
fi
bad=$(grep -rn '## *no critic' perl | grep -Ev '## *no critic *\([A-Za-z0-9_:]+\) -- .+' || true)
if [ -n "$bad" ]; then printf 'no critic without policy and reason:\n%s\n' "$bad"; exit 1; fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $perl_files; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: FFI::Platypus is not installed; Perl tests"
elif ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Test2::V0 is not installed; Perl tests"
else
  cargo build --offline --locked $J --release -p ricemath-cosmo-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_COSMO_LIB="$PWD/target/release/libricemath_cosmo_capi.so" RICEMATH_COSMO_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])' 2>/dev/null || true)
if ! command -v python3 >/dev/null 2>&1; then
  echo "SKIPPED: python3 is not installed; pyo3 package"
elif [ ! -f "$PY_INC/Python.h" ]; then
  echo "SKIPPED: Python.h is missing; pyo3 package"
elif ! command -v maturin >/dev/null 2>&1; then
  echo "SKIPPED: maturin is not installed; pyo3 package"
else
  pyo3_started=$SECONDS
  export CARGO_TARGET_DIR="$PWD/target/pyo3"
  cargo fmt --manifest-path python/pyo3/Cargo.toml --check
  cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
  cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
  rm -rf target/pyo3/wheels target/pyo3/site
  maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
  python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
  if python3 -c 'import pytest' >/dev/null 2>&1; then
    PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_COSMO_LIB="$PWD/target/release/libricemath_cosmo_capi.so" RICEMATH_COSMO_TRANSCRIPT="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
  else
    echo "SKIPPED: pytest is not installed; pyo3 package tests"
  fi
  unset CARGO_TARGET_DIR
  echo "pyo3 step seconds: $((SECONDS - pyo3_started))"
fi

matlab_started=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style *$|mh:ignore_style *[^ -]|mh:ignore_style *-- *$|pragma Justify *\( *[a-z_]+ *, *"[^"]*" *\) *;' matlab --include='*.m' --exclude-dir=generated | grep -vE 'mh:ignore_style -- [^ ]|pragma Justify\([a-z_]+, "[a-z_]+", "[^"]+"\)'; then
  echo "lint exception without a reason"; exit 1
fi
if have mh_style; then mh_style matlab; fi
if have mh_lint; then mh_lint matlab; fi
if have mh_metric; then mh_metric --ci matlab; fi
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC matlab/src/mex_core.c; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-cosmo-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cosmo_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_COSMO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
echo "MATLAB steps seconds: $((SECONDS - matlab_started))"

excel_started=$SECONDS
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && have node; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs or node is missing; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --target ES2022 --module NodeNext --moduleResolution NodeNext --strict \
      --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax \
      --noUncheckedIndexedAccess --skipLibCheck --types node \
      --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
  fi
else
  echo "SKIPPED: tsc is not installed; Excel type check"
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- [^ ]'; then
  echo "lint exception without a rule or a reason"; exit 1
fi
if have eslint && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  echo "SKIPPED: eslint or typescript-eslint is not installed; Excel eslint"
fi
if have prettier; then
  prettier --config excel/package.json --check excel
else
  echo "SKIPPED: prettier is not installed; Excel prettier"
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && have node; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml or node is missing; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
if ! have node; then
  echo "SKIPPED: node is not installed; Excel custom functions"
elif [ ! -f target/wasm/ricemath_cosmo_wasm.wasm ]; then
  echo "SKIPPED: target/wasm/ricemath_cosmo_wasm.wasm is missing; Excel custom functions"
else
  RICEMATH_COSMO_WASM="$PWD/target/wasm/ricemath_cosmo_wasm.wasm" RICEMATH_COSMO_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && have node && have tsc; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs, node or tsc is missing; add-in build"
fi
echo "Excel steps seconds: $((SECONDS - excel_started))"

xll_started=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then
    echo "SKIPPED: $XLL_CC is missing; $1"; return 1
  fi
  if [ ! -d "$(rustc --print target-libdir --target "$XLL_TARGET")" ]; then
    echo "SKIPPED: Rust target $XLL_TARGET is missing; $1"; return 1
  fi
}
step "XLL: capi static library (windows-gnu)"
if xll_ready "XLL static library"; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cosmo-capi
fi
step "XLL: cross build with -Werror"
if xll_ready "XLL cross build"; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cosmo-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_cosmo_capi.a"
  $XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_cosmo.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if command -v "$XLL_CC" >/dev/null 2>&1; then
  XLL_INCLUDE=$($XLL_CC -print-sysroot)/include
  if [ ! -f "$XLL_INCLUDE/windows.h" ]; then XLL_INCLUDE=/usr/$($XLL_CC -dumpmachine)/include; fi
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
else
  echo "SKIPPED: $XLL_CC is missing; XLL static analysis"
fi
step "XLL: UDF harness under wine"
if xll_ready "XLL harness" && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-cosmo-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_cosmo.xll target/xll/fixture_results.tsv tests/fixtures
fi
echo "XLL steps seconds: $((SECONDS - xll_started))"

printf '\nGATE GREEN\n'
