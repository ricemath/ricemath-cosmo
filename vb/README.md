# Visual Basic cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`RiceMath.Cosmo` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it. This page shows how to use it from Visual Basic (VB.NET).

There is no second package. Visual Basic calls the assembly `RiceMath.Cosmo` of the page [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md). The page is for VB.NET on .NET 10 or newer. VBA in Office (Visual Basic for Applications) is not covered: for Excel, use the page [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md).

## Install

Use .NET 10 or newer. Install the package with `dotnet add package RiceMath.Cosmo`. If the registry does not have this version, build it from the source in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-cosmo-capi`
2. Add a project reference to your Visual Basic project: `dotnet add reference csharp/src/RiceMath.Cosmo.csproj`
3. Set the environment variable `RICEMATH_COSMO_LIB` to the full path of the built C library in `target/release/` (`libricemath_cosmo_capi.so` on Linux, `libricemath_cosmo_capi.dylib` on macOS, `ricemath_cosmo_capi.dll` on Windows).

If the library does not load, the error message names `RICEMATH_COSMO_LIB` and the file name it expected.

## Complete example

Save this as `Program.vb`:

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Cosmo

Module Example
    Sub Main()
        Dim ci = CultureInfo.InvariantCulture
        Dim p = CosmoParams.FlatLambda(70.0, 0.3)
        Dim d As Double = Cosmology.LuminosityDistance(p, 0.5)
        Dim age As Double = Cosmology.Age(p, 0.0)
        Console.WriteLine(String.Format(ci, "Luminosity distance at z=0.5: {0:F1} Mpc", d))
        Console.WriteLine(String.Format(ci, "Age today: {0:F2} Gyr", age))
        Dim model = MeasuredParams.Exact(p)
        Dim r As MeasuredResult = Cosmology.ComovingDistance(model, New Measured(0.5, 0.01))
        Console.WriteLine(String.Format(ci, "Comoving distance: {0:F1} +/- {1:F1} Mpc", r.Value, r.StdDev))
        Try
            Cosmology.EFunction(p, -1.0)
        Catch e As CosmoException
            Console.WriteLine(String.Format(ci, "Error kind: {0}, argument {1}", e.Kind, e.Position))
        End Try
    End Sub
End Module
```

Output:

```text
Luminosity distance at z=0.5: 2832.9 Mpc
Age today: 13.47 Gyr
Comoving distance: 1888.6 +/- 32.7 Mpc
Error kind: InvalidInput, argument 1
```

## How to read an error

A rejected call throws `CosmoException`. Read these properties:

- `Kind`: the kind of the error, a `CosmoErrorKind` value: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
- `Field`: the name of the input that the library rejected.
- `Reason`: the reason text of the library.
- `Position`: the zero-based position of the argument, or `Nothing` when it is not known.

No function returns a numeric status code. The program does not stop on a rejected call. Use `Try` and `Catch e As CosmoException`.

## Numbers with a standard deviation

Each function that takes real numbers has a second form with the same name. Every real argument becomes a `Measured(value, stdDev)`, and the model becomes `MeasuredParams`. Use `MeasuredParams.Exact(p)` to make one from a `CosmoParams`. The function returns a `MeasuredResult` with these properties:

- `Value`: the result. It has the same bits as the plain call.
- `StdDev`: the standard deviation of the result.
- `Gradient`: how much the result changes for each input.
- `Warnings`: the notes of the call.

A note called `near_limit` appears when the value plus or minus 2 standard deviations leaves the range of an input. You still get the full result, and `ToString` shows the note. A negative, infinite or NaN standard deviation throws `CosmoException` with `Kind` equal to `BadStdDev`. The functions `ComovingDistancePropagate` and its like in `CosmologyUncertain` take arrays of values and standard deviations. See the page [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) for all the details.

## Functions

Each function is a `Shared` method of the class `Cosmology`. The model is a `CosmoParams`; `CosmoParamsF32` and `Single` arguments give the `Single` form. The page [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) lists the inputs, the result and the failure cases of each function.

Not in this language: critical_density_u, dark_energy_density_scale_u, dark_energy_w_u, growth_factor_u, growth_rate_u, omega_curvature_u, omega_dark_energy_u, omega_matter_u, omega_neutrino_u, omega_photon_u, angular_diameter_distance_u, comoving_distance_u, luminosity_distance_u, e_function_u, hubble_parameter_u, inv_e_function_u, redshift_at_comoving_distance_u, redshift_at_distance_modulus_u, redshift_at_luminosity_distance_u, comoving_kpc_per_arcmin_u, distance_modulus_u, proper_kpc_per_arcmin_u, age_u, lookback_time_u, redshift_at_age_u, redshift_at_lookback_time_u, amplitude_from_sigma8_u, power_spectrum_eh98_u, sigma8_from_amplitude_u, angular_diameter_distance_between_u, comoving_distance_between_u, particle_horizon_u, sound_horizon_u, transverse_comoving_distance_u, comoving_volume_between_u, comoving_volume_u, differential_comoving_volume_u

The names above end with `_u` in Rust. In Visual Basic they are the `Measured` overloads of the functions of the table, with the same name and no suffix.

<!-- functions:begin -->
| Function | What it does |
| --- | --- |
| `Age` | Tells you how old the universe was when the light of an object left it. |
| `AmplitudeFromSigma8` | Tells you which amplitude gives a chosen sigma8. |
| `AngularDiameterDistance` | Tells you the distance that links the size of an object to the angle it covers in the sky. |
| `AngularDiameterDistanceBetween` | Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. |
| `BandLuminosityErgS` | The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). |
| `ComovingDistance` | Tells you how far away an object is today, along the line of sight, when you know its redshift. |
| `ComovingDistanceBetween` | Tells you how far apart two objects are along the line of sight, when you know both redshifts. |
| `ComovingKpcPerArcmin` | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. |
| `ComovingVolume` | Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. |
| `ComovingVolumeBetween` | Whole-sky comoving volume between two redshifts. |
| `CriticalDensity` | Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. |
| `DarkEnergyDensityScale` | Tells you how much the dark energy density changed since today, at a redshift. |
| `DarkEnergyW` | Tells you the pressure ratio of dark energy at a redshift. |
| `DifferentialComovingVolume` | Tells you how much space lies in a thin slice of redshift, in one patch of sky. |
| `DistanceModulus` | Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. |
| `DragRedshiftEh98` | Estimates when matter stops being dragged along by light. |
| `EFunction` | Tells you how fast the universe expands at a redshift, compared with now. |
| `FluxErgSCm2` | The inverse of `luminosity_erg_s`. |
| `GrowthFactor` | Linear matter growth, normalized to 1 today. |
| `GrowthRate` | Logarithmic rate of linear matter growth. |
| `HaloConcentration` | Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation. |
| `HaloMassMsun` | Tells you the mass of a halo of a given radius, in solar masses. |
| `HaloMultiplicity` | Tells you the share of mass in halos of a given size, from a named published mass function fit. |
| `HaloRadiusKpc` | Tells you the radius of a halo of a given mass, in kpc. |
| `HubbleDistance` | Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. |
| `HubbleParameter` | Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. |
| `HubbleTime` | Tells you the basic time scale of the model: one divided by the Hubble constant. |
| `InvEFunction` | Tells you the inverse of the expansion ratio at a redshift. |
| `LookbackTime` | Tells you how long ago the light of an object left it, when you know its redshift. |
| `LookbackTimeBetween` | The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)). |
| `LuminosityDistance` | Tells you the distance that links how bright an object looks to how bright it really is. |
| `LuminosityErgS` | The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. |
| `Model` | Returns the checked model values of a model. |
| `NfwCircularVelocityKmS` | Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s. |
| `NfwConvertConcentration` | Tells you the concentration of a halo when you measure its edge at a different overdensity. |
| `NfwDensityMsunKpc3` | Tells you how dense a dark matter halo is at a distance from its centre. |
| `NfwEnclosedMassMsun` | Tells you how much mass of an NFW halo lies inside a distance from its centre. |
| `NfwPotentialKm2S2` | Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2. |
| `OmegaCurvature` | Tells you what share of the total density comes from the bend of space at a redshift. |
| `OmegaDarkEnergy` | Tells you what share of the total density is dark energy at a redshift. |
| `OmegaMatter` | Tells you what share of the total density is matter at a redshift. |
| `OmegaNeutrino` | Tells you what share of the total density is neutrinos at a redshift. |
| `OmegaPhoton` | Tells you what share of the total density is light from the cosmic microwave background at a redshift. |
| `ParticleHorizon` | Comoving distance light can have travelled since the start of expansion. |
| `PowerSpectrumEh98` | Tells you how strongly matter clumps at a given size scale and redshift. |
| `ProperKpcPerArcmin` | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. |
| `ProperKpcPerArcsec` | The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60. |
| `RecombinationRedshiftHs96` | Estimates when the oldest freely travelling light was last scattered. |
| `RedshiftAtAge` | Tells you the redshift at which the universe had a given age. |
| `RedshiftAtComovingDistance` | Tells you the redshift of an object, when you know its comoving distance. |
| `RedshiftAtDistanceModulus` | Tells you the redshift of an object, when you know its distance modulus. |
| `RedshiftAtLookbackTime` | Tells you the redshift of an object, when you know how long ago its light left. |
| `RedshiftAtLuminosityDistance` | Tells you the redshift of an object, when you know its luminosity distance. |
| `Sigma8FromAmplitude` | Tells you how lumpy matter is inside spheres of 8 Mpc/h, for a given amplitude. |
| `SoundHorizon` | Comoving distance sound can travel in the baryon and photon fluid. |
| `SurveyComovingVolume` | The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees). |
| `TransferEh98` | Tells you how early pressure and gravity changed the strength of matter clumping across scales, including baryon oscillations. |
| `TransferEh98Nowiggle` | Tells you the smooth change in matter clumping across scales, with the baryon oscillations removed. |
| `TransverseComovingDistance` | Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. |
| `VirialOverdensityBn98` | Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. |
| `AgePropagate` | Same as `Age`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `AmplitudeFromSigma8Propagate` | Same as `AmplitudeFromSigma8`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `AngularDiameterDistanceBetweenPropagate` | Same as `AngularDiameterDistanceBetween`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `AngularDiameterDistancePropagate` | Same as `AngularDiameterDistance`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `ComovingDistanceBetweenPropagate` | Same as `ComovingDistanceBetween`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `ComovingDistancePropagate` | Same as `ComovingDistance`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `ComovingKpcPerArcminPropagate` | Same as `ComovingKpcPerArcmin`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `ComovingVolumeBetweenPropagate` | Same as `ComovingVolumeBetween`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `ComovingVolumePropagate` | Same as `ComovingVolume`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `CriticalDensityPropagate` | Same as `CriticalDensity`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `DarkEnergyDensityScalePropagate` | Same as `DarkEnergyDensityScale`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `DarkEnergyWPropagate` | Same as `DarkEnergyW`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `DifferentialComovingVolumePropagate` | Same as `DifferentialComovingVolume`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `DistanceModulusPropagate` | Same as `DistanceModulus`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `DragRedshiftEh98Propagate` | Same as `DragRedshiftEh98`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `EFunctionPropagate` | Same as `EFunction`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `GrowthFactorPropagate` | Same as `GrowthFactor`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `GrowthRatePropagate` | Same as `GrowthRate`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `HubbleParameterPropagate` | Same as `HubbleParameter`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `InvEFunctionPropagate` | Same as `InvEFunction`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `LookbackTimePropagate` | Same as `LookbackTime`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `LuminosityDistancePropagate` | Same as `LuminosityDistance`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `OmegaCurvaturePropagate` | Same as `OmegaCurvature`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `OmegaDarkEnergyPropagate` | Same as `OmegaDarkEnergy`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `OmegaMatterPropagate` | Same as `OmegaMatter`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `OmegaNeutrinoPropagate` | Same as `OmegaNeutrino`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `OmegaPhotonPropagate` | Same as `OmegaPhoton`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `ParticleHorizonPropagate` | Same as `ParticleHorizon`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `PowerSpectrumEh98Propagate` | Same as `PowerSpectrumEh98`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `ProperKpcPerArcminPropagate` | Same as `ProperKpcPerArcmin`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `RecombinationRedshiftHs96Propagate` | Same as `RecombinationRedshiftHs96`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `RedshiftAtAgePropagate` | Same as `RedshiftAtAge`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `RedshiftAtComovingDistancePropagate` | Same as `RedshiftAtComovingDistance`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `RedshiftAtDistanceModulusPropagate` | Same as `RedshiftAtDistanceModulus`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `RedshiftAtLookbackTimePropagate` | Same as `RedshiftAtLookbackTime`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `RedshiftAtLuminosityDistancePropagate` | Same as `RedshiftAtLuminosityDistance`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `Sigma8FromAmplitudePropagate` | Same as `Sigma8FromAmplitude`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `SoundHorizonPropagate` | Same as `SoundHorizon`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `TransferEh98NowigglePropagate` | Same as `TransferEh98Nowiggle`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `TransferEh98Propagate` | Same as `TransferEh98`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
| `TransverseComovingDistancePropagate` | Same as `TransverseComovingDistance`, with arrays of values and standard deviations; returns a `MeasuredResult`. |
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
