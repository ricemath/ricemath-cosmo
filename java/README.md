# Java cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#vb)

`com.ricemath.cosmo` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it.

## Install

Use JDK 22 or newer. There is no third-party Java dependency and no JNI. The package is not on Maven Central yet.

Until then, build it from the source. Run these steps in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-cosmo-capi`
2. Compile the classes: `javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')`
3. Make the jar: `jar --create --file ricemath-cosmo.jar -C build/classes .`
4. Run Java with the jar on the class path, `--enable-native-access=ALL-UNNAMED`, and the system property `-Dricemath.cosmo.lib=<full path of the C library in target/release/>`.

When the package is on Maven Central, this command installs it. The jar holds the C library for each platform, so you install no C library.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-cosmo</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-cosmo:0.1.2'
```

Run Java with `--enable-native-access=ALL-UNNAMED`.

Platforms (the jar holds `native/<os>-<arch>/<file>`):

| Platform | File |
| --- | --- |
| linux-x86_64 | `libricemath_cosmo_capi.so` |
| linux-aarch64 | `libricemath_cosmo_capi.so` |
| macos-x86_64 | `libricemath_cosmo_capi.dylib` |
| macos-aarch64 | `libricemath_cosmo_capi.dylib` |
| windows-x86_64 | `ricemath_cosmo_capi.dll` |

The loader tries the file named by `-Dricemath.cosmo.lib`, then `RICEMATH_COSMO_LIB`, then the file for your platform inside the jar, then `java.library.path`.
It writes the jar file to a private temporary folder of the process, loads it, and removes it when the process ends.
If your platform is not in the jar, the message names the platform and the property `ricemath.cosmo.lib`. It includes each loader failure as a suppressed exception.

To build the jar from source for this platform, run `tools/gate.sh`, or compile the classes with `javac --release 22` and add the library with the `jar` tool under `native/<os>-<arch>/`.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.cosmo.Cosmo;
import com.ricemath.cosmo.CosmoException;
import com.ricemath.cosmo.Params;

public class Example {
    public static void main(String[] args) {
        var model = Params.flat(70.0, 0.3);
        System.out.printf(java.util.Locale.ROOT, "H(0) = %.1f km/s/Mpc%n", Cosmo.hubbleParameter(model, 0.0));
        try {
            Cosmo.comovingDistance(model, -1.0);
        } catch (CosmoException error) {
            System.out.println(error.kind + " field=" + error.field);
        }
        System.out.printf(java.util.Locale.ROOT, "Halo radius = %.2f kpc%n", Cosmo.haloRadiusKpc(model, 0.0, 1.0e12, 200.0));
        System.out.printf(java.util.Locale.ROOT, "Concentration = %.2f%n", Cosmo.haloConcentration("duffy2008_200c_full_z0_2", 2.0e12, 0.0));
        System.out.println("First set = " + Cosmo.setKey(0));
    }
}
```

On Linux, compile and run it with:

```sh
javac --release 22 -cp target/java/ricemath-cosmo.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.cosmo.lib="$PWD/target/release/libricemath_cosmo_capi.so" -cp target/java/ricemath-cosmo.jar:. Example
```

Output:

```text
H(0) = 70.0 km/s/Mpc
INVALID_INPUT field=z
Halo radius = 206.28 kpc
Concentration = 5.71
First set = planck2018_ttteee_lowe_lensing
```

## Uncertainty

Plain calls do not change. `Cosmo.comovingDistance(model, 0.5)` still takes a `double` and returns a `double`, with the same bits as before. You add no cast and no import for it.

To carry an uncertainty, pass a `Measured` value in the same input position. The call returns an `Uncertain` result with `value()`, `stdDev()`, `gradient()` and `warnings()`.

```java
import com.ricemath.cosmo.Cosmo;
import com.ricemath.cosmo.Measured;
import com.ricemath.cosmo.Params;
import com.ricemath.cosmo.Uncertain;

public class UncertainExample {
    public static void main(String[] args) {
        var model = Params.flat(70.0, 0.3);
        double plain = Cosmo.comovingDistance(model, 0.5);
        Uncertain measured = Cosmo.comovingDistance(model, new Measured(0.5, 0.02));
        System.out.println(plain == measured.value());
    }
}
```

| Plain call | Call with an uncertainty |
| --- | --- |
| `Cosmo.comovingDistance(model, 0.5)` | `Cosmo.comovingDistance(model, new Measured(0.5, 0.02))` |
| `Cosmo.hubbleParameter(model, 0.5)` | `Cosmo.hubbleParameter(model, new Measured(0.5, 0.02))` |

The value of the result is the same as the plain result. A call that fails in the plain form fails the same way in the other form. An input close to its limit gives a result with a `near_limit` warning. When an output has no valid uncertainty, `isAvailable()` is false.

## Models and errors

`Params` stores double inputs. `ParamsF32` stores float inputs. Both are immutable records.
Their constructor fields are `h0`, `om0`, `ode0`, `tCmb0`, `nEff`, `w0`, `wa`, `kind`, `darkEnergy`, in that order.
`h0` is in km/s/Mpc; `tCmb0` is in K. The other real inputs have no unit.
Use kind 0 for a flat model (the library derives `ode0`), or 1 for a curved model.
Use darkEnergy 0 for Lambda, 1 for constant `w0`, or 2 for `w0 + wa (1-a)`.
`Params.flat(h0, om0)` and `ParamsF32.flat(h0, om0)` make flat Lambda models without radiation.
Inputs are checked by the C library on each computation.

Each function below takes `Params` and double arguments. Its overload takes `ParamsF32` and float arguments and returns float.
`model` returns `ModelValues` or `ModelValuesF32`, immutable records with `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` and `flat`.
The density fields have no unit. `h0` is in km/s/Mpc; `flat` is a boolean.

A rejected call throws `CosmoException`. Its `kind` enum is `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
Read `field` and `reason` for the cause, and `argumentPosition` for the zero-based C argument position (-1 if absent).
The complete detail also has `code`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.
The `set` bits 1, 2, 4, 8 and 16 say which of these last five values are present.
The three integer count fields hold unsigned 64-bit values as Java long bits; use `Long.toUnsignedString` to print them.
No computing method returns a numeric status code.

Each call owns a confined arena and closes it before returning. Records and errors hold copied Java values. No native call data survives the call.
Calls may run on several threads at once. The C header has no slice or callback functions. All its functions are supported; there are no exceptions to the coverage list.

The growth functions require Lambda dark energy, no radiation and positive matter. The sound horizon requires a positive baryon fraction no greater than the matter fraction and a model with photons. Unsupported physical models raise `CosmoException`.

## Functions

### model

`model(params)` returns the checked model values described above.
C functions: `rm_cosmo_model`, `rm_cosmo_model_f32`.

### eFunction

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

C functions: `rm_cosmo_e_function`, `rm_cosmo_e_function_f32`.

### invEFunction

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes one divided by `e_function`.

C functions: `rm_cosmo_inv_e_function`, `rm_cosmo_inv_e_function_f32`.

### hubbleParameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

C functions: `rm_cosmo_hubble_parameter`, `rm_cosmo_hubble_parameter_f32`.

### omegaMatter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the matter density of today to this redshift and divides by the total.

C functions: `rm_cosmo_omega_matter`, `rm_cosmo_omega_matter_f32`.

### omegaDarkEnergy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the dark energy density to this redshift and divides by the total.

C functions: `rm_cosmo_omega_dark_energy`, `rm_cosmo_omega_dark_energy_f32`.

### omegaPhoton

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the photon density to this redshift and divides by the total.

C functions: `rm_cosmo_omega_photon`, `rm_cosmo_omega_photon_f32`.

### omegaNeutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the neutrino density to this redshift and divides by the total.

C functions: `rm_cosmo_omega_neutrino`, `rm_cosmo_omega_neutrino_f32`.

### omegaCurvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the curvature term to this redshift and divides by the total.

C functions: `rm_cosmo_omega_curvature`, `rm_cosmo_omega_curvature_f32`.

### criticalDensity

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

C functions: `rm_cosmo_critical_density`, `rm_cosmo_critical_density_f32`.

### darkEnergyDensityScale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0. Or the result does not fit in the number type.

**Method:** It uses the closed formula of the dark energy model of `c`.

C functions: `rm_cosmo_dark_energy_density_scale`, `rm_cosmo_dark_energy_density_scale_f32`.

### darkEnergyW

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

C functions: `rm_cosmo_dark_energy_w`, `rm_cosmo_dark_energy_w_f32`.

### hubbleDistance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides the speed of light by the Hubble constant.

C functions: `rm_cosmo_hubble_distance`, `rm_cosmo_hubble_distance_f32`.

### comovingDistance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

C functions: `rm_cosmo_comoving_distance`, `rm_cosmo_comoving_distance_f32`.

### transverseComovingDistance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

C functions: `rm_cosmo_transverse_comoving_distance`, `rm_cosmo_transverse_comoving_distance_f32`.

### luminosityDistance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

C functions: `rm_cosmo_luminosity_distance`, `rm_cosmo_luminosity_distance_f32`.

### angularDiameterDistance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It divides the transverse comoving distance by one plus `z`.

C functions: `rm_cosmo_angular_diameter_distance`, `rm_cosmo_angular_diameter_distance_f32`.

### comovingDistanceBetween

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

C functions: `rm_cosmo_comoving_distance_between`, `rm_cosmo_comoving_distance_between_f32`.

### angularDiameterDistanceBetween

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

C functions: `rm_cosmo_angular_diameter_distance_between`, `rm_cosmo_angular_diameter_distance_between_f32`.

### distanceModulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

C functions: `rm_cosmo_distance_modulus`, `rm_cosmo_distance_modulus_f32`.

### properKpcPerArcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

C functions: `rm_cosmo_proper_kpc_per_arcmin`, `rm_cosmo_proper_kpc_per_arcmin_f32`.

### comovingKpcPerArcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

C functions: `rm_cosmo_comoving_kpc_per_arcmin`, `rm_cosmo_comoving_kpc_per_arcmin_f32`.

### comovingVolume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

C functions: `rm_cosmo_comoving_volume`, `rm_cosmo_comoving_volume_f32`.

### differentialComovingVolume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

C functions: `rm_cosmo_differential_comoving_volume`, `rm_cosmo_differential_comoving_volume_f32`.

### hubbleTime

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides a fixed constant by the Hubble constant.

C functions: `rm_cosmo_hubble_time`, `rm_cosmo_hubble_time_f32`.

### lookbackTime

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

C functions: `rm_cosmo_lookback_time`, `rm_cosmo_lookback_time_f32`.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

C functions: `rm_cosmo_age`, `rm_cosmo_age_f32`.

### redshiftAtComovingDistance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `value`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

C functions: `rm_cosmo_redshift_at_comoving_distance`, `rm_cosmo_redshift_at_comoving_distance_f32`.

### redshiftAtLuminosityDistance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `value`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

C functions: `rm_cosmo_redshift_at_luminosity_distance`, `rm_cosmo_redshift_at_luminosity_distance_f32`.

### redshiftAtDistanceModulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `value`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

C functions: `rm_cosmo_redshift_at_distance_modulus`, `rm_cosmo_redshift_at_distance_modulus_f32`.

### redshiftAtLookbackTime

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `value`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

C functions: `rm_cosmo_redshift_at_lookback_time`, `rm_cosmo_redshift_at_lookback_time_f32`.

### redshiftAtAge

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `value`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

C functions: `rm_cosmo_redshift_at_age`, `rm_cosmo_redshift_at_age_f32`.

### properKpcPerArcsec

**In plain words:** Tells you how many kiloparsecs one arcsecond covers in the sky at a redshift.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. At least 0.

**Result:** A length in kpc per arcsecond.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** It divides `properKpcPerArcmin` by 60.

C functions: `rm_cosmo_proper_kpc_per_arcsec`, `rm_cosmo_proper_kpc_per_arcsec_f32`.

### lookbackTimeBetween

**In plain words:** Tells you the time in Gyr that passes from redshift `z2` back to redshift `z1`.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z1`, `z2`: redshifts, no unit. Both at least 0, and `z2` at least `z1`.

**Result:** A time in Gyr.

**It fails when:** an input is not finite or is below 0, or `z2` is below `z1`, or the result does not fit in the number type.

**Method:** It integrates dz / ((1+z) H(z)) from `z1` to `z2`.

C functions: `rm_cosmo_lookback_time_between`, `rm_cosmo_lookback_time_between_f32`.

### surveyComovingVolume

**In plain words:** Tells you the comoving volume of a survey that covers some sky area between two redshifts.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z1`, `z2`: redshifts, no unit. Both at least 0, and `z2` at least `z1`.
- `areaDeg2`: the sky area in square degrees. Above 0 and at most the whole sky.

**Result:** A volume in Mpc^3.

**It fails when:** an input is outside its range, or the result does not fit in the number type.

**Method:** It takes the comoving volume between `z1` and `z2` and scales it by the area over the whole sky.

C functions: `rm_cosmo_survey_comoving_volume`, `rm_cosmo_survey_comoving_volume_f32`.

### virialOverdensityBn98

**In plain words:** Tells you how many times the critical density the mean density in a just-collapsed halo is, at a redshift.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor. It must be flat with Lambda dark energy.
- `z`: the redshift, no unit. At least 0.

**Result:** The overdensity, no unit.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** The Bryan and Norman (1998) fit 18 pi^2 + 82 x - 39 x^2, with x = omegaMatter(z) - 1.

C functions: `rm_cosmo_virial_overdensity_bn98`, `rm_cosmo_virial_overdensity_bn98_f32`.

### haloRadiusKpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. At least 0.
- `massMsun`: the halo mass in solar masses. Above 0.
- `overdensity`: the mean density inside the radius, as a multiple of the critical density at `z`. Above 0.

**Result:** A radius in kpc.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** The mean density inside R is `overdensity` times the critical density, so R^3 = 2 G M / (overdensity H(z)^2).

C functions: `rm_cosmo_halo_radius_kpc`, `rm_cosmo_halo_radius_kpc_f32`.

### haloMassMsun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. At least 0.
- `radiusKpc`: the proper radius in kpc. Above 0.
- `overdensity`: as a multiple of the critical density at `z`. Above 0.

**Result:** A mass in solar masses.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** The inverse of `haloRadiusKpc`: M = overdensity H(z)^2 R^3 / (2 G).

C functions: `rm_cosmo_halo_mass_msun`, `rm_cosmo_halo_mass_msun_f32`.

### nfwDensityMsunKpc3

**In plain words:** Tells you how dense an NFW dark matter halo is at a distance from its centre.

**Inputs:**
- `massMsun`: the mass inside `radiusKpc`, in solar masses. Above 0.
- `radiusKpc`: the halo radius in kpc. Above 0.
- `concentration`: the radius divided by the scale radius, no unit. Above 0.
- `rKpc`: the distance from the centre in kpc. Above 0.

**Result:** A density in solar masses per kpc^3.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** The Navarro, Frenk and White (1997) profile.

C functions: `rm_cosmo_nfw_density_msun_kpc3`, `rm_cosmo_nfw_density_msun_kpc3_f32`.

### nfwEnclosedMassMsun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Inputs:**
- `massMsun`: the mass inside `radiusKpc`, in solar masses. Above 0.
- `radiusKpc`: the halo radius in kpc. Above 0.
- `concentration`: the radius divided by the scale radius, no unit. Above 0.
- `rKpc`: the distance from the centre in kpc. At least 0.

**Result:** A mass in solar masses.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** M m(y) / m(C), with m(x) = ln(1+x) - x/(1+x).

C functions: `rm_cosmo_nfw_enclosed_mass_msun`, `rm_cosmo_nfw_enclosed_mass_msun_f32`.

### nfwCircularVelocityKmS

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre.

**Inputs:**
- `massMsun`: the mass inside `radiusKpc`, in solar masses. Above 0.
- `radiusKpc`: the halo radius in kpc. Above 0.
- `concentration`: the radius divided by the scale radius, no unit. Above 0.
- `rKpc`: the distance from the centre in kpc. At least 0.

**Result:** A speed in km/s.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** sqrt(G M(<r) / r) with the enclosed NFW mass.

C functions: `rm_cosmo_nfw_circular_velocity_km_s`, `rm_cosmo_nfw_circular_velocity_km_s_f32`.

### nfwPotentialKm2S2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre.

**Inputs:**
- `massMsun`: the mass inside `radiusKpc`, in solar masses. Above 0.
- `radiusKpc`: the halo radius in kpc. Above 0.
- `concentration`: the radius divided by the scale radius, no unit. Above 0.
- `rKpc`: the distance from the centre in kpc. At least 0.

**Result:** A potential in km^2/s^2.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** -(G M / (r_s m(C))) ln(1+y) / y, with y = r / r_s.

C functions: `rm_cosmo_nfw_potential_km2_s2`, `rm_cosmo_nfw_potential_km2_s2_f32`.

### nfwConvertConcentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Inputs:**
- `concentration`: the concentration at the first overdensity. Above 0.
- `overdensityFrom`, `overdensityTo`: both against the same reference density. Above 0.

**Result:** The concentration at `overdensityTo`, no unit.

**It fails when:** an input is not finite or is outside its stated range, or the result does not fit in the number type.

**Method:** It solves for the new concentration by bracketing and bisection.

C functions: `rm_cosmo_nfw_convert_concentration`, `rm_cosmo_nfw_convert_concentration_f32`.

### haloConcentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Inputs:**
- `key`: the name of the relation, for example `duttonmaccio2014_nfw_200c`.
- `massMsunPerH`: the mass in solar masses per h. Above 0.
- `z`: the redshift, no unit. At least 0.

**Result:** The concentration, no unit.

**It fails when:** the key is unknown, or an input is outside its range, or the result does not fit in the number type.

**Method:** A power law or a log-linear fit of the named set.

C functions: `rm_cosmo_halo_concentration`, `rm_cosmo_halo_concentration_f32`.

### haloMultiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Inputs:**
- `key`: the name of the fit, for example `tinker2008_table2_delta200`.
- `sigma`: the linear rms density fluctuation. Above 0.
- `z`: the redshift, no unit. At least 0.

**Result:** The multiplicity, no unit.

**It fails when:** the key is unknown, or an input is outside its range, or the result does not fit in the number type.

**Method:** f(sigma) = A(z) ((sigma/b(z))^(-a(z)) + 1) exp(-c(z)/sigma^2).

C functions: `rm_cosmo_halo_multiplicity`, `rm_cosmo_halo_multiplicity_f32`.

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

C functions: `rm_cosmo_Cosmology::flat`, `rm_cosmo_Cosmology::flat_f32`.

### Cosmology::new

**In plain words:** Makes a model of an open, closed or flat universe. Use it when you want to give the dark energy share yourself.

**Inputs:**
- `h0`: the Hubble constant in km/s/Mpc. Finite and above 0.
- `om0` and `ode0`: the matter and dark energy shares today, no unit. Finite and at least 0.
- `dark_energy` and `radiation`: as in `Cosmology::flat`.

**Result:** A checked `Cosmology`. Its curvature share is one minus all other shares.

**It fails when:** An input is outside its range, or the radiation density does not fit in the number type.

**Method:** It checks each input and derives the curvature share.

C functions: `rm_cosmo_Cosmology::new`, `rm_cosmo_Cosmology::new_f32`.

### Radiation::new

**In plain words:** Packs the light and neutrino settings of a model. Use it as the last input of `Params.flat` or the `Params` constructor.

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

## Measured inputs

Each `double` method with a model has a same-name overload that takes a `Measured` for each real input and returns an `Uncertain`; the model fields are exact. A method ending in `Propagate` takes the C arrays (`value`, `stdDev`, and a row-major correlation matrix or `null`) and calls `rm_cosmo_<name>_propagate`; with a model, `value` starts with the seven model fields. A note of kind near_limit is in `warnings()` and goes to `System.Logger` at WARNING; an unavailable output throws `CosmoException` of kind `UNAVAILABLE`.

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

### 0.1

Java 22 API over the C shared library, with float and double overloads, immutable model records, complete error details and concurrent calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### properKpcPerArcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcsecond, at the time of emission.

**It fails when:** An input is not in the range above, or the model is not valid.

### lookbackTimeBetween

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z1`: the first redshift, no unit. Finite and at least 0.
- `z2`: the second redshift, no unit. Finite and at least 0.

**Result:** A time in Gyr.

**It fails when:** An input is not in the range above, or the model is not valid.

### surveyComovingVolume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z1`: the first redshift, no unit. Finite and at least 0.
- `z2`: the second redshift, no unit. Finite and at least 0.
- `areaDeg2`: the area in square degrees. Above 0 and at most the whole sky.

**Result:** A volume in Mpc^3.

**It fails when:** An input is not in the range above, or the model is not valid.

### virialOverdensityBn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The overdensity, a number without unit.

**It fails when:** An input is not in the range above, or the model is not valid.

### haloRadiusKpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `overdensity`: the multiple of the critical density, no unit. Finite and above 0.

**Result:** A radius in kpc.

**It fails when:** An input is not in the range above, or the model is not valid.

### haloMassMsun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `overdensity`: the multiple of the critical density, no unit. Finite and above 0.

**Result:** A mass in solar masses.

**It fails when:** An input is not in the range above, or the model is not valid.

### luminosityErgS

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `fluxErgSCm2`: the flux in erg per second per cm^2. Finite and at least 0.

**Result:** A luminosity in erg per second. It has a `double` form only.

**It fails when:** An input is not in the range above, or the model is not valid.

C functions: `rm_cosmo_luminosity_erg_s`.

### fluxErgSCm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `luminosityErgS`: the luminosity in erg per second. Finite and at least 0.

**Result:** A flux in erg per second per cm^2. It has a `double` form only.

**It fails when:** An input is not in the range above, or the model is not valid.

C functions: `rm_cosmo_flux_erg_s_cm2`.

### bandLuminosityErgS

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Inputs:**
- `params`: the universe model, made with `Params.flat` or the `Params` constructor.
- `z`: the redshift, no unit. Finite and at least 0.
- `fluxErgSCm2`: the flux in erg per second per cm^2. Finite and at least 0.
- `photonIndex`: the photon index, no unit. Finite.

**Result:** A luminosity in erg per second. It has a `double` form only.

**It fails when:** An input is not in the range above, or the model is not valid.

C functions: `rm_cosmo_band_luminosity_erg_s`.

### nfwDensityMsunKpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A density in solar masses per kpc^3.

**It fails when:** An input is not in the range above, or the model is not valid.

### nfwEnclosedMassMsun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A mass in solar masses.

**It fails when:** An input is not in the range above, or the model is not valid.

### nfwCircularVelocityKmS

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A speed in km/s.

**It fails when:** An input is not in the range above, or the model is not valid.

### nfwPotentialKm2S2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Inputs:**
- `massMsun`: the halo mass in solar masses. Finite and above 0.
- `radiusKpc`: the halo radius in kpc. Finite and above 0.
- `concentration`: the concentration, no unit. Finite and above 0.
- `rKpc`: the radius of the point in kpc. Finite and above 0.

**Result:** A potential in km^2/s^2.

**It fails when:** An input is not in the range above, or the model is not valid.

### nfwConvertConcentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Inputs:**
- `concentration`: the concentration, no unit. Finite and above 0.
- `overdensityFrom`: the first overdensity, no unit. Finite and above 0.
- `overdensityTo`: the second overdensity, no unit. Finite and above 0.

**Result:** The concentration at the second overdensity, no unit.

**It fails when:** An input is not in the range above, or the model is not valid.

### haloConcentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Inputs:**
- `key`: the name of the record, as text. A known key.
- `massMsunPerH`: the halo mass over the small h, in solar masses. Finite and above 0.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The concentration, no unit.

**It fails when:** An input is not in the range above, or the model is not valid. An unknown key gives `INVALID_INPUT`.

### haloMultiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Inputs:**
- `key`: the name of the record, as text. A known key.
- `sigma`: the rms of the density field, no unit. Finite and above 0.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The multiplicity, no unit.

**It fails when:** An input is not in the range above, or the model is not valid. An unknown key gives `INVALID_INPUT`.

### setCount, setKey, setValuesOf, setParams

**In plain words:** Give the named cosmological parameter sets of published tables: how many there are, the key of one, its values with their errors, and the flat model of the set.

**Inputs:**
- `index`: the place of the set, from 0 below `setCount()`.
- `key`: the name of the set, for example `planck2018_ttteee_lowe_lensing`.
- `useRadiation`: true to take the temperature and neutrino number of the set when it has both.

**Result:** `setValuesOf` gives 25 numbers: the value, the upper error and the lower error of h0, om0, ode0, obH2, ocH2, nS and sigma8; then tCmb0, nEff, sumMNuEv and ob0. A number that the table does not give is NaN. `setParams` gives a `Params`.

**It fails when:** the key is unknown or the index is out of range.

**Method:** They read the published table of the set.

C functions: `rm_cosmo_set_key`, `rm_cosmo_set_values_of`, `rm_cosmo_set_params` (and `rm_cosmo_set_count`).

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate


## Settings record

The settings record is a block that the caller owns. The Java package does not wrap it yet; the C library and the Python package do.

- Unsupported: `rm_cosmo_settings_age` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_align` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_angular_diameter_distance` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_apply_env_text` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_apply_env_var` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_apply_yaml` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_comoving_distance` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_cosmology` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_default` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_distance_modulus` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_fingerprint` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_get` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_halo_concentration` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_halo_mass_msun` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_halo_multiplicity` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_halo_radius_kpc` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_info` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_info_count` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_lookback_time` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_luminosity_distance` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_luminosity_erg_s` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_proper_kpc_per_arcsec` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_set` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_set_named` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_set_with_sd` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_size` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_validate` — the Java package has no settings record.
- Unsupported: `rm_cosmo_settings_yaml` — the Java package has no settings record.

## Settings

`Settings` is the settings record of the C library: `Settings.defaults()`, `Settings.fromFile(path)`, `Settings.fromEnvironment()`, `get`, `getNamed`, `set`, `setNamed`, `applyYaml`, `applyEnvText`, `applyEnvVar`, `yaml()` (written text), `fingerprint()`, `validate()`, `describe()` and `copy()`. The order of the sources, last wins: defaults, the file named by `RICEMATH_CONFIG`, the variables `RICEMATH_COSMO_*`, the program, the argument. No folder is searched. A config error is a `CosmoException` with `line()` and `key()`. The functions that have a settings form in Rust take a last argument of type `Settings` and then only the numbers, for example `Cosmo.comovingDistance(1.0, settings)`; a call without it gives the same bits as before.

The C calls behind it: `rm_cosmo_settings_age` `rm_cosmo_settings_align` `rm_cosmo_settings_angular_diameter_distance` `rm_cosmo_settings_apply_env_text` `rm_cosmo_settings_apply_env_var` `rm_cosmo_settings_apply_yaml` `rm_cosmo_settings_comoving_distance` `rm_cosmo_settings_cosmology` `rm_cosmo_settings_default` `rm_cosmo_settings_distance_modulus` `rm_cosmo_settings_fingerprint` `rm_cosmo_settings_get` `rm_cosmo_settings_halo_concentration` `rm_cosmo_settings_halo_mass_msun` `rm_cosmo_settings_halo_multiplicity` `rm_cosmo_settings_halo_radius_kpc` `rm_cosmo_settings_info` `rm_cosmo_settings_info_count` `rm_cosmo_settings_lookback_time` `rm_cosmo_settings_luminosity_distance` `rm_cosmo_settings_luminosity_erg_s` `rm_cosmo_settings_proper_kpc_per_arcsec` `rm_cosmo_settings_set` `rm_cosmo_settings_set_named` `rm_cosmo_settings_set_with_sd` `rm_cosmo_settings_size` `rm_cosmo_settings_validate` `rm_cosmo_settings_yaml` 
