# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files come from the ricemath-roots template at commit `15fc77b485c4`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-cosmo` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-cosmo-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_cosmo_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_cosmo.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-cosmo-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathcosmo` | `release-ci.yml`, `wheels.yml` |

The wheel tests use `wasm/examples/fixture_results.rs` and
`python/pyo3/tests/test_replay.py`. They set `RICEMATH_COSMO_TRANSCRIPT`
to the result file. They run outside the source package.

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Package test

In `release-ci.yml` the jobs `native`, `musl` and `emulated` test the crate as a user gets it: `cargo package`,
one `.crate` file, unpack, then `cargo test --release` in the unpacked folder (`cross test` in `emulated`, with
`CROSS_CONFIG` set to `.github/cross.toml`). The other workspace crates keep `--workspace --exclude`.
If the registry does not have the core crate version, the steps pass it with `--config` and copy `vendor/generated/num-core`
into the unpacked folder; the copy is only for this test. Remove both when the core is published.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-cosmo`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
