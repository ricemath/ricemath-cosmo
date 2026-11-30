# Release 0.1.0: owner checklist

Release preparation only: nothing has been published and `publish = false` remains set.
The owner performs the first publish. Review the package contents and open points below first.

1. Remove `publish = false` from `Cargo.toml` when ready for the first publish.
2. Run `nice -n 10 tools/gate.sh`; require exit 0 and the final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` from the clean release tree; review its file list.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish`.
6. Tag the published commit `v0.1.0`.

## Package contents inspected during preparation

The following is the stdout of `cargo package --offline --locked --list --allow-dirty`.
The clean-tree listing in step 3 is the owner's final package check.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-d1a45ee8314a4cd69143d91867060d17.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/age.yaml`
- `spec/angular_scale.yaml`
- `spec/comoving_distance.yaml`
- `spec/comoving_volume.yaml`
- `spec/critical_density.yaml`
- `spec/dark_energy.yaml`
- `spec/density_parameters.yaml`
- `spec/distance_between.yaml`
- `spec/distance_modulus.yaml`
- `spec/e_function.yaml`
- `spec/lookback_time.yaml`
- `spec/luminosity_distance.yaml`
- `spec/redshift_at_distance.yaml`
- `spec/redshift_at_time.yaml`
- `spec/transverse_comoving_distance.yaml`
- `src/constants.rs`
- `src/density.rs`
- `src/distance.rs`
- `src/error.rs`
- `src/float.rs`
- `src/generated/gauss.rs`
- `src/hubble.rs`
- `src/integrate.rs`
- `src/inverse.rs`
- `src/inverse_time.rs`
- `src/lib.rs`
- `src/model.rs`
- `src/scale.rs`
- `src/time.rs`
- `src/transverse.rs`
- `src/volume.rs`
- `tests/common/mod.rs`
- `tests/constants.rs`
- `tests/density.rs`
- `tests/distance.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/constants.tsv`
- `tests/fixtures/inverse.tsv`
- `tests/fixtures/inverse_f32.tsv`
- `tests/fixtures/models.tsv`
- `tests/fixtures/models_f32.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/hubble.rs`
- `tests/inverse.rs`
- `tests/inverse_time.rs`
- `tests/model.rs`
- `tests/replay_guard.rs`
- `tests/scale.rs`
- `tests/time.rs`
- `tests/transverse.rs`
- `tests/volume.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`
- `tools/oracle/models.py`

Both `tests/fixtures/` and `tools/` are included, as listed above. The fixtures occupy
2,088,351 bytes (about 2 MB). The owner decides whether to keep them in the published package.
The required worker notes are also included by the current package rules.

## Open validation points

The following points from PLAN.md's "Not measured or not done in the seed" remain open:

- The inverse tolerance factor k = 256 has no float-mirror measurement. Crate fixture replay now
  measures inverse errors in the validation report, but does not supply that separate mirror check.
- No comparison with astropy or another independent cosmology package.
- The microcontroller no_std build is conditional on `thumbv7em-none-eabihf` being installed;
  host tests with `--no-default-features` do not replace that target check.
- Rust 1.85 is declared and checked by clippy's MSRV lint, without a Rust 1.85 toolchain build.
- No CI workflow; adding one remains an owner step, as does the later platform matrix in PLAN.md.
- Speed is not measured; no benchmark results are claimed.

The seed's missing implementations and unmet stub tolerances are resolved: all specs are implemented,
and the gate replays crate code against the fixtures. The float mirror still uses host C math while
the crate uses libm; the passing fixture checks validate the existing bounds for the measured cases.
