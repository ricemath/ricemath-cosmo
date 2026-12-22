# Java cosmology

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`com.ricemath.cosmo` computes distances, ages, expansion rates, densities and redshifts in an expanding universe. Give it a model and a redshift to find how far away an object is or when its light left it.

## Install

Use JDK 22 or newer. There is no third-party Java dependency and no JNI. The jar holds the C library for each platform, so you install no C library.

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
```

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

The growth functions require Lambda dark energy, no radiation and positive matter. The sound horizon requires a positive baryon fraction no greater than the matter fraction and a model with photons. Unsupported physical models raise `CosmoE <<cut 10 chars by kit>>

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
- `z`: the redshift, no unit. Finite and
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 20986 bytes)
