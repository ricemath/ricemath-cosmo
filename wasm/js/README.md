# @ricemath/cosmo

This package calculates cosmological distances, times, volumes and densities for FLRW models.
Every number comes from the packaged `cosmo.wasm` file. The JavaScript code computes nothing itself.

## Install

```sh
npm install @ricemath/cosmo
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import { load } from '@ricemath/cosmo';

const cosmo = await load();
const params = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 };
const d = cosmo.f64.luminosityDistance(params, 1);
console.log(`luminosity distance at z 1: ${d.toPrecision(15)} Mpc`);
console.log(`age at z 0: ${cosmo.f64.age(params, 0).toPrecision(15)} Gyr`);
console.log(`f32 luminosity distance at z 1: ${cosmo.f32.luminosityDistance(params, 1).toPrecision(6)} Mpc`);
// output: luminosity distance at z 1: 6607.05237686707 Mpc
// output: age at z 0: 13.4616971036152 Gyr
// output: f32 luminosity distance at z 1: 6607.05 Mpc
```

## Example (browser)

`load()` with no argument reads the `cosmo.wasm` file that is next to `cosmo.js`.
A bundler can move the file. Then fetch the file yourself and pass the bytes or a compiled module.

```js
import { load } from '@ricemath/cosmo';

const bytes = await (await fetch('/assets/cosmo.wasm')).arrayBuffer();
const cosmo = await load(bytes);
// Or pass a WebAssembly.Module:
// const cosmo = await load(await WebAssembly.compileStreaming(fetch('/assets/cosmo.wasm')));
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`.
The `f64` object and the `f32` object have the same members.
Each member takes `params` first. `z`, `z1` and `z2` are redshifts.

| Function | What it does |
| --- | --- |
| `model(params)` | Returns the derived model values: h0, om0, ode0, ogamma0, onu0, or0, ok0, flat. |
| `call(name, params, args)` | Calls a module function by its snake_case name. Returns a Float64Array. |
| `age`, `lookbackTime` | Age of the universe and lookback time, in Gyr. |
| `hubbleTime`, `hubbleDistance` | Hubble time in Gyr and Hubble distance in Mpc. |
| `hubbleParameter`, `eFunction`, `invEFunction` | Hubble parameter in km/s/Mpc, E(z) and 1/E(z). |
| `comovingDistance`, `comovingDistanceBetween`, `transverseComovingDistance` | Comoving distances, in Mpc. |
| `luminosityDistance`, `angularDiameterDistance`, `angularDiameterDistanceBetween` | Luminosity and angular diameter distances, in Mpc. |
| `distanceModulus` | Distance modulus, in magnitude. |
| `comovingVolume`, `comovingVolumeBetween`, `differentialComovingVolume` | Volumes in Mpc^3, and volume per steradian. |
| `comovingKpcPerArcmin`, `properKpcPerArcmin` | Angular scales, in kpc/arcmin. |
| `criticalDensity` | Critical density, in kg/m^3. |
| `omegaMatter`, `omegaPhoton`, `omegaNeutrino`, `omegaDarkEnergy`, `omegaCurvature` | Density parameters at z. |
| `darkEnergyW`, `darkEnergyDensityScale` | Dark energy equation of state and density scale. |
| `particleHorizon`, `soundHorizon` | Horizon distances. `soundHorizon` also takes `ob0`. |
| `growthFactor`, `growthRate` | Linear growth factor and growth rate. |
| `redshiftAtAge`, `redshiftAtLookbackTime`, `redshiftAtComovingDistance`, `redshiftAtLuminosityDistance`, `redshiftAtDistanceModulus` | Inverse functions. Each takes a target `value` and returns a redshift. |

## Errors

A call that the module rejects throws `CosmoError`. `CosmoError` extends `Error`.
It has these fields: `name` (`"CosmoError"`), `status` (number), `code` (text), `input` (the invalid input name or an empty string) and `reason`.
The message starts with `code (status N)`.

| Status | Code |
| --- | --- |
| 0 | `OK` (no error) |
| 1 | `INVALID_INPUT` |
| 2 | `NO_VALUE` |
| 3 | `NO_CONVERGENCE` |
| 4 | `NULL_POINTER` |
| 5 | `PANIC` |
| 6 | `UNKNOWN_ERROR` |
| 100 | `BAD_CALL` |

`STATUS` holds these constants. An unknown function name or an unknown `darkEnergy` value throws status 100 before the module runs.
A WebAssembly trap stays a trap.

## Numbers and accuracy

Every number is a JavaScript number. The `f64` object computes in f64.
The `f32` object rounds each input to f32, computes in f32, and returns f32 values as JavaScript numbers.
Units: km/s/Mpc for h0 and the Hubble parameter, Mpc for distances, Gyr for times, kg/m^3 for densities, K for tCmb0, Mpc^3 for volumes.
Other parameters have no unit.
`flat` defaults to `true`. `darkEnergy` defaults to `"lambda"` and also accepts `"w"` and `"w0wa"`.
Missing numeric fields default to zero. The module checks the model, so a missing `h0` is an error.
The results are checked against fixtures from mpmath at 60 digits. They are fixture measurements, not accuracy guarantees for the full domain.
One module instance is for one thread.

## Documentation

See [the full documentation](https://github.com/ricemath/ricemath-cosmo/blob/HEAD/docs/wasm.md) for the model inputs, the member table and the f32 calls.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
