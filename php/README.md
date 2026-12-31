# PHP cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`RiceMath\Cosmo` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it. It calls the C library of this project with the FFI extension of PHP.

## Install

You need PHP 8.2 or newer with the `ffi` extension. The package has no other PHP dependency. Install with `cpanm Math::RiceMath::Cosmo`. If the registry does not have this version, build it from a copy of this repository:

1. Copy the `php/` folder of this repository into your project, for example to `libs/ricemath-cosmo/`.
2. Build the C library: `cargo build --release -p ricemath-cosmo-capi`. This makes `target/release/libricemath_cosmo_capi.so` (`.dylib` on macOS, `ricemath_cosmo_capi.dll` on Windows).
3. Put the library file in `libs/ricemath-cosmo/lib/`, or set the variable `RICEMATH_COSMO_LIB` to the full path of the file.
4. Add a Composer path repository to the `composer.json` of your project:

```json
{
    "repositories": [{ "type": "path", "url": "libs/ricemath-cosmo" }],
    "require": { "ricemath/cosmo": "*" }
}
```

5. Run `composer update ricemath/cosmo`. Composer makes `vendor/autoload.php`.

Without Composer, use `require 'libs/ricemath-cosmo/src/autoload.php';`.

The loader tries these places in this order: the file named by `RICEMATH_COSMO_LIB`, the folder `php/lib/`, then the system search of your platform. If no place works, the `CosmoException` names each place that it tried.

### The ffi.enable setting

PHP loads the FFI extension only when the setting `ffi.enable` allows it. The default value is `preload`. In this mode FFI works in the command line and in preloaded files only. This package makes its FFI object when the first call runs (it uses `FFI::cdef`), so a web server (PHP-FPM or Apache) needs `ffi.enable=true` in `php.ini`. Preloading with `opcache.preload` does not give FFI to a web request. You can preload the classes of `src/` to start faster, but the setting must still be `true`. Run a command line program with `php -d ffi.enable=1 example.php`.

## Complete example

Save this as `example.php` in the folder that has `vendor/autoload.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Cosmo\Cosmo;
use RiceMath\Cosmo\CosmoException;
use RiceMath\Cosmo\Measured;
use RiceMath\Cosmo\Params;
use RiceMath\Cosmo\ParamsU;
use RiceMath\Cosmo\Uncertain;

$model = Params::flat(70.0, 0.3);
printf("H(0) = %.1f km/s/Mpc\n", Cosmo::hubbleParameter($model, 0.0));
try {
    Cosmo::comovingDistance($model, -1.0);
} catch (CosmoException $error) {
    echo $error->kind->name, ' field=', $error->field, "\n";
}
printf("Halo radius = %.2f kpc\n", Cosmo::haloRadiusKpc($model, 0.0, 1.0e12, 200.0));
printf("Concentration = %.2f\n", Cosmo::haloConcentration('duffy2008_200c_full_z0_2', 2.0e12, 0.0));
$measured = ParamsU::flat(new Measured(70.0, 1.0), new Measured(0.3, 0.01));
$result = Uncertain::comovingDistance($measured, new Measured(0.5, 0.02));
printf("Distance = %.1f +/- %.1f Mpc, note %d\n", $result->value, $result->stdDev, $result->note);
```

Run it with:

```sh
php -d ffi.enable=1 example.php
```

Output:

```text
H(0) = 70.0 km/s/Mpc
InvalidInput field=z
Halo radius = 206.28 kpc
Concentration = 5.71
Distance = 1888.6 +/- 71.1 Mpc, note 0
```

## Models and errors

`Params` is a readonly class. Its constructor fields are `h0`, `om0`, `ode0`, `tCmb0`, `nEff`, `w0`, `wa`, `kind` and `darkEnergy`, in that order. `h0` is in km/s/Mpc and `tCmb0` is in K. The other real fields have no unit. Use `kind` 0 for a flat model (the library finds `ode0`) or 1 for a curved model. Use `darkEnergy` 0 for Lambda, 1 for a constant `w0`, or 2 for `w0` and `wa`. `Params::flat($h0, $om0)` makes a flat Lambda model without radiation.

Each function takes a `Params` and numbers. The `F32` form of a function does the work in single precision (a C `float`). PHP numbers are doubles, so it rounds your inputs to `float` and returns the result as a PHP float. `Cosmo::model` returns `ModelValues`, a readonly class with `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` and `flat`.

A rejected call throws `CosmoException`. Read these fields:

- `kind`: an `ErrorKind` enum. The cases are `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation`, `Unavailable` and `LoadFailure`.
- `field` and `reason`: the name of the input that failed and the cause.
- `argumentPosition`: the zero-based C argument position, or -1 if there is none.
- `status`: the C status code.
- `detailSet`, `expected`, `found`, `index`, `expectedValue` and `foundValue`: more detail. The bits 1, 2, 4, 8 and 16 of `detailSet` say which of these five values the library set. PHP integers are signed, so a count above 2^63 shows as a negative number.

A failed call does not change the next call. The package keeps no state between calls, except the loaded library.

## Results with a standard deviation

A plain call takes numbers and returns a float. To carry an uncertainty, use the class `Uncertain` with `Measured` inputs. A `Measured` has a `value` and a `stdDev` in the unit of the value. A standard deviation of 0 marks an exact input. A model with measured fields is a `ParamsU`.

`Uncertain::comovingDistance($params, new Measured(0.5, 0.02))` returns a `MeasuredOut`. It has `value` (the same bits as the plain result), `stdDev`, `note` and `noteText`. Read `note` after each call. A call can succeed and still have a note. `note` is 0 when there is nothing to report. A note of kind 1 (`near_limit`) means that the result is valid but an input is near a limit of the method. A note of kind 2 (`unavailable`) means that the value or its deviation is not available, and both are NaN. `noteKind()` gives the kind, and `noteText` gives the text.

`Uncertain::comovingDistancePropagate($params, $value, $stdDev, $corr)` takes the real inputs as one list in the plain order. The model comes first as seven numbers (`h0`, `om0`, `ode0`, `tCmb0`, `nEff`, `w0`, `wa`), then the other inputs. `$stdDev` has one deviation for each input. `$corr` is an optional n by n correlation matrix in row-major order, or null for independent inputs. The `$params` argument gives only `kind` and `darkEnergy`. The result is a `Propagated` with `value`, `stdDev`, `note`, `noteText` and `gradient` (the partial derivatives, in the order of the inputs). A bad deviation throws `BadStdDev`, a bad matrix throws `BadCorrelation`, and a result with no finite uncertainty throws `Unavailable`.

## Functions

The table has one line for each C function. The `F32` forms and the uncertain forms share the line of their plain function. The library has no `bulk` or `batch` call at this time. The sections after the table say in plain words what each function does. The settings block of the C library has no PHP class in this release (the file `not-in-this-package.tsv` names each C function that the package does not wrap, with the reason).

<!-- functions:begin -->

| C function | PHP calls | Uncertain calls | Inputs (unit) | Result (unit) |
| --- | --- | --- | --- | --- |
| `model` | `Cosmo::model`, `Cosmo::modelF32` | none | params (model) | ModelValues (h0 in km/s/Mpc) |
| `e_function` | `Cosmo::eFunction`, `Cosmo::eFunctionF32` | `Uncertain::eFunction`, `Uncertain::eFunctionF32`, `Uncertain::eFunctionPropagate`, `Uncertain::eFunctionPropagateF32` | params (model), redshift z (no unit) | no unit |
| `inv_e_function` | `Cosmo::invEFunction`, `Cosmo::invEFunctionF32` | `Uncertain::invEFunction`, `Uncertain::invEFunctionF32`, `Uncertain::invEFunctionPropagate`, `Uncertain::invEFunctionPropagateF32` | params (model), redshift z (no unit) | no unit |
| `hubble_parameter` | `Cosmo::hubbleParameter`, `Cosmo::hubbleParameterF32` | `Uncertain::hubbleParameter`, `Uncertain::hubbleParameterF32`, `Uncertain::hubbleParameterPropagate`, `Uncertain::hubbleParameterPropagateF32` | params (model), redshift z (no unit) | km/s/Mpc |
| `comoving_distance` | `Cosmo::comovingDistance`, `Cosmo::comovingDistanceF32` | `Uncertain::comovingDistance`, `Uncertain::comovingDistanceF32`, `Uncertain::comovingDistancePropagate`, `Uncertain::comovingDistancePropagateF32` | params (model), redshift z (no unit) | Mpc |
| `luminosity_distance` | `Cosmo::luminosityDistance`, `Cosmo::luminosityDistanceF32` | `Uncertain::luminosityDistance`, `Uncertain::luminosityDistanceF32`, `Uncertain::luminosityDistancePropagate`, `Uncertain::luminosityDistancePropagateF32` | params (model), redshift z (no unit) | Mpc |
| `angular_diameter_distance` | `Cosmo::angularDiameterDistance`, `Cosmo::angularDiameterDistanceF32` | `Uncertain::angularDiameterDistance`, `Uncertain::angularDiameterDistanceF32`, `Uncertain::angularDiameterDistancePropagate`, `Uncertain::angularDiameterDistancePropagateF32` | params (model), redshift z (no unit) | Mpc |
| `omega_matter` | `Cosmo::omegaMatter`, `Cosmo::omegaMatterF32` | `Uncertain::omegaMatter`, `Uncertain::omegaMatterF32`, `Uncertain::omegaMatterPropagate`, `Uncertain::omegaMatterPropagateF32` | params (model), redshift z (no unit) | no unit |
| `omega_dark_energy` | `Cosmo::omegaDarkEnergy`, `Cosmo::omegaDarkEnergyF32` | `Uncertain::omegaDarkEnergy`, `Uncertain::omegaDarkEnergyF32`, `Uncertain::omegaDarkEnergyPropagate`, `Uncertain::omegaDarkEnergyPropagateF32` | params (model), redshift z (no unit) | no unit |
| `omega_photon` | `Cosmo::omegaPhoton`, `Cosmo::omegaPhotonF32` | `Uncertain::omegaPhoton`, `Uncertain::omegaPhotonF32`, `Uncertain::omegaPhotonPropagate`, `Uncertain::omegaPhotonPropagateF32` | params (model), redshift z (no unit) | no unit |
| `omega_neutrino` | `Cosmo::omegaNeutrino`, `Cosmo::omegaNeutrinoF32` | `Uncertain::omegaNeutrino`, `Uncertain::omegaNeutrinoF32`, `Uncertain::omegaNeutrinoPropagate`, `Uncertain::omegaNeutrinoPropagateF32` | params (model), redshift z (no unit) | no unit |
| `omega_curvature` | `Cosmo::omegaCurvature`, `Cosmo::omegaCurvatureF32` | `Uncertain::omegaCurvature`, `Uncertain::omegaCurvatureF32`, `Uncertain::omegaCurvaturePropagate`, `Uncertain::omegaCurvaturePropagateF32` | params (model), redshift z (no unit) | no unit |
| `dark_energy_density_scale` | `Cosmo::darkEnergyDensityScale`, `Cosmo::darkEnergyDensityScaleF32` | `Uncertain::darkEnergyDensityScale`, `Uncertain::darkEnergyDensityScaleF32`, `Uncertain::darkEnergyDensityScalePropagate`, `Uncertain::darkEnergyDensityScalePropagateF32` | params (model), redshift z (no unit) | no unit |
| `dark_energy_w` | `Cosmo::darkEnergyW`, `Cosmo::darkEnergyWF32` | `Uncertain::darkEnergyW`, `Uncertain::darkEnergyWF32`, `Uncertain::darkEnergyWPropagate`, `Uncertain::darkEnergyWPropagateF32` | params (model), redshift z (no unit) | no unit |
| `critical_density` | `Cosmo::criticalDensity`, `Cosmo::criticalDensityF32` | `Uncertain::criticalDensity`, `Uncertain::criticalDensityF32`, `Uncertain::criticalDensityPropagate`, `Uncertain::criticalDensityPropagateF32` | params (model), redshift z (no unit) | kg/m^3 |
| `lookback_time` | `Cosmo::lookbackTime`, `Cosmo::lookbackTimeF32` | `Uncertain::lookbackTime`, `Uncertain::lookbackTimeF32`, `Uncertain::lookbackTimePropagate`, `Uncertain::lookbackTimePropagateF32` | params (model), redshift z (no unit) | Gyr |
| `age` | `Cosmo::age`, `Cosmo::ageF32` | `Uncertain::age`, `Uncertain::ageF32`, `Uncertain::agePropagate`, `Uncertain::agePropagateF32` | params (model), redshift z (no unit) | Gyr |
| `transverse_comoving_distance` | `Cosmo::transverseComovingDistance`, `Cosmo::transverseComovingDistanceF32` | `Uncertain::transverseComovingDistance`, `Uncertain::transverseComovingDistanceF32`, `Uncertain::transverseComovingDistancePropagate`, `Uncertain::transverseComovingDistancePropagateF32` | params (model), redshift z (no unit) | Mpc |
| `comoving_volume` | `Cosmo::comovingVolume`, `Cosmo::comovingVolumeF32` | `Uncertain::comovingVolume`, `Uncertain::comovingVolumeF32`, `Uncertain::comovingVolumePropagate`, `Uncertain::comovingVolumePropagateF32` | params (model), redshift z (no unit) | Mpc^3 |
| `differential_comoving_volume` | `Cosmo::differentialComovingVolume`, `Cosmo::differentialComovingVolumeF32` | `Uncertain::differentialComovingVolume`, `Uncertain::differentialComovingVolumeF32`, `Uncertain::differentialComovingVolumePropagate`, `Uncertain::differentialComovingVolumePropagateF32` | params (model), redshift z (no unit) | Mpc^3 per unit z per sr |
| `distance_modulus` | `Cosmo::distanceModulus`, `Cosmo::distanceModulusF32` | `Uncertain::distanceModulus`, `Uncertain::distanceModulusF32`, `Uncertain::distanceModulusPropagate`, `Uncertain::distanceModulusPropagateF32` | params (model), redshift z (no unit) | mag |
| `proper_kpc_per_arcmin` | `Cosmo::properKpcPerArcmin`, `Cosmo::properKpcPerArcminF32` | `Uncertain::properKpcPerArcmin`, `Uncertain::properKpcPerArcminF32`, `Uncertain::properKpcPerArcminPropagate`, `Uncertain::properKpcPerArcminPropagateF32` | params (model), redshift z (no unit) | kpc/arcmin |
| `comoving_kpc_per_arcmin` | `Cosmo::comovingKpcPerArcmin`, `Cosmo::comovingKpcPerArcminF32` | `Uncertain::comovingKpcPerArcmin`, `Uncertain::comovingKpcPerArcminF32`, `Uncertain::comovingKpcPerArcminPropagate`, `Uncertain::comovingKpcPerArcminPropagateF32` | params (model), redshift z (no unit) | kpc/arcmin |
| `hubble_time` | `Cosmo::hubbleTime`, `Cosmo::hubbleTimeF32` | `Uncertain::hubbleTime`, `Uncertain::hubbleTimeF32`, `Uncertain::hubbleTimePropagate`, `Uncertain::hubbleTimePropagateF32` | params (model) | Gyr |
| `hubble_distance` | `Cosmo::hubbleDistance`, `Cosmo::hubbleDistanceF32` | `Uncertain::hubbleDistance`, `Uncertain::hubbleDistanceF32`, `Uncertain::hubbleDistancePropagate`, `Uncertain::hubbleDistancePropagateF32` | params (model) | Mpc |
| `comoving_distance_between` | `Cosmo::comovingDistanceBetween`, `Cosmo::comovingDistanceBetweenF32` | `Uncertain::comovingDistanceBetween`, `Uncertain::comovingDistanceBetweenF32`, `Uncertain::comovingDistanceBetweenPropagate`, `Uncertain::comovingDistanceBetweenPropagateF32` | params (model), redshift z1 (no unit), redshift z2 (no unit) | Mpc |
| `angular_diameter_distance_between` | `Cosmo::angularDiameterDistanceBetween`, `Cosmo::angularDiameterDistanceBetweenF32` | `Uncertain::angularDiameterDistanceBetween`, `Uncertain::angularDiameterDistanceBetweenF32`, `Uncertain::angularDiameterDistanceBetweenPropagate`, `Uncertain::angularDiameterDistanceBetweenPropagateF32` | params (model), redshift z1 (no unit), redshift z2 (no unit) | Mpc |
| `redshift_at_comoving_distance` | `Cosmo::redshiftAtComovingDistance`, `Cosmo::redshiftAtComovingDistanceF32` | `Uncertain::redshiftAtComovingDistance`, `Uncertain::redshiftAtComovingDistanceF32`, `Uncertain::redshiftAtComovingDistancePropagate`, `Uncertain::redshiftAtComovingDistancePropagateF32` | params (model), value (Mpc) | no unit (redshift) |
| `redshift_at_luminosity_distance` | `Cosmo::redshiftAtLuminosityDistance`, `Cosmo::redshiftAtLuminosityDistanceF32` | `Uncertain::redshiftAtLuminosityDistance`, `Uncertain::redshiftAtLuminosityDistanceF32`, `Uncertain::redshiftAtLuminosityDistancePropagate`, `Uncertain::redshiftAtLuminosityDistancePropagateF32` | params (model), value (Mpc) | no unit (redshift) |
| `redshift_at_distance_modulus` | `Cosmo::redshiftAtDistanceModulus`, `Cosmo::redshiftAtDistanceModulusF32` | `Uncertain::redshiftAtDistanceModulus`, `Uncertain::redshiftAtDistanceModulusF32`, `Uncertain::redshiftAtDistanceModulusPropagate`, `Uncertain::redshiftAtDistanceModulusPropagateF32` | params (model), value (mag) | no unit (redshift) |
| `redshift_at_lookback_time` | `Cosmo::redshiftAtLookbackTime`, `Cosmo::redshiftAtLookbackTimeF32` | `Uncertain::redshiftAtLookbackTime`, `Uncertain::redshiftAtLookbackTimeF32`, `Uncertain::redshiftAtLookbackTimePropagate`, `Uncertain::redshiftAtLookbackTimePropagateF32` | params (model), value (Gyr) | no unit (redshift) |
| `redshift_at_age` | `Cosmo::redshiftAtAge`, `Cosmo::redshiftAtAgeF32` | `Uncertain::redshiftAtAge`, `Uncertain::redshiftAtAgeF32`, `Uncertain::redshiftAtAgePropagate`, `Uncertain::redshiftAtAgePropagateF32` | params (model), value (Gyr) | no unit (redshift) |
| `error_kind` | `Cosmo::errorKind` | none | none | no unit |
| `error_kind_name` | `Cosmo::errorKindName` | none | none | no unit |
| `status_name` | `Cosmo::statusName` | none | none | no unit |
| `version` | `Cosmo::version` | none | none | no unit |
| `growth_factor` | `Cosmo::growthFactor`, `Cosmo::growthFactorF32` | `Uncertain::growthFactor`, `Uncertain::growthFactorF32`, `Uncertain::growthFactorPropagate`, `Uncertain::growthFactorPropagateF32` | params (model), redshift z (no unit) | no unit |
| `growth_rate` | `Cosmo::growthRate`, `Cosmo::growthRateF32` | `Uncertain::growthRate`, `Uncertain::growthRateF32`, `Uncertain::growthRatePropagate`, `Uncertain::growthRatePropagateF32` | params (model), redshift z (no unit) | no unit |
| `particle_horizon` | `Cosmo::particleHorizon`, `Cosmo::particleHorizonF32` | `Uncertain::particleHorizon`, `Uncertain::particleHorizonF32`, `Uncertain::particleHorizonPropagate`, `Uncertain::particleHorizonPropagateF32` | params (model), redshift z (no unit) | Mpc |
| `sound_horizon` | `Cosmo::soundHorizon`, `Cosmo::soundHorizonF32` | `Uncertain::soundHorizon`, `Uncertain::soundHorizonF32`, `Uncertain::soundHorizonPropagate`, `Uncertain::soundHorizonPropagateF32` | params (model), ob0 (no unit), redshift z (no unit) | Mpc |
| `comoving_volume_between` | `Cosmo::comovingVolumeBetween`, `Cosmo::comovingVolumeBetweenF32` | `Uncertain::comovingVolumeBetween`, `Uncertain::comovingVolumeBetweenF32`, `Uncertain::comovingVolumeBetweenPropagate`, `Uncertain::comovingVolumeBetweenPropagateF32` | params (model), redshift z1 (no unit), redshift z2 (no unit) | Mpc^3 |
| `power_spectrum_eh98` | `Cosmo::powerSpectrumEh98`, `Cosmo::powerSpectrumEh98F32` | `Uncertain::powerSpectrumEh98`, `Uncertain::powerSpectrumEh98F32`, `Uncertain::powerSpectrumEh98Propagate`, `Uncertain::powerSpectrumEh98PropagateF32` | params (model), k (h/Mpc), redshift z (no unit), n_s (no unit), amplitude ((Mpc/h)^(3+n_s)), omega_b (no unit), t_cmb (K) | (Mpc/h)^3 |
| `sigma8_from_amplitude` | `Cosmo::sigma8FromAmplitude`, `Cosmo::sigma8FromAmplitudeF32` | `Uncertain::sigma8FromAmplitude`, `Uncertain::sigma8FromAmplitudeF32`, `Uncertain::sigma8FromAmplitudePropagate`, `Uncertain::sigma8FromAmplitudePropagateF32` | params (model), n_s (no unit), amplitude ((Mpc/h)^(3+n_s)), omega_b (no unit), t_cmb (K) | no unit |
| `amplitude_from_sigma8` | `Cosmo::amplitudeFromSigma8`, `Cosmo::amplitudeFromSigma8F32` | `Uncertain::amplitudeFromSigma8`, `Uncertain::amplitudeFromSigma8F32`, `Uncertain::amplitudeFromSigma8Propagate`, `Uncertain::amplitudeFromSigma8PropagateF32` | params (model), n_s (no unit), sigma8 (no unit), omega_b (no unit), t_cmb (K) | (Mpc/h)^(3+n_s) |
| `transfer_eh98` | `Cosmo::transferEh98`, `Cosmo::transferEh98F32` | `Uncertain::transferEh98`, `Uncertain::transferEh98F32`, `Uncertain::transferEh98Propagate`, `Uncertain::transferEh98PropagateF32` | k (h/Mpc), omega_m (no unit), omega_b (no unit), h (no unit), t_cmb (K) | no unit |
| `transfer_eh98_nowiggle` | `Cosmo::transferEh98Nowiggle`, `Cosmo::transferEh98NowiggleF32` | `Uncertain::transferEh98Nowiggle`, `Uncertain::transferEh98NowiggleF32`, `Uncertain::transferEh98NowigglePropagate`, `Uncertain::transferEh98NowigglePropagateF32` | k (h/Mpc), omega_m (no unit), omega_b (no unit), h (no unit), t_cmb (K) | no unit |
| `recombination_redshift_hs96` | `Cosmo::recombinationRedshiftHs96`, `Cosmo::recombinationRedshiftHs96F32` | `Uncertain::recombinationRedshiftHs96`, `Uncertain::recombinationRedshiftHs96F32`, `Uncertain::recombinationRedshiftHs96Propagate`, `Uncertain::recombinationRedshiftHs96PropagateF32` | baryon_h2 (no unit), matter_h2 (no unit) | no unit |
| `drag_redshift_eh98` | `Cosmo::dragRedshiftEh98`, `Cosmo::dragRedshiftEh98F32` | `Uncertain::dragRedshiftEh98`, `Uncertain::dragRedshiftEh98F32`, `Uncertain::dragRedshiftEh98Propagate`, `Uncertain::dragRedshiftEh98PropagateF32` | baryon_h2 (no unit), matter_h2 (no unit) | no unit |
| `proper_kpc_per_arcsec` | `Cosmo::properKpcPerArcsec`, `Cosmo::properKpcPerArcsecF32` | none | params (model), redshift z (no unit) | kpc/arcsec |
| `lookback_time_between` | `Cosmo::lookbackTimeBetween`, `Cosmo::lookbackTimeBetweenF32` | none | params (model), redshift z1 (no unit), redshift z2 (no unit) | Gyr |
| `survey_comoving_volume` | `Cosmo::surveyComovingVolume`, `Cosmo::surveyComovingVolumeF32` | none | params (model), redshift z1 (no unit), redshift z2 (no unit), area_deg2 (square degrees) | Mpc^3 |
| `virial_overdensity_bn98` | `Cosmo::virialOverdensityBn98`, `Cosmo::virialOverdensityBn98F32` | none | params (model), redshift z (no unit) | no unit |
| `halo_radius_kpc` | `Cosmo::haloRadiusKpc`, `Cosmo::haloRadiusKpcF32` | none | params (model), redshift z (no unit), mass_msun (solar masses), overdensity (relative to critical) | kpc |
| `halo_mass_msun` | `Cosmo::haloMassMsun`, `Cosmo::haloMassMsunF32` | none | params (model), redshift z (no unit), radius_kpc (kpc), overdensity (relative to critical) | solar masses |
| `luminosity_erg_s` | `Cosmo::luminosityErgS` | none | params (model), redshift z (no unit), flux_erg_s_cm2 (erg/s/cm^2) | erg/s |
| `flux_erg_s_cm2` | `Cosmo::fluxErgSCm2` | none | params (model), redshift z (no unit), luminosity_erg_s (erg/s) | erg/s/cm^2 |
| `band_luminosity_erg_s` | `Cosmo::bandLuminosityErgS` | none | params (model), redshift z (no unit), flux_erg_s_cm2 (erg/s/cm^2), photon_index (no unit) | erg/s |
| `nfw_density_msun_kpc3` | `Cosmo::nfwDensityMsunKpc3`, `Cosmo::nfwDensityMsunKpc3F32` | none | mass_msun (solar masses), radius_kpc (kpc), concentration (no unit), r_kpc (kpc) | solar masses/kpc^3 |
| `nfw_enclosed_mass_msun` | `Cosmo::nfwEnclosedMassMsun`, `Cosmo::nfwEnclosedMassMsunF32` | none | mass_msun (solar masses), radius_kpc (kpc), concentration (no unit), r_kpc (kpc) | solar masses |
| `nfw_circular_velocity_km_s` | `Cosmo::nfwCircularVelocityKmS`, `Cosmo::nfwCircularVelocityKmSF32` | none | mass_msun (solar masses), radius_kpc (kpc), concentration (no unit), r_kpc (kpc) | km/s |
| `nfw_potential_km2_s2` | `Cosmo::nfwPotentialKm2S2`, `Cosmo::nfwPotentialKm2S2F32` | none | mass_msun (solar masses), radius_kpc (kpc), concentration (no unit), r_kpc (kpc) | km^2/s^2 |
| `nfw_convert_concentration` | `Cosmo::nfwConvertConcentration`, `Cosmo::nfwConvertConcentrationF32` | none | concentration (no unit), overdensity_from (no unit), overdensity_to (no unit) | no unit |
| `halo_concentration` | `Cosmo::haloConcentration`, `Cosmo::haloConcentrationF32` | none | key (text), mass_msun_per_h (solar masses/h), redshift z (no unit) | no unit |
| `halo_multiplicity` | `Cosmo::haloMultiplicity`, `Cosmo::haloMultiplicityF32` | none | key (text), sigma (no unit), redshift z (no unit) | no unit |
| `set_count` | `Cosmo::setCount` | none | none | no unit |
| `set_params` | `Cosmo::setParams` | none | key (text), use_radiation (0 or 1) | Params |
| `note_text` | `Cosmo::noteText` | none | none | no unit |

### model

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::model`. C functions: `rm_cosmo_model`.

### e_function

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

PHP: `Cosmo::eFunction`. C functions: `rm_cosmo_e_function`.

### inv_e_function

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

PHP: `Cosmo::invEFunction`. C functions: `rm_cosmo_inv_e_function`.

### hubble_parameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

PHP: `Cosmo::hubbleParameter`. C functions: `rm_cosmo_hubble_parameter`.

### comoving_distance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

PHP: `Cosmo::comovingDistance`. C functions: `rm_cosmo_comoving_distance`.

### luminosity_distance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

PHP: `Cosmo::luminosityDistance`. C functions: `rm_cosmo_luminosity_distance`.

### angular_diameter_distance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

PHP: `Cosmo::angularDiameterDistance`. C functions: `rm_cosmo_angular_diameter_distance`.

### omega_matter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

PHP: `Cosmo::omegaMatter`. C functions: `rm_cosmo_omega_matter`.

### omega_dark_energy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

PHP: `Cosmo::omegaDarkEnergy`. C functions: `rm_cosmo_omega_dark_energy`.

### omega_photon

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

PHP: `Cosmo::omegaPhoton`. C functions: `rm_cosmo_omega_photon`.

### omega_neutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

PHP: `Cosmo::omegaNeutrino`. C functions: `rm_cosmo_omega_neutrino`.

### omega_curvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

PHP: `Cosmo::omegaCurvature`. C functions: `rm_cosmo_omega_curvature`.

### dark_energy_density_scale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

PHP: `Cosmo::darkEnergyDensityScale`. C functions: `rm_cosmo_dark_energy_density_scale`.

### dark_energy_w

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

PHP: `Cosmo::darkEnergyW`. C functions: `rm_cosmo_dark_energy_w`.

### critical_density

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

PHP: `Cosmo::criticalDensity`. C functions: `rm_cosmo_critical_density`.

### lookback_time

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

PHP: `Cosmo::lookbackTime`. C functions: `rm_cosmo_lookback_time`.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

PHP: `Cosmo::age`. C functions: `rm_cosmo_age`.

### transverse_comoving_distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

PHP: `Cosmo::transverseComovingDistance`. C functions: `rm_cosmo_transverse_comoving_distance`.

### comoving_volume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

PHP: `Cosmo::comovingVolume`. C functions: `rm_cosmo_comoving_volume`.

### differential_comoving_volume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

PHP: `Cosmo::differentialComovingVolume`. C functions: `rm_cosmo_differential_comoving_volume`.

### distance_modulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

PHP: `Cosmo::distanceModulus`. C functions: `rm_cosmo_distance_modulus`.

### proper_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

PHP: `Cosmo::properKpcPerArcmin`. C functions: `rm_cosmo_proper_kpc_per_arcmin`.

### comoving_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

PHP: `Cosmo::comovingKpcPerArcmin`. C functions: `rm_cosmo_comoving_kpc_per_arcmin`.

### hubble_time

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

PHP: `Cosmo::hubbleTime`. C functions: `rm_cosmo_hubble_time`.

### hubble_distance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

PHP: `Cosmo::hubbleDistance`. C functions: `rm_cosmo_hubble_distance`.

### comoving_distance_between

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

PHP: `Cosmo::comovingDistanceBetween`. C functions: `rm_cosmo_comoving_distance_between`.

### angular_diameter_distance_between

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

PHP: `Cosmo::angularDiameterDistanceBetween`. C functions: `rm_cosmo_angular_diameter_distance_between`.

### redshift_at_comoving_distance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

PHP: `Cosmo::redshiftAtComovingDistance`. C functions: `rm_cosmo_redshift_at_comoving_distance`.

### redshift_at_luminosity_distance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

PHP: `Cosmo::redshiftAtLuminosityDistance`. C functions: `rm_cosmo_redshift_at_luminosity_distance`.

### redshift_at_distance_modulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

PHP: `Cosmo::redshiftAtDistanceModulus`. C functions: `rm_cosmo_redshift_at_distance_modulus`.

### redshift_at_lookback_time

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

PHP: `Cosmo::redshiftAtLookbackTime`. C functions: `rm_cosmo_redshift_at_lookback_time`.

### redshift_at_age

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

PHP: `Cosmo::redshiftAtAge`. C functions: `rm_cosmo_redshift_at_age`.

### error_kind

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::errorKind`. C functions: `rm_cosmo_error_kind`.

### error_kind_name

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::errorKindName`. C functions: `rm_cosmo_error_kind_name`.

### status_name

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::statusName`. C functions: `rm_cosmo_status_name`.

### version

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::version`. C functions: `rm_cosmo_version`.

### growth_factor

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::growthFactor`. C functions: `rm_cosmo_growth_factor`.

### growth_rate

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::growthRate`. C functions: `rm_cosmo_growth_rate`.

### particle_horizon

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::particleHorizon`. C functions: `rm_cosmo_particle_horizon`.

### sound_horizon

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::soundHorizon`. C functions: `rm_cosmo_sound_horizon`.

### comoving_volume_between

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::comovingVolumeBetween`. C functions: `rm_cosmo_comoving_volume_between`.

### power_spectrum_eh98

**In plain words:** Tells you how strongly matter clumps at a given size scale and redshift. Use it to compare a model with galaxy surveys.

PHP: `Cosmo::powerSpectrumEh98`. C functions: `rm_cosmo_power_spectrum_eh98`.

### sigma8_from_amplitude

**In plain words:** Tells you how lumpy matter is inside spheres of 8 Mpc/h, for a given amplitude. Use it to check the amplitude against the usual sigma8 number.

PHP: `Cosmo::sigma8FromAmplitude`. C functions: `rm_cosmo_sigma8_from_amplitude`.

### amplitude_from_sigma8

**In plain words:** Tells you which amplitude gives a chosen sigma8. Use it to fix the size of the power spectrum from a measured sigma8.

PHP: `Cosmo::amplitudeFromSigma8`. C functions: `rm_cosmo_amplitude_from_sigma8`.

### transfer_eh98

**In plain words:** Tells you how early pressure and gravity changed the strength of matter clumping across scales, including baryon oscillations.

PHP: `Cosmo::transferEh98`. C functions: `rm_cosmo_transfer_eh98`.

### transfer_eh98_nowiggle

**In plain words:** Tells you the smooth change in matter clumping across scales, with the baryon oscillations removed.

PHP: `Cosmo::transferEh98Nowiggle`. C functions: `rm_cosmo_transfer_eh98_nowiggle`.

### recombination_redshift_hs96

**In plain words:** Estimates when the oldest freely travelling light was last scattered.

PHP: `Cosmo::recombinationRedshiftHs96`. C functions: `rm_cosmo_recombination_redshift_hs96`.

### drag_redshift_eh98

**In plain words:** Estimates when matter stops being dragged along by light.

PHP: `Cosmo::dragRedshiftEh98`. C functions: `rm_cosmo_drag_redshift_eh98`.

### proper_kpc_per_arcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

PHP: `Cosmo::properKpcPerArcsec`. C functions: `rm_cosmo_proper_kpc_per_arcsec`.

### lookback_time_between

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

PHP: `Cosmo::lookbackTimeBetween`. C functions: `rm_cosmo_lookback_time_between`.

### survey_comoving_volume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

PHP: `Cosmo::surveyComovingVolume`. C functions: `rm_cosmo_survey_comoving_volume`.

### virial_overdensity_bn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

PHP: `Cosmo::virialOverdensityBn98`. C functions: `rm_cosmo_virial_overdensity_bn98`.

### halo_radius_kpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

PHP: `Cosmo::haloRadiusKpc`. C functions: `rm_cosmo_halo_radius_kpc`.

### halo_mass_msun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

PHP: `Cosmo::haloMassMsun`. C functions: `rm_cosmo_halo_mass_msun`.

### luminosity_erg_s

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

PHP: `Cosmo::luminosityErgS`. C functions: `rm_cosmo_luminosity_erg_s`.

### flux_erg_s_cm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

PHP: `Cosmo::fluxErgSCm2`. C functions: `rm_cosmo_flux_erg_s_cm2`.

### band_luminosity_erg_s

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

PHP: `Cosmo::bandLuminosityErgS`. C functions: `rm_cosmo_band_luminosity_erg_s`.

### nfw_density_msun_kpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

PHP: `Cosmo::nfwDensityMsunKpc3`. C functions: `rm_cosmo_nfw_density_msun_kpc3`.

### nfw_enclosed_mass_msun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

PHP: `Cosmo::nfwEnclosedMassMsun`. C functions: `rm_cosmo_nfw_enclosed_mass_msun`.

### nfw_circular_velocity_km_s

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

PHP: `Cosmo::nfwCircularVelocityKmS`. C functions: `rm_cosmo_nfw_circular_velocity_km_s`.

### nfw_potential_km2_s2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

PHP: `Cosmo::nfwPotentialKm2S2`. C functions: `rm_cosmo_nfw_potential_km2_s2`.

### nfw_convert_concentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

PHP: `Cosmo::nfwConvertConcentration`. C functions: `rm_cosmo_nfw_convert_concentration`.

### halo_concentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

PHP: `Cosmo::haloConcentration`. C functions: `rm_cosmo_halo_concentration`.

### halo_multiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

PHP: `Cosmo::haloMultiplicity`. C functions: `rm_cosmo_halo_multiplicity`.

### set_count

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::setCount`. C functions: `rm_cosmo_set_count`.

### set_params

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::setParams`. C functions: `rm_cosmo_set_params`.

### note_text

**In plain words:** Calls the C function of this name.

PHP: `Cosmo::noteText`. C functions: `rm_cosmo_note_text`.

Each function above also has an uncertain form in the table.

Not in this language: age_propagate, age_u, amplitude_from_sigma8_propagate, amplitude_from_sigma8_u, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, angular_diameter_distance_propagate, angular_diameter_distance_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_distance_propagate, comoving_distance_u, comoving_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_volume_between_propagate, comoving_volume_between_u, comoving_volume_propagate, comoving_volume_u, critical_density_propagate, critical_density_u, dark_energy_density_scale_propagate, dark_energy_density_scale_u, dark_energy_w_propagate, dark_energy_w_u, differential_comoving_volume_propagate, differential_comoving_volume_u, distance_modulus_propagate, distance_modulus_u, drag_redshift_eh98_propagate, drag_redshift_eh98_u, e_function_propagate, e_function_u, growth_factor_propagate, growth_factor_u, growth_rate_propagate, growth_rate_u, hubble_distance_propagate, hubble_distance_u, hubble_parameter_propagate, hubble_parameter_u, hubble_time_propagate, hubble_time_u, inv_e_function_propagate, inv_e_function_u, lookback_time_propagate, lookback_time_u, luminosity_distance_propagate, luminosity_distance_u, omega_curvature_propagate, omega_curvature_u, omega_dark_energy_propagate, omega_dark_energy_u, omega_matter_propagate, omega_matter_u, omega_neutrino_propagate, omega_neutrino_u, omega_photon_propagate, omega_photon_u, particle_horizon_propagate, particle_horizon_u, power_spectrum_eh98_propagate, power_spectrum_eh98_u, proper_kpc_per_arcmin_propagate, proper_kpc_per_arcmin_u, recombination_redshift_hs96_propagate, recombination_redshift_hs96_u, redshift_at_age_propagate, redshift_at_age_u, redshift_at_comoving_distance_propagate, redshift_at_comoving_distance_u, redshift_at_distance_modulus_propagate, redshift_at_distance_modulus_u, redshift_at_lookback_time_propagate, redshift_at_lookback_time_u, redshift_at_luminosity_distance_propagate, redshift_at_luminosity_distance_u, sigma8_from_amplitude_propagate, sigma8_from_amplitude_u, sound_horizon_propagate, sound_horizon_u, transfer_eh98_nowiggle_propagate, transfer_eh98_nowiggle_u, transfer_eh98_propagate, transfer_eh98_u, transverse_comoving_distance_propagate, transverse_comoving_distance_u

<!-- functions:end -->

## Release notes

No release yet. This first version of the PHP package matches the C library version 0.1.2.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
