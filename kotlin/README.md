# Kotlin cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`com.ricemath.cosmo.kotlin` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it. It is a thin layer over the [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) classes: it adds named and default arguments and results with field names, and it does no calculation of its own.

## Install

Use a desktop or server JVM, Java 22 or later. The package does not run on Android. It has no dependency except the Kotlin standard library. If the registry does not have this version, build it from the source folder in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-cosmo-capi`
2. Compile the Java classes: `javac --release 22 -d build/java $(find java/src/main/java -name '*.java')`
3. Compile the Kotlin layer: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin $(find kotlin/src/main/kotlin -name '*.kt')`
4. Run your program with `build/java`, `build/kotlin` and `kotlin-stdlib.jar` on the class path, with `--enable-native-access=ALL-UNNAMED` and with `-Dricemath.cosmo.lib=<full path of the C library in target/release/>`.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.cosmo.kotlin.CosmoException
import com.ricemath.cosmo.kotlin.comovingDistance
import com.ricemath.cosmo.kotlin.flatParams
import com.ricemath.cosmo.kotlin.hubbleParameter
import com.ricemath.cosmo.kotlin.measured
import com.ricemath.cosmo.kotlin.toEstimate
import java.util.Locale

fun main() {
    val model = flatParams(h0 = 70.0, om0 = 0.3)
    println("H(0) = %.1f km/s/Mpc".format(Locale.ROOT, hubbleParameter(model, z = 0.0)))
    try {
        comovingDistance(model, z = -1.0)
    } catch (error: CosmoException) {
        println("${error.kind} field=${error.field}")
    }
    val distance = comovingDistance(model, measured(value = 0.5, stdDev = 0.02)).toEstimate()
    println("D = %.1f +/- %.1f Mpc".format(Locale.ROOT, distance.value, distance.stdDev))
    println("warnings = ${distance.warnings}")
}
```

On Linux, compile and run it from the root of this repository, after the steps of Install, with:

```sh
kotlinc -jvm-target 22 -cp build/java:build/kotlin Example.kt -d build/example
java --enable-native-access=ALL-UNNAMED -Dricemath.cosmo.lib="$PWD/target/release/libricemath_cosmo_capi.so" -cp build/java:build/kotlin:build/example:kotlin-stdlib.jar ExampleKt
```

Output:

```text
H(0) = 70.0 km/s/Mpc
INVALID_INPUT field=z
D = 1888.6 +/- 65.5 Mpc
warnings = []
```

## Errors

A call that fails throws `CosmoException`. It has `kind` (the category, for example `INVALID_INPUT`), `field` (the name of the input that is wrong) and `reason` (a sentence). A new call after an error works as usual. A Kotlin program catches it with `try` and `catch (error: CosmoException)`.

## Results with a standard deviation

Give `measured(value, stdDev)` in the place of a plain input. The call returns an `Uncertain` result. `toEstimate()` reads it as an `Estimate` with the fields `value`, `stdDev`, `gradient` and `warnings`. The value is the same as the value of the plain call. A warning such as `near_limit` means that an input is close to its limit. When an output has no valid standard deviation, `toEstimate()` throws `CosmoException` and `estimateOrNull()` returns null. The `...Propagate` functions take arrays of values and standard deviations, and an optional correlation matrix.

## Functions

Each function has a form for `Params` with `Double` and a form for `ParamsF32` with `Float`. The uncertain form takes `Measured` inputs and returns `Uncertain`. All three forms are in one line. A function that takes `Settings` has a last argument of that type.

<!-- functions:begin -->
| Function | Inputs | Result | C names without `rm_cosmo_` |
| --- | --- | --- | --- |
| `model` | `params`; none | checked model values | `model`, `model_f32` |
| `eFunction` | `params`; `z`: the redshift, no unit. | A number with no unit. | `e_function`, `e_function_f32`, `e_function_f32_u`, `e_function_u` |
| `invEFunction` | `params`; `z`: the redshift, no unit. | A number with no unit. | `inv_e_function`, `inv_e_function_f32`, `inv_e_function_f32_u`, `inv_e_function_u` |
| `hubbleParameter` | `params`; `z`: the redshift, no unit. | The Hubble parameter in km/s/Mpc. | `hubble_parameter`, `hubble_parameter_f32`, `hubble_parameter_f32_u`, `hubble_parameter_u` |
| `comovingDistance` | `params`; `z`: the redshift, no unit. | The comoving distance in Mpc. | `comoving_distance`, `comoving_distance_f32`, `comoving_distance_f32_u`, `comoving_distance_u`, `settings_comoving_distance` |
| `luminosityDistance` | `params`; `z`: the redshift, no unit. | The luminosity distance in Mpc. | `luminosity_distance`, `luminosity_distance_f32`, `luminosity_distance_f32_u`, `luminosity_distance_u`, `settings_luminosity_distance` |
| `angularDiameterDistance` | `params`; `z`: the redshift, no unit. | The angular diameter distance in Mpc. | `angular_diameter_distance`, `angular_diameter_distance_f32`, `angular_diameter_distance_f32_u`, `angular_diameter_distance_u`, `settings_angular_diameter_distance` |
| `omegaMatter` | `params`; `z`: the redshift, no unit. | A fraction with no unit. | `omega_matter`, `omega_matter_f32`, `omega_matter_f32_u`, `omega_matter_u` |
| `omegaDarkEnergy` | `params`; `z`: the redshift, no unit. | A fraction with no unit. | `omega_dark_energy`, `omega_dark_energy_f32`, `omega_dark_energy_f32_u`, `omega_dark_energy_u` |
| `omegaPhoton` | `params`; `z`: the redshift, no unit. | A fraction with no unit. | `omega_photon`, `omega_photon_f32`, `omega_photon_f32_u`, `omega_photon_u` |
| `omegaNeutrino` | `params`; `z`: the redshift, no unit. | A fraction with no unit. | `omega_neutrino`, `omega_neutrino_f32`, `omega_neutrino_f32_u`, `omega_neutrino_u` |
| `omegaCurvature` | `params`; `z`: the redshift, no unit. | A fraction with no unit. | `omega_curvature`, `omega_curvature_f32`, `omega_curvature_f32_u`, `omega_curvature_u` |
| `darkEnergyDensityScale` | `params`; `z`: the redshift, no unit. | A number with no unit. | `dark_energy_density_scale`, `dark_energy_density_scale_f32`, `dark_energy_density_scale_f32_u`, `dark_energy_density_scale_u` |
| `darkEnergyW` | `params`; `z`: the redshift, no unit. | The value of `w`, with no unit. | `dark_energy_w`, `dark_energy_w_f32`, `dark_energy_w_f32_u`, `dark_energy_w_u` |
| `criticalDensity` | `params`; `z`: the redshift, no unit. | The critical density in kg/m^3. | `critical_density`, `critical_density_f32`, `critical_density_f32_u`, `critical_density_u` |
| `lookbackTime` | `params`; `z`: the redshift, no unit. | The lookback time in Gyr. | `lookback_time`, `lookback_time_f32`, `lookback_time_f32_u`, `lookback_time_u`, `settings_lookback_time` |
| `age` | `params`; `z`: the redshift, no unit. | The age in Gyr. | `age`, `age_f32`, `age_f32_u`, `age_u`, `settings_age` |
| `transverseComovingDistance` | `params`; `z`: the redshift, no unit. | The transverse comoving distance in Mpc. | `transverse_comoving_distance`, `transverse_comoving_distance_f32`, `transverse_comoving_distance_f32_u`, `transverse_comoving_distance_u` |
| `comovingVolume` | `params`; `z`: the redshift, no unit. | The comoving volume in Mpc^3. | `comoving_volume`, `comoving_volume_f32`, `comoving_volume_f32_u`, `comoving_volume_u` |
| `differentialComovingVolume` | `params`; `z`: the redshift, no unit. | The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area). | `differential_comoving_volume`, `differential_comoving_volume_f32`, `differential_comoving_volume_f32_u`, `differential_comoving_volume_u` |
| `distanceModulus` | `params`; `z`: the redshift, no unit. | The distance modulus in magnitudes. | `distance_modulus`, `distance_modulus_f32`, `distance_modulus_f32_u`, `distance_modulus_u`, `settings_distance_modulus` |
| `properKpcPerArcmin` | `params`; `z`: the redshift, no unit. | A length in kpc for each arcminute, at the time of emission. | `proper_kpc_per_arcmin`, `proper_kpc_per_arcmin_f32`, `proper_kpc_per_arcmin_f32_u`, `proper_kpc_per_arcmin_u` |
| `comovingKpcPerArcmin` | `params`; `z`: the redshift, no unit. | A length in comoving kpc for each arcminute. | `comoving_kpc_per_arcmin`, `comoving_kpc_per_arcmin_f32`, `comoving_kpc_per_arcmin_f32_u`, `comoving_kpc_per_arcmin_u` |
| `hubbleTime` | `params`; none | The Hubble time in Gyr (one Gyr is one billion years). | `hubble_time`, `hubble_time_f32`, `hubble_time_f32_u`, `hubble_time_u` |
| `hubbleDistance` | `params`; none | The Hubble distance in Mpc. | `hubble_distance`, `hubble_distance_f32`, `hubble_distance_f32_u`, `hubble_distance_u` |
| `comovingDistanceBetween` | `params`; `z1`: dimensionless redshift; `z2`: dimensionless redshift | The comoving distance between the two redshifts in Mpc. | `comoving_distance_between`, `comoving_distance_between_f32`, `comoving_distance_between_f32_u`, `comoving_distance_between_u` |
| `angularDiameterDistanceBetween` | `params`; `z1`: dimensionless redshift; `z2`: dimensionless redshift | The angular diameter distance in Mpc. | `angular_diameter_distance_between`, `angular_diameter_distance_between_f32`, `angular_diameter_distance_between_f32_u`, `angular_diameter_distance_between_u` |
| `redshiftAtComovingDistance` | `params`; `value`: the comoving distance in Mpc. | The redshift, no unit. | `redshift_at_comoving_distance`, `redshift_at_comoving_distance_f32`, `redshift_at_comoving_distance_f32_u`, `redshift_at_comoving_distance_u` |
| `redshiftAtLuminosityDistance` | `params`; `value`: the luminosity distance in Mpc. | The redshift, no unit. | `redshift_at_luminosity_distance`, `redshift_at_luminosity_distance_f32`, `redshift_at_luminosity_distance_f32_u`, `redshift_at_luminosity_distance_u` |
| `redshiftAtDistanceModulus` | `params`; `value`: the distance modulus in magnitudes. | The redshift, no unit. | `redshift_at_distance_modulus`, `redshift_at_distance_modulus_f32`, `redshift_at_distance_modulus_f32_u`, `redshift_at_distance_modulus_u` |
| `redshiftAtLookbackTime` | `params`; `value`: the lookback time in Gyr. | The redshift, no unit. | `redshift_at_lookback_time`, `redshift_at_lookback_time_f32`, `redshift_at_lookback_time_f32_u`, `redshift_at_lookback_time_u` |
| `redshiftAtAge` | `params`; `value`: the age in Gyr. | The redshift, no unit. | `redshift_at_age`, `redshift_at_age_f32`, `redshift_at_age_f32_u`, `redshift_at_age_u` |
| `growthFactor` | `params`; `z`: dimensionless redshift | computed value in the units documented on the user page | `growth_factor`, `growth_factor_f32`, `growth_factor_f32_u`, `growth_factor_u` |
| `growthRate` | `params`; `z`: dimensionless redshift | computed value in the units documented on the user page | `growth_rate`, `growth_rate_f32`, `growth_rate_f32_u`, `growth_rate_u` |
| `particleHorizon` | `params`; `z`: dimensionless redshift | computed value in the units documented on the user page | `particle_horizon`, `particle_horizon_f32`, `particle_horizon_f32_u`, `particle_horizon_u` |
| `soundHorizon` | `params`; `ob0`: baryon density fraction; `z`: dimensionless redshift | computed value in the units documented on the user page | `sound_horizon`, `sound_horizon_f32`, `sound_horizon_f32_u`, `sound_horizon_u` |
| `comovingVolumeBetween` | `params`; `z1`: dimensionless redshift; `z2`: dimensionless redshift | computed value in the units documented on the user page | `comoving_volume_between`, `comoving_volume_between_f32`, `comoving_volume_between_f32_u`, `comoving_volume_between_u` |
| `powerSpectrumEh98` | `params`; `k`: the wave number in h/Mpc.; `z`: the redshift, no unit.; `nS`: the spectral index, no unit.; `amplitude`: the amplitude in (Mpc/h)^(3 + n_s).; `omegaB`: the baryon density fraction, no unit.; `tCmb`: the temperature of the background light in kelvin. | The linear matter power spectrum in (Mpc/h)^3. | `power_spectrum_eh98`, `power_spectrum_eh98_f32`, `power_spectrum_eh98_f32_u`, `power_spectrum_eh98_u` |
| `sigma8FromAmplitude` | `params`; `nS`: the spectral index, no unit.; `amplitude`: the amplitude in (Mpc/h)^(3 + n_s).; `omegaB`: the baryon density fraction, no unit.; `tCmb`: the temperature of the background light in kelvin. | sigma8, no unit. | `sigma8_from_amplitude`, `sigma8_from_amplitude_f32`, `sigma8_from_amplitude_f32_u`, `sigma8_from_amplitude_u` |
| `amplitudeFromSigma8` | `params`; `nS`: the spectral index, no unit.; `sigma8`: the target sigma8, no unit.; `omegaB`: the baryon density fraction, no unit.; `tCmb`: the temperature of the background light in kelvin. | The amplitude in (Mpc/h)^(3 + n_s). | `amplitude_from_sigma8`, `amplitude_from_sigma8_f32`, `amplitude_from_sigma8_f32_u`, `amplitude_from_sigma8_u` |
| `transferEh98` | `params`; `k`: wave number in h/Mpc; `omegaM`: matter density fraction; `omegaB`: baryon density fraction; `h`: dimensionless Hubble parameter; `tCmb`: CMB temperature in K | A dimensionless transfer function, tending to 1 at small `k`. | `transfer_eh98`, `transfer_eh98_f32`, `transfer_eh98_f32_u`, `transfer_eh98_u` |
| `transferEh98Nowiggle` | `params`; `k`: wave number in h/Mpc; `omegaM`: matter density fraction; `omegaB`: baryon density fraction; `h`: dimensionless Hubble parameter; `tCmb`: CMB temperature in K | A dimensionless smooth transfer function, tending to 1 at small `k`. | `transfer_eh98_nowiggle`, `transfer_eh98_nowiggle_f32`, `transfer_eh98_nowiggle_f32_u`, `transfer_eh98_nowiggle_u` |
| `recombinationRedshiftHs96` | `params`; `baryonH2`: physical baryon density Omega_b h^2; `matterH2`: physical matter density Omega_m h^2 | A unitless last-scattering redshift. | `recombination_redshift_hs96`, `recombination_redshift_hs96_f32`, `recombination_redshift_hs96_f32_u`, `recombination_redshift_hs96_u` |
| `dragRedshiftEh98` | `params`; `baryonH2`: physical baryon density Omega_b h^2; `matterH2`: physical matter density Omega_m h^2 | A unitless baryon-drag redshift. | `drag_redshift_eh98`, `drag_redshift_eh98_f32`, `drag_redshift_eh98_f32_u`, `drag_redshift_eh98_u` |
| `eFunctionPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `e_function_propagate`, `e_function_propagate_f32` |
| `invEFunctionPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `inv_e_function_propagate`, `inv_e_function_propagate_f32` |
| `hubbleParameterPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `hubble_parameter_propagate`, `hubble_parameter_propagate_f32` |
| `comovingDistancePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `comoving_distance_propagate`, `comoving_distance_propagate_f32` |
| `luminosityDistancePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `luminosity_distance_propagate`, `luminosity_distance_propagate_f32` |
| `angularDiameterDistancePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `angular_diameter_distance_propagate`, `angular_diameter_distance_propagate_f32` |
| `omegaMatterPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `omega_matter_propagate`, `omega_matter_propagate_f32` |
| `omegaDarkEnergyPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `omega_dark_energy_propagate`, `omega_dark_energy_propagate_f32` |
| `omegaPhotonPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `omega_photon_propagate`, `omega_photon_propagate_f32` |
| `omegaNeutrinoPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `omega_neutrino_propagate`, `omega_neutrino_propagate_f32` |
| `omegaCurvaturePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `omega_curvature_propagate`, `omega_curvature_propagate_f32` |
| `darkEnergyDensityScalePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `dark_energy_density_scale_propagate`, `dark_energy_density_scale_propagate_f32` |
| `darkEnergyWPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `dark_energy_w_propagate`, `dark_energy_w_propagate_f32` |
| `criticalDensityPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `critical_density_propagate`, `critical_density_propagate_f32` |
| `lookbackTimePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `lookback_time_propagate`, `lookback_time_propagate_f32` |
| `agePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `age_propagate`, `age_propagate_f32` |
| `transverseComovingDistancePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `transverse_comoving_distance_propagate`, `transverse_comoving_distance_propagate_f32` |
| `comovingVolumePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `comoving_volume_propagate`, `comoving_volume_propagate_f32` |
| `differentialComovingVolumePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `differential_comoving_volume_propagate`, `differential_comoving_volume_propagate_f32` |
| `distanceModulusPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `distance_modulus_propagate`, `distance_modulus_propagate_f32` |
| `properKpcPerArcminPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `proper_kpc_per_arcmin_propagate`, `proper_kpc_per_arcmin_propagate_f32` |
| `comovingKpcPerArcminPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `comoving_kpc_per_arcmin_propagate`, `comoving_kpc_per_arcmin_propagate_f32` |
| `hubbleTimePropagate` | `params`; `value`: the 7 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 7 by 7 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `hubble_time_propagate`, `hubble_time_propagate_f32` |
| `hubbleDistancePropagate` | `params`; `value`: the 7 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 7 by 7 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `hubble_distance_propagate`, `hubble_distance_propagate_f32` |
| `comovingDistanceBetweenPropagate` | `params`; `value`: the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 9 by 9 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `comoving_distance_between_propagate`, `comoving_distance_between_propagate_f32` |
| `angularDiameterDistanceBetweenPropagate` | `params`; `value`: the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 9 by 9 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `angular_diameter_distance_between_propagate`, `angular_diameter_distance_between_propagate_f32` |
| `redshiftAtComovingDistancePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `redshift_at_comoving_distance_propagate`, `redshift_at_comoving_distance_propagate_f32` |
| `redshiftAtLuminosityDistancePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `redshift_at_luminosity_distance_propagate`, `redshift_at_luminosity_distance_propagate_f32` |
| `redshiftAtDistanceModulusPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `redshift_at_distance_modulus_propagate`, `redshift_at_distance_modulus_propagate_f32` |
| `redshiftAtLookbackTimePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `redshift_at_lookback_time_propagate`, `redshift_at_lookback_time_propagate_f32` |
| `redshiftAtAgePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `redshift_at_age_propagate`, `redshift_at_age_propagate_f32` |
| `growthFactorPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `growth_factor_propagate`, `growth_factor_propagate_f32` |
| `growthRatePropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `growth_rate_propagate`, `growth_rate_propagate_f32` |
| `particleHorizonPropagate` | `params`; `value`: the 8 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 8 by 8 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `particle_horizon_propagate`, `particle_horizon_propagate_f32` |
| `soundHorizonPropagate` | `params`; `value`: the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 9 by 9 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `sound_horizon_propagate`, `sound_horizon_propagate_f32` |
| `comovingVolumeBetweenPropagate` | `params`; `value`: the 9 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 9 by 9 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `comoving_volume_between_propagate`, `comoving_volume_between_propagate_f32` |
| `powerSpectrumEh98Propagate` | `params`; `value`: the 13 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 13 by 13 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `power_spectrum_eh98_propagate`, `power_spectrum_eh98_propagate_f32` |
| `sigma8FromAmplitudePropagate` | `params`; `value`: the 11 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 11 by 11 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `sigma8_from_amplitude_propagate`, `sigma8_from_amplitude_propagate_f32` |
| `amplitudeFromSigma8Propagate` | `params`; `value`: the 11 numbers of the C call: the seven model fields h0, om0, ode0, tCmb0, nEff, w0, wa, then the inputs; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 11 by 11 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `amplitude_from_sigma8_propagate`, `amplitude_from_sigma8_propagate_f32` |
| `transferEh98Propagate` | `params`; `value`: the 5 numbers of the C call; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 5 by 5 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `transfer_eh98_propagate`, `transfer_eh98_propagate_f32` |
| `transferEh98NowigglePropagate` | `params`; `value`: the 5 numbers of the C call; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 5 by 5 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `transfer_eh98_nowiggle_propagate`, `transfer_eh98_nowiggle_propagate_f32` |
| `recombinationRedshiftHs96Propagate` | `params`; `value`: the 2 numbers of the C call; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 2 by 2 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `recombination_redshift_hs96_propagate`, `recombination_redshift_hs96_propagate_f32` |
| `dragRedshiftEh98Propagate` | `params`; `value`: the 2 numbers of the C call; `stdDev`: the standard deviations in the same order, zero for an exact input; `corr`: the 2 by 2 correlation matrix in row-major order, or null for independent inputs | The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative. **It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists. **Method:** Exact analytic first derivatives and covariance propagation. | `drag_redshift_eh98_propagate`, `drag_redshift_eh98_propagate_f32` |
| `version` | none | semantic version string | `version` |
| `statusName` | `params`; `status`: C status kind | readable status name | `status_name` |
| `errorKind` | `params`; `code`: C error code | error kind enum | `error_kind` |
| `errorKindName` | `params`; `code`: C error code | readable kind name | `error_kind_name` |
| `properKpcPerArcsec` | `params`; `z`: `c`, `z` (at least 0). | The value in the unit named above. | `proper_kpc_per_arcsec`, `proper_kpc_per_arcsec_f32`, `settings_proper_kpc_per_arcsec` |
| `lookbackTimeBetween` | `params`; `z1`: input, see the user page for its unit; `z2`: input, see the user page for its unit | The value in the unit named above. | `lookback_time_between`, `lookback_time_between_f32` |
| `surveyComovingVolume` | `params`; `z1`: input, see the user page for its unit; `z2`: input, see the user page for its unit; `areaDeg2`: input, see the user page for its unit | The value in the unit named above. | `survey_comoving_volume`, `survey_comoving_volume_f32` |
| `virialOverdensityBn98` | `params`; `z`: c: Cosmology<T>; flat model with DarkEnergy::Lambda. | The overdensity relative to the critical density at z (no unit). | `virial_overdensity_bn98`, `virial_overdensity_bn98_f32` |
| `haloRadiusKpc` | `params`; `z`: input, see the user page for its unit; `massMsun`: input, see the user page for its unit; `overdensity`: input, see the user page for its unit | The proper radius in kpc. | `halo_radius_kpc`, `halo_radius_kpc_f32`, `settings_halo_radius_kpc`, `settings_halo_radius_kpc_f32` |
| `haloMassMsun` | `params`; `z`: input, see the user page for its unit; `radiusKpc`: input, see the user page for its unit; `overdensity`: input, see the user page for its unit | The mass in solar masses. | `halo_mass_msun`, `halo_mass_msun_f32`, `settings_halo_mass_msun`, `settings_halo_mass_msun_f32` |
| `luminosityErgS` | `params`; `z`: input, see the user page for its unit; `fluxErgSCm2`: input, see the user page for its unit | The value in the unit named above. | `luminosity_erg_s`, `luminosity_erg_s_f32`, `settings_luminosity_erg_s`, `settings_luminosity_erg_s_f32` |
| `fluxErgSCm2` | `params`; `z`: input, see the user page for its unit; `luminosityErgS`: input, see the user page for its unit | The value in the unit named above. | `flux_erg_s_cm2`, `flux_erg_s_cm2_f32` |
| `bandLuminosityErgS` | `params`; `z`: input, see the user page for its unit; `fluxErgSCm2`: input, see the user page for its unit; `photonIndex`: input, see the user page for its unit | The value in the unit named above. | `band_luminosity_erg_s`, `band_luminosity_erg_s_f32` |
| `nfwDensityMsunKpc3` | `params`; `massMsun`: input, see the user page for its unit; `radiusKpc`: input, see the user page for its unit; `concentration`: input, see the user page for its unit; `rKpc`: input, see the user page for its unit | The density in solar masses per kpc^3. | `nfw_density_msun_kpc3`, `nfw_density_msun_kpc3_f32` |
| `nfwEnclosedMassMsun` | `params`; `massMsun`: input, see the user page for its unit; `radiusKpc`: input, see the user page for its unit; `concentration`: input, see the user page for its unit; `rKpc`: input, see the user page for its unit | The enclosed mass in solar masses; 0 at r_kpc = 0. | `nfw_enclosed_mass_msun`, `nfw_enclosed_mass_msun_f32` |
| `nfwCircularVelocityKmS` | `params`; `massMsun`: input, see the user page for its unit; `radiusKpc`: input, see the user page for its unit; `concentration`: input, see the user page for its unit; `rKpc`: input, see the user page for its unit | The circular speed in km/s; 0 at r_kpc = 0. | `nfw_circular_velocity_km_s`, `nfw_circular_velocity_km_s_f32` |
| `nfwPotentialKm2S2` | `params`; `massMsun`: input, see the user page for its unit; `radiusKpc`: input, see the user page for its unit; `concentration`: input, see the user page for its unit; `rKpc`: input, see the user page for its unit | The potential in km^2/s^2, negative; at r_kpc = 0 the limit -G M / (r_s m(C)). | `nfw_potential_km2_s2`, `nfw_potential_km2_s2_f32` |
| `nfwConvertConcentration` | `params`; `concentration`: input, see the user page for its unit; `overdensityFrom`: input, see the user page for its unit; `overdensityTo`: input, see the user page for its unit | The new concentration C2 (no unit). | `nfw_convert_concentration`, `nfw_convert_concentration_f32` |
| `haloConcentration` | `params`; `key`: name of the record; `massMsunPerH`: input, see the user page for its unit; `z`: input, see the user page for its unit | The median NFW concentration (no unit). | `halo_concentration`, `halo_concentration_f32`, `settings_halo_concentration`, `settings_halo_concentration_f32` |
| `haloMultiplicity` | `params`; `key`: name of the record; `sigma`: input, see the user page for its unit; `z`: input, see the user page for its unit | The multiplicity f(sigma) (no unit). | `halo_multiplicity`, `halo_multiplicity_f32`, `settings_halo_multiplicity`, `settings_halo_multiplicity_f32` |
| `setCount` | none | the number of named parameter sets | `set_count` |
| `setKey` | `params`; `index`: place of the set, from 0 below #setCount() | the key of the set | `set_key` |
| `setValuesOf` | `params`; `key`: name of the set | 25 numbers: for each of h0, om0, ode0, obH2, ocH2, nS and sigma8 the value, the upper and the lower error; then tCmb0, nEff, sumMNuEv and ob0 (NaN when the table gives none) | `set_values_of` |
| `setParams` | `params`; `key`: name of the set; `useRadiation`: true to take the temperature and neutrino number of the set when it has both | the flat model of the set | `set_params` |

Not in this package (see `kotlin/not-in-this-package.tsv`):

| C name without `rm_cosmo_` | Reason |
| --- | --- |
| `age_i64` | the forms of this language come with its own task |
| `age_ratio` | the forms of this language come with its own task |
| `amplitude_from_sigma8_i64` | the forms of this language come with its own task |
| `amplitude_from_sigma8_ratio` | the forms of this language come with its own task |
| `angular_diameter_distance_between_i64` | the forms of this language come with its own task |
| `angular_diameter_distance_between_ratio` | the forms of this language come with its own task |
| `angular_diameter_distance_i64` | the forms of this language come with its own task |
| `angular_diameter_distance_ratio` | the forms of this language come with its own task |
| `band_luminosity_erg_s_i64` | the forms of this language come with its own task |
| `band_luminosity_erg_s_ratio` | the forms of this language come with its own task |
| `comoving_distance_between_i64` | the forms of this language come with its own task |
| `comoving_distance_between_ratio` | the forms of this language come with its own task |
| `comoving_distance_i64` | the forms of this language come with its own task |
| `comoving_distance_ratio` | the forms of this language come with its own task |
| `comoving_kpc_per_arcmin_i64` | the forms of this language come with its own task |
| `comoving_kpc_per_arcmin_ratio` | the forms of this language come with its own task |
| `comoving_volume_between_i64` | the forms of this language come with its own task |
| `comoving_volume_between_ratio` | the forms of this language come with its own task |
| `comoving_volume_i64` | the forms of this language come with its own task |
| `comoving_volume_ratio` | the forms of this language come with its own task |
| `critical_density_i64` | the forms of this language come with its own task |
| `critical_density_ratio` | the forms of this language come with its own task |
| `dark_energy_density_scale_i64` | the forms of this language come with its own task |
| `dark_energy_density_scale_ratio` | the forms of this language come with its own task |
| `dark_energy_w_i64` | the forms of this language come with its own task |
| `dark_energy_w_ratio` | the forms of this language come with its own task |
| `differential_comoving_volume_i64` | the forms of this language come with its own task |
| `differential_comoving_volume_ratio` | the forms of this language come with its own task |
| `distance_modulus_i64` | the forms of this language come with its own task |
| `distance_modulus_ratio` | the forms of this language come with its own task |
| `drag_redshift_eh98_i64` | the forms of this language come with its own task |
| `drag_redshift_eh98_ratio` | the forms of this language come with its own task |
| `e_function_i64` | the forms of this language come with its own task |
| `e_function_ratio` | the forms of this language come with its own task |
| `flux_erg_s_cm2_i64` | the forms of this language come with its own task |
| `flux_erg_s_cm2_ratio` | the forms of this language come with its own task |
| `growth_factor_i64` | the forms of this language come with its own task |
| `growth_factor_ratio` | the forms of this language come with its own task |
| `growth_rate_i64` | the forms of this language come with its own task |
| `growth_rate_ratio` | the forms of this language come with its own task |
| `halo_concentration_i64` | the forms of this language come with its own task |
| `halo_concentration_ratio` | the forms of this language come with its own task |
| `halo_mass_msun_i64` | the forms of this language come with its own task |
| `halo_mass_msun_ratio` | the forms of this language come with its own task |
| `halo_multiplicity_i64` | the forms of this language come with its own task |
| `halo_multiplicity_ratio` | the forms of this language come with its own task |
| `halo_radius_kpc_i64` | the forms of this language come with its own task |
| `halo_radius_kpc_ratio` | the forms of this language come with its own task |
| `hubble_parameter_i64` | the forms of this language come with its own task |
| `hubble_parameter_ratio` | the forms of this language come with its own task |
| `inv_e_function_i64` | the forms of this language come with its own task |
| `inv_e_function_ratio` | the forms of this language come with its own task |
| `lookback_time_between_i64` | the forms of this language come with its own task |
| `lookback_time_between_ratio` | the forms of this language come with its own task |
| `lookback_time_i64` | the forms of this language come with its own task |
| `lookback_time_ratio` | the forms of this language come with its own task |
| `luminosity_distance_i64` | the forms of this language come with its own task |
| `luminosity_distance_ratio` | the forms of this language come with its own task |
| `luminosity_erg_s_i64` | the forms of this language come with its own task |
| `luminosity_erg_s_ratio` | the forms of this language come with its own task |
| `nfw_circular_velocity_km_s_i64` | the forms of this language come with its own task |
| `nfw_circular_velocity_km_s_ratio` | the forms of this language come with its own task |
| `nfw_convert_concentration_i64` | the forms of this language come with its own task |
| `nfw_convert_concentration_ratio` | the forms of this language come with its own task |
| `nfw_density_msun_kpc3_i64` | the forms of this language come with its own task |
| `nfw_density_msun_kpc3_ratio` | the forms of this language come with its own task |
| `nfw_enclosed_mass_msun_i64` | the forms of this language come with its own task |
| `nfw_enclosed_mass_msun_ratio` | the forms of this language come with its own task |
| `nfw_potential_km2_s2_i64` | the forms of this language come with its own task |
| `nfw_potential_km2_s2_ratio` | the forms of this language come with its own task |
| `note_text` | the Java package has no method for it |
| `omega_curvature_i64` | the forms of this language come with its own task |
| `omega_curvature_ratio` | the forms of this language come with its own task |
| `omega_dark_energy_i64` | the forms of this language come with its own task |
| `omega_dark_energy_ratio` | the forms of this language come with its own task |
| `omega_matter_i64` | the forms of this language come with its own task |
| `omega_matter_ratio` | the forms of this language come with its own task |
| `omega_neutrino_i64` | the forms of this language come with its own task |
| `omega_neutrino_ratio` | the forms of this language come with its own task |
| `omega_photon_i64` | the forms of this language come with its own task |
| `omega_photon_ratio` | the forms of this language come with its own task |
| `particle_horizon_i64` | the forms of this language come with its own task |
| `particle_horizon_ratio` | the forms of this language come with its own task |
| `power_spectrum_eh98_i64` | the forms of this language come with its own task |
| `power_spectrum_eh98_ratio` | the forms of this language come with its own task |
| `proper_kpc_per_arcmin_i64` | the forms of this language come with its own task |
| `proper_kpc_per_arcmin_ratio` | the forms of this language come with its own task |
| `proper_kpc_per_arcsec_i64` | the forms of this language come with its own task |
| `proper_kpc_per_arcsec_ratio` | the forms of this language come with its own task |
| `recombination_redshift_hs96_i64` | the forms of this language come with its own task |
| `recombination_redshift_hs96_ratio` | the forms of this language come with its own task |
| `redshift_at_age_i64` | the forms of this language come with its own task |
| `redshift_at_age_ratio` | the forms of this language come with its own task |
| `redshift_at_comoving_distance_i64` | the forms of this language come with its own task |
| `redshift_at_comoving_distance_ratio` | the forms of this language come with its own task |
| `redshift_at_distance_modulus_i64` | the forms of this language come with its own task |
| `redshift_at_distance_modulus_ratio` | the forms of this language come with its own task |
| `redshift_at_lookback_time_i64` | the forms of this language come with its own task |
| `redshift_at_lookback_time_ratio` | the forms of this language come with its own task |
| `redshift_at_luminosity_distance_i64` | the forms of this language come with its own task |
| `redshift_at_luminosity_distance_ratio` | the forms of this language come with its own task |
| `settings_align` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_apply_env_text` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_apply_env_var` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_apply_yaml` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_cosmology` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_default` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_fingerprint` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_get` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_halo_concentration_i64` | the forms of this language come with its own task |
| `settings_halo_concentration_ratio` | the forms of this language come with its own task |
| `settings_halo_mass_msun_i64` | the forms of this language come with its own task |
| `settings_halo_mass_msun_ratio` | the forms of this language come with its own task |
| `settings_halo_multiplicity_i64` | the forms of this language come with its own task |
| `settings_halo_multiplicity_ratio` | the forms of this language come with its own task |
| `settings_halo_radius_kpc_i64` | the forms of this language come with its own task |
| `settings_halo_radius_kpc_ratio` | the forms of this language come with its own task |
| `settings_info` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_info_count` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_luminosity_erg_s_i64` | the forms of this language come with its own task |
| `settings_luminosity_erg_s_ratio` | the forms of this language come with its own task |
| `settings_set` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_set_named` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_set_with_sd` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_size` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_validate` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `settings_yaml` | the Java package has no Cosmo method for it; use the class Settings, which Kotlin uses as it is (the type alias Settings) |
| `sigma8_from_amplitude_i64` | the forms of this language come with its own task |
| `sigma8_from_amplitude_ratio` | the forms of this language come with its own task |
| `sound_horizon_i64` | the forms of this language come with its own task |
| `sound_horizon_ratio` | the forms of this language come with its own task |
| `survey_comoving_volume_i64` | the forms of this language come with its own task |
| `survey_comoving_volume_ratio` | the forms of this language come with its own task |
| `transfer_eh98_i64` | the forms of this language come with its own task |
| `transfer_eh98_nowiggle_i64` | the forms of this language come with its own task |
| `transfer_eh98_nowiggle_ratio` | the forms of this language come with its own task |
| `transfer_eh98_ratio` | the forms of this language come with its own task |
| `transverse_comoving_distance_i64` | the forms of this language come with its own task |
| `transverse_comoving_distance_ratio` | the forms of this language come with its own task |
| `virial_overdensity_bn98_i64` | the forms of this language come with its own task |
| `virial_overdensity_bn98_ratio` | the forms of this language come with its own task |
<!-- functions:end -->

## Release notes


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
