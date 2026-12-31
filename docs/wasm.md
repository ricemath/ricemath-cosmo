# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes the model and all 31 functions through a plain C ABI with no imports or host callbacks. It provides f64 and f32 calls without wasm-bindgen, wasm-pack, or npm.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate wasm/: call exports for the model and all 31 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | done |

## Install

Install with `npm install @ricemath/cosmo`. If the registry does not have this version, build it from the source using the steps below.

## Install

Install with `npm install @ricemath/cosmo`. If the registry does not have this version, build it from source using the steps below.

## Install from npm

Use Node 22 or later. The package is an ES module. The npm page is https://www.npmjs.com/package/@ricemath/cosmo.
The package holds the `cosmo.wasm` file, and `load()` with no argument reads it.

## Build

Run these commands from the repository root. Installing the target is an owner
step; the gate does not install it.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-cosmo-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_cosmo_wasm.wasm`.
No wasm-bindgen, wasm-pack, or npm is needed.

## Module ABI

All addresses are u32 byte offsets in exported linear `memory`; strings end with a zero byte. One instance is for one thread. A Rust panic traps. The module allocates its lists.

| Export | Arguments | Result |
| --- | --- | --- |
| rm_cosmo_wasm_args | count: u32 | u32 address of count zeroed f64 slots |
| rm_cosmo_wasm_call | function: u32 | i32 status, f64 computation |
| rm_cosmo_wasm_call_f32 | function: u32 | i32 status, f32 computation |
| rm_cosmo_wasm_result_ptr | none | u32 address of f64 results |
| rm_cosmo_wasm_result_len | none | u32 result count |
| rm_cosmo_wasm_error_ptr | none | u32 address of last error record |
| rm_cosmo_wasm_function_count | none | u32, 32 |
| rm_cosmo_wasm_function_name | function: u32 | u32 string address; 0 for unknown number |
| rm_cosmo_wasm_status_name | status: i32 | u32 string address; unknown codes give `unknown` |
| rm_cosmo_wasm_version | none | u32 core version string address |

Call `args(count)`, then write the input list, then call `call(number)` or `call_f32(number)`. Every list begins with nine f64 values: `kind, dark_energy, h0, om0, ode0, t_cmb0, n_eff, w0, wa`. `kind` is 0 for flat or 1 for curved; `dark_energy` is 0 for Lambda, 1 for constant w, or 2 for w0wa. Both codes must be whole numbers from 0 to 255; unsupported integral codes give core invalid-input errors. Flat models derive `ode0`; Lambda ignores `w0, wa`, and constant w ignores `wa`. The f32 call rounds each floating input to f32 and widens each result exactly to f64. On success read `result_len()` f64 slots at `result_ptr()`; on failure the results are empty. Read `error_ptr()` for the last call's record, which is all zero on success. Argument addresses last until the next `args` call; results last until the next call. The error address lasts for the instance; metadata strings are static. Allocation may grow memory: recreate JavaScript memory views after calls that allocate.

The error record is 128 bytes: signed i32 status at byte 0, zero-terminated 28-byte name at byte 4, and zero-terminated 96-byte reason at byte 32. Text is truncated to leave a final zero byte. Status codes are 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`, 4 `null_pointer`, 5 `panic`, 6 `unknown_error`, and 100 `bad_call`. Codes 4 and 5 belong to the shared C ABI; these scalar exports accept no host pointers and a Rust panic traps instead of returning 5. Unknown numbers, incorrect counts, and malformed code encodings return 100 with a reason.

The following arguments follow the nine model values. Units follow the core API: Mpc, Gyr, kg/m^3, Mpc^3, Mpc^3/sr, kpc/arcmin, and magnitudes as appropriate; redshifts are dimensionless.

| Number | Function | Extra arguments | Results |
| --- | --- | --- | --- |
| 0 | model | none | h0, om0, ode0, ogamma0, onu0, or0, ok0, flat (1 or 0) |
| 1 | age | z | age |
| 2 | angular_diameter_distance | z | angular_diameter_distance |
| 3 | angular_diameter_distance_between | z1, z2 | angular_diameter_distance_between |
| 4 | comoving_distance | z | comoving_distance |
| 5 | comoving_distance_between | z1, z2 | comoving_distance_between |
| 6 | comoving_kpc_per_arcmin | z | comoving_kpc_per_arcmin |
| 7 | comoving_volume | z | comoving_volume |
| 8 | critical_density | z | critical_density |
| 9 | dark_energy_density_scale | z | dark_energy_density_scale |
| 10 | dark_energy_w | z | dark_energy_w |
| 11 | differential_comoving_volume | z | differential_comoving_volume |
| 12 | distance_modulus | z | distance_modulus |
| 13 | e_function | z | e_function |
| 14 | hubble_distance | none | hubble_distance |
| 15 | hubble_parameter | z | hubble_parameter |
| 16 | hubble_time | none | hubble_time |
| 17 | inv_e_function | z | inv_e_function |
| 18 | lookback_time | z | lookback_time |
| 19 | luminosity_distance | z | luminosity_distance |
| 20 | omega_curvature | z | omega_curvature |
| 21 | omega_dark_energy | z | omega_dark_energy |
| 22 | omega_matter | z | omega_matter |
| 23 | omega_neutrino | z | omega_neutrino |
| 24 | omega_photon | z | omega_photon |
| 25 | proper_kpc_per_arcmin | z | proper_kpc_per_arcmin |
| 26 | transverse_comoving_distance | z | transverse_comoving_distance |
| 27 | redshift_at_age | value | redshift |
| 28 | redshift_at_comoving_distance | value | redshift |
| 29 | redshift_at_distance_modulus | value | redshift |
| 30 | redshift_at_lookback_time | value | redshift |
| 31 | redshift_at_luminosity_distance | value | redshift |

## JavaScript wrapper

`wasm/js/cosmo.js` is an ES module for Node 22 and browsers. Its exports are
`STATUS` (the frozen status constants), `CosmoError`, and `load`. The private
package includes hand-written declarations in `cosmo.d.ts`, with no dependencies.
The caller supplies the `.wasm` file; the wrapper makes no network requests.

`await load(source)` accepts an `ArrayBuffer`, a typed array (including a Node
`Buffer`), or a `WebAssembly.Module`, and instantiates it with no imports. It
returns exactly `version`, `exports`, `functionNames`, `f64`, and `f32`.
`exports` is the instance's raw exports; `functionNames` is a frozen array read
from the module. Each precision object has the same 40 members below.

`params` is a model parameter object. `flat` defaults to `true`; `darkEnergy`
defaults to `"lambda"`, and also accepts `"w"` and `"w0wa"`. Missing numeric
fields default to zero: `h0`, `om0`, `ode0`, `tCmb0`, `nEff`, `w`, `w0`, `wa`.
`h0` is in km/s/Mpc and `tCmb0` in K; other parameters are dimensionless.
`ode0` is read only when `flat` is false. Constant `"w"` uses `w`; `"w0wa"`
uses `w0` and `wa`. The module validates the model, so a missing `h0` is invalid.

All named members receive `params` first, except `transferEh98`, `transferEh98Nowiggle`, `recombinationRedshiftHs96` and `dragRedshiftEh98`, which need no model. `z`, `z1`, and `z2` are redshifts.
For inverse functions, `value` has the unit shown in the arguments column.

| Member | Arguments | Result | Unit |
| --- | --- | --- | --- |
| call | name, params, args: number[] | copied Float64Array | depends on function |
| model | params | { h0, om0, ode0, ogamma0, onu0, or0, ok0, flat } | h0: km/s/Mpc; densities: dimensionless; flat: boolean |
| age | params, z | number | Gyr |
| angularDiameterDistance | params, z | number | Mpc |
| angularDiameterDistanceBetween | params, z1, z2 | number | Mpc |
| comovingDistance | params, z | number | Mpc |
| comovingDistanceBetween | params, z1, z2 | number | Mpc |
| comovingKpcPerArcmin | params, z | number | kpc/arcmin |
| comovingVolume | params, z | number | Mpc^3 |
| criticalDensity | params, z | number | kg/m^3 |
| darkEnergyDensityScale | params, z | number | dimensionless |
| darkEnergyW | params, z | number | dimensionless |
| differentialComovingVolume | params, z | number | Mpc^3/sr |
| distanceModulus | params, z | number | magnitude |
| eFunction | params, z | number | dimensionless |
| hubbleDistance | params | number | Mpc |
| hubbleParameter | params, z | number | km/s/Mpc |
| hubbleTime | params | number | Gyr |
| invEFunction | params, z | number | dimensionless |
| lookbackTime | params, z | number | Gyr |
| luminosityDistance | params, z | number | Mpc |
| omegaCurvature | params, z | number | dimensionless |
| omegaDarkEnergy | params, z | number | dimensionless |
| omegaMatter | params, z | number | dimensionless |
| omegaNeutrino | params, z | number | dimensionless |
| omegaPhoton | params, z | number | dimensionless |
| properKpcPerArcmin | params, z | number | kpc/arcmin |
| transverseComovingDistance | params, z | number | Mpc |
| redshiftAtAge | params, value (Gyr) | redshift | dimensionless |
| redshiftAtComovingDistance | params, value (Mpc) | redshift | dimensionless |
| redshiftAtDistanceModulus | params, value (magnitude) | redshift | dimensionless |
| redshiftAtLookbackTime | params, value (Gyr) | redshift | dimensionless |
| redshiftAtLuminosityDistance | params, value (Mpc) | redshift | dimensionless |
| transferEh98 | k (h/Mpc), omegaM, omegaB, h, tCmb (K); no params | number | dimensionless |
| transferEh98Nowiggle | k (h/Mpc), omegaM, omegaB, h, tCmb (K); no params | number | dimensionless |
| recombinationRedshiftHs96 | baryonH2, matterH2; no params | number | redshift |
| dragRedshiftEh98 | baryonH2, matterH2; no params | number | redshift |
| powerSpectrumEh98 | params, k (h/Mpc), z, nS, amplitude, omegaB, tCmb (K) | number | (Mpc/h)^3 |
| sigma8FromAmplitude | params, nS, amplitude, omegaB, tCmb (K) | number | dimensionless |
| amplitudeFromSigma8 | params, nS, sigma8, omegaB, tCmb (K) | number | (Mpc/h)^(3+nS) |

`call` uses the module's snake_case function names from `functionNames`. Its
`args` array contains only arguments after the model. Results are independent
copies and remain valid after subsequent calls or memory growth. The wrapper
computes no cosmological values. For `f32`, the module rounds each floating input
to f32 and computes in f32; each result is an f32 value represented as a
JavaScript number (or stored in the raw call's Float64Array).

`CosmoError` extends `Error`: `name` is `"CosmoError"`, `status` is numeric,
`code` is the module status text, `input` is the invalid input name or `""`,
and `reason` is the error reason. Its message starts with `code (status N)`
and appends `: ` followed by nonempty input and reason texts. Unknown function
names and unknown `darkEnergy` values throw status `STATUS.BAD_CALL` (100)
before calling the module. A nonzero module status decodes its error record;
a WebAssembly trap remains a trap.

## Use from Node

With Node 22, run an ES module from the repository root. Read the built module
with `readFileSync` and pass its bytes to `load`:

```js
import { load } from './wasm/js/cosmo.js';
import { readFileSync } from 'node:fs';
const cosmo = await load(readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_cosmo_wasm.wasm'));
const params = { h0: 70, om0: 0.3 };
console.log(cosmo.f64.model(params).flat); // true
console.log(cosmo.f64.lookbackTime(params, 0)); // 0 Gyr
```

## Measured inputs and uncertainty

Every function of the wrapper has a second form with the same name. The first form is the plain
one and does not change: plain numbers give a number, with the same bits, errors and speed. The
second form takes a `{ value, stdDev }` record for each measured input, mixed with plain numbers in
the order of the arguments, and returns `{ value, stdDev, gradient, warnings }`. In `cosmo.d.ts`
the plain declaration comes first. The wrapper looks for records only when an argument is not a number.

```js
const params = { h0: { value: 70, stdDev: 2 }, om0: 0.3 };
console.log(cosmo.f64.lookbackTime({ h0: 70, om0: 0.3 }, 1)); // a number, as before
const r = cosmo.f64.lookbackTime(params, { value: 1, stdDev: 0.01 }); // an object
console.log(r.value, r.stdDev, r.gradient); // gradient: h0, om0, ode0, tCmb0, nEff, w0, wa, z
```

The inputs are independent by default. For linked inputs pass `{ correlation }` as the last
argument: a square array with one row for each coordinate, in the order of the gradient. The
module then uses the full covariance formula, and you can check it with the gradient. Invalid
deviations throw a `CosmoError` for input `std_dev`; a result of an earlier call is refused,
because it has lost its correlations. Near a limit, `warnings` holds `near_limit` with the input
name and `console.warn` prints it. At a seam with a step of at most one hundredth of the deviation,
the step is added to the deviation; a larger step throws `unavailable`.

The module exports `rm_cosmo_wasm_call_u` and `rm_cosmo_wasm_call_u_f32`. They read the same
argument list as the plain call, followed by one deviation for each coordinate and, optionally, the
row-major correlations. They write value, deviation and gradient to the result list, and
`rm_cosmo_wasm_warning_ptr` gives the name of the input of a warning. The status codes 101 to 103
are `bad_std_dev`, `bad_correlation` and `unavailable`.

## Settings

The module has a table of settings records. `load()` returns a class `Settings` bound to the instance. The wrapper reads no file: give it config text.

```js
const { Settings } = await load(bytes);
const s = Settings.fromYaml("cosmo:\n  parameters.h0: 70\n");
s.set("halo_overdensity", 500).setNamed("halo_reference", "mean");
s.get("parameters.h0");   // 70
s.yaml();                 // the full config text
s.fingerprint();          // bigint, equal to the Rust value
s.call("comovingDistance", 0.5); // with the model of the settings
```

Members: `get`, `set`, `setNamed`, `fromYaml`, `fromEnvText`, `yaml`, `fingerprint`, `call` (age, angularDiameterDistance, comovingDistance, distanceModulus, lookbackTime, luminosityDistance) and `free`. A config text error is a `ConfigError` with `kind`, `line` (0 for a call of `set`), `start` and `end` (bytes). `wasm/tests/settings.mjs` runs the config cases of `tests/settings.rs`.

## Rules

- One instance is for one thread. The module has no imports or host callbacks.
- The `f32` object rounds each floating input to f32, computes in f32, and returns
  f32 values represented as JavaScript numbers.
- Each call builds the model from `params` again. An invalid model throws the
  constructor's `CosmoError`, with the invalid input name in `input`.
- Units are km/s/Mpc for the Hubble constant and parameter, Mpc for distances,
  Gyr for times, kg/m^3 for densities, K for temperatures, and Mpc^3 for volumes.
  The table above gives the units for angular scales and differential volume.
- A Rust panic is a `WebAssembly.RuntimeError`.
- `@ricemath/cosmo` in `wasm/js/package.json` is private and not published.
- A browser example page is not made yet.

## Tests and proof of equal bits

After the C library steps, `tools/gate.sh` builds the release module offline, checks types, and replays fixtures under Node. Missing Node or wasm32 prints `SKIPPED:`; no host imports are needed.

`wasm/examples/fixture_results.rs` checks every dispatcher result against a direct core call, then emits tab-separated `R`, precision, function, file:line, arguments, status, results, and invalid-input name.
Numbers use comma-joined 16-digit f64 hex bits; errors use `-` for results; absent input names use `-`.
`END 17452` follows 8731 f64 and 8721 f32 rows. Oracle columns are unused here.
`wasm/tests/check-types.mjs` checks exports, declarations, members and package metadata; it prints `types check: 3 exports, 7 declarations, 38 members match`.
`wasm/tests/replay.mjs` compares raw exports with every native row and checks named wrappers, errors and version. It prints `wasm replay: 17452 fixture rows with equal bits
(f64 8731, f32 8721), 28 wrapper checks` on one line. Both scripts exit 1 on failure.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) uses a flat model with radiation,
then a curved w0wa model, and catches a `CosmoError`. Every printed result comes
from the module. The gate copies the release module to `target/wasm/` and
compares the example output with the block below. After the build above, run:

```sh
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_cosmo_wasm.wasm target/wasm/ricemath_cosmo_wasm.wasm
node wasm/js/example.mjs target/wasm/ricemath_cosmo_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->
```text
model: ode0 0.699914680948442, or0 0.0000853190515584357, ok0 0
luminosity distance at z 1: 6607.05237686707 Mpc
age at z 0: 13.4616971036152 Gyr
redshift at that luminosity distance: 1
f32 luminosity distance at z 1: 6607.05 Mpc
curved w0wa comoving volume at z 1: 132046519360.266 Mpc^3
distance modulus at z 0: status 2 (no_value): the luminosity distance is not greater than 0
```

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

## Halos, named parameter sets and observer conveniences

The wrapper has 17 more members: `virialOverdensityBn98`, `haloRadiusKpc`, `haloMassMsun`,
`nfwDensityMsunKpc3`, `nfwEnclosedMassMsun`, `nfwCircularVelocityKmS`, `nfwPotentialKm2S2`,
`nfwConvertConcentration`, `haloConcentration`, `haloMultiplicity`, `properKpcPerArcsec`,
`lookbackTimeBetween`, `surveyComovingVolume`, `luminosityErgS`, `fluxErgSCm2`, `bandLuminosityErgS`
and `cosmologySet`. Masses are in solar masses, radii in kpc, speeds in km/s and times in Gyr.
`haloConcentration`, `haloMultiplicity` and `cosmologySet` take the key of a named relation or set as text.
Each member has a section, with an example whose output the gate checks, in `wasm/js/README.md`.
`wasm/tests/halo.mjs` compares each function with `tests/data/halo.tsv` at the tolerance of the Rust test
and checks eight invalid inputs. The `_u` and `_propagate` forms of these functions are not in this language.
