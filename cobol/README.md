# RiceMath Cosmo for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

This library works out distances, times, densities and volumes in an expanding universe. You give it a model of the universe and a redshift. COBOL programs call it through the C library with GnuCOBOL.

## Install

You need GnuCOBOL 3 or later, a C compiler and Rust.

1. Get the source folder: https://github.com/ricemath/ricemath-cosmo/tree/main/cobol
2. In the top folder of the source, build the C library:

```text
cargo build --release -p ricemath-cosmo-capi
```

3. Build and run the example:

```text
cobc -x -free -fstatic-call -I cobol/copy -o example cobol/examples/example.cob -L target/release -lricemath_cosmo_capi
LD_LIBRARY_PATH=target/release ./example
```

## Example

The program is `cobol/examples/example.cob`. It uses a flat model with a Hubble constant of 70 km/s/Mpc and a matter share of 0.3. It asks for the luminosity distance and the age at redshift 1. Then it asks for the age at redshift -2, which <<cut 14 chars by kit>>

<!-- expected output of cobol/examples/example.cob -->
```text
luminosity distance (Mpc): 6607.657611
age (Gyr): 5.751646
error: invalid_input
```

## How to call a function

Copy `rmcosmo-const.cpy` and `rmcosmo-types.cpy` from `cobol/copy`. Fill `RM-COSMO-PARAMS`, then call the C function by its name: `rm_cosmo_` and the function name below.

```text
CALL "rm_cosmo_age" USING RM-COSMO-PARAMS BY VALUE z
    BY REFERENCE answer RM-COSMO-ERROR-DETAIL RETURNING code-value
```

- Give the arguments in this order: the model, the inputs, the result, the error detail.
- A `double` is `COMP-2`. A `float` is `COMP-1`. A status code is `BINARY-LONG SIGNED`.
- Always call with `-fstatic-call`. Some names are too long for a call that looks up the name while the program runs.
- `RM-KIND` is 0 for a flat model and 1 for a curved one. `RM-DARK-ENERGY` is 0 for a constant of lambda, 1 for a constant w and 2 for w0 and wa.
- The model values come from `rm_cosmo_model`, in `RM-COSMO-MODEL-VALUES`.

### Single precision

For single precision, use `RM-COSMO-PARAMS-F32` and `COMP-1`.

GnuCOBOL cannot pass a `COMP-1` value BY VALUE to C. So these functions cannot be called directly: every `_f32` function that takes a redshift, a value or `ob0`. The functions `rm_cosmo_model_f32`, `rm_cosmo_hubble_time_f32` and `rm_cosmo_h <<cut 43 chars by kit>>

For the others, add the file `cobol/c/rmcosmo_f32.c` to your `cobc` command, with `-A -Icapi/include`. Then call the name with `_ref` at the end, and give the numbers BY REFERENCE:

```text
CALL "rm_cosmo_age_f32_ref" USING RM-COSMO-PARAMS-F32 z answer
    RM-COSMO-ERROR-DETAIL RETURNING code-value
```

No function of this library needs a callback.

## How to read an error

Each call returns a code. The code 0 means success. With any other code the result field does not change, and your program goes on.

- `rm_cosmo_error_kind` turns a code into a status, such as `RM-COSMO-INVALID-INPUT` or `RM-COSMO-NO-VALUE`.
- `rm_cosmo_status_name` gives the name of a status, and `rm_cosmo_error_kind_name` the name for a code. Both return a pointer to text that ends with a zero byte.
- `RM-ERR-FIELD` and `RM-ERR-REASON` in `RM-COSMO-ERROR-DETAIL` tell which input was wrong and why.
- `rm_cosmo_version` returns the version of the library.

## Functions: Expansion of the universe

### e_function

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### inv_e_function

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes one divided by `e_function`.

### hubble_parameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

## Functions: Density and dark energy

### omega_matter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the matter density of today to this redshift and divides by the total.

### omega_dark_energy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the dark energy density to this redshift and divides by the total.

### omega_photon

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the photon density to this redshift and divides by the total.

### omega_neutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the neutrino density to this redshift and divides by the total.

### omega_curvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the curvature term to this redshift and divides by the total.

### critical_density

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### dark_energy_density_scale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0. Or the result does not fit in the number type.

**Method:** It uses the closed formula of the dark energy model of `c`.

### dark_energy_w

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

## Functions: Distances

### hubble_distance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides the speed of light by the Hubble constant.

### comoving_distance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### transverse_comoving_distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

### luminosity_distance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails w
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 14734 bytes)
