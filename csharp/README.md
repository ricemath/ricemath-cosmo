# C# cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#vb)

`RiceMath.Cosmo` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it. It works from C#, F# and Visual Basic.

## Install

Use .NET 10 or newer. The package is not on NuGet yet.

Until then, build it from the source. Run these steps in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-cosmo-capi`
2. Build the project: `dotnet build csharp/src/RiceMath.Cosmo.csproj`
3. Add it to your project: `dotnet add reference csharp/src/RiceMath.Cosmo.csproj`
4. Set the environment variable `RICEMATH_COSMO_LIB` to the full path of the C library in `target/release/`.

When the package is on NuGet, this command installs it. The package holds the C library, so there is nothing else to install, and it has no package dependency:

```sh
dotnet add package RiceMath.Cosmo
```

The package holds the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. There is no library for win-arm64, because the release workflows do not build that platform. On win-arm64, build the C library yourself and set `RICEMATH_COSMO_LIB`.

The assembly calls the C library `ricemath_cosmo_capi` through P/Invoke.

To use the source instead of the package, add the project or the built `RiceMath.Cosmo.dll` to your solution:

```sh
dotnet add reference csharp/src/RiceMath.Cosmo.csproj
```

Put the C library where .NET can find it. The loader tries these in order:

1. The file named by the environment variable `RICEMATH_COSMO_LIB`.
2. The library that sits next to the assembly.
3. The system search path.

The file is `libricemath_cosmo_capi.so` on Linux, `libricemath_cosmo_capi.dylib` on macOS and `ricemath_cosmo_capi.dll` on Windows. If none loads, the error message names `RICEMATH_COSMO_LIB` and the file name it expected.

## Complete example

```csharp
using RiceMath.Cosmo;

var p = CosmoParams.FlatLambda(70.0, 0.3);
double d = Cosmology.LuminosityDistance(p, 0.5);
double age = Cosmology.Age(p, 0.0);
Console.WriteLine($"Luminosity distance at z=0.5: {d:F1} Mpc");
Console.WriteLine($"Age today: {age:F2} Gyr");
try
{
    Cosmology.EFunction(p, -1.0);
}
catch (CosmoException e)
{
    Console.WriteLine($"Error kind: {e.Kind}, argument {e.Position}");
}
```

Output:

<!-- expected output of csharp/tests/Example.cs -->
```text
Luminosity distance at z=0.5: 2832.9 Mpc
Age today: 13.47 Gyr
Error kind: InvalidInput, argument 1
```

## Halos and named sets example

```csharp
using RiceMath.Cosmo;

var p = CosmoParams.FlatLambda(70.0, 0.3);
double r = Cosmology.HaloRadiusKpc(p, 0.0, 1.0e12, 200.0);
double v = Cosmology.NfwCircularVelocityKmS(1.0e12, r, 10.0, 0.2);
double c = Cosmology.HaloConcentration("duffy2008_200c_full_z0_2", 2.0e12, 0.0);
var planck = CosmologySets.Params(CosmologySets.Key(0), false);
Console.WriteLine($"Halo radius: {r:F2} kpc");
Console.WriteLine($"Circular speed at 0.2 kpc: {v:F2} km/s");
Console.WriteLine($"Concentration: {c:F2}");
Console.WriteLine($"First set: {CosmologySets.Key(0)}, h0 {planck.H0:F2}");
try
{
    Cosmology.HaloRadiusKpc(p, 0.0, -1.0, 200.0);
}
catch (CosmoException e)
{
    Console.WriteLine($"Error kind: {e.Kind}");
}
```

Output:

<!-- expected output of csharp/tests/HaloExample.cs -->
```text
Halo radius: 206.28 kpc
Circular speed at 0.2 kpc: 25.89 km/s
Concentration: 5.71
First set: planck2018_ttteee_lowe_lensing, h0 67.36
Error kind: InvalidInput
```

## F# example

```fsharp
open RiceMath.Cosmo

let p = CosmoParams.FlatLambda(70.0, 0.3)
printfn "%.1f Mpc" (Cosmology.LuminosityDistance(p, 0.5))
```

## Visual Basic example

```vb
Imports RiceMath.Cosmo

Module Example
    Sub Main()
        Dim p = CosmoParams.FlatLambda(70.0, 0.3)
        Console.WriteLine("{0:F1} Mpc", Cosmology.LuminosityDistance(p, 0.5))
    End Sub
End Module
```

## Numbers with an uncertainty

Plain calls do not change: same signatures, same results, no new argument and no new dependency. This section is for callers who want a standard deviation with each number.

Each method that takes real numbers has an overload with the same name. Every real argument becomes a `Measured(value, stdDev)`, in the order of the plain call. Use `Measured.Exact(x)` for an exact input. The model becomes `MeasuredParams`; `MeasuredParams.Exact(p)` makes one from a `CosmoParams`. The result is a `MeasuredResult` with `Value`, `StdDev`, `Gradient`, `Warnings` and `IsAvailable`. The value has the same bits as the plain result. The inputs count as independent. For a correlation matrix use the lower-level `...Propagate` methods of `CosmologyUncertain`: they take spans for the values, the standard deviations and the row-major matrix.

```csharp
using RiceMath.Cosmo;

var p = CosmoParams.FlatLambda(70.0, 0.3);
double plain = Cosmology.ComovingDistance(p, 0.5);
var model = MeasuredParams.Exact(p);
MeasuredResult result = Cosmology.ComovingDistance(model, new Measured(0.5, 0.01));
MeasuredResult warned = Cosmology.ComovingDistance(model, new Measured(0.01, 0.01));
Console.WriteLine(plain);
Console.WriteLine(result);
Console.WriteLine(warned);
```

Output:

<!-- expected output of csharp/tests/UncertainExample.cs -->
```text
1888.6253959334058
1888.6253959334058 +/- 32.72708864659019
42.73092581379443 +/- 42.63415376220699 (warning: near_limit: z)
```

A warning is called near_limit. It appears when the value plus or minus 2 standard deviations leaves the range of an input. You get the full result, and `ToString` shows the warning with the name of the input, as in the last line above. `Warnings` holds the same text. It is not a failure. A value outside the range throws `CosmoException`, as in the plain call.

A negative, infinite or NaN standard deviation throws `CosmoException` with `Kind` equal to `BadStdDev`. An output that is unavailable has `IsAvailable` false; reading `Value` or `StdDev` then throws `CosmoException` with `Kind` equal to `Unavailable` and the reason. The kinds `BadStdDev`, `BadCorrelation` and `Unavailable` are new; plain calls never give them.

## Models and errors

`CosmoParams` stores double inputs. `CosmoParamsF32` stores float inputs. Both are `readonly record struct` values.
The fields are `H0`, `Om0`, `Ode0`, `TCmb0`, `NEff`, `W0`, `Wa`, `Kind` and `DarkEnergy`, in that order.
`H0` is in km/s/Mpc; `TCmb0` is in K. The other real inputs have no unit.
`Kind` is `CosmologyKind.Flat` (the library derives `Ode0`) or `CosmologyKind.Curved`.
`DarkEnergy` is `DarkEnergyModel.Lambda`, `ConstantW` or `W0Wa`.
`CosmoParams.FlatLambda(h0, om0)` makes a flat Lambda model without radiation.
The C library checks the inputs on each computation.

Each function below takes `CosmoParams` and double arguments. Its overload takes `CosmoParamsF32` and float arguments and returns float.
`Model` returns `ModelValues` or `ModelValuesF32`. The density fields have no unit. `H0` is in km/s/Mpc.

A rejected call throws `CosmoException`. Its `Kind` is a `CosmoErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
Read `Field` and `Reason` for the cause, and `Position` for the zero-based argument position (null if absent).
The detail also has `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` when the library gives them.
No method returns a numeric status code. The process does not stop on a rejected call.
Calls may run on several threads at once.

`Version` is a static property that returns the version text of the C library.

The C header has no slice or callback function.

Not available in C#: `rm_cosmo_error_kind`, `rm_cosmo_error_kind_name`, `rm_cosmo_status_name`, `rm_cosmo_set_key`, `rm_cosmo_set_values_of` and `rm_cosmo_set_params`. They turn a C status code into a number or a name. A C# method never returns a status code, so `CosmoException.Kind` replaces them. The three set functions are in the class `CosmologySets` as `Key`, `Values` and `Params`, with `Count`. Every other function of the header has a method.

The growth functions require Lambda dark energy, no radiation and positive matter. The sound horizon requires a positive baryon fraction no greater than the matter fraction and a model with photons. Unsupported physical models throw `CosmoException`.

## Functions

### Model

`Model(p)` returns the checked model values described above.

### EFunction

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### InvEFunction

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes one divided by `e_function`.

### HubbleParameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

### OmegaMatter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the matter density of today to this redshift and divides by the total.

### OmegaDarkEnergy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the dark energy density to this redshift and divides by the total.

### OmegaPhoton

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the photon density to this redshift and divides by the total.

### OmegaNeutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the neutrino density to this redshift and divides by the total.

### OmegaCurvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the curvature term to this redshift and divides by the total.

### CriticalDensity

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### DarkEnergyDensityScale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0. Or the result does not fit in the number type.

**Method:** It uses the closed formula of the dark energy model of `c`.

### DarkEnergyW

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

### HubbleDistance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides the speed of light by the Hubble constant.

### ComovingDistance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### TransverseComovingDistance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

### LuminosityDistance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

### AngularDiameterDistance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It divides the transverse comoving distance by one plus `z`.

### ComovingDistanceBetween

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### AngularDiameterDistanceBetween

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### DistanceModulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### ProperKpcPerArcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### ComovingKpcPerArcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### ComovingVolume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### DifferentialComovingVolume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### HubbleTime

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides a fixed constant by the Hubble constant.

### LookbackTime

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### Age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### RedshiftAtComovingDistance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `value`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### RedshiftAtLuminosityDistance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `value`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### RedshiftAtDistanceModulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `value`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### RedshiftAtLookbackTime

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `value`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### RedshiftAtAge

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `value`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

### Cosmology::flat

**In plain words:** Makes a model of a flat universe. Use it first, before any other function. You give the expansion rate and the matter share, and it works out the dark energy share.

**Inputs:**
- `h0`: the Hubble constant in km/s/Mpc. Finite and above 0.
- `om0`: the matter share of the density today, no unit. Finite and at least 0. With the radiation share it must be at most 1.
- `dark_energy`: `DarkEnergy::Lambda`, `DarkEnergy::ConstantW` or the `w0` and `wa` form. `w`, `w0` and `wa` are finite.
- `radiation`: `Radiation::new(t_cmb0, n_eff)` or `Radiation::NONE`. `t_cmb0` is in K and `n_eff` is a count. Both finite and at least 0.

**Result:** A checked `Cosmology`.

**It fails when:** An input is outside its range, or `om0` plus the radiation share is above 1, or the radiation density does not fit in the number type.

**Method:** It checks each input and sets the dark energy share to one minus the other shares.

### Cosmology::new

**In plain words:** Makes a model of an open, closed or flat universe. Use it when you want to give the dark energy share yourself.

**Inputs:**
- `h0`: the Hubble constant in km/s/Mpc. Finite and above 0.
- `om0` and `ode0`: the matter and dark energy shares today, no unit. Finite and at least 0.
- `dark_energy` and `radiation`: as in `Cosmology::flat`.

**Result:** A checked `Cosmology`. Its curvature share is one minus all other shares.

**It fails when:** An input is outside its range, or the radiation density does not fit in the number type.

**Method:** It checks each input and derives the curvature share.

### Radiation::new

**In plain words:** Packs the light and neutrino settings of a model. Use it as the last input of `CosmoParams.FlatLambda` or the `CosmoParams` constructor.

**Inputs:**
- `t_cmb0`: the temperature of the cosmic microwave background today, in K. Use 2.725 for our universe.
- `n_eff`: the number of neutrino kinds, no unit. Use 3.046 for our universe.

**Result:** A `Radiation` value.

**It fails when:** It does not fail. `Cosmology::flat` and `Cosmology::new` check the values.

**Method:** It stores the two numbers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### GrowthFactor

Linear matter growth, normalized to 1 today.

Inputs: `params, z`. Redshifts have no unit. Result: dimensionless growth factor.

### GrowthRate

Logarithmic rate of linear matter growth.

Inputs: `params, z`. Redshifts have no unit. Result: dimensionless growth rate.

### ParticleHorizon

Comoving distance light can have travelled since the start of expansion.

Inputs: `params, z`. Redshifts have no unit. Result: Mpc.

### SoundHorizon

Comoving distance sound can travel in the baryon and photon fluid.

Inputs: `params, ob0, z; ob0 is the present baryon density fraction`. Redshifts have no unit. Result: Mpc.

### PowerSpectrumEh98

Linear matter power spectrum P(k, z) with the Eisenstein-Hu 1998 baryonic transfer function.

Inputs: `params, k, z, nS, amplitude, omegaB, tCmb`. `k` is wave number in h/Mpc; `z` is dimensionless redshift; `nS` is spectral index; `amplitude` is amplitude in (Mpc/h)^(3+n_s); `omegaB` is baryon density fraction; `tCmb` is CMB temperature in K. Result: (Mpc/h)^3. Invalid input throws `CosmoException`.

Example: `Cosmo.powerSpectrumEh98(Params.flat(70, 0.3), 0.1, 0.0, 0.96, 25000.0, 0.05, 2.725)` gives `45.37640213427021`.

### Sigma8FromAmplitude

The rms mass variance sigma8 in 8 Mpc/h spheres at z = 0 for a given amplitude.

Inputs: `params, nS, amplitude, omegaB, tCmb`. `nS` is spectral index; `amplitude` is amplitude in (Mpc/h)^(3+n_s); `omegaB` is baryon density fraction; `tCmb` is CMB temperature in K. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.sigma8FromAmplitude(Params.flat(70, 0.3), 0.96, 25000.0, 0.05, 2.725)` gives `0.07301706050857619`.

### AmplitudeFromSigma8

The power spectrum amplitude that gives a chosen sigma8.

Inputs: `params, nS, sigma8, omegaB, tCmb`. `nS` is spectral index; `sigma8` is dimensionless sigma8 at z = 0; `omegaB` is baryon density fraction; `tCmb` is CMB temperature in K. Result: (Mpc/h)^(3+n_s). Invalid input throws `CosmoException`.

Example: `Cosmo.amplitudeFromSigma8(Params.flat(70, 0.3), 0.96, 0.8, 0.05, 2.725)` gives `3001036.600067574`.

### TransferEh98

Eisenstein-Hu 1998 transfer function with baryon wiggles.

Inputs: `k, omegaM, omegaB, h, tCmb`. `k` is wave number in h/Mpc; `omegaM` is matter density fraction; `omegaB` is baryon density fraction; `h` is dimensionless Hubble parameter; `tCmb` is CMB temperature in K. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.transferEh98(0.1, 0.3, 0.05, 0.7, 2.725)` gives `0.12866043773814398`.

### TransferEh98Nowiggle

Eisenstein-Hu 1998 smooth transfer function without wiggles.

Inputs: `k, omegaM, omegaB, h, tCmb`. `k` is wave number in h/Mpc; `omegaM` is matter density fraction; `omegaB` is baryon density fraction; `h` is dimensionless Hubble parameter; `tCmb` is CMB temperature in K. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.transferEh98Nowiggle(0.1, 0.3, 0.05, 0.7, 2.725)` gives `0.13125706330829962`.

### RecombinationRedshiftHs96

Redshift of recombination from the Hu and Sugiyama 1996 fit.

Inputs: `baryonH2, matterH2`. `baryonH2` is physical baryon density Omega_b h^2; `matterH2` is physical matter density Omega_m h^2. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.recombinationRedshiftHs96(0.0224, 0.14)` gives `1091.6045793375197`.

### DragRedshiftEh98

Redshift of the drag epoch from the Eisenstein and Hu 1998 fit.

Inputs: `baryonH2, matterH2`. `baryonH2` is physical baryon density Omega_b h^2; `matterH2` is physical matter density Omega_m h^2. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.dragRedshiftEh98(0.0224, 0.14)` gives `1020.523158586833`.

### ComovingVolumeBetween

Whole-sky comoving volume between two redshifts.

Inputs: `params, z1, z2`. Redshifts have no unit. Result: Mpc^3.

### Version

`version()` returns the native semantic version string. C function: `rm_cosmo_version`.

### StatusName

`statusName(status)` takes an integer C status kind and returns its readable name. C function: `rm_cosmo_status_name`.

### ErrorKind

`errorKind(code)` decodes a C error code into the `CosmoException.Kind` enum. C function: `rm_cosmo_error_kind`.

### ErrorKindName

`errorKindName(code)` takes an integer C error code and returns the readable kind name. C function: `rm_cosmo_error_kind_name`.

### ProperKpcPerArcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcsecond, at the time of emission.

**It fails when:** An input is not in the range above, or the model is not valid.

### LookbackTimeBetween

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z1`: the first redshift, no unit. Finite and at least 0.
- `z2`: the second redshift, no unit. Finite and at least 0.

**Result:** A time in Gyr.

**It fails when:** An input is not in the range above, or the model is not valid.

### SurveyComovingVolume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z1`: the first redshift, no unit. Finite and at least 0.
- `z2`: the second redshift, no unit. Finite and at least 0.
- `areaDeg2`: the area in square degrees. Above 0 and at most the whole sky.

**Result:** A volume in Mpc^3.

**It fails when:** An input is not in the range above, or the model is not valid.

### VirialOverdensityBn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The overdensity, a number without unit.

**It fails when:** An input is not in the range above, or the model is not valid.

### HaloRadiusKpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `overdensity`: the multiple of the critical density, no unit. Finite and above 0.

**Result:** A radius in kpc.

**It fails when:** An input is not in the range above, or the model is not valid.

### HaloMassMsun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `overdensity`: the multiple of the critical density, no unit. Finite and above 0.

**Result:** A mass in solar masses.

**It fails when:** An input is not in the range above, or the model is not valid.

### LuminosityErgS

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `fluxErgSCm2`: the flux in erg per second per cm^2. Finite and at least 0.

**Result:** A luminosity in erg per second. It has a `double` form only.

**It fails when:** An input is not in the range above, or the model is not valid.

### FluxErgSCm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `luminosityErgS`: the luminosity in erg per second. Finite and at least 0.

**Result:** A flux in erg per second per cm^2. It has a `double` form only.

**It fails when:** An input is not in the range above, or the model is not valid.

### BandLuminosityErgS

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Inputs:**
- `p`: the universe model, made with `CosmoParams.FlatLambda` or the `CosmoParams` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `fluxErgSCm2`: the flux in erg per second per cm^2. Finite and at least 0.
- `photonIndex`: the photon index, no unit. Finite.

**Result:** A luminosity in erg per second. It has a `double` form only.

**It fails when:** An input is not in the range above, or the model is not valid.

### NfwDensityMsunKpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A density in solar masses per kpc^3.

**It fails when:** An input is not in the range above, or the model is not valid.

### NfwEnclosedMassMsun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A mass in solar masses.

**It fails when:** An input is not in the range above, or the model is not valid.

### NfwCircularVelocityKmS

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A speed in km/s.

**It fails when:** An input is not in the range above, or the model is not valid.

### NfwPotentialKm2S2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A potential in km^2/s^2.

**It fails when:** An input is not in the range above, or the model is not valid.

### NfwConvertConcentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Inputs:**
- `concentration`: the concentration, no unit. Finite and above 0.
- `overdensityFrom`: the first overdensity, no unit. Finite and above 0.
- `overdensityTo`: the second overdensity, no unit. Finite and above 0.

**Result:** The concentration at the second overdensity, no unit.

**It fails when:** An input is not in the range above, or the model is not valid.

### HaloConcentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Inputs:**
- `key`: the name of the record. A known key.
- `massMsunPerH`: the halo mass over the small h, in solar masses. Finite and above 0.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The concentration, no unit.

**It fails when:** An input is not finite or not in the range above, or the model is not valid. A string key that is not known also gives `InvalidInput`.

### HaloMultiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Inputs:**
- `key`: the name of the record. A known key.
- `sigma`: the rms of the density field, no unit. Finite and above 0.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The multiplicity, no unit.

**It fails when:** An input is not finite or not in the range above, or the model is not valid. A string key that is not known also gives `InvalidInput`.

### CosmologySets

**In plain words:** Gives the named cosmological parameter sets of published tables: `Count`, `Key(index)`, `Values(key)` with each value and its two errors, and `Params(key, useRadiation)`, which builds the flat model of the set.

**Inputs:**
- `index`: the place of the set, from 0 below `Count`.
- `key`: the name of the set, for example `planck2018_ttteee_lowe_lensing`.
- `useRadiation`: true to take the temperature and neutrino number of the set when it has both.

**Result:** `Values` gives a `SetValues` record; `Params` gives a `CosmoParams`. A value that the table does not give is NaN.

**It fails when:** the key is unknown or the index is out of range.

**Method:** It reads the published table of the set.

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, hubble_parameter_propagate, hubble_parameter_u, inv_e_function_propagate, inv_e_function_u, redshift_at_comoving_distance_propagate, redshift_at_comoving_distance_u, redshift_at_distance_modulus_propagate, redshift_at_distance_modulus_u, redshift_at_luminosity_distance_propagate, redshift_at_luminosity_distance_u, comoving_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, distance_modulus_propagate, distance_modulus_u, proper_kpc_per_arcmin_propagate, proper_kpc_per_arcmin_u, age_propagate, age_u, lookback_time_propagate, lookback_time_u, redshift_at_age_propagate, redshift_at_age_u, redshift_at_lookback_time_propagate, redshift_at_lookback_time_u, amplitude_from_sigma8_propagate, amplitude_from_sigma8_u, power_spectrum_eh98_propagate, power_spectrum_eh98_u, sigma8_from_amplitude_propagate, sigma8_from_amplitude_u, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, particle_horizon_propagate, particle_horizon_u, sound_horizon_propagate, sound_horizon_u, transverse_comoving_distance_propagate, transverse_comoving_distance_u, comoving_volume_between_propagate, comoving_volume_between_u, comoving_volume_propagate, comoving_volume_u, differential_comoving_volume_propagate, differential_comoving_volume_u.

## Release notes

### 0.1

C# API over the C shared library, with float and double overloads, record structs, complete error details and concurrent calls.

More: <https://github.com/ricemath/ricemath-cosmo/tree/main/csharp>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, hubble_parameter_propagate, hubble_parameter_u, inv_e_function_propagate, inv_e_function_u, redshift_at_comoving_distance_propagate, redshift_at_comoving_distance_u, redshift_at_distance_modulus_propagate, redshift_at_distance_modulus_u, redshift_at_luminosity_distance_propagate, redshift_at_luminosity_distance_u, comoving_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, distance_modulus_propagate, distance_modulus_u, proper_kpc_per_arcmin_propagate, proper_kpc_per_arcmin_u, age_propagate, age_u, lookback_time_propagate, lookback_time_u, redshift_at_age_propagate, redshift_at_age_u, redshift_at_lookback_time_propagate, redshift_at_lookback_time_u.


Not available in C#: `rm_cosmo_settings_age`, `rm_cosmo_settings_align`, `rm_cosmo_settings_angular_diameter_distance`, `rm_cosmo_settings_apply_env_text`, `rm_cosmo_settings_apply_env_var`, `rm_cosmo_settings_apply_yaml`, `rm_cosmo_settings_comoving_distance`, `rm_cosmo_settings_cosmology`, `rm_cosmo_settings_default`, `rm_cosmo_settings_distance_modulus`, `rm_cosmo_settings_fingerprint`, `rm_cosmo_settings_get`, `rm_cosmo_settings_halo_concentration`, `rm_cosmo_settings_halo_mass_msun`, `rm_cosmo_settings_halo_multiplicity`, `rm_cosmo_settings_halo_radius_kpc`, `rm_cosmo_settings_info`, `rm_cosmo_settings_info_count`, `rm_cosmo_settings_lookback_time`, `rm_cosmo_settings_luminosity_distance`, `rm_cosmo_settings_luminosity_erg_s`, `rm_cosmo_settings_proper_kpc_per_arcsec`, `rm_cosmo_settings_set`, `rm_cosmo_settings_set_named`, `rm_cosmo_settings_set_with_sd`, `rm_cosmo_settings_size`, `rm_cosmo_settings_validate`, `rm_cosmo_settings_yaml`. The C# package has no settings record yet.

## Settings

`Settings` is the settings record of the C library: `Settings.Default()`, `Settings.FromFile(path)`, `Settings.FromEnvironment()`, `Get`, `GetNamed`, `Set`, `SetNamed`, `ApplyYaml`, `ApplyEnvText`, `ApplyEnvVar`, `Yaml()` (written text), `Fingerprint()`, `Validate()`, `Describe()` and `Copy()`. The order of the sources, last wins: defaults, the file named by `RICEMATH_CONFIG`, the variables `RICEMATH_COSMO_*`, the program, the argument. No folder is searched. A config error is a `CosmoException` with `Line` and `Key`. The functions that have a settings form in Rust take a last argument of type `Settings` and then only the numbers, for example `Cosmology.ComovingDistance(1.0, settings)`; a call without it gives the same bits as before.

The C calls behind it: `rm_cosmo_settings_age` `rm_cosmo_settings_align` `rm_cosmo_settings_angular_diameter_distance` `rm_cosmo_settings_apply_env_text` `rm_cosmo_settings_apply_env_var` `rm_cosmo_settings_apply_yaml` `rm_cosmo_settings_comoving_distance` `rm_cosmo_settings_cosmology` `rm_cosmo_settings_default` `rm_cosmo_settings_distance_modulus` `rm_cosmo_settings_fingerprint` `rm_cosmo_settings_get` `rm_cosmo_settings_halo_concentration` `rm_cosmo_settings_halo_mass_msun` `rm_cosmo_settings_halo_multiplicity` `rm_cosmo_settings_halo_radius_kpc` `rm_cosmo_settings_info` `rm_cosmo_settings_info_count` `rm_cosmo_settings_lookback_time` `rm_cosmo_settings_luminosity_distance` `rm_cosmo_settings_luminosity_erg_s` `rm_cosmo_settings_proper_kpc_per_arcsec` `rm_cosmo_settings_set` `rm_cosmo_settings_set_named` `rm_cosmo_settings_set_with_sd` `rm_cosmo_settings_size` `rm_cosmo_settings_validate` `rm_cosmo_settings_yaml` 
