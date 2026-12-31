# @ricemath/cosmo, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you that its luminosity distance is about 6600 Mpc for a flat model with a Hubble constant of 70 and a matter share of 0.3. The answers are the same on every computer.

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

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`. The `f64` object and the `f32` object have the same members. Each member takes `params` first. `z`, `z1` and `z2` are redshifts. A redshift is a number that tells how much the light of an object is stretched.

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

The exa| [`transferEh98`](#transfereh98) | Tells you how much clumping is damped at a scale, with baryon wiggles. |
| [`transferEh98Nowiggle`](#transfereh98nowiggle) | Tells you the same damping with the wiggles left out. |
| [`recombinationRedshiftHs96`](#recombinationredshifths96) | Tells you the redshift at which the early gas turned neutral. |
| [`dragRedshiftEh98`](#dragredshifteh98) | Tells you the redshift at which baryons stopped being dragged by light. |
| [`powerSpectrumEh98`](#powerspectrumeh98) | Tells you how strongly matter clumps at a scale and a redshift. |
| [`sigma8FromAmplitude`](#sigma8fromamplitude) | Tells you sigma8 for a spectrum amplitude. |
| [`amplitudeFromSigma8`](#amplitudefromsigma8) | Tells you the spectrum amplitude for a sigma8. |
| [`virialOverdensityBn98`](#virialoverdensitybn98) | Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. |
| [`haloRadiusKpc`](#haloradiuskpc) | Tells you the radius of a halo of a given mass, in kpc. |
| [`haloMassMsun`](#halomassmsun) | Tells you the mass of a halo of a given radius, in solar masses. |
| [`nfwDensityMsunKpc3`](#nfwdensitymsunkpc3) | Tells you how dense a dark matter halo is at a distance from its centre. |
| [`nfwEnclosedMassMsun`](#nfwenclosedmassmsun) | Tells you how much mass of an NFW halo lies inside a distance from its centre. |
| [`nfwCircularVelocityKmS`](#nfwcircularvelocitykms) | Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s. |
| [`nfwPotentialKm2S2`](#nfwpotentialkm2s2) | Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2. |
| [`nfwConvertConcentration`](#nfwconvertconcentration) | Tells you the concentration of a halo when you measure its edge at a different overdensity. |
| [`haloConcentration`](#haloconcentration) | Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation. |
| [`haloMultiplicity`](#halomultiplicity) | Tells you the share of mass in halos of a given size, from a named published mass function fit. |
| [`properKpcPerArcsec`](#properkpcperarcsec) | The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60. |
| [`lookbackTimeBetween`](#lookbacktimebetween) | The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)). |
| [`surveyComovingVolume`](#surveycomovingvolume) | The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees). |
| [`luminosityErgS`](#luminosityergs) | The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. |
| [`fluxErgSCm2`](#fluxergscm2) | The inverse of `luminosity_erg_s`. |
| [`bandLuminosityErgS`](#bandluminosityergs) | The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). |
| [`cosmologySet`](#cosmologyset) | Gives you a published set of cosmological numbers by its key. |
mples below use `params = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 }`. The growth examples use `gparams = { h0: 70, om0: 0.3 }`, because growth needs a model with no radiation. Each example prints the `f64` result with 15 digits and the `f32` result with 6 digits.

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

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Call:** `cosmo.f64.darkEnergyDensityScale(params, z)` returns a `number`. `cosmo.f32.darkEnergyDensityScale(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.darkEnergyDensityScale(params, 1).toPrecision(15));
console.log(cosmo.f32.darkEnergyDensityScale(params, 1).toPrecision(6));
```

```text
1.00000000000000
1.00000
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It uses the closed formula of the dark energy model of `c`.

### `darkEnergyW`

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Call:** `cosmo.f64.darkEnergyW(params, z)` returns a `number`. `cosmo.f32.darkEnergyW(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.darkEnergyW(params, 1).toPrecision(15));
console.log(cosmo.f32.darkEnergyW(params, 1).toPrecision(6));
```

```text
-1.00000000000000
-1.00000
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

### `omegaCurvature`

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Call:** `cosmo.f64.omegaCurvature(params, z)` returns a `number`. `cosmo.f32.omegaCurvature(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.omegaCurvature(params, 1).toPrecision(15));
console.log(cosmo.f32.omegaCurvature(params, 1).toPrecision(6));
```

```text
0.00000000000000
0.00000
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the curvature term to this redshift and divides by the total.

### `omegaDarkEnergy`

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Call:** `cosmo.f64.omegaDarkEnergy(params, z)` returns a `number`. `cosmo.f32.omegaDarkEnergy(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A fraction with no unit. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.omegaDarkEnergy(params, 1).toPrecision(15));
console.log(cosmo.f32.omegaDarkEnergy(params, 1).toPrecision(6));
```

```text
0.225685758556577
0.225686
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the dark energy density to this redshift and divides by the total.

### `omegaMatter`

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Call:** `cosmo.f64.omegaMatter(params, z)` returns a `number`. `cosmo.f32.omegaMatter(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A fraction with no unit. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.omegaMatter(params, 1).toPrecision(15));
console.log(cosmo.f32.omegaMatter(params, 1).toPrecision(6));
```

```text
0.773874066767408
0.773874
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the matter density of today to this redshift and divides by the total.

### `omegaNeutrino`

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Call:** `cosmo.f64.omegaNeutrino(params, z)` returns a `number`. `cosmo.f32.omegaNeutrino(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A fraction with no unit. It is 0 for a model with no radiation. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.omegaNeutrino(params, 1).toPrecision(15));
console.log(cosmo.f32.omegaNeutrino(params, 1).toPrecision(6));
```

```text
0.000179988619442696
0.000179989
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the neutrino density to this redshift and divides by the total.

### `omegaPhoton`

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Call:** `cosmo.f64.omegaPhoton(params, z)` returns a `number`. `cosmo.f32.omegaPhoton(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A fraction with no unit. It is 0 for a model with no radiation. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.omegaPhoton(params, 1).toPrecision(15));
console.log(cosmo.f32.omegaPhoton(params, 1).toPrecision(6));
```

```text
0.000260186056572403
0.000260186
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the photon density to this redshift and divides by the total.

### `angularDiameterDistance`

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Call:** `cosmo.f64.angularDiameterDistance(params, z)` returns a `number`. `cosmo.f32.angularDiameterDistance(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The angular diameter distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.angularDiameterDistance(params, 1).toPrecision(15));
console.log(cosmo.f32.angularDiameterDistance(params, 1).toPrecision(6));
```

```text
1651.76309421677
1651.76
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It divides the transverse comoving distance by one plus `z`.

### `comovingDistance`

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Call:** `cosmo.f64.comovingDistance(params, z)` returns a `number`. `cosmo.f32.comovingDistance(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The comoving distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.comovingDistance(params, 1).toPrecision(15));
console.log(cosmo.f32.comovingDistance(params, 1).toPrecision(6));
```

```text
3303.52618843354
3303.53
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### `luminosityDistance`

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Call:** `cosmo.f64.luminosityDistance(params, z)` returns a `number`. `cosmo.f32.luminosityDistance(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The luminosity distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.luminosityDistance(params, 1).toPrecision(15));
console.log(cosmo.f32.luminosityDistance(params, 1).toPrecision(6));
```

```text
6607.05237686707
6607.05
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

### `eFunction`

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Call:** `cosmo.f64.eFunction(params, z)` returns a `number`. `cosmo.f32.eFunction(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.eFunction(params, 1).toPrecision(15));
console.log(cosmo.f32.eFunction(params, 1).toPrecision(6));
```

```text
1.76104508340172
1.76105
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### `hubbleParameter`

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Call:** `cosmo.f64.hubbleParameter(params, z)` returns a `number`. `cosmo.f32.hubbleParameter(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The Hubble parameter in km/s/Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.hubbleParameter(params, 1).toPrecision(15));
console.log(cosmo.f32.hubbleParameter(params, 1).toPrecision(6));
```

```text
123.273155838121
123.273
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

### `invEFunction`

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Call:** `cosmo.f64.invEFunction(params, z)` returns a `number`. `cosmo.f32.invEFunction(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.invEFunction(params, 1).toPrecision(15));
console.log(cosmo.f32.invEFunction(params, 1).toPrecision(6));
```

```text
0.567844633522017
0.567845
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It computes one divided by `e_function`.

### `redshiftAtComovingDistance`

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Call:** `cosmo.f64.redshiftAtComovingDistance(params, value)` returns a `number`. `cosmo.f32.redshiftAtComovingDistance(params, value)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `number` | Mpc | the target value | finite, at least 0 |

**Result:** The redshift, no unit. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- `CosmoError` with `code` `"no_value"`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- `CosmoError` with `code` `"no_convergence"`: the search does not finish in 200 steps. Choose another target.

**Example:**

```js
console.log(cosmo.f64.redshiftAtComovingDistance(params, 3000).toPrecision(15));
console.log(cosmo.f32.redshiftAtComovingDistance(params, 3000).toPrecision(6));
```

```text
0.879533378819956
0.879533
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### `redshiftAtDistanceModulus`

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Call:** `cosmo.f64.redshiftAtDistanceModulus(params, value)` returns a `number`. `cosmo.f32.redshiftAtDistanceModulus(params, value)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `number` | mag | the target value | finite |

**Result:** The redshift, no unit. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- `CosmoError` with `code` `"no_value"`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- `CosmoError` with `code` `"no_convergence"`: the search does not finish in 200 steps. Choose another target.

**Example:**

```js
console.log(cosmo.f64.redshiftAtDistanceModulus(params, 44).toPrecision(15));
console.log(cosmo.f32.redshiftAtDistanceModulus(params, 44).toPrecision(6));
```

```text
0.963407987608379
0.963408
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### `redshiftAtLuminosityDistance`

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Call:** `cosmo.f64.redshiftAtLuminosityDistance(params, value)` returns a `number`. `cosmo.f32.redshiftAtLuminosityDistance(params, value)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `number` | Mpc | the target value | finite, at least 0 |

**Result:** The redshift, no unit. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- `CosmoError` with `code` `"no_value"`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- `CosmoError` with `code` `"no_convergence"`: the search does not finish in 200 steps. Choose another target.

**Example:**

```js
console.log(cosmo.f64.redshiftAtLuminosityDistance(params, 6000).toPrecision(15));
console.log(cosmo.f32.redshiftAtLuminosityDistance(params, 6000).toPrecision(6));
```

```text
0.924951762506034
0.924952
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### `redshiftAtAge`

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Call:** `cosmo.f64.redshiftAtAge(params, value)` returns a `number`. `cosmo.f32.redshiftAtAge(params, value)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `number` | Gyr | the target value | finite, above 0 |

**Result:** The redshift, no unit. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- `CosmoError` with `code` `"no_value"`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- `CosmoError` with `code` `"no_convergence"`: the search does not finish in 200 steps. Choose another target.

**Example:**

```js
console.log(cosmo.f64.redshiftAtAge(params, 5).toPrecision(15));
console.log(cosmo.f32.redshiftAtAge(params, 5).toPrecision(6));
```

```text
1.21003946969900
1.21004
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

### `redshiftAtLookbackTime`

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Call:** `cosmo.f64.redshiftAtLookbackTime(params, value)` returns a `number`. `cosmo.f32.redshiftAtLookbackTime(params, value)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `number` | Gyr | the target value | finite, at least 0 |

**Result:** The redshift, no unit. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- `CosmoError` with `code` `"no_value"`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- `CosmoError` with `code` `"no_convergence"`: the search does not finish in 200 steps. Choose another target.

**Example:**

```js
console.log(cosmo.f64.redshiftAtLookbackTime(params, 5).toPrecision(15));
console.log(cosmo.f32.redshiftAtLookbackTime(params, 5).toPrecision(6));
```

```text
0.494339421929506
0.494339
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### `comovingKpcPerArcmin`

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Call:** `cosmo.f64.comovingKpcPerArcmin(params, z)` returns a `number`. `cosmo.f32.comovingKpcPerArcmin(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A length in comoving kpc for each arcminute. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.comovingKpcPerArcmin(params, 1).toPrecision(15));
console.log(cosmo.f32.comovingKpcPerArcmin(params, 1).toPrecision(6));
```

```text
960.956815233730
960.957
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### `distanceModulus`

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Call:** `cosmo.f64.distanceModulus(params, z)` returns a `number`. `cosmo.f32.distanceModulus(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The distance modulus in magnitudes. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.distanceModulus(params, 1).toPrecision(15));
console.log(cosmo.f32.distanceModulus(params, 1).toPrecision(6));
```

```text
44.1000387482797
44.1000
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### `properKpcPerArcmin`

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Call:** `cosmo.f64.properKpcPerArcmin(params, z)` returns a `number`. `cosmo.f32.properKpcPerArcmin(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A length in kpc for each arcminute, at the time of emission. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.properKpcPerArcmin(params, 1).toPrecision(15));
console.log(cosmo.f32.properKpcPerArcmin(params, 1).toPrecision(6));
```

```text
480.478407616865
480.478
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### `age`

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Call:** `cosmo.f64.age(params, z)` returns a `number`. `cosmo.f32.age(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The age in Gyr. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.age(params, 1).toPrecision(15));
console.log(cosmo.f32.age(params, 1).toPrecision(6));
```

```text
5.74697651456171
5.74698
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### `hubbleTime`

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Call:** `cosmo.f64.hubbleTime(params)` returns a `number`. `cosmo.f32.hubbleTime(params)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |

**Result:** The Hubble time in Gyr (one Gyr is one billion years). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: the model is not valid. Correct the model fields. For a valid model this function does not fail.

**Example:**

```js
console.log(cosmo.f64.hubbleTime(params).toPrecision(15));
console.log(cosmo.f32.hubbleTime(params).toPrecision(6));
```

```text
13.9684603097256
13.9685
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It divides a fixed constant by the Hubble constant.

### `lookbackTime`

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Call:** `cosmo.f64.lookbackTime(params, z)` returns a `number`. `cosmo.f32.lookbackTime(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The lookback time in Gyr. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.lookbackTime(params, 1).toPrecision(15));
console.log(cosmo.f32.lookbackTime(params, 1).toPrecision(6));
```

```text
7.71472058905346
7.71472
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### `angularDiameterDistanceBetween`

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Call:** `cosmo.f64.angularDiameterDistanceBetween(params, z1, z2)` returns a `number`. `cosmo.f32.angularDiameterDistanceBetween(params, z1, z2)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `number` | no unit | the first redshift | finite, at least 0, not above z2 |
| `z2` | `number` | no unit | the second redshift | finite, at least 0 |

**Result:** The angular diameter distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`, or the model is not valid. Give finite redshifts with `z1` not above `z2`.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.angularDiameterDistanceBetween(params, 0.5, 1).toPrecision(15));
console.log(cosmo.f32.angularDiameterDistanceBetween(params, 0.5, 1).toPrecision(6));
```

```text
707.494242854218
707.494
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### `comovingDistanceBetween`

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Call:** `cosmo.f64.comovingDistanceBetween(params, z1, z2)` returns a `number`. `cosmo.f32.comovingDistanceBetween(params, z1, z2)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `number` | no unit | the first redshift | finite, at least 0, not above z2 |
| `z2` | `number` | no unit | the second redshift | finite, at least 0 |

**Result:** The comoving distance between the two redshifts in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`, or the model is not valid. Give finite redshifts with `z1` not above `z2`.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.comovingDistanceBetween(params, 0.5, 1).toPrecision(15));
console.log(cosmo.f32.comovingDistanceBetween(params, 0.5, 1).toPrecision(6));
```

```text
1414.98848570844
1414.99
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### `hubbleDistance`

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Call:** `cosmo.f64.hubbleDistance(params)` returns a `number`. `cosmo.f32.hubbleDistance(params)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |

**Result:** The Hubble distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: the model is not valid. Correct the model fields. For a valid model this function does not fail.

**Example:**

```js
console.log(cosmo.f64.hubbleDistance(params).toPrecision(15));
console.log(cosmo.f32.hubbleDistance(params).toPrecision(6));
```

```text
4282.74940000000
4282.75
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It divides the speed of light by the Hubble constant.

### `transverseComovingDistance`

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Call:** `cosmo.f64.transverseComovingDistance(params, z)` returns a `number`. `cosmo.f32.transverseComovingDistance(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The transverse comoving distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.transverseComovingDistance(params, 1).toPrecision(15));
console.log(cosmo.f32.transverseComovingDistance(params, 1).toPrecision(6));
```

```text
3303.52618843354
3303.53
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

### `comovingVolume`

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Call:** `cosmo.f64.comovingVolume(params, z)` returns a `number`. `cosmo.f32.comovingVolume(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The comoving volume in Mpc^3. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.comovingVolume(params, 1).toPrecision(15));
console.log(cosmo.f32.comovingVolume(params, 1).toPrecision(6));
```

```text
151015620443.951
1.51016e+11
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### `differentialComovingVolume`

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Call:** `cosmo.f64.differentialComovingVolume(params, z)` returns a `number`. `cosmo.f32.differentialComovingVolume(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.differentialComovingVolume(params, 1).toPrecision(15));
console.log(cosmo.f32.differentialComovingVolume(params, 1).toPrecision(6));
```

```text
26540414220.7823
2.65404e+10
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### `growthFactor`

**In plain words:** Tells you how much the clumps of matter have grown at a redshift, compared with now. Use it to scale the size of structure from one time to another.

**Call:** `cosmo.f64.growthFactor(params, z)` returns a `number`. `cosmo.f32.growthFactor(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A number with no unit. It is 1 at redshift 0 and gets smaller as `z` grows. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"invalid_input"`: the model has radiation, is not a Lambda model, or has no matter. Use a Lambda model with `tCmb0` 0.

**Example:**

```js
console.log(cosmo.f64.growthFactor(gparams, 1).toPrecision(15));
console.log(cosmo.f32.growthFactor(gparams, 1).toPrecision(6));
```

```text
0.611805753300607
0.611806
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It solves the equation for the growth of small density changes in matter.

### `growthRate`

**In plain words:** Tells you how fast the clumps of matter grow at a redshift. Use it to model how galaxies move toward each other.

**Call:** `cosmo.f64.growthRate(params, z)` returns a `number`. `cosmo.f32.growthRate(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** A number with no unit: the logarithmic growth rate. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"invalid_input"`: the model has radiation, is not a Lambda model, or has no matter. Use a Lambda model with `tCmb0` 0.

**Example:**

```js
console.log(cosmo.f64.growthRate(gparams, 1).toPrecision(15));
console.log(cosmo.f32.growthRate(gparams, 1).toPrecision(6));
```

```text
0.869285121185007
0.869285
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes the logarithmic change of the growth factor with the scale of the universe.

### `particleHorizon`

**In plain words:** Tells you how far light could travel from the start of the universe to a redshift. Use it to know which regions could have talked to each other.

**Call:** `cosmo.f64.particleHorizon(params, z)` returns a `number`. `cosmo.f32.particleHorizon(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The comoving distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.particleHorizon(params, 1).toPrecision(15));
console.log(cosmo.f32.particleHorizon(params, 1).toPrecision(6));
```

```text
10590.6603828169
10590.7
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the speed of light over the expansion history, from the start of the universe to `z`.

### `soundHorizon`

**In plain words:** Tells you how far a sound wave could travel in the early hot gas before a redshift. Use it as a ruler for large patterns in the sky.

**Call:** `cosmo.f64.soundHorizon(params, ob0, z)` returns a `number`. `cosmo.f32.soundHorizon(params, ob0, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `ob0` | `number` | no unit | the baryon share of the density today | above 0 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |

**Result:** The comoving distance in Mpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `ob0` or `z` is out of range, or the model is not valid. Give a baryon share `ob0` above 0 and a finite `z` of at least 0.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.soundHorizon(params, 0.05, 1).toPrecision(15));
console.log(cosmo.f32.soundHorizon(params, 0.05, 1).toPrecision(6));
```

```text
1077.04070809122
1077.04
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the speed of sound in the gas of photons and baryons over the expansion history.

### `comovingVolumeBetween`

**In plain words:** Tells you the volume of space between two redshifts, for the whole sky. Use it to count how many objects a survey can hold.

**Call:** `cosmo.f64.comovingVolumeBetween(params, z1, z2)` returns a `number`. `cosmo.f32.comovingVolumeBetween(params, z1, z2)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `number` | no unit | the first redshift | finite, at least 0, not above z2 |
| `z2` | `number` | no unit | the second redshift | finite, at least 0 |

**Result:** The comoving volume in Mpc^3. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`, or the model is not valid. Give finite redshifts with `z1` not above `z2`.
- `CosmoError` with `code` `"no_value"`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```js
console.log(cosmo.f64.comovingVolumeBetween(params, 0.5, 1).toPrecision(15));
console.log(cosmo.f32.comovingVolumeBetween(params, 0.5, 1).toPrecision(6));
```

```text
122801560300.336
1.22802e+11
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes the difference of the two comoving volumes.

### `transferEh98`

**In plain words:** Tells you how much the clumping of matter at a scale is damped compared with the largest scales, with the small wiggles that baryons leave.

**Call:** `cosmo.f64.transferEh98(k, omegaM, omegaB, h, tCmb)` returns a `number`. `cosmo.f32.transferEh98(k, omegaM, omegaB, h, tCmb)` is the single precision call. This function needs no model: it has no `params` argument.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `number` | h/Mpc | the wavenumber | finite, above 0 |
| `omegaM` | `number` | no unit | the matter share of the density | finite, above 0 |
| `omegaB` | `number` | no unit | the baryon share of the density | finite, above 0, below `omegaM` |
| `h` | `number` | no unit | the Hubble constant divided by 100 km/s/Mpc | finite, above 0 |
| `tCmb` | `number` | K | the temperature of the microwave background | finite, above 0 |

**Result:** The transfer function, a share between 0 and 1 (no unit). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `k` or another input is out of range. Give a value in the range shown in the Limits column.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.transferEh98(0.1, 0.3, 0.05, 0.7, 2.725).toPrecision(15));
console.log(cosmo.f32.transferEh98(0.1, 0.3, 0.05, 0.7, 2.725).toPrecision(6));
```

```text
0.128660437738144
0.128660
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the fit of Eisenstein and Hu (1998) for baryons and cold dark matter.

### `transferEh98Nowiggle`

**In plain words:** Tells you the same damping as `transferEh98`, but smoothed so that the baryon wiggles are left out.

**Call:** `cosmo.f64.transferEh98Nowiggle(k, omegaM, omegaB, h, tCmb)` returns a `number`. `cosmo.f32.transferEh98Nowiggle(k, omegaM, omegaB, h, tCmb)` is the single precision call. This function needs no model: it has no `params` argument.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `number` | h/Mpc | the wavenumber | finite, above 0 |
| `omegaM` | `number` | no unit | the matter share of the density | finite, above 0 |
| `omegaB` | `number` | no unit | the baryon share of the density | finite, above 0, below `omegaM` |
| `h` | `number` | no unit | the Hubble constant divided by 100 km/s/Mpc | finite, above 0 |
| `tCmb` | `number` | K | the temperature of the microwave background | finite, above 0 |

**Result:** The smooth transfer function (no unit). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `k` or another input is out of range. Give a value in the range shown in the Limits column.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.transferEh98Nowiggle(0.1, 0.3, 0.05, 0.7, 2.725).toPrecision(15));
console.log(cosmo.f32.transferEh98Nowiggle(0.1, 0.3, 0.05, 0.7, 2.725).toPrecision(6));
```

```text
0.131257063308300
0.131257
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the no-wiggle fit of Eisenstein and Hu (1998).

### `recombinationRedshiftHs96`

**In plain words:** Tells you the redshift at which the hot gas of the early universe turned neutral.

**Call:** `cosmo.f64.recombinationRedshiftHs96(baryonH2, matterH2)` returns a `number`. `cosmo.f32.recombinationRedshiftHs96(baryonH2, matterH2)` is the single precision call. This function needs no model: it has no `params` argument.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `baryonH2` | `number` | no unit | the baryon share times h squared | finite, above 0 |
| `matterH2` | `number` | no unit | the matter share times h squared | finite, above 0 |

**Result:** The redshift of recombination (no unit). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `baryonH2` or `matterH2` is out of range. Give a value in the range shown in the Limits column.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.recombinationRedshiftHs96(0.022, 0.14).toPrecision(15));
console.log(cosmo.f32.recombinationRedshiftHs96(0.022, 0.14).toPrecision(6));
```

```text
1092.18652737082
1092.19
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the fit of Hu and Sugiyama (1996).

### `dragRedshiftEh98`

**In plain words:** Tells you the redshift at which baryons stopped being dragged along by the light.

**Call:** `cosmo.f64.dragRedshiftEh98(baryonH2, matterH2)` returns a `number`. `cosmo.f32.dragRedshiftEh98(baryonH2, matterH2)` is the single precision call. This function needs no model: it has no `params` argument.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `baryonH2` | `number` | no unit | the baryon share times h squared | finite, above 0 |
| `matterH2` | `number` | no unit | the matter share times h squared | finite, above 0 |

**Result:** The redshift of the drag epoch (no unit). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `baryonH2` or `matterH2` is out of range. Give a value in the range shown in the Limits column.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.dragRedshiftEh98(0.022, 0.14).toPrecision(15));
console.log(cosmo.f32.dragRedshiftEh98(0.022, 0.14).toPrecision(6));
```

```text
1019.63181968719
1019.63
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the fit of Eisenstein and Hu (1998).

### `powerSpectrumEh98`

**In plain words:** Tells you how strongly matter clumps at a scale and a redshift.

**Call:** `cosmo.f64.powerSpectrumEh98(params, k, z, nS, amplitude, omegaB, tCmb)` returns a `number`. `cosmo.f32.powerSpectrumEh98(params, k, z, nS, amplitude, omegaB, tCmb)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy, no radiation, as for the growth functions) | h0 above 0; om0 above 0; `tCmb0` and `nEff` 0 |
| `k` | `number` | h/Mpc | the wavenumber | finite, above 0 |
| `z` | `number` | no unit | the redshift | finite, at least 0 |
| `nS` | `number` | no unit | the spectral index | finite |
| `amplitude` | `number` | (Mpc/h)^(3+nS) | the amplitude of the primordial spectrum | finite, above 0 |
| `omegaB` | `number` | no unit | the baryon share of the density | finite, above 0, below `om0` |
| `tCmb` | `number` | K | the temperature of the microwave background | finite, above 0 |

**Result:** The power spectrum in (Mpc/h)^3. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `k` or another input is out of range, or the model is not valid. Give a value in the range shown in the Limits column.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.powerSpectrumEh98(gparams, 0.1, 0, 0.96, 2.5e4, 0.05, 2.725).toPrecision(15));
console.log(cosmo.f32.powerSpectrumEh98(gparams, 0.1, 0, 0.96, 2.5e4, 0.05, 2.725).toPrecision(6));
```

```text
45.3764021342702
45.3764
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies a power law by the square of the transfer function and the square of the growth factor.

### `sigma8FromAmplitude`

**In plain words:** Tells you how much matter varies in spheres of 8 Mpc/h, for a given spectrum amplitude.

**Call:** `cosmo.f64.sigma8FromAmplitude(params, nS, amplitude, omegaB, tCmb)` returns a `number`. `cosmo.f32.sigma8FromAmplitude(params, nS, amplitude, omegaB, tCmb)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy, no radiation, as for the growth functions) | h0 above 0; om0 above 0; `tCmb0` and `nEff` 0 |
| `nS` | `number` | no unit | the spectral index | finite |
| `amplitude` | `number` | (Mpc/h)^(3+nS) | the amplitude of the primordial spectrum | finite, above 0 |
| `omegaB` | `number` | no unit | the baryon share of the density | finite, above 0, below `om0` |
| `tCmb` | `number` | K | the temperature of the microwave background | finite, above 0 |

**Result:** The value of sigma8 (no unit). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `amplitude` or another input is out of range, or the model is not valid. Give a value in the range shown in the Limits column.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.sigma8FromAmplitude(gparams, 0.96, 2.5e4, 0.05, 2.725).toPrecision(15));
console.log(cosmo.f32.sigma8FromAmplitude(gparams, 0.96, 2.5e4, 0.05, 2.725).toPrecision(6));
```

```text
0.0730170605085762
0.0730171
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the power spectrum over wavenumber with a top-hat window.

### `amplitudeFromSigma8`

**In plain words:** Tells you the spectrum amplitude that gives a wanted sigma8.

**Call:** `cosmo.f64.amplitudeFromSigma8(params, nS, sigma8, omegaB, tCmb)` returns a `number`. `cosmo.f32.amplitudeFromSigma8(params, nS, sigma8, omegaB, tCmb)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy, no radiation, as for the growth functions) | h0 above 0; om0 above 0; `tCmb0` and `nEff` 0 |
| `nS` | `number` | no unit | the spectral index | finite |
| `sigma8` | `number` | no unit | the wanted variation in spheres of 8 Mpc/h | finite, above 0 |
| `omegaB` | `number` | no unit | the baryon share of the density | finite, above 0, below `om0` |
| `tCmb` | `number` | K | the temperature of the microwave background | finite, above 0 |

**Result:** The amplitude in (Mpc/h)^(3+nS). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: `sigma8` or another input is out of range, or the model is not valid. Give a value in the range shown in the Limits column.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.amplitudeFromSigma8(gparams, 0.96, 0.8, 0.05, 2.725).toPrecision(15));
console.log(cosmo.f32.amplitudeFromSigma8(gparams, 0.96, 0.8, 0.05, 2.725).toPrecision(6));
```

```text
3001036.60006757
3.00104e+6
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It inverts `sigma8FromAmplitude`; the amplitude scales the square of sigma8.

### `virialOverdensityBn98`

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Call:** `cosmo.f64.virialOverdensityBn98(params, z)` returns a `number`. `cosmo.f32.virialOverdensityBn98(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z` | `number` | none | redshift, finite, at least 0. | see Errors |

**Result:** The overdensity relative to the critical density at z (no unit). About 18 pi^2 for a flat matter-only model. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: z is invalid, or the model is not flat with a cosmological constant. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.virialOverdensityBn98(gparams, 0.5).toPrecision(15));
console.log(cosmo.f32.virialOverdensityBn98(gparams, 0.5).toPrecision(6));
```

```text
137.618354204957
137.618
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** The Bryan and Norman (1998) fit 18 pi^2 + 82 x - 39 x^2, with x = omega_matter(c, z) - 1.

### `haloRadiusKpc`

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Call:** `cosmo.f64.haloRadiusKpc(params, z, massMsun, overdensity)` returns a `number`. `cosmo.f32.haloRadiusKpc(params, z, massMsun, overdensity)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z` | `number` | none | redshift. | see Errors |
| `massMsun` | `number` | none | mass in solar masses, above 0. | see Errors |
| `overdensity` | `number` | none | relative to the critical density at z, above 0. | see Errors |

**Result:** The proper radius in kpc. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid, or the result is not finite. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.haloRadiusKpc(gparams, 0, 1e12, 200).toPrecision(15));
console.log(cosmo.f32.haloRadiusKpc(gparams, 0, 1e12, 200).toPrecision(6));
```

```text
206.278993139937
206.279
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** The mean density inside R is overdensity times the critical density, so R^3 = 2 G M / (overdensity H(z)^2).

### `haloMassMsun`

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Call:** `cosmo.f64.haloMassMsun(params, z, radiusKpc, overdensity)` returns a `number`. `cosmo.f32.haloMassMsun(params, z, radiusKpc, overdensity)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z` | `number` | none | redshift. | see Errors |
| `radiusKpc` | `number` | none | proper radius in kpc, above 0. | see Errors |
| `overdensity` | `number` | none | relative to the critical density at z, above 0. | see Errors |

**Result:** The mass in solar masses. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid, or the result is not finite. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.haloMassMsun(gparams, 0, 200, 200).toPrecision(15));
console.log(cosmo.f32.haloMassMsun(gparams, 0, 200, 200).toPrecision(6));
```

```text
911433481250.602
9.11433e+11
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** The inverse of halo_radius_kpc: M = overdensity H(z)^2 R^3 / (2 G).

### `nfwDensityMsunKpc3`

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Call:** `cosmo.f64.nfwDensityMsunKpc3(massMsun, radiusKpc, concentration, rKpc)` returns a `number`. `cosmo.f32.nfwDensityMsunKpc3(massMsun, radiusKpc, concentration, rKpc)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `massMsun` | `number` | none | mass inside radius_kpc, above 0. | see Errors |
| `radiusKpc` | `number` | none | halo radius, above 0. | see Errors |
| `concentration` | `number` | none | R / r_s, above 0. | see Errors |
| `rKpc` | `number` | none | distance from the centre, above 0. | see Errors |

**Result:** The density in solar masses per kpc^3. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid, or r_kpc is 0. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.nfwDensityMsunKpc3(1e12, 200, 8, 50).toPrecision(15));
console.log(cosmo.f32.nfwDensityMsunKpc3(1e12, 200, 8, 50).toPrecision(6));
```

```text
216261.104509073
216261
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** The Navarro, Frenk and White (1997) profile: M / (4 pi r_s^3 m(C)) / (y (1+y)^2), with m(x) = ln(1+x) - x/(1+x) and y = r / r_s.

### `nfwEnclosedMassMsun`

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Call:** `cosmo.f64.nfwEnclosedMassMsun(massMsun, radiusKpc, concentration, rKpc)` returns a `number`. `cosmo.f32.nfwEnclosedMassMsun(massMsun, radiusKpc, concentration, rKpc)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `massMsun` | `number` | none |  | see Errors |
| `radiusKpc` | `number` | none |  | see Errors |
| `concentration` | `number` | none |  | see Errors |
| `rKpc` | `number` | none | distance, at least 0. | see Errors |

**Result:** The enclosed mass in solar masses; 0 at r_kpc = 0. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.nfwEnclosedMassMsun(1e12, 200, 8, 50).toPrecision(15));
console.log(cosmo.f32.nfwEnclosedMassMsun(1e12, 200, 8, 50).toPrecision(6));
```

```text
330148925704.270
3.30149e+11
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** M m(y) / m(C), with m(x) = ln(1+x) - x/(1+x); a series is used for small x.

### `nfwCircularVelocityKmS`

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Call:** `cosmo.f64.nfwCircularVelocityKmS(massMsun, radiusKpc, concentration, rKpc)` returns a `number`. `cosmo.f32.nfwCircularVelocityKmS(massMsun, radiusKpc, concentration, rKpc)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `massMsun` | `number` | none |  | see Errors |
| `radiusKpc` | `number` | none |  | see Errors |
| `concentration` | `number` | none |  | see Errors |
| `rKpc` | `number` | none | distance, at least 0. | see Errors |

**Result:** The circular speed in km/s; 0 at r_kpc = 0. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.nfwCircularVelocityKmS(1e12, 200, 8, 50).toPrecision(15));
console.log(cosmo.f32.nfwCircularVelocityKmS(1e12, 200, 8, 50).toPrecision(6));
```

```text
168.519625933920
168.520
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** sqrt(G M(<r) / r) with the enclosed mass of nfw_enclosed_mass_msun.

### `nfwPotentialKm2S2`

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Call:** `cosmo.f64.nfwPotentialKm2S2(massMsun, radiusKpc, concentration, rKpc)` returns a `number`. `cosmo.f32.nfwPotentialKm2S2(massMsun, radiusKpc, concentration, rKpc)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `massMsun` | `number` | none |  | see Errors |
| `radiusKpc` | `number` | none |  | see Errors |
| `concentration` | `number` | none |  | see Errors |
| `rKpc` | `number` | none | distance, at least 0. | see Errors |

**Result:** The potential in km^2/s^2, negative; at r_kpc = 0 the limit -G M / (r_s m(C)). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.nfwPotentialKm2S2(1e12, 200, 8, 50).toPrecision(15));
console.log(cosmo.f32.nfwPotentialKm2S2(1e12, 200, 8, 50).toPrecision(6));
```

```text
-72229.7894512715
-72229.8
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** -(G M / (r_s m(C))) ln(1+y) / y, with y = r / r_s.

### `nfwConvertConcentration`

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Call:** `cosmo.f64.nfwConvertConcentration(concentration, fromOverdensity, toOverdensity)` returns a `number`. `cosmo.f32.nfwConvertConcentration(concentration, fromOverdensity, toOverdensity)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `concentration` | `number` | none | above 0. overdensity_from, overdensity_to: both relative to the same density, above 0. | see Errors |
| `fromOverdensity` | `number` | none |  | see Errors |
| `toOverdensity` | `number` | none |  | see Errors |

**Result:** The new concentration C2 (no unit). The new radius is R C2 / C, and the new mass is nfw_enclosed_mass_msun at that radius. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid, or no solution is found within the step limit. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.nfwConvertConcentration(8, 200, 500).toPrecision(15));
console.log(cosmo.f32.nfwConvertConcentration(8, 200, 500).toPrecision(6));
```

```text
5.41542086768589
5.41542
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** Solves (m(C2)/C2^3) / overdensity_to = (m(C)/C^3) / overdensity_from by bracketing and bisection; m(x)/x^3 falls for all x, so there is one solution.

### `haloConcentration`

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Call:** `cosmo.f64.haloConcentration(key, massMsunPerH, z)` returns a `number`. `cosmo.f32.haloConcentration(key, massMsunPerH, z)` is the single precision call. The key is the text of a named relation or set.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `string` | none |  | see Errors |
| `massMsunPerH` | `number` | none | mass in solar masses per h, above 0. | see Errors |
| `z` | `number` | none | at least 0. | see Errors |

**Result:** The median NFW concentration (no unit). Outside the redshift range of the set it gives the value of the equation. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid, or the result is not finite. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.haloConcentration('duffy2008_200c_full_z0_2', 1e12, 0).toPrecision(15));
console.log(cosmo.f32.haloConcentration('duffy2008_200c_full_z0_2', 1e12, 0).toPrecision(6));
```

```text
6.05233039319848
6.05233
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** The power law c = A (M/M_pivot)^B (1+z)^D or the log-linear form log10 c = a(z) + b(z) log10(M/M_pivot) of the set.

### `haloMultiplicity`

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Call:** `cosmo.f64.haloMultiplicity(key, sigma, z)` returns a `number`. `cosmo.f32.haloMultiplicity(key, sigma, z)` is the single precision call. The key is the text of a named relation or set.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `string` | none |  | see Errors |
| `sigma` | `number` | none | linear rms density fluctuation, above 0. | see Errors |
| `z` | `number` | none | at least 0. | see Errors |

**Result:** The multiplicity f(sigma) (no unit). It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is invalid, or the result is not finite. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.haloMultiplicity('tinker2008_table2_delta200', 1, 0).toPrecision(15));
console.log(cosmo.f32.haloMultiplicity('tinker2008_table2_delta200', 1, 0).toPrecision(6));
```

```text
0.283208268704934
0.283208
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** f(sigma) = A(z) ((sigma/b(z))^(-a(z)) + 1) exp(-c(z)/sigma^2), each coefficient scaled by its power of (1+z).

### `properKpcPerArcsec`

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Call:** `cosmo.f64.properKpcPerArcsec(params, z)` returns a `number`. `cosmo.f32.properKpcPerArcsec(params, z)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z` | `number` | none |  | see Errors |

**Result:** The value in the unit named above. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is outside its stated range, or the result has no finite value. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.properKpcPerArcsec(gparams, 1).toPrecision(15));
console.log(cosmo.f32.properKpcPerArcsec(gparams, 1).toPrecision(6));
```

```text
8.00870702569013
8.00871
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** Proper kpc per arcminute divided by 60.

### `lookbackTimeBetween`

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Call:** `cosmo.f64.lookbackTimeBetween(params, z1, z2)` returns a `number`. `cosmo.f32.lookbackTimeBetween(params, z1, z2)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z1` | `number` | none |  | see Errors |
| `z2` | `number` | none |  | see Errors |

**Result:** The value in the unit named above. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is outside its stated range, or the result has no finite value. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.lookbackTimeBetween(gparams, 0.5, 1).toPrecision(15));
console.log(cosmo.f32.lookbackTimeBetween(gparams, 0.5, 1).toPrecision(6));
```

```text
2.67469907430350
2.67470
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** One integral of dz / ((1+z) H(z)) from z1 to z2.

### `surveyComovingVolume`

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Call:** `cosmo.f64.surveyComovingVolume(params, z1, z2, areaDeg2)` returns a `number`. `cosmo.f32.surveyComovingVolume(params, z1, z2, areaDeg2)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z1` | `number` | none |  | see Errors |
| `z2` | `number` | none |  | see Errors |
| `areaDeg2` | `number` | none |  | see Errors |

**Result:** The value in the unit named above. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is outside its stated range, or the result has no finite value. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.surveyComovingVolume(gparams, 0.5, 1, 100).toPrecision(15));
console.log(cosmo.f32.surveyComovingVolume(gparams, 0.5, 1, 100).toPrecision(6));
```

```text
297770465.346141
2.97770e+8
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** Shell volume times area over the whole sky area.

### `luminosityErgS`

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Call:** `cosmo.f64.luminosityErgS(params, z, fluxErgSCm2)` returns a `number`. `cosmo.f32.luminosityErgS(params, z, fluxErgSCm2)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z` | `number` | none |  | see Errors |
| `fluxErgSCm2` | `number` | none |  | see Errors |

**Result:** The value in the unit named above. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is outside its stated range, or the result has no finite value. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.luminosityErgS(gparams, 1, 1e-13).toPrecision(15));
console.log(cosmo.f32.luminosityErgS(gparams, 1, 1e-13).toPrecision(6));
```

```text
5.22403426287695e+44
5.22403e+44
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** 4 pi D_L^2 F with D_L from `luminosity_distance` in cm.

### `fluxErgSCm2`

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Call:** `cosmo.f64.fluxErgSCm2(params, z, luminosityErgS)` returns a `number`. `cosmo.f32.fluxErgSCm2(params, z, luminosityErgS)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z` | `number` | none |  | see Errors |
| `luminosityErgS` | `number` | none |  | see Errors |

**Result:** The value in the unit named above. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is outside its stated range, or the result has no finite value. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.fluxErgSCm2(gparams, 1, 1e44).toPrecision(15));
console.log(cosmo.f32.fluxErgSCm2(gparams, 1, 1e44).toPrecision(6));
```

```text
1.91422940524376e-14
1.91423e-14
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** L over 4 pi D_L^2 with D_L in cm.

### `bandLuminosityErgS`

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Call:** `cosmo.f64.bandLuminosityErgS(params, z, fluxErgSCm2, photonIndex)` returns a `number`. `cosmo.f32.bandLuminosityErgS(params, z, fluxErgSCm2, photonIndex)` is the single precision call.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `Params` | none | the model of the universe (Lambda dark energy; radiation not used) | h0 above 0; om0 above 0 |
| `z` | `number` | none |  | see Errors |
| `fluxErgSCm2` | `number` | none |  | see Errors |
| `photonIndex` | `number` | none |  | see Errors |

**Result:** The value in the unit named above. It is a JavaScript `number`. The `f32` call rounds the result to single precision.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: an input is outside its stated range, or the result has no finite value. Give a value in the range shown in the Inputs table.
- `CosmoError` with `code` `"no_value"`: the result does not fit in the number type. Choose other inputs.

**Example:**

```js
console.log(cosmo.f64.bandLuminosityErgS(gparams, 1, 1e-13, 1.7).toPrecision(15));
console.log(cosmo.f32.bandLuminosityErgS(gparams, 1, 1e-13, 1.7).toPrecision(6));
```

```text
4.24323434866889e+44
4.24323e+44
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** 4 pi D_L^2 F (1+z)^(Gamma - 2).

### `cosmologySet`

**In plain words:** Gives you a published set of cosmological numbers by its key.

**Call:** `cosmo.f64.cosmologySet(key)` returns an object. `cosmo.f32.cosmologySet(key)` gives the same values.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `string` | none | the key of a named set | one of the four keys of the library |

**Result:** An object with `h0` (km/s/Mpc), `om0`, `ode0`, `obH2`, `ocH2`, `nS`, `sigma8`, `tCmb0` (K), `nEff`, `sumMNuEv` (eV) and `ob0`. A value that the paper does not give is `NaN`.

**Errors:**

- `CosmoError` with `code` `"invalid_input"`: the key names no set. Use one of the four keys.

**Example:**

```js
const s = cosmo.f64.cosmologySet('planck2018_ttteee_lowe_lensing');
console.log(s.h0.toPrecision(15));
console.log(s.om0.toPrecision(15));
```

```text
67.3600000000000
0.315300000000000
```

The first line is `h0`. The second line is `om0`.

**Method:** A direct form of the definition, as described above.

## Measured inputs and uncertainty

Each function above also takes inputs with an uncertainty. The name is the same. A plain call with
plain numbers does not change: it returns a number, with the same bits, errors and speed as before.
The library looks for `{ value, stdDev }` records only when an argument is not a number.

Use a record `{ value, stdDev }` for each input that you measured, in the same unit as the value.
Mix numbers and records in the order of the arguments. A plain number is exact. A temperature
deviation is a difference in K. The call returns `{ value, stdDev, gradient, warnings }`. The `value`
has the same bits as the plain result. The `gradient` holds the partial derivatives, in the order of
the coordinates: `h0`, `om0`, `ode0`, `tCmb0`, `nEff`, `w0` (or `w`), `wa`, then the arguments after
the model. The inputs are independent unless you say they are not.

```js
import { load } from '@ricemath/cosmo';
const cosmo = await load();
const flat = { h0: 70, om0: 0.3 };
console.log(cosmo.f64.luminosityDistance(flat, 1).toFixed(2));
// output: 6607.66
const measured = { h0: { value: 70, stdDev: 2 }, om0: { value: 0.3, stdDev: 0.01 } };
const r = cosmo.f64.luminosityDistance(measured, { value: 1, stdDev: 0.01 });
console.log(r.value.toFixed(2), r.stdDev.toFixed(2));
// output: 6607.66 209.41
console.log(r.gradient.map((g) => g.toFixed(1)).join(' '));
// output: -94.4 -3920.6 0.0 0.0 0.0 0.0 0.0 8168.7
```

To link inputs, pass a last argument `{ correlation }`: a square array of correlations, with one row
for each coordinate in the order above. The call then uses the full covariance formula. You can check
it with the gradient: the variance is the sum over `i` and `j` of `gradient[i] * stdDev[i] *
correlation[i][j] * gradient[j] * stdDev[j]`.

```js
import { load } from '@ricemath/cosmo';
const cosmo = await load();
const measured = { h0: { value: 70, stdDev: 2 }, om0: { value: 0.3, stdDev: 0.01 } };
const z = { value: 1, stdDev: 0.01 };
const correlation = Array.from({ length: 8 }, (_, i) => Array.from({ length: 8 }, (_, j) => (i === j ? 1 : 0)));
correlation[0][1] = correlation[1][0] = -0.8;
const linked = cosmo.f64.luminosityDistance(measured, z, { correlation });
console.log(linked.stdDev.toFixed(2));
// output: 178.91
const s = [2, 0.01, 0, 0, 0, 0, 0, 0.01];
let variance = 0;
for (let i = 0; i < 8; i += 1) {
  for (let j = 0; j < 8; j += 1) variance += linked.gradient[i] * s[i] * correlation[i][j] * linked.gradient[j] * s[j];
}
console.log(Math.sqrt(variance).toFixed(2));
// output: 178.91
```

An invalid `stdDev` (negative, infinite or NaN) throws a `CosmoError` with the input `std_dev`. An object
that came from an earlier uncertain result is refused, because it has lost its correlations. When the
interval of two standard deviations leaves the range of an input, `warnings` holds `near_limit` with the
input name, and `console.warn` prints it. At a seam, a step of at most one hundredth of the deviation is
added to the deviation. A larger step has no single linear deviation, and the call throws `unavailable`.

## Errors

A call that the module rejects throws `CosmoError`. `CosmoError` extends `Error`. It has these fields: `name` (`"CosmoError"`), `status` (number), `code` (text), `input` (the name of the invalid input, or an empty string) and `reason` (text). The message starts with `code (status N)`.

| `status` | `STATUS` name | `code` text | Meaning |
| --- | --- | --- | --- |
| 0 | `OK` | `"ok"` | no error |
| 1 | `INVALID_INPUT` | `"invalid_input"` | an input is not valid |
| 2 | `NO_VALUE` | `"no_value"` | the quantity has no value there |
| 3 | `NO_CONVERGENCE` | `"no_convergence"` | an iteration did not converge |
| 4 | `NULL_POINTER` | `"null_pointer"` | a pointer is null |
| 5 | `PANIC` | `"panic"` | the module stopped on a fault |
| 6 | `UNKNOWN_ERROR` | `"unknown_error"` | an error this version does not know |
| 100 | `BAD_CALL` | `"bad_call"` | an unknown function name or an unknown `darkEnergy` value |

`STATUS` holds the numbers. A `BAD_CALL` is thrown before the module runs. A WebAssembly trap stays a trap and is not a `CosmoError`.

## Number types

Every number is a JavaScript `number`. The `f64` object computes in `f64`. The `f32` object rounds each input to `f32`, computes in `f32` and returns `f32` values as JavaScript numbers.

Most functions also have three more forms. Add an ending to the name of the function:

- `F32` (for example `luminosityDistanceF32`): takes numbers, rounds each one to single precision and returns a single precision number. A number above the range of `f32` is an error.
- `Ratio` (for example `luminosityDistanceRatio`): each real argument is a `bigint` or `{ num, den }` with `bigint` parts, also mixed. The result is a `number`. A part outside the range of a 64-bit integer, a denominator of 0, or a whole number that a `number` cannot hold exactly (such as 2^53 + 1) is a `CosmoError` with `code` `"invalid_input"`.
- `Integer` (for example `luminosityDistanceInteger`): each real argument is a `bigint`, with the same limits.

```js
const params = { h0: 70, om0: 0.3 };
console.log(cosmo.f64.luminosityDistanceF32(params, 1));
console.log(cosmo.f64.luminosityDistanceRatio(params, { num: 1n, den: 2n }));
console.log(cosmo.f64.comovingDistanceBetweenRatio(params, 1n, { num: 3n, den: 2n }));
console.log(cosmo.f64.luminosityDistanceInteger(params, 2n));
```

```text
6607.65771484375
2832.9380939001085
1060.0269603461354
15539.586223228118
```

The model stays a plain record in each form. Functions that have no such forms: the settings calls (`Settings.call` takes one number), and the Rust helpers `fraction` and `cosmology`, which have no member in this package. The list is in `docs/wasm-number-form-exceptions.md`.

Units: km/s/Mpc for `h0` and the Hubble parameter, Mpc for distances, Gyr for times, kg/m^3 for densities, K for `tCmb0`, Mpc^3 for volumes. Other parameters have no unit. One module instance is for one thread.

## Accuracy

Every function was compared with reference values from mpmath, a Python library that does maths with 60 digits. The check uses 8,687 rows for `f64` and 8,677 rows for `f32`, for all 31 functions of the Rust crate.

- The largest error for `f64` is 51.04 times the machine epsilon, times the scale of the test value. The machine epsilon is the smallest step between two numbers of the type.
- The largest error for `f32` is 23.27 times the machine epsilon, times the scale of the test value.
- These numbers come from test rows. They are not a promise for the full range of inputs.
- The full list of each function is in the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json).

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

## Release notes

- **0.1.1** (npm, 2026-12-10): the first release of `@ricemath/cosmo`. It runs a WebAssembly module and gives the same bits as the native build.
- **Unreleased:** no change that a JavaScript user can see.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

- The package is made from the crate `wasm/`. The script `wasm/build-npm.sh` builds it for the target `wasm32-unknown-unknown` and copies `cosmo.wasm` and the licence files into `wasm/js/`.
- `cosmo.js` loads the module, writes the inputs into its memory, calls the module function and reads the result. It adds no maths.
- The gate checks the types with `wasm/tests/check-types.mjs`, replays the test values with `wasm/tests/replay.mjs`, and runs every example of this page with `wasm/tests/readme.mjs`.
- More about the binding is in [the WebAssembly document](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
