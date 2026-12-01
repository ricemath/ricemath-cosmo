# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or a
start by hand. To start it by hand, use
`gh workflow run release-ci.yml --ref <branch>` or select **Run workflow** on the
repository's Actions page.

The workflow has three jobs:

- `gate` runs `tools/gate.sh` on `ubuntu-latest`, with Rust, clippy, rustfmt,
  the `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node.js 22.
  Optional tools that are absent keep the gate's own `SKIPPED` path.
- `native` runs the workspace release tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64).
  Each runner also builds the C library and compiles and runs `capi/tests/smoke.c`
  when that file exists, using `cc` on Linux and macOS and MSVC on Windows.
- `emulated` uses cross-rs with QEMU user emulation in its Docker images to run
  the root crate's release tests and fixture replay for
  `s390x-unknown-linux-gnu` (big-endian) and `riscv64gc-unknown-linux-gnu`.

In a private repository, runner minutes for macOS, Windows, and arm runners
count against the account. The local `tools/gate.sh` remains the check for every
change.

The result table of each run is added to this page by hand after the run.
