# @ricemath/cosmo, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronome <<cut 339 chars by kit>>

This package gives you that library as a WebAssembly module with a JavaScript and TypeScript interface. Every number comes from the packaged `cosmo.wasm` file. The JavaScript code computes nothing itself.

## Install

```sh
npm install @ricemath/cosmo
```

- Use Node 22 or later, or a current browser with WebAssembly.
- The package is an ES module only. It has no dependencies.
- It has type declarations for TypeScript in `cosmo.d.ts`.
- The released version is 0.1.1 (npm, 2026-12-10).

Import line:

```js
import { load, CosmoError, STATUS } from '@ricemath/cosmo';
```

## Quick start

In Node. `load()` returns the object `cosmo`. The `f64` member computes in double precision and the `f32` member in single precision.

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

In the browser. `load()` with no argument reads the `cosmo.wasm` file that is next to `cosmo.js`. A bundler can move the file. Then fetch the file yourself and pass the bytes or a compiled module.

```js
import { load } from '@ricemath/cosmo';

const bytes = await (await fetch('/assets/cosmo.wasm')).arrayBuffer();
const cosmo = await load(bytes);
// Or pass a WebAssembly.Module:
// const cosmo = await load(await WebAssembly.compileStreaming(fetch('/assets/cosmo.wasm')));
```

A call that fails throws `CosmoError`. This program shows it:

```js
import { load, CosmoError } from '@ricemath/cosmo';

const cosmo = await load();
const params = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 };
try {
  cosmo.f64.distanceModulus(params, 0);
} catch (error) {
  if (!(error instanceof CosmoError)) throw error;
  console.log(`status ${error.status} (${error.code}): ${error.reason}`);
}
// output: status 2 (no_value): the luminosity distance is not greater than 0
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` object and the `f32` object have the same members. Each member takes `params` first. `z`, `z1` and `z2` are redshifts. A redshift is a number that tells how  <<cut 41 chars by kit>>

`params` is a plain object. Missing numeric fields default to zero. `flat` defaults to `true`. `darkEnergy` is `"lambda"` (the default), `"w"` or `"w0wa"`. The module checks the model, so a missing `h0` is an error.

| Function | In plain words |
| --- | --- |
| [`criticalDensity`](#criticaldensity) | Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. |
| [`darkEnergyDensityScale`](#darkenergydensityscale) | Tells you how much the dark energy density changed since today, at a redshift. |
| [`darkEnergyW`](#darkenergyw) | Tells you the pressure ratio of dark energy at a redshift. |
| [`omegaCurvature`](#omegacurvature) | Tells you what share of the total density comes from the bend of space at a redshift. |
| [`omegaDarkEnergy`](#omegadarkenergy) | Tells you what share of the total density is dark energy at a redshift. |
| [`omegaMatter`](#omegamatter) | Tells you what share of the total density is matter at a redshift. |
| [`omegaNeutrino`](#omeganeutrino) | Tells you what share of the total density is neutrinos at a redshift. |
| [`omegaPhoton`](#omegaphoton) | Tells you what share of the total density is light from the cosmic microwave background at a redshift. |
| [`angularDiameterDistance`](#angulardiameterdistance) | Tells you the distance that links the size of an object to the angle it covers in the sky. |
| [`comovingDistance`](#comovingdistance) | Tells you how far away an object is today, along the line of sight, when you know its redshift. |
| [`luminosityDistance`](#luminositydistance) | Tells you the distance that links how bright an object looks to how bright it really is. |
| [`eFunction`](#efunction) | Tells you how fast the universe expands at a redshift, compared with now. |
| [`hubbleParameter`](#hubbleparameter) | Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. |
| [`invEFunction`](#invefunction) | Tells you the inverse of the expansion ratio at a redshift. |
| [`redshiftAtComovingDistance`](#redshiftatcomovingdistance) | Tells you the redshift of an object, when you know its comoving distance. |
| [`redshiftAtDistanceModulus`](#redshiftatdistancemodulus) | Tells you the redshift of an object, when you know its distance modulus. |
| [`redshiftAtLuminosityDistance`](#redshiftatluminositydistance) | Tells you the redshift of an object, when you know its luminosity distance. |
| [`redshiftAtAge`](#redshiftatage) | Tells you the redshift at which the universe had a given age. |
| [`redshiftAtLookbackTime`](#redshiftatlookbacktime) | Tells you the redshift of an object, when you know how long ago its light left. |
| [`comovingKpcPerArcmin`](#comovingkpcperarcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. |
| [`distanceModulus`](#distancemodulus) | Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. |
| [`properKpcPerArcmin`](#properkpcperarcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. |
| [`age`](#age) | Tells you how old the universe was when the light of an object left it. |
| [`hubbleTime`](#hubbletime) | Tells you the basic time scale of the model: one divided by the Hubble constant. |
| [`lookbackTime`](#lookbacktime) | Tells you how long ago the light of an object left it, when you know its redshift. |
| [`angularDiameterDistanceBetween`](#angulardiameterdistancebetween) | Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. |
| [`comovingDistanceBetween`](#comovingdistancebetween) | Tells you how far apart two objects are along the line of sight, when you know both redshifts. |
| [`hubbleDistance`](#hubbledistance) | Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. |
| [`transverseComovingDistance`](#transversecomovingdistance) | Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. |
| [`comovingVolume`](#comovingvolume) | Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. |
| [`differentialComovingVolume`](#differentialcomovingvolume) | Tells you how much space lies in a thin slice of redshift, in one patch of sky. |
| [`growthFactor`](#growthfactor) | Tells you how much the clumps of matter have grown at a redshift, compared with now. |
| [`growthRate`](#growthrate) | Tells you how fast the clumps of matter grow at a redshift. |
| [`particleHorizon`](#particlehorizon) | Tells you how far light could travel from the start of the universe to a redshift. |
| [`soundHorizon`](#soundhorizon) | Tells you how far a sound wave could travel in the early hot gas before a redshift. |
| [`comovingVolumeBetween`](#comovingvolumebetween) | Tells you the volume of space between two redshifts, for the whole sky. |

The examples below use `params = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 }`. The growth examples use `gparams = { h0: 70, om0: 0.3 }`, because growth needs a model with no radiation. Each example prints the `f64` result with 15 digits <<cut 36 chars by kit>>

### `model`

**In plain words:** Builds the model from `params` and gives you its derived numbers: the dark energy share, the radiation shares and the curvature.

**Call:** `cosmo.f64.model(params)` returns a `ModelValues` object. `cosmo.f32.model(params)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |

**Result:** An object with the fields `h0` (km/s/Mpc), `om0`, `ode0`, `ogamma0` (photons), `onu0` (neutrinos), `or0` (radiation) and `ok0` (curvature), all without a unit, and `flat` (`boolean`).

**Errors:** `CosmoError` with code `INVALID_INPUT` when a model field is out of range. Correct that field.

**Example:**

```js
const m = cosmo.f64.model(params);
console.log(m.ode0.toPrecision(15), m.or0.toPrecision(15), m.ok0, m.flat);
```

```text
0.699914680948442 0.0000853190515584357 0 true
```

**Method:** It checks the inputs and derives the dark energy share from the flat condition, and the radiation shares from the temperature of the cosmic microwave background.

### `call`

**In plain words:** Calls a function of the module by its snake_case name. Use it when you pick the function at run time.

**Call:** `cosmo.f64.call(name, params, args)` returns a `Float64Array`. `cosmo.f32.call` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `name` | `string` | none | the function name, for example `"age"` | one of `functionNames` |
| `params` | `Params` | none | the model of the universe | as for the other functions |
| `args` | `number[]` | as the function | the arguments after `params` | the count that the function needs |

**Result:** A `Float64Array` with the result.

**Errors:** `CosmoError` with status 100 (`STATUS.BAD_CALL`) when the name is unknown. Other errors are those of the named function.

**Example:**

```js
console.log(cosmo.f64.call('age', params, [1])[0].toPrecision(15));
```

```text
5.74697651456171
```

**Method:** It looks up the name and runs the same module function as the named member.

### `criticalDensity`

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Call:** `cosmo.f64.criticalDensity(params, z)` returns a `number`. `cosmo.f32.criticalDensity(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The critical density in kg/m^3. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.criticalDensity(params, 1).toPrecision(15));
console.log(cosmo.f32.criticalDensity(params, 1).toPrecision(6));
```

```text
2.85437881481214e-26
2.85438e-26
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### `darkEnergyDensityScale`
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 57024 bytes)
