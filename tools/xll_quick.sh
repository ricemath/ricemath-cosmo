#!/usr/bin/env bash
# Quick local build of the XLL and its harness with the gate flags; run from the repository root.
set -euo pipefail
FL=$(sed -n 's/^XLL_FLAGS="\(.*\)"$/\1/p' tools/gate.sh)
LIB=target/x86_64-pc-windows-gnu/release/libricemath_cosmo_capi.a
NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
mkdir -p target/xll
# shellcheck disable=SC2086
x86_64-w64-mingw32-gcc $FL -static -shared excel-xll/src/xll.c "$LIB" $NATIVE -o target/xll/ricemath_cosmo.xll
# shellcheck disable=SC2086
x86_64-w64-mingw32-gcc $FL -static excel-xll/tests/harness.c "$LIB" $NATIVE -o target/xll/harness.exe
if [ "${1:-}" = run ]; then
  cargo run --offline --locked --quiet -p ricemath-cosmo-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_cosmo.xll target/xll/fixture_results.tsv tests/fixtures
fi
