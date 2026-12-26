# PLAN: ricemath-cosmo

Status 2026-11-30: all rows of release 0.1 are done; release 0.1.0 is ready for the owner.
Nothing is published; the owner does the first publish. Plan source: the owner's `ricemathplan` directory
(domains/astro-astronomy-astrodynamics.md row ASTRO-3, the first project of the shelf `astro`;
08-owner-decisions.md; 14-citations-and-validation.md).

## Scope of release 0.1

Distances and times of Friedmann-Lemaitre-Robertson-Walker (FLRW) cosmology, for `f32` and `f64`:

- Models with checked parameters: flat and curved LCDM, wCDM (constant `w`), w0wa (`w(a) = w0 + wa (1 - a)`).
  Parameters: the Hubble constant, the matter density, the dark energy density (flat: derived), radiation
  from the temperature of the cosmic microwave background, massless neutrinos through `N_eff`.
- `E(z) = H(z) / H0`, `1 / E(z)` and `H(z)` (seed); the density parameters at `z`, the critical density at
  `z`, the dark energy density evolution and `w(z)`.
- Distances: the Hubble distance, the comoving distance on the line of sight, the luminosity distance and
  the angular diameter distance (seed for these three); the transverse comoving distance; the comoving
  distance and the angular diameter distance between two redshifts; the distance modulus; the proper and
  the comoving length per arcminute.
- The comoving volume to `z` and the differential comoving volume.
- Times: the Hubble time, the lookback time, the age at `z`.
- The inverse problem: the redshift at which the comoving distance, the luminosity distance, the distance
  modulus, the lookback time or the age has a given value, by a private bracketing solver.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency.

Adjustments to the recommended scope (2026-11-30):

1. The seed holds `E(z)`, the comoving distance, the luminosity distance and the angular diameter distance
   for every model type (flat and curved; Lambda, constant `w`, `w0`, `wa`), not for flat LCDM only. The
   integral takes any `E(z)`, so a row "wCDM and w0wa distances" or "curved models" would have tests that
   pass on the seed. The curvature factor is in the seed for the same reason.
2. Massive neutrinos are not in 0.1: no source of their density formula was read. Neutrinos are massless
   (`N_eff`).
3. One model type (`Cosmology`) with a dark energy enum, not one type per model (design point C4).
4. The functions are free functions of the model and `z`, in one module per row (design point C11).
5. No independent cosmology package is a validation route: `astropy` is not installed where the fixtures
   were made, and no astropy code was read. Route S of the generator (the same integrals over the scale
   factor with a different split, and closed forms) takes that place. A later row may add a comparison with
   astropy values when a session with that package makes them.
6. The redshift from a time (lookback time, age) is a row of its own after the time row and the solver row.

Later, not in 0.1: massive neutrinos, the growth factor and structure functions, the
sound horizon (halo overdensity, NFW profile, concentration and multiplicity are done in Rust), named parameter sets of published surveys (their terms and values need a source that was
read), a redshift below 0 (future times), unit types, the Python package (its own repository), calculator
pages, other languages, a comparison with astropy values, the platform matrix of the owner
decision of 2026-11-28 (a row of its own after 0.1).

Done in Rust (2026-12-25): the exact numbers of the new source files are fractions, and `tools/check_exact_numbers.py` keeps the rule in the gate.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants and operations the functions need (`abs`, `min`, `max`, `sqrt`, `cbrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `log10`, `powf`, `sin`, `cos`, `sinh`, `cosh`, `asin`, `asinh`, conversions `from_f64`, `to_f64`). All of them except `abs`, `min`, `max` go through `libm`. |
| C2 | Units: the Hubble constant in km/s/Mpc, distances in Mpc, times in Gyr (10^9 Julian years), densities in kg/m^3, temperatures in K, the volume in Mpc^3. All constants are in `src/constants.rs` (public module `constants`), each one a named `f64` with its value and the name of its standard: the SI (speed of light, Boltzmann and Planck constants, exact), CODATA 2018 (the constant of gravitation), IAU 2012 Resolution B2 (astronomical unit), IAU 2015 Resolution B2 (parsec), the Julian year. No text of a standard was read (`read: none`). The derived constants (Stefan-Boltzmann constant, Hubble time factor, critical density factor, photon density factor, neutrino factor `(7/8) (4/11)^(4/3)`, arcminute) are computed from the base constants with mpmath by the generator; `tests/fixtures/constants.tsv` holds each value and `tests/constants.rs` compares the bits. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Input rules, checked first, before any work: `h0` finite and greater than 0; `om0`, `ode0`, `t_cmb0`, `n_eff` finite and at least 0; `w`, `w0`, `wa` finite; a flat model with `om0` plus the radiation density above 1 is `InvalidInput "om0"`. A redshift must be finite and at least 0. A redshift below 0 is `InvalidInput "z"`, also when it is below 0 only by a rounding error of the caller (for example `-1e-17`): the crate does not clamp it; `-0.0` is 0. `NoValue`: the inputs are valid but the quantity has no finite value (`E(z)^2` not greater than 0, a point at or beyond the antipode of a closed model, the age of a model with no big bang, the distance modulus at `z = 0`, a result above the largest value of the type). `NoConvergence`: a limit of the integration rule or of the solver. Helpers: `crate::error::{check_finite, check_positive, check_non_negative, check_z, value}`. |
| C4 | The model: `Cosmology<T>` with private fields, made by `Cosmology::flat(h0, om0, dark_energy, radiation)` (the dark energy density is derived, `ode0 = 1 - om0 - or0`, and `ok0` is exactly 0) or `Cosmology::new(h0, om0, ode0, dark_energy, radiation)` (the curvature is derived, `ok0 = 1 - om0 - ode0 - or0`). `DarkEnergy<T>` (`#[non_exhaustive]`): `Lambda`, `ConstantW { w }`, `W0Wa { w0, wa }`. `Radiation<T> { t_cmb0, n_eff }` with `Radiation::NONE`. Photons: `ogamma0 = PHOTON_DENSITY_H2_PER_K4 * t_cmb0^4 / h0^2` (the energy density of a black body, `4 sigma T^4 / c^3`, over the critical density). Massless neutrinos: `onu0 = n_eff (7/8) (4/11)^(4/3) ogamma0`. `or0 = ogamma0 + onu0`. Getters: `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0`, `dark_energy`, `radiation`, `is_flat`. |
| C5 | The Hubble function: `E(z)^2 = or0 (1+z)^4 + om0 (1+z)^3 + ok0 (1+z)^2 + ode0 f(z)`, with `f(z) = 1` (Lambda), `(1+z)^(3 (1+w))` (constant `w`), `(1+z)^(3 (1+w0+wa)) exp(-3 wa z / (1+z))` (`w0`, `wa`). The code uses the bounded form `P(a) = a^4 E^2 = or0 + om0 a + ok0 a^2 + ode0 d(a)` with `a = 1 / (1+z)` and `d(a) = a^4`, `a^(1-3w)` or `a^(1-3(w0+wa)) exp(-3 wa (1-a))` (`Cosmology::scaled_e2`, `dark_energy_term`), so a large redshift does not overflow before the result does: `E = (1+z)^2 sqrt(P(a))`. A model with `ode0 = 0` does not compute `d(a)`. `P(a) <= 0` (a model with no big bang at that redshift) gives `NoValue`. |
| C6 | Integration (`src/integrate.rs`, crate-internal, no allocation): the 8-point Gauss-Legendre rule on sub-intervals with bisection. For an interval: `whole` = the rule on it, `halves` = the sum of the rule on its two halves, `err = abs(halves - whole)`. The interval is accepted with the value `halves` when `err <= tol abs(halves)` or `err <= eps abs(first) (b - a) / (hi - lo)` (`eps`: machine epsilon; `first`: `halves` of the full interval). Else the halves are examined, the left half first. `tol = 2^-39` (`f64`), `2^-17` (`f32`). The error of `halves` is about `err / 2^16` for a smooth integrand, so the result has an error of a few eps. Limits: a fixed stack of 31 waiting intervals, 2000 examined intervals (16 integrand values each); at a limit `NoConvergence`. An integrand value that is not finite gives `NoValue`. The nodes and weights are in `src/generated/gauss.rs`, written by the generator (mpmath, 60 digits) and held by the MANIFEST. |
| C7 | Variables of integration. Distances and the lookback time: `x = ln(1 + z)`, `chi = integral of a / sqrt(P(a)) dx` and `t_L / t_H = integral of a^2 / sqrt(P(a)) dx` with `a = exp(-x)`, from 0 to `ln_1p(z)`. The integrand is smooth for every redshift, a redshift of 10^10 is an interval of length 23, and a very small redshift keeps its relative accuracy (no difference of near values). The age: `s = sqrt(a)`, `t / t_H = integral from 0 to (1+z)^(-1/2) of 2 s^3 / sqrt(P(s^2)) ds`, which is smooth at `s = 0` for a model with matter or radiation, so the integral to infinite redshift needs no cut. |
| C8 | Curvature. The transverse comoving distance is `D_M = D_H chi S(ok0 chi^2)` with `S(u) = sinh(sqrt(u)) / sqrt(u)` for `u > 0`, `1` for `u = 0`, `sin(sqrt(-u)) / sqrt(-u)` for `u < 0`. The three branches agree within the rounding of `sinh` and `sin` as `u` goes to 0 (no division of two small differences), so the result is continuous at zero curvature: the fixtures hold models with `ok0 = +-2^-20` and `+-2^-40` and the flat model as their twin. A closed model at or beyond its antipode (`sqrt(-u) >= pi`) gives `NoValue`. The comoving volume uses `V = (4 pi / 3) D_C^3 g(4 ok0 chi^2)` with `g(v) = 6 (sinh(sqrt(v)) / sqrt(v) - 1) / v` and its series for `abs(v) <= 4`; the usual closed forms cancel near zero curvature. |
| C9 | Accuracy. Each fixture row holds its bound: `abs(y - o) <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `abs(o)`, or larger where the problem is ill-conditioned (the header of `values.tsv` gives each case: cancellation in `P(a)` of a closed model, the rounding of a derived parameter, the rounding of the limits of an integral between two near redshifts). `k` per function and model is the smallest power of two at least 4 times the largest error of a float mirror of the stated method in the generator (`tools/oracle/mirror.py`, numpy, same type), at least 16. In the f64 file 7788 of 8400 rows have `k = 16`; the largest is 256 (`omega_dark_energy` of the model with `w0 + wa = -1.8`: the rounding of the exponent at a large redshift; `differential_comoving_volume` of the closed model near its antipode) and the distances of the closed model near its antipode have 128. In the f32 file 6724 of 8390 rows have `k = 16` and the largest is 128. Measured in the seed with the crate code, in units of `eps scale`: `e_function` 1.1 (f64) and 1.2 (f32), `inv_e_function` 1.1 and 1.5, `hubble_parameter` 1.2 and 1.3, `comoving_distance` 2.7 and 8.5, `luminosity_distance` 6.4 and 8.6, `angular_diameter_distance` 5.7 and 8.8; for the closed model near its antipode (`k = 128`) the two last ones reach 26 in f64. The redshifts are 0, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1, 2, 3, 6, 10, 100, 1100, 1e5 and 1e10 (f32 file: 1e9, because `a^4` is below the smallest normal f32 at 1e10). The f32 file leaves out a row whose value is outside 1e-30 to 1e30. |
| C10 | Inverse functions: a crate-internal bracketing solver `solve_rising(f, target)` in `src/inverse.rs` (its rule is in the module doc: the bracket grows by the factor 4 in `1 + z` up to `z = 1e12`, then a refinement that never leaves the bracket, at most 200 steps). The fixture bound is `k eps (abs(z) + abs(value / (d value / dz)))` with `k = 256` for every row: a relative rounding of the value moves `z` by the second term. `k` is not measured by a float mirror (see "Not measured"). |
| C11 | One public module per row (`density`, `time`, `transverse`, `volume`, `scale`, `inverse`, `inverse_time`), declared in the seed. A stub holds only its doc (row, signatures, spec names, method). The functions are free functions `f(&Cosmology<T>, z)`. Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are the standard FLRW
integrals as the textbooks give them. Each spec cites Hogg (1999), "Distance measures in cosmology" (the
source that the plan names) with `read: none` and no locator. No astropy code was read or copied.

| Route | What | Where |
|---|---|---|
| O | `mpmath.quad` of the defining integrals at 60 digits, in `x = ln(1 + z)` (the age tail in `s = sqrt(a)`) | `tools/oracle/models.py`, the `o` column |
| S | The same integrals over the scale factor `a` with a geometric split; closed forms for flat LCDM with no radiation (the hypergeometric function 2F1 for the distance, `asinh` for the age), the Einstein-de Sitter, Milne and de Sitter models. The generator stops when O and S differ by more than 1e-40 (largest difference: 1.6e-52) | the generator only |
| X | `scipy.integrate.quad` in float64 of the integrals over `z`, and the formulas in numpy float64: a coarse check (an `x` value farther than 1e-9 from `o` is dropped: 238 of 8400 rows) | the `x` column |
| P | Properties: `D_L = (1+z)^2 D_A`; the values at `z = 0`; `age(0) - lookback(z) = age(z)`; a distance rises with `z` where the oracle does (`mono` column); the curved result tends to the flat result (`twin` column, models `near_flat_*`, `nearer_flat_*`); `w = -1` and `(w0, wa) = (-1, 0)` give LCDM, `(w0, 0)` gives wCDM (twin band 0) | `tests/common/`, the test files |

There is no independent cosmology package route in this seed.

Hard cases in the fixtures (24 models): a very small redshift (1e-8), a very large redshift (1100, 1e5,
1e10), curvature `+-2^-20` and `+-2^-40`, closed models (one with radiation, one with matter only, one that
passes its antipode between `z = 2` and `z = 3`, one with `E(z)^2 <= 0` at the redshifts 0.5 to 6), `w = -2.5`
and `w = -0.25`, `w0 + wa = -1.8`, strong radiation (`t_cmb0 = 20 K`), the Einstein-de Sitter, Milne and
de Sitter models, and 20 rows of bad constructor inputs.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from the condition of the problem and from a float mirror of the stated method in the
generator, not from the code of the row. If a row cannot meet a tolerance with a correct method, the author
does not change the fixture and writes in the commit message: the function, the fixture rows (model, `z`,
value), the largest measured error in units of the fixture bound, and the method used. The owner then
decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, constants, integration rule, `hubble`, `distance`, oracle, fixtures, stubs, specs, gate | - |
| DENSITY-PARAMETERS-AND-DARK-ENERGY | `density`: 8 functions | - |
| LOOKBACK-TIME-AND-AGE | `time`: `hubble_time`, `lookback_time`, `age` | - |
| TRANSVERSE-DISTANCE-AND-DISTANCE-BETWEEN | `transverse`: 4 functions | - |
| COMOVING-VOLUME | `volume`: `comoving_volume`, `differential_comoving_volume` | - |
| DISTANCE-MODULUS-AND-ANGULAR-SCALE | `scale`: 3 functions | - |
| REDSHIFT-FROM-DISTANCE | `inverse`: the solver and 3 functions | - |
| REDSHIFT-FROM-TIME | `inverse_time`: 2 functions | time row, solver row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -6 | C library `capi/`: C functions for all 31 functions in f64 and f32, header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -6 |

Each function row edits only its own module file and spec files and creates its own test file, so the six
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerance factor of the inverse functions (`k = 256`) is not measured by a float mirror: the seed has
  no solver. The bound allows 16 times the error that the forward functions pass on.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host for `exp`, `pow`, `sin` and `sinh`, the crate uses `libm`; the factor 4
  covers the difference (the seed functions reach the same errors as the mirror).
- No comparison with astropy or another cosmology package (not installed, nothing downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. One distance costs some hundred integrand values.

## Recombination fits (2026-12-22)

Rust now provides `recombination_redshift_hs96(baryon_h2, matter_h2)` and
`drag_redshift_eh98(baryon_h2, matter_h2)`, generic over `Float`, returning
`Result<T, Error>`. These dimensionless physical-density fits are an approved
post-0.1 expansion. Sources, assumptions and domains are in `spec/recombination.yaml`.
Other language bindings remain later tasks; see the X10 expansion note.


## Matter power spectrum (2026-12-22)

Rust now provides the EH98 baryonic and smooth transfer functions in
`transfer_eh98`, and linear power, sigma8 from amplitude and amplitude from sigma8
in `power_spectrum`. These approved post-0.1 functions use public module paths.
Signatures, units and the finite-band sigma8 limitation are recorded in
`docs/expansion/x10-structure-functions-power-sp.md` and their specs.
