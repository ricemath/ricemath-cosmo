#!/usr/bin/env bash
# Build the npm package folder wasm/js/: the WebAssembly module and the licence files.
# Usage: wasm/build-npm.sh   (from anywhere; nothing is published)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
cargo build --release --locked --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_cosmo_wasm.wasm" "$here/js/cosmo.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$here/js/$f"
done
echo "wasm/build-npm.sh: wrote wasm/js/cosmo.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
