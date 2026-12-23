# C# cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#vb)

`RiceMath.Cosmo` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it. It works from C#, F# and Visual Basic.

## Install

Use .NET 10 or newer. There is no third-party package. The assembly calls the C library `ricemath_cosmo_capi` through P/Invoke.

Add the project or the built `RiceMath.Cosmo.dll` to your solution:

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

The C header has no slice or callback function, so every function has a method. There are no exceptions to the coverage list.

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

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate.

## Release notes

### 0.1

C# API over the C shared library, with float and double overloads, record structs, complete error details and concurrent calls.

More: <https://github.com/ricemath/ricemath-cosmo/tree/main/csharp>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

C functions: `rm_cosmo_Radiation::new`, `rm_cosmo_Radiation::new_f32`.

### growthFactor

Linear matter growth, normalized to 1 today.

Inputs: `params, z`. Redshifts have no unit. Result: dimensionless growth factor.

C functions: `rm_cosmo_growth_factor`, `rm_cosmo_growth_factor_f32`.

### growthRate

Logarithmic rate of linear matter growth.

Inputs: `params, z`. Redshifts have no unit. Result: dimensionless growth rate.

C functions: `rm_cosmo_growth_rate`, `rm_cosmo_growth_rate_f32`.

### particleHorizon

Comoving distance light can have travelled since the start of expansion.

Inputs: `params, z`. Redshifts have no unit. Result: Mpc.

C functions: `rm_cosmo_particle_horizon`, `rm_cosmo_particle_horizon_f32`.

### soundHorizon

Comoving distance sound can travel in the baryon and photon fluid.

Inputs: `params, ob0, z; ob0 is the present baryon density fraction`. Redshifts have no unit. Result: Mpc.

C functions: `rm_cosmo_sound_horizon`, `rm_cosmo_sound_horizon_f32`.

### powerSpectrumEh98

Linear matter power spectrum P(k, z) with the Eisenstein-Hu 1998 baryonic transfer function.

Inputs: `params, k, z, nS, amplitude, omegaB, tCmb`. `k` is wave number in h/Mpc; `z` is dimensionless redshift; `nS` is spectral index; `amplitude` is amplitude in (Mpc/h)^(3+n_s); `omegaB` is baryon density fraction; `tCmb` is CMB temperature in K. Result: (Mpc/h)^3. Invalid input throws `CosmoException`.

Example: `Cosmo.powerSpectrumEh98(Params.flat(70, 0.3), 0.1, 0.0, 0.96, 25000.0, 0.05, 2.725)` gives `45.37640213427021`.

C functions: `rm_cosmo_power_spectrum_eh98`, `rm_cosmo_power_spectrum_eh98_f32`.

### sigma8FromAmplitude

The rms mass variance sigma8 in 8 Mpc/h spheres at z = 0 for a given amplitude.

Inputs: `params, nS, amplitude, omegaB, tCmb`. `nS` is spectral index; `amplitude` is amplitude in (Mpc/h)^(3+n_s); `omegaB` is baryon density fraction; `tCmb` is CMB temperature in K. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.sigma8FromAmplitude(Params.flat(70, 0.3), 0.96, 25000.0, 0.05, 2.725)` gives `0.07301706050857619`.

C functions: `rm_cosmo_sigma8_from_amplitude`, `rm_cosmo_sigma8_from_amplitude_f32`.

### amplitudeFromSigma8

The power spectrum amplitude that gives a chosen sigma8.

Inputs: `params, nS, sigma8, omegaB, tCmb`. `nS` is spectral index; `sigma8` is dimensionless sigma8 at z = 0; `omegaB` is baryon density fraction; `tCmb` is CMB temperature in K. Result: (Mpc/h)^(3+n_s). Invalid input throws `CosmoException`.

Example: `Cosmo.amplitudeFromSigma8(Params.flat(70, 0.3), 0.96, 0.8, 0.05, 2.725)` gives `3001036.600067574`.

C functions: `rm_cosmo_amplitude_from_sigma8`, `rm_cosmo_amplitude_from_sigma8_f32`.

### transferEh98

Eisenstein-Hu 1998 transfer function with baryon wiggles.

Inputs: `k, omegaM, omegaB, h, tCmb`. `k` is wave number in h/Mpc; `omegaM` is matter density fraction; `omegaB` is baryon density fraction; `h` is dimensionless Hubble parameter; `tCmb` is CMB temperature in K. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.transferEh98(0.1, 0.3, 0.05, 0.7, 2.725)` gives `0.12866043773814398`.

C functions: `rm_cosmo_transfer_eh98`, `rm_cosmo_transfer_eh98_f32`.

### transferEh98Nowiggle

Eisenstein-Hu 1998 smooth transfer function without wiggles.

Inputs: `k, omegaM, omegaB, h, tCmb`. `k` is wave number in h/Mpc; `omegaM` is matter density fraction; `omegaB` is baryon density fraction; `h` is dimensionless Hubble parameter; `tCmb` is CMB temperature in K. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.transferEh98Nowiggle(0.1, 0.3, 0.05, 0.7, 2.725)` gives `0.13125706330829962`.

C functions: `rm_cosmo_transfer_eh98_nowiggle`, `rm_cosmo_transfer_eh98_nowiggle_f32`.

### recombinationRedshiftHs96

Redshift of recombination from the Hu and Sugiyama 1996 fit.

Inputs: `baryonH2, matterH2`. `baryonH2` is physical baryon density Omega_b h^2; `matterH2` is physical matter density Omega_m h^2. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.recombinationRedshiftHs96(0.0224, 0.14)` gives `1091.6045793375197`.

C functions: `rm_cosmo_recombination_redshift_hs96`, `rm_cosmo_recombination_redshift_hs96_f32`.

### dragRedshiftEh98

Redshift of the drag epoch from the Eisenstein and Hu 1998 fit.

Inputs: `baryonH2, matterH2`. `baryonH2` is physical baryon density Omega_b h^2; `matterH2` is physical matter density Omega_m h^2. Result: dimensionless. Invalid input throws `CosmoException`.

Example: `Cosmo.dragRedshiftEh98(0.0224, 0.14)` gives `1020.523158586833`.

C functions: `rm_cosmo_drag_redshift_eh98`, `rm_cosmo_drag_redshift_eh98_f32`.

### comovingVolumeBetween

Whole-sky comoving volume between two redshifts.

Inputs: `params, z1, z2`. Redshifts have no unit. Result: Mpc^3.

C functions: `rm_cosmo_comoving_volume_between`, `rm_cosmo_comoving_volume_between_f32`.

### version

`version()` returns the native semantic version string. C function: `rm_cosmo_version`.

### statusName

`statusName(status)` takes an integer C status kind and returns its readable name. C function: `rm_cosmo_status_name`.

### errorKind

`errorKind(code)` decodes a C error code into the `CosmoException.Kind` enum. C function: `rm_cosmo_error_kind`.

### errorKindName

`errorKindName(code)` takes an integer C error code and returns the readable kind name. C function: `rm_cosmo_error_kind_name`.

## Release notes

### 0.1

Java 22 API over the C shared library, with float and double overloads, immutable model records, complete error details and concurrent calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate.
