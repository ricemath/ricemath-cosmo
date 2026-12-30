# Release notes

Added opt-in Rust measured inputs, analytic gradients and correlated uncertainty propagation for density, growth, distances and E(z); plain calls are unchanged.

## Unreleased

<!-- parts -->
- The GitHub check runs with corrected tool versions.

- C#: csharp/pack.sh builds the NuGet package RiceMath.Cosmo, checks it and replays the fixtures from it; nuget.yml builds and tests it and uploads the artifact nuget-package. Nothing is published.

- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links to them.
- R: the install steps of the R page work in a fresh clone (clone, `cargo build --release`, `R CMD INSTALL r`); the package links the static C library, so it loads after the build folder is gone; a test runs the R examples of the page in order.
- C library: a program finds the shared library by its own name, on an rpath or in a standard folder, and not in the folder where the library was built.
- Python: `Cosmology.parameters` is now present on the compiled class as on the type stub: a read-only tuple of the nine model values in the same order in both the compiled and the ctypes layers; the package test reads the stub and fails on a missing name, field or non-int IntEnum member.
- README: the last Rust example of the uncertainty section no longer hides a line with "# ", so a copy of the example shows the same code as the page. A test in `tests/readme_hidden_lines.rs` keeps hidden lines out of the README's Rust examples.
- Licences: NOTICE ends with the licence texts of each crate that a compiled package contains (`tools/third_party_notices.py`, checked by the gate); libm is MIT only. The wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE (`license-files`), and the npm package and C archive carry the same three files.
- Tests: the gate and the platform run test the unpacked crate package (`tools/gate.sh`, `release-ci.yml`); the tests that read repository files or start other programs are left out of the package and still run in the gate.
- Gate: gnatcheck and AUnit are found through the default install folders; a gnatcheck failure or a missing AUnit is red. Four rules in ada/gnatcheck.rules (cyclomatic complexity 20); five subprograms split into private helpers with no change of result.
- Excel XLL: worksheet functions for the named parameter sets (`COSMO.COSMOLOGY_SET`), the observer functions (`COSMO.PROPER_KPC_PER_ARCSEC`, `COSMO.LOOKBACK_TIME_BETWEEN`, `COSMO.SURVEY_COMOVING_VOLUME`, `COSMO.LUMINOSITY_ERG_S`, `COSMO.FLUX_ERG_S_CM2`, `COSMO.BAND_LUMINOSITY_ERG_S`) and the halo functions (virial overdensity, halo radius and mass, NFW density, mass, speed and potential, concentration conversion, `COSMO.HALO_CONCENTRATION`, `COSMO.HALO_MULTIPLICITY`), with tests against `tests/data/halo.tsv`.
- Rust API change, for release 0.2.0 (the package version is unchanged): `uncertain::Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` are now the shared types of `ricemath-core` (`ricemath_core::measured`), re-exported at the same paths with `uncertain::Fraction`, so a measured value goes into another ricemath library with no conversion. `Measured` fields are read with `value()` and `std_dev()`; `Measured::new` gives the shared `UncertainError`, and `uncertain::UncertainError` has `From` for it with the same texts. Values, warnings and error texts of the functions are unchanged. New `tools/check_core_snapshot.py` gate step checks the vendored copy.
- Fortran and COBOL: the named parameter sets (`cosmology_set_count`, `cosmology_set_key`, `cosmology_set_values`, `cosmology_set_params`), the observer functions (`proper_kpc_per_arcsec`, `lookback_time_between`, `survey_comoving_volume`, `luminosity_erg_s`, `flux_erg_s_cm2`, `band_luminosity_erg_s`) and the halo functions (`virial_overdensity_bn98`, `halo_radius_kpc`, `halo_mass_msun`, the four `nfw_` functions, `nfw_convert_concentration`, `halo_concentration`, `halo_multiplicity`). Fortran has the module `ricemath_cosmo_halo`; COBOL calls the C exports and has the record `RM-COSMO-SET-VALUES`. Both have tests against `tests/data/halo.tsv` and one invalid input for each function.
- R, Perl, Java, C# and MATLAB/Octave: a settings type on the settings calls of the C library (default, from file, from environment, get, set, set_named, written text, fingerprint, describe) and an optional settings argument on each function that has a `_with` form; a call without it keeps its bits. A config error carries the line and the key. Excel, Fortran and COBOL pages say that settings are not available there.
- Ada: the generic package `Ricemath_Cosmo.Settings` and `Ricemath_Cosmo.Config`: the settings record, the `.yml` and `.env` config text with the fraction forms, the same keys, errors (line, byte range) and written text as Rust; `Settings_From_File` reads a file by its name; AUnit test `settings and config text`.
- WebAssembly: `Settings` class (get, set, setNamed, fromYaml, fromEnvText, yaml, fingerprint, call) and the settings exports of the module; the wrapper reads no file.
- C and Python: the settings record. The C library has an opaque settings block with `rm_cosmo_settings_*` calls (default, get, set, set_with_sd, set_named, apply_yaml, apply_env_text, apply_env_var, yaml, fingerprint, validate, info) and the `_with` functions; the Python package has `Settings`, `load_env_file`, the module object `settings`, and `settings=` on the functions that have a `_with` form. Python reads `RICEMATH_CONFIG` and `RICEMATH_COSMO_*` and gives the text to the C parser; a call without `settings=` keeps its bits.
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**` and for tags, and for pull requests; pushes of `task/...` branches no longer start a run.

- WebAssembly and Excel add-in: named parameter sets, observer conveniences and halo functions (`virial_overdensity_bn98`, NFW profile functions, `halo_concentration`, `halo_multiplicity`), with replay tests and pages.
- C, C#, Java, R and MATLAB/Octave: bindings, tests and documentation for named parameter sets, observer conveniences (`proper_kpc_per_arcsec`, `lookback_time_between`, `survey_comoving_volume`, `luminosity_erg_s`, `flux_erg_s_cm2`, `band_luminosity_erg_s`) and halo functions (`virial_overdensity_bn98`, `halo_radius_kpc`, `halo_mass_msun`, NFW profile functions, `nfw_convert_concentration`, `halo_concentration`, `halo_multiplicity`).
- Fix (F4): `age` and `particle_horizon` give the value, not `NoConvergence` or `NoValue`, for a model with dark energy only and a convergent tail (age with `-1 < 2 + 3w < 0`, horizon with `-1 < 3w < 0`), and `e_function` and `inv_e_function` no longer overflow in `f32` when `(1+z)^2` alone does; Go and Ada follow; other results keep their bits.
- Rust: exact numbers of the new functions stay exact: `tools/check_exact_numbers.py` is a gate step, and config text takes fractions `p/q` (`settings::fraction`, `Settings::set_fraction`, written text with `p/q`).
- Go: the settings record and the config text of the Rust crate: `Settings`, `DefaultSettings`, `SettingsFromFile`, `SettingsFromEnv`, `SettingsFromYAML`, `ApplyYAML`, `ApplyEnvText`, `ApplyEnvVar`, `YAML`, `Fingerprint` (same keys, errors with line and byte range, written text and fingerprint as Rust) and the `...With` functions. Nothing is read when the package starts.
- Gate: when the Ada gnatcheck step fails, it prints each finding (file, line, column and rule text) from `gnatcheck.out`, or the output and the path it looked for; an old `gnatcheck.out` is removed first.
- Rust: `settings` and `config` modules: the `Settings` record with cited defaults, `.yml` and `.env` config text (`apply_yaml`, `apply_env_text`, `apply_env_var`, `yaml`, `fingerprint`) and `cosmology`, `measured_cosmology` and `*_with` functions that use the settings; other languages follow.
- Rust: `halo` and `halo_relations` modules: `virial_overdensity_bn98`, `halo_radius_kpc`, `halo_mass_msun`, NFW density, enclosed mass, circular speed, potential, `nfw_convert_concentration`, `halo_concentration` and `halo_multiplicity` with named published sets; other languages follow.
- Go, Ada, WebAssembly and JavaScript: named parameter sets, halo functions and the observer conveniences, with reference tests. The Excel add-in has the halo functions and COSMOLOGY_SET.
- C#: `Measured` overloads with the same name for the 41 functions that have a `_propagate` export, `MeasuredParams`, `MeasuredResult`, `...Propagate` methods in `CosmologyUncertain` (generated by `tools/gen_csharp_uncertain.py`) and the error kinds `BadStdDev`, `BadCorrelation` and `Unavailable`; plain calls are unchanged.
- Python: wheels.yml builds a source package that needs no built C library and wheels for free-threaded Python 3.14t; neither is on PyPI yet.
- Ada: `Uncertain_Scale`, `Uncertain_Inverse` and `Uncertain_Fits` add measured forms of `Distance_Modulus`, `Proper_Kpc_Per_Arcmin`, `Comoving_Kpc_Per_Arcmin`, `Particle_Horizon`, `Comoving_Volume`, `Differential_Comoving_Volume`, the five `Redshift_At_...` inverses, the three `..._Between` functions, `Hubble_Time`, `Hubble_Distance`, `Recombination_Redshift_Hs96` and `Drag_Redshift_Eh98`; `docs/ada.md` describes them. 
- Ada: `Uncertain_Spectrum` adds measured forms of `Growth_Factor`, `Growth_Rate`, `Sound_Horizon`, `Transfer_Eh98`, `Transfer_Eh98_Nowiggle`, `Power_Spectrum_Eh98`, `Sigma8_From_Amplitude` and `Amplitude_From_Sigma8`; every uncertainty form of the C header now has an Ada form and the exclusion list is empty.
- Ada: `tests/ada_uncertain_coverage.rs` keeps ada/ in step with the C header: each function with a `_u` or `_propagate` form must have an Ada form in `ricemath_cosmo-uncertain*.ads` or be in the reasoned list in the test source. A second test removes one form from a temporary copy and checks that the check fails.
- Rust core: one seam rule for the uncertainty functions (`seam_rule` in `src/uncertain.rs`). A corner adds the step to the standard deviation and scales the gradient. A jump makes only the changed outputs unavailable. The transfer function uses it. Plain calls are unchanged. See `docs/uncertainty-seam-rule.md`.
- Ada: `Uncertain_Density` has Measured overloads (measured z, gradient 1 is d/dz) of `Omega_Matter`, `Omega_Dark_Energy`, `Omega_Photon`, `Omega_Neutrino`, `Omega_Curvature`, `Critical_Density` and `Dark_Energy_Density_Scale`; the plain calls are unchanged. Tests compare with `tests/data/uncertain_reference.tsv`.

- C release: archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for `x86-64-v3` and `x86-64-v4` on Linux and Windows; the normal archives stay baseline.
- COBOL: `RM-<FUNCTION>-U` paragraphs (generated by `tools/oracle/gen_cobol_measured.py` in `cobol/copy/rmcosmo-uncertain*.cpy`) that call the `_propagate` functions of the C library for 41 double precision functions, with correlation, gradients, note kind, note text and the example `cobol/examples/uncertain.cob`; plain calls are unchanged.

- Added `parameter_sets` (two Planck 2018 sets) and observer functions `proper_kpc_per_arcsec`, `lookback_time_between`, `survey_comoving_volume`, `luminosity_erg_s`, `flux_erg_s_cm2`, `band_luminosity_erg_s`.
- Excel add-in: a `_U` function beside each plain function, with standard deviations in cells (value, std_dev, note). Plain formulas are unchanged.

- Excel XLL: the gate runs `tools/check_excel_xll_coverage.py`. It fails and names each function that has an uncertainty form in the C header and none in `excel-xll/`. The list of reasoned exceptions is empty. The user page `docs/excel-xll.md` and `docs/pages/functions.md` show a plain call and a call with standard deviations.
- Excel XLL: a `_U` function beside each of the 43 plain functions (`xll_<name>_u`), with standard deviations in cells (value, std_dev, note). The harness checks them against `tests/data/uncertain_reference.tsv`. Plain formulas are unchanged.

- Go: `U` and `Propagate` forms of `LookbackTime`, `Age`, `ComovingVolume`, `ComovingVolumeBetween`, `DifferentialComovingVolume` and the five `RedshiftAt...` inverses (`go/time_volume_u.go`); plain calls are unchanged.

- Fortran: module `ricemath_cosmo_uncertain` (generated by `tools/oracle/gen_fortran_measured.py`) with the `measured` and `measured_out` types, same-name measured calls for 40 double precision functions over the C `_propagate` functions, optional `corr` and `grad`, and `cosmo_note_text`; plain calls are unchanged. Single precision, `hubble_time` and `hubble_distance` are not yet done.
- Java: `Measured` overloads and `...Propagate` methods for the double functions that have a `_propagate` export in the C library; plain methods are unchanged.

- JavaScript and WebAssembly: every function of `wasm/js/cosmo.js` takes `{ value, stdDev }` records next to plain numbers (same name, plain declaration first in `cosmo.d.ts`) and returns `{ value, stdDev, gradient, warnings }`; optional `{ correlation }` last argument; new module exports `rm_cosmo_wasm_call_u`, `rm_cosmo_wasm_call_u_f32` and `rm_cosmo_wasm_warning_ptr`; plain calls are unchanged. `wasm/tests/uncertain.mjs` replays `tests/data/uncertain_reference.tsv`; both JavaScript pages have a section 'Measured inputs and uncertainty'.

- C: `rm_cosmo_<name>_u` and `_f32_u` measured calls for every in-scope function that has a `_propagate` export (86 declarations in `ricemath_cosmo_uncertain.h`): independent inputs, plain parameter order, measured-field structs, a measured output and detail last; the plain header and plain calls are unchanged. A C99 test replays `tests/data/uncertain_reference.tsv`, the `near_limit` note, errors and four threads; `docs/c-api.md` has a new section 'Numbers with an uncertainty'. Binding inventories list these as uncertain call, next rows.

- C: `rm_cosmo_hubble_time_propagate` and `rm_cosmo_hubble_distance_propagate` (and `_f32`), declared in `ricemath_cosmo_uncertain.h`; the gradient is `-scale / h0` for h0 and zero for the other inputs.

- C: `_propagate` exports (and `_f32`) for 41 in-scope functions, declared in `ricemath_cosmo_uncertain.h`: correlated propagation with row-major `corr` (or NULL), `out_value`, `out_std_dev`, `out_note` and optional `out_grad`; new status codes 7 to 9; checked by a C99 replay of `tests/data/uncertain_reference.tsv`.

- C: optional header `ricemath_cosmo_uncertain.h` (shared measured types, note encoding, `rm_cosmo_note_text`); the plain header is unchanged and the release archive holds both.

- C#: NuGet package `RiceMath.Cosmo` with the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64, the workflow `nuget.yml` (publishes on a `v*` tag only), and a gate step that replays the C# tests from the packed package.
- Excel XLL: add the model-free EH98 transfer functions and the recombination and drag redshifts (they take plain numbers, no model range).
- WebAssembly, JavaScript and the Excel add-in: add the transfer functions, recombination and drag redshifts, linear matter power and the sigma8/amplitude conversions, with reference replay and invalid-input tests.
- Fortran and COBOL: add `transfer_eh98`, `transfer_eh98_nowiggle`, `power_spectrum_eh98`, `sigma8_from_amplitude`, `amplitude_from_sigma8`, `recombination_redshift_hs96` and `drag_redshift_eh98`, with replay of the reference files and invalid-input tests.

- Excel XLL: expose linear matter power and sigma8/amplitude conversions, with reference replay and argument help.

- MATLAB/Octave: document the seven structure and recombination bindings and replay their independent reference tables and invalid inputs.

- Rust: add EH98 baryonic and smooth transfer functions, linear matter power and sigma8/amplitude conversions through public modules.

- Rust: add `recombination_redshift_hs96` and `drag_redshift_eh98`, with checked physical-density ranges and independent reference tests.

- The SIMD kernels need the opt-in `simd` feature. A default build uses the scalar kernels and has no unsafe code.
- A C library is in the `capi/` folder. It gives every function for `f64` and `f32`. The header is `capi/include/ricemath_cosmo.h`. Build it from a checkout.

## 0.1.2 (Rust and Python, 2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## 0.1.1 (Rust 2026-12-08, JavaScript 2026-12-10, Python 2026-12-11)

- Rust: crate `ricemath-cosmo` 0.1.1.
- Python: package `pyrmathcosmo` 0.1.1. It uses a compiled module that works with Python 3.11 and later. A fallback loads a C library that you build yourself.
- JavaScript and TypeScript: package `@ricemath/cosmo` 0.1.1. It runs a WebAssembly module and gives the same bits as the native build.

## 0.1.0 (Rust, 2026-12-07)

- Expansion: `e_function`, `inv_e_function`, `hubble_parameter`.
- Density and dark energy: `omega_matter`, `omega_dark_energy`, `omega_photon`, `omega_neutrino`,
  `omega_curvature`, `critical_density`, `dark_energy_density_scale`, `dark_energy_w`.
- Distances and angular scales: `hubble_distance`, `comoving_distance`, `luminosity_distance`,
  `angular_diameter_distance`, `transverse_comoving_distance`, `comoving_distance_between`,
  `angular_diameter_distance_between`, `distance_modulus`, `proper_kpc_per_arcmin`,
  `comoving_kpc_per_arcmin`.
- Volumes: `comoving_volume`, `differential_comoving_volume`.
- Times: `hubble_time`, `lookback_time`, `age`.
- Inverse functions: `redshift_at_comoving_distance`, `redshift_at_luminosity_distance`,
  `redshift_at_distance_modulus`, `redshift_at_lookback_time`, `redshift_at_age`.
- Models: flat and curved LCDM, wCDM and w0wa, with radiation and massless neutrinos.
- Number types: `f32` and `f64`. The crate works with `no_std`, allocates nothing and needs only `libm`.
- All 31 functions are at the crate root.
- A [validation report](docs/validation-report.json) gives the largest error of each function and number type.
