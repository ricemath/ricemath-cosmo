# Swift cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`RiceMathCosmo` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 or newer and a Rust toolchain. The Swift package has no other dependency. It calls the C library of this project. Add the package with `.package(url: "https://github.com/ricemath/ricemath-cosmo", from: "0.1.2")`. If the registry does not have this version, build it from the source folder:

1. Build the C library in a copy of this repository: `cargo build --release -p ricemath-cosmo-capi`. This makes `target/release/libricemath_cosmo_capi.so`.
2. Add the `swift/` folder of the copy as a path dependency in the `Package.swift` of your program:

```swift
// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "MyProgram",
    dependencies: [.package(path: "../ricemath-cosmo/swift")],
    targets: [
        .executableTarget(
            name: "MyProgram",
            dependencies: [.product(name: "RiceMathCosmo", package: "swift")]
        ),
    ]
)
```

3. Build and run with the folder of the C library on the link path and on the run path:

```sh
swift run -Xlinker -L../ricemath-cosmo/target/release -Xlinker -rpath -Xlinker "$PWD/../ricemath-cosmo/target/release"
```

## Complete example

This is the file `Sources/RiceMathCosmoExample/main.swift` of the package:

```swift
import RiceMathCosmo

func show(_ label: String, _ value: Double, _ unit: String) {
    let rounded = (value * 100).rounded() / 100
    print("\(label) = \(rounded) \(unit)")
}

let model = Params.flat(h0: 70.0, om0: 0.3)

do {
    show("H(0)", try Cosmo.hubbleParameter(model, 0.0), "km/s/Mpc")
    show("Comoving distance at z = 1", try Cosmo.comovingDistance(model, 1.0), "Mpc")
    show("Age at z = 0", try Cosmo.age(model, 0.0), "Gyr")
} catch {
    print("Unexpected error: \(error)")
}

do {
    _ = try Cosmo.comovingDistance(model, -1.0)
} catch let error as CosmoError {
    print("Error: \(error.kind.map { "\($0)" } ?? "unknown") field=\(error.field)")
} catch {
    print("Unexpected error: \(error)")
}

do {
    let measured = ParamsU(h0: Measured(70.0, stdDev: 1.0), om0: Measured(0.3, stdDev: 0.01))
    let result = try Cosmo.comovingDistance(measured, Measured(0.5, stdDev: 0.02))
    print("Comoving distance at z = 0.5: \((result.value * 10).rounded() / 10) Mpc,")
    print("standard deviation \((result.stdDev * 10).rounded() / 10) Mpc, no note: \(result.note.isNone)")
} catch {
    print("Unexpected error: \(error)")
}
```

Output:

```text
H(0) = 70.0 km/s/Mpc
Comoving distance at z = 1 = 3303.83 Mpc
Age at z = 0 = 13.47 Gyr
Error: invalidInput field=z
Comoving distance at z = 0.5: 1888.6 Mpc,
standard deviation 71.1 Mpc, no note: true
```

## Models and errors

`Params` stores `Double` numbers and `ParamsF32` stores `Float` numbers. Their fields are `h0`, `om0`, `ode0`, `tCmb0`, `nEff`, `w0`, `wa`, `kind` and `darkEnergy`. `h0` is in km/s/Mpc and `tCmb0` is in K. The other real fields have no unit. Use `kind` 0 for a flat model (the library finds `ode0`) and 1 for a curved model. Use `darkEnergy` 0 for Lambda, 1 for a constant `w0`, and 2 for `w0` and `wa`. `Params.flat(h0:om0:)` makes a flat Lambda model with no radiation.

Each function takes a `Params` and `Double` numbers. The `Float` form takes a `ParamsF32` and `Float` numbers and gives a `Float`. Each function that can fail throws a `CosmoError`.

How to read an error:

- `kind` tells the class of the error: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`. It is `nil` when this version of the library does not know the kind.
- `field` names the input that caused the error. `reason` is a short text.
- `position` is the zero-based position of the C argument, or `nil`.
- `code` is the C status code. `expected`, `found`, `index`, `expectedValue` and `foundValue` hold more detail when the library gives it, and are `nil` when it does not.

The growth functions need Lambda dark energy, no radiation and positive matter. The sound horizon needs a positive baryon fraction that is not above the matter fraction, and a model with photons.

Calls can run on several threads at the same time. A `Settings` value holds a lock, so threads can share it.

## Results with a standard deviation

A function that has a model also takes a `ParamsU`, and a `Measured` number for each real input. A `Measured` number holds a `value` and a `stdDev`. A standard deviation of 0 means that the input is exact. The call gives an `Uncertain` result with `value`, `stdDev` and `note`. The `value` is the same as the plain result.

The call can succeed and still give a note. Read `note` after each call: the status alone does not say that the result is free of notes.

- `note.isNone` is true when there is nothing to report.
- `note.isNearLimit` is true when the result is valid but an input is near a limit of the method.
- `note.isUnavailable` is true when the value or its standard deviation is not available. Both are then NaN.
- `note.input` is the zero-based position of the input that the note is about, or `nil`. `note.text` is a short text.

A function with the ending `Propagate` takes arrays: `values`, `stdDevs` and an optional `correlation` matrix in row-major order. With a model, `values` starts with the seven real fields of the model: `h0`, `om0`, `ode0`, `tCmb0`, `nEff`, `w0`, `wa`. The result has `value`, `stdDev`, `note` and `gradient`, the partial derivatives in the order of `values`. A wrong array length throws `invalidInput`.

## Functions

Each line of the table is one function. The `Float` form and the forms with a standard deviation share the line of the function. Inputs with a model also take the model of the same number type.

<!-- swift-function-table: begin (written by tools/gen_swift.py) -->
| Swift call | Inputs and units | Result and unit | Other forms |
| --- | --- | --- | --- |
| `Cosmo.model(params)` | `params`: model | `ModelValues`, no unit except h0 in km/s/Mpc | `Float` |
| `Cosmo.eFunction(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.invEFunction(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.hubbleParameter(params, z)` | `params`: model; `z`: redshift, no unit | km/s/Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.comovingDistance(params, z)` | `params`: model; `z`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.luminosityDistance(params, z)` | `params`: model; `z`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.angularDiameterDistance(params, z)` | `params`: model; `z`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.omegaMatter(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.omegaDarkEnergy(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.omegaPhoton(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.omegaNeutrino(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.omegaCurvature(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.darkEnergyDensityScale(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.darkEnergyW(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.criticalDensity(params, z)` | `params`: model; `z`: redshift, no unit | kg/m^3 | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.lookbackTime(params, z)` | `params`: model; `z`: redshift, no unit | Gyr | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.age(params, z)` | `params`: model; `z`: redshift, no unit | Gyr | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.transverseComovingDistance(params, z)` | `params`: model; `z`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.comovingVolume(params, z)` | `params`: model; `z`: redshift, no unit | Mpc^3 | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.differentialComovingVolume(params, z)` | `params`: model; `z`: redshift, no unit | Mpc^3 per unit redshift per steradian | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.distanceModulus(params, z)` | `params`: model; `z`: redshift, no unit | mag | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.properKpcPerArcmin(params, z)` | `params`: model; `z`: redshift, no unit | kpc per arcminute | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.comovingKpcPerArcmin(params, z)` | `params`: model; `z`: redshift, no unit | kpc per arcminute | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.hubbleTime(params)` | `params`: model | Gyr | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.hubbleDistance(params)` | `params`: model | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.comovingDistanceBetween(params, z1, z2)` | `params`: model; `z1`: redshift, no unit; `z2`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.angularDiameterDistanceBetween(params, z1, z2)` | `params`: model; `z1`: redshift, no unit; `z2`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.redshiftAtComovingDistance(params, value)` | `params`: model; `value`: Mpc | redshift, no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.redshiftAtLuminosityDistance(params, value)` | `params`: model; `value`: Mpc | redshift, no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.redshiftAtDistanceModulus(params, value)` | `params`: model; `value`: mag | redshift, no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.redshiftAtLookbackTime(params, value)` | `params`: model; `value`: Gyr | redshift, no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.redshiftAtAge(params, value)` | `params`: model; `value`: Gyr | redshift, no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.errorKind(code)` | `code`: status code | kind number | none |
| `Cosmo.errorKindName(code)` | `code`: status code | text | none |
| `Cosmo.statusName(status)` | `status`: status number | text | none |
| `Cosmo.version()` | none | text | none |
| `Cosmo.growthFactor(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.growthRate(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.particleHorizon(params, z)` | `params`: model; `z`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.soundHorizon(params, ob0, z)` | `params`: model; `ob0`: no unit; `z`: redshift, no unit | Mpc | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.comovingVolumeBetween(params, z1, z2)` | `params`: model; `z1`: redshift, no unit; `z2`: redshift, no unit | Mpc^3 | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.powerSpectrumEh98(params, k, z, nS, amplitude, omegaB, tCmb)` | `params`: model; `k`: h/Mpc; `z`: redshift, no unit; `nS`: no unit; `amplitude`: (Mpc/h)^(3+n_s); `omegaB`: no unit; `tCmb`: K | (Mpc/h)^3 | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.sigma8FromAmplitude(params, nS, amplitude, omegaB, tCmb)` | `params`: model; `nS`: no unit; `amplitude`: (Mpc/h)^(3+n_s); `omegaB`: no unit; `tCmb`: K | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.amplitudeFromSigma8(params, nS, sigma8, omegaB, tCmb)` | `params`: model; `nS`: no unit; `sigma8`: no unit; `omegaB`: no unit; `tCmb`: K | (Mpc/h)^(3+n_s) | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.transferEh98(k, omegaM, omegaB, h, tCmb)` | `k`: h/Mpc; `omegaM`: no unit; `omegaB`: no unit; `h`: no unit; `tCmb`: K | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.transferEh98Nowiggle(k, omegaM, omegaB, h, tCmb)` | `k`: h/Mpc; `omegaM`: no unit; `omegaB`: no unit; `h`: no unit; `tCmb`: K | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.recombinationRedshiftHs96(baryonH2, matterH2)` | `baryonH2`: no unit; `matterH2`: no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.dragRedshiftEh98(baryonH2, matterH2)` | `baryonH2`: no unit; `matterH2`: no unit | no unit | `Float`, `Measured`, `MeasuredF32`, arrays (`Propagate`), `Float` arrays |
| `Cosmo.properKpcPerArcsec(params, z)` | `params`: model; `z`: redshift, no unit | kpc per arcsecond | `Float` |
| `Cosmo.lookbackTimeBetween(params, z1, z2)` | `params`: model; `z1`: redshift, no unit; `z2`: redshift, no unit | Gyr | `Float` |
| `Cosmo.surveyComovingVolume(params, z1, z2, areaDeg2)` | `params`: model; `z1`: redshift, no unit; `z2`: redshift, no unit; `areaDeg2`: square degrees | Mpc^3 | `Float` |
| `Cosmo.virialOverdensityBn98(params, z)` | `params`: model; `z`: redshift, no unit | no unit | `Float` |
| `Cosmo.haloRadiusKpc(params, z, massMsun, overdensity)` | `params`: model; `z`: redshift, no unit; `massMsun`: Msun; `overdensity`: no unit, relative to critical | kpc | `Float` |
| `Cosmo.haloMassMsun(params, z, radiusKpc, overdensity)` | `params`: model; `z`: redshift, no unit; `radiusKpc`: kpc; `overdensity`: no unit, relative to critical | Msun | `Float` |
| `Cosmo.luminosityErgS(params, z, fluxErgSCm2)` | `params`: model; `z`: redshift, no unit; `fluxErgSCm2`: erg/s/cm^2 | erg/s | none |
| `Cosmo.fluxErgSCm2(params, z, luminosityErgS)` | `params`: model; `z`: redshift, no unit; `luminosityErgS`: erg/s | erg/s/cm^2 | none |
| `Cosmo.bandLuminosityErgS(params, z, fluxErgSCm2, photonIndex)` | `params`: model; `z`: redshift, no unit; `fluxErgSCm2`: erg/s/cm^2; `photonIndex`: no unit | erg/s | none |
| `Cosmo.nfwDensityMsunKpc3(massMsun, radiusKpc, concentration, rKpc)` | `massMsun`: Msun; `radiusKpc`: kpc; `concentration`: no unit; `rKpc`: kpc | Msun/kpc^3 | `Float` |
| `Cosmo.nfwEnclosedMassMsun(massMsun, radiusKpc, concentration, rKpc)` | `massMsun`: Msun; `radiusKpc`: kpc; `concentration`: no unit; `rKpc`: kpc | Msun | `Float` |
| `Cosmo.nfwCircularVelocityKmS(massMsun, radiusKpc, concentration, rKpc)` | `massMsun`: Msun; `radiusKpc`: kpc; `concentration`: no unit; `rKpc`: kpc | km/s | `Float` |
| `Cosmo.nfwPotentialKm2S2(massMsun, radiusKpc, concentration, rKpc)` | `massMsun`: Msun; `radiusKpc`: kpc; `concentration`: no unit; `rKpc`: kpc | km^2/s^2 | `Float` |
| `Cosmo.nfwConvertConcentration(concentration, overdensityFrom, overdensityTo)` | `concentration`: no unit; `overdensityFrom`: no unit, relative to critical; `overdensityTo`: no unit, relative to critical | no unit | `Float` |
| `Cosmo.haloConcentration(key, massMsunPerH, z)` | `key`: name; `massMsunPerH`: Msun/h; `z`: redshift, no unit | no unit | `Float` |
| `Cosmo.haloMultiplicity(key, sigma, z)` | `key`: name; `sigma`: no unit; `z`: redshift, no unit | no unit | `Float` |
| `Cosmo.setCount()` | none | count | none |
| `Cosmo.setKey(index)` | `index`: position, no unit | text | none |
| `Cosmo.setValuesOf(key)` | `key`: set name | `SetValues`, see below | none |
| `Cosmo.setParams(key, useRadiation)` | `key`: name; `useRadiation`: 0 or 1 | `Params` | none |
| `Settings()` | none | new `Settings` | none |
| `Settings()` | none | new `Settings` | none |
| `Settings()` | none | new `Settings` | none |
| `settings.get(key)` | `key`: name | see the function text | none |
| `settings.set(key, value)` | `key`: name; `value`: number | see the function text | none |
| `settings.setWithSd(key, value, stdDev)` | `key`: name; `value`: number; `stdDev`: see the function text | see the function text | none |
| `settings.setNamed(key, name)` | `key`: name; `name`: name | see the function text | none |
| `settings.applyYaml(text)` | `text`: text | see the function text | none |
| `settings.applyEnvText(text)` | `text`: text | see the function text | none |
| `settings.applyEnvVar(name, value)` | `name`: name; `value`: number | see the function text | none |
| `settings.yaml()` | none | YAML text | none |
| `settings.fingerprint()` | none | see the function text | none |
| `settings.validate()` | none | see the function text | none |
| `Settings.keyCount` | none | count | none |
| `Settings.keyInfo(index)` | `index`: position, no unit | `KeyInfo` | none |
| `settings.cosmology()` | none | `Params` | none |
| `settings.comovingDistance(z)` | `z`: redshift, no unit | Mpc | none |
| `settings.luminosityDistance(z)` | `z`: redshift, no unit | Mpc | none |
| `settings.angularDiameterDistance(z)` | `z`: redshift, no unit | Mpc | none |
| `settings.distanceModulus(z)` | `z`: redshift, no unit | mag | none |
| `settings.lookbackTime(z)` | `z`: redshift, no unit | Gyr | none |
| `settings.age(z)` | `z`: redshift, no unit | Gyr | none |
| `settings.properKpcPerArcsec(z)` | `z`: redshift, no unit | kpc per arcsecond | none |
| `settings.luminosityErgS(x, y)` | `x`: as the plain function; `y`: as the plain function | erg/s | none |
| `settings.haloRadiusKpc(x, y)` | `x`: as the plain function; `y`: as the plain function | kpc | none |
| `settings.haloMassMsun(x, y)` | `x`: as the plain function; `y`: as the plain function | Msun | none |
| `settings.haloConcentration(x, y)` | `x`: as the plain function; `y`: as the plain function | no unit | none |
| `settings.haloMultiplicity(x, y)` | `x`: as the plain function; `y`: as the plain function | no unit | none |
| `Cosmo.noteText(note)` | `note`: note code | text | none |
<!-- swift-function-table: end -->

The settings are named numbers. `Settings()` makes a block with the default values. `settings.set`, `settings.get` and the other calls of the table read and change it. `Settings.keyInfo(index)` describes each key.

<!-- swift-function-sections: begin (written by tools/gen_swift.py) -->
### eFunction

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

Swift call: `Cosmo.eFunction(params, z)`.

### invEFunction

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

Swift call: `Cosmo.invEFunction(params, z)`.

### hubbleParameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

Swift call: `Cosmo.hubbleParameter(params, z)`.

### comovingDistance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

Swift call: `Cosmo.comovingDistance(params, z)`.

### luminosityDistance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

Swift call: `Cosmo.luminosityDistance(params, z)`.

### angularDiameterDistance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

Swift call: `Cosmo.angularDiameterDistance(params, z)`.

### omegaMatter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

Swift call: `Cosmo.omegaMatter(params, z)`.

### omegaDarkEnergy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

Swift call: `Cosmo.omegaDarkEnergy(params, z)`.

### omegaPhoton

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

Swift call: `Cosmo.omegaPhoton(params, z)`.

### omegaNeutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

Swift call: `Cosmo.omegaNeutrino(params, z)`.

### omegaCurvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

Swift call: `Cosmo.omegaCurvature(params, z)`.

### darkEnergyDensityScale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

Swift call: `Cosmo.darkEnergyDensityScale(params, z)`.

### darkEnergyW

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

Swift call: `Cosmo.darkEnergyW(params, z)`.

### criticalDensity

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

Swift call: `Cosmo.criticalDensity(params, z)`.

### lookbackTime

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

Swift call: `Cosmo.lookbackTime(params, z)`.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

Swift call: `Cosmo.age(params, z)`.

### transverseComovingDistance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

Swift call: `Cosmo.transverseComovingDistance(params, z)`.

### comovingVolume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

Swift call: `Cosmo.comovingVolume(params, z)`.

### differentialComovingVolume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

Swift call: `Cosmo.differentialComovingVolume(params, z)`.

### distanceModulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

Swift call: `Cosmo.distanceModulus(params, z)`.

### properKpcPerArcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

Swift call: `Cosmo.properKpcPerArcmin(params, z)`.

### comovingKpcPerArcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

Swift call: `Cosmo.comovingKpcPerArcmin(params, z)`.

### hubbleTime

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

Swift call: `Cosmo.hubbleTime(params)`.

### hubbleDistance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

Swift call: `Cosmo.hubbleDistance(params)`.

### comovingDistanceBetween

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

Swift call: `Cosmo.comovingDistanceBetween(params, z1, z2)`.

### angularDiameterDistanceBetween

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

Swift call: `Cosmo.angularDiameterDistanceBetween(params, z1, z2)`.

### redshiftAtComovingDistance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

Swift call: `Cosmo.redshiftAtComovingDistance(params, value)`.

### redshiftAtLuminosityDistance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

Swift call: `Cosmo.redshiftAtLuminosityDistance(params, value)`.

### redshiftAtDistanceModulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

Swift call: `Cosmo.redshiftAtDistanceModulus(params, value)`.

### redshiftAtLookbackTime

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

Swift call: `Cosmo.redshiftAtLookbackTime(params, value)`.

### redshiftAtAge

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

Swift call: `Cosmo.redshiftAtAge(params, value)`.

### powerSpectrumEh98

**In plain words:** Tells you how strongly matter clumps at a given size scale and redshift. Use it to compare a model with galaxy surveys.

Swift call: `Cosmo.powerSpectrumEh98(params, k, z, nS, amplitude, omegaB, tCmb)`.

### sigma8FromAmplitude

**In plain words:** Tells you how lumpy matter is inside spheres of 8 Mpc/h, for a given amplitude. Use it to check the amplitude against the usual sigma8 number.

Swift call: `Cosmo.sigma8FromAmplitude(params, nS, amplitude, omegaB, tCmb)`.

### amplitudeFromSigma8

**In plain words:** Tells you which amplitude gives a chosen sigma8. Use it to fix the size of the power spectrum from a measured sigma8.

Swift call: `Cosmo.amplitudeFromSigma8(params, nS, sigma8, omegaB, tCmb)`.

### transferEh98

**In plain words:** Tells you how early pressure and gravity changed the strength of matter clumping across scales, including baryon oscillations.

Swift call: `Cosmo.transferEh98(k, omegaM, omegaB, h, tCmb)`.

### transferEh98Nowiggle

**In plain words:** Tells you the smooth change in matter clumping across scales, with the baryon oscillations removed.

Swift call: `Cosmo.transferEh98Nowiggle(k, omegaM, omegaB, h, tCmb)`.

### recombinationRedshiftHs96

**In plain words:** Estimates when the oldest freely travelling light was last scattered.

Swift call: `Cosmo.recombinationRedshiftHs96(baryonH2, matterH2)`.

### dragRedshiftEh98

**In plain words:** Estimates when matter stops being dragged along by light.

Swift call: `Cosmo.dragRedshiftEh98(baryonH2, matterH2)`.

### properKpcPerArcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

Swift call: `Cosmo.properKpcPerArcsec(params, z)`.

### lookbackTimeBetween

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

Swift call: `Cosmo.lookbackTimeBetween(params, z1, z2)`.

### surveyComovingVolume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

Swift call: `Cosmo.surveyComovingVolume(params, z1, z2, areaDeg2)`.

### virialOverdensityBn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

Swift call: `Cosmo.virialOverdensityBn98(params, z)`.

### haloRadiusKpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

Swift call: `Cosmo.haloRadiusKpc(params, z, massMsun, overdensity)`.

### haloMassMsun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

Swift call: `Cosmo.haloMassMsun(params, z, radiusKpc, overdensity)`.

### luminosityErgS

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

Swift call: `Cosmo.luminosityErgS(params, z, fluxErgSCm2)`.

### fluxErgSCm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

Swift call: `Cosmo.fluxErgSCm2(params, z, luminosityErgS)`.

### bandLuminosityErgS

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

Swift call: `Cosmo.bandLuminosityErgS(params, z, fluxErgSCm2, photonIndex)`.

### nfwDensityMsunKpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

Swift call: `Cosmo.nfwDensityMsunKpc3(massMsun, radiusKpc, concentration, rKpc)`.

### nfwEnclosedMassMsun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

Swift call: `Cosmo.nfwEnclosedMassMsun(massMsun, radiusKpc, concentration, rKpc)`.

### nfwCircularVelocityKmS

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

Swift call: `Cosmo.nfwCircularVelocityKmS(massMsun, radiusKpc, concentration, rKpc)`.

### nfwPotentialKm2S2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

Swift call: `Cosmo.nfwPotentialKm2S2(massMsun, radiusKpc, concentration, rKpc)`.

### nfwConvertConcentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

Swift call: `Cosmo.nfwConvertConcentration(concentration, overdensityFrom, overdensityTo)`.

### haloConcentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

Swift call: `Cosmo.haloConcentration(key, massMsunPerH, z)`.

### haloMultiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

Swift call: `Cosmo.haloMultiplicity(key, sigma, z)`.
<!-- swift-function-sections: end -->

The forms with a standard deviation (`Measured`) and with arrays (`Propagate`) have no section of their own. They share the section and the line of the table of the plain function. The line for the page checker follows.

<!-- swift-not-in-line: begin (written by tools/gen_swift.py) -->
Not in this language: omega_matter_propagate, omega_dark_energy_propagate, omega_photon_propagate, omega_neutrino_propagate, omega_curvature_propagate, critical_density_propagate, dark_energy_density_scale_propagate, dark_energy_w_propagate, growth_factor_propagate, growth_rate_propagate, comoving_distance_propagate, luminosity_distance_propagate, angular_diameter_distance_propagate, e_function_propagate, inv_e_function_propagate, hubble_parameter_propagate, distance_modulus_propagate, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_propagate, lookback_time_propagate, age_propagate, transverse_comoving_distance_propagate, particle_horizon_propagate, comoving_volume_propagate, differential_comoving_volume_propagate, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_propagate, redshift_at_lookback_time_propagate, redshift_at_age_propagate, comoving_distance_between_propagate, angular_diameter_distance_between_propagate, comoving_volume_between_propagate, sound_horizon_propagate, power_spectrum_eh98_propagate, sigma8_from_amplitude_propagate, amplitude_from_sigma8_propagate, transfer_eh98_propagate, transfer_eh98_nowiggle_propagate, recombination_redshift_hs96_propagate, drag_redshift_eh98_propagate, hubble_time_propagate, hubble_distance_propagate, omega_matter_u, omega_dark_energy_u, omega_photon_u, omega_neutrino_u, omega_curvature_u, critical_density_u, dark_energy_density_scale_u, dark_energy_w_u, growth_factor_u, growth_rate_u, comoving_distance_u, luminosity_distance_u, angular_diameter_distance_u, e_function_u, inv_e_function_u, hubble_parameter_u, distance_modulus_u, proper_kpc_per_arcmin_u, comoving_kpc_per_arcmin_u, lookback_time_u, age_u, transverse_comoving_distance_u, particle_horizon_u, comoving_volume_u, differential_comoving_volume_u, redshift_at_comoving_distance_u, redshift_at_luminosity_distance_u, redshift_at_distance_modulus_u, redshift_at_lookback_time_u, redshift_at_age_u, comoving_distance_between_u, angular_diameter_distance_between_u, comoving_volume_between_u, sound_horizon_u, power_spectrum_eh98_u, sigma8_from_amplitude_u, amplitude_from_sigma8_u, transfer_eh98_u, transfer_eh98_nowiggle_u, recombination_redshift_hs96_u, drag_redshift_eh98_u, hubble_time_u, hubble_distance_u
<!-- swift-not-in-line: end -->

## Release notes

### 0.1

First release of the Swift package: Swift 6 on Linux, over the C library. It has all the functions of the table, the `Float` forms, the forms with a standard deviation, and the settings. Parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
