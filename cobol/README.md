# RiceMath Cosmo for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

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

The program is `cobol/examples/example.cob`. It uses a flat model with a Hubble constant of 70 km/s/Mpc and a matter share of 0.3. It asks for the luminosity distance and the age at redshift 1. Then it asks for the age at redshift -2, which is not valid.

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

GnuCOBOL cannot pass a `COMP-1` value BY VALUE to C. So these functions cannot be called directly: every `_f32` function that takes a redshift, a value or `ob0`. The functions `rm_cosmo_model_f32`, `rm_cosmo_hubble_time_f32` and `rm_cosmo_hubble_distance_f32` can be called directly.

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

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

### angular_diameter_distance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It divides the transverse comoving distance by one plus `z`.

### comoving_distance_between

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### angular_diameter_distance_between

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### distance_modulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### proper_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### comoving_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

## Functions: Volumes

### comoving_volume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### differential_comoving_volume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

## Functions: Times

### hubble_time

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides a fixed constant by the Hubble constant.

### lookback_time

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

## Functions: Redshift from a measured value

### redshift_at_comoving_distance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### redshift_at_luminosity_distance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### redshift_at_distance_modulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### redshift_at_lookback_time

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### redshift_at_age

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

## Functions: Make a model

Every function above needs a model of the universe. Make it with these functions.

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

**In plain words:** Packs the light and neutrino settings of a model. Use it as the last input of `Cosmology::flat` or `Cosmology::new`.

**Inputs:**
- `t_cmb0`: the temperature of the cosmic microwave background today, in K. Use 2.725 for our universe.
- `n_eff`: the number of neutrino kinds, no unit. Use 3.046 for our universe.

**Result:** A `Radiation` value.

**It fails when:** It does not fail. `Cosmology::flat` and `Cosmology::new` check the values.

**Method:** It stores the two numbers.

### transfer_eh98

**In plain words:** Tells you how much matter clumping is changed at each scale, with the baryon wiggles.

**Inputs:**
- `k`: the wave number in h/Mpc. Finite and at least 0.
- `omega_m`: the matter density fraction. Above 0.
- `omega_b`: the baryon density fraction. Above 0 and at most `omega_m`.
- `h`: the Hubble constant over 100 km/s/Mpc. Above 0.
- `t_cmb`: the temperature of the CMB in K. Above 0.

**Result:** The transfer function, no unit. It goes to 1 at small `k`.

**It fails when:** an input is outside its range or the result is not finite.

**Example:** k=0.1, omega_m=0.3, omega_b=0.05, h=0.7, t_cmb=2.725. The result is 0.128660.

### transfer_eh98_nowiggle

**In plain words:** Tells you the same, with the baryon wiggles removed.

**Inputs:**
- The same as `transfer_eh98`. `omega_b` may also be 0.

**Result:** The smooth transfer function, no unit.

**It fails when:** an input is outside its range or the result is not finite.

**Example:** k=0.1, omega_m=0.3, omega_b=0.05, h=0.7, t_cmb=2.725. The result is 0.131257.

### power_spectrum_eh98

**In plain words:** Gives the linear matter power at a wave number and a redshift.

**Inputs:**
- `params`: the universe model. Its `om0` and `h0` set the matter and the Hubble constant.
- `k`: the wave number in h/Mpc. At least 0.
- `z`: the redshift, at least 0.
- `n_s`: the spectral index.
- `amplitude`: the power amplitude in (Mpc/h)^(3+n_s). At least 0.
- `omega_b`, `t_cmb`: as for `transfer_eh98`.

**Result:** The power in (Mpc/h)^3.

**It fails when:** an input is outside its range or the result is not finite.

**Example:** k=0.1, z=0, n_s=0.96, amplitude=25000, omega_b=0.05, t_cmb=2.725, flat model with h0=70, om0=0.3. The result is 45.3764.

### sigma8_from_amplitude

**In plain words:** Gives the rms mass variance in 8 Mpc/h spheres for a power amplitude.

**Inputs:**
- `params`: the universe model.
- `n_s`: the spectral index.
- `amplitude`: the power amplitude. At least 0.
- `omega_b`, `t_cmb`: as for `transfer_eh98`.

**Result:** sigma8, no unit.

**It fails when:** an input is outside its range or the result is not finite.

**Example:** flat model with h0=70, om0=0.3, n_s=0.96, amplitude=2.5e4, omega_b=0.05, t_cmb=2.725. The result is 7.301706e-02.

### amplitude_from_sigma8

**In plain words:** Gives the power amplitude that gives a chosen sigma8.

**Inputs:**
- `params`: the universe model.
- `n_s`: the spectral index.
- `sigma8`: the target. At least 0.
- `omega_b`, `t_cmb`: as for `transfer_eh98`.

**Result:** The amplitude in (Mpc/h)^(3+n_s).

**It fails when:** an input is outside its range or the result is not finite.

**Example:** flat model with h0=70, om0=0.3, n_s=0.96, sigma8=0.8, omega_b=0.05, t_cmb=2.725. The result is 3.001037e+06.

### recombination_redshift_hs96

**In plain words:** Gives the redshift at which the universe became neutral, by the fit of Hu and Sugiyama (1996).

**Inputs:**
- `baryon_h2`: the baryon density times h squared, 0.0025 to 0.25.
- `matter_h2`: the matter density times h squared, 0.025 to 0.64. At least `baryon_h2`.

**Result:** The redshift, no unit.

**It fails when:** an input is outside its range.

**Example:** baryon_h2=0.0224, matter_h2=0.143. The result is 1091.8636.

### drag_redshift_eh98

**In plain words:** Gives the redshift at which baryons stopped being dragged by the photons, by the fit of Eisenstein and Hu (1998).

**Inputs:**
- The same as `recombination_redshift_hs96`.

**Result:** The redshift, no unit.

**It fails when:** an input is outside its range.

**Example:** baryon_h2=0.0224, matter_h2=0.143. The result is 1020.7821.

The functions above work in `f64` and `f32` through the COBOL binding. Each result shows the error of the C library: a status code and a detail record.

### proper_kpc_per_arcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z`: the redshift, no unit. Finite and at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** A length in kpc for each arcsecond, at the time of emission. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** `z` is not finite or is below 0, or the result has no finite value.

**Example:**

```cobol
CALL "rm_cosmo_proper_kpc_per_arcsec"
    USING RM-COSMO-PARAMS BY VALUE Z
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### lookback_time_between

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z1`: the first redshift, at least 0.
- `Z2`: the second redshift, at least `z1`.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** A time in Gyr. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid or `z2` is below `z1`.

**Example:**

```cobol
CALL "rm_cosmo_lookback_time_between"
    USING RM-COSMO-PARAMS BY VALUE Z1 Z2
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### survey_comoving_volume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z1`: the first redshift, at least 0.
- `Z2`: the second redshift, at least `z1`.
- `AREA-DEG2`: the survey area in square degrees, above 0 and at most the whole sky.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** A volume in Mpc^3. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is out of range.

**Example:**

```cobol
CALL "rm_cosmo_survey_comoving_volume"
    USING RM-COSMO-PARAMS BY VALUE Z1 Z2 AREA-DEG2
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### luminosity_erg_s

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z`: the redshift, no unit. Above 0.
- `FLUX-ERG-S-CM2`: the flux in erg/s/cm^2, at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The luminosity in erg/s. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** the flux is below 0 or not finite, or `z` is not valid.

**Example:**

```cobol
CALL "rm_cosmo_luminosity_erg_s"
    USING RM-COSMO-PARAMS BY VALUE Z FLUX-ERG-S-CM2
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### flux_erg_s_cm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z`: the redshift, no unit. Above 0.
- `LUMINOSITY-ERG-S`: the luminosity in erg/s, at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The flux in erg/s/cm^2. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** the luminosity is below 0, or `z` is 0.

**Example:**

```cobol
CALL "rm_cosmo_flux_erg_s_cm2"
    USING RM-COSMO-PARAMS BY VALUE Z LUMINOSITY-ERG-S
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### band_luminosity_erg_s

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z`: the redshift, no unit. Above 0.
- `FLUX-ERG-S-CM2`: the flux in the band, in erg/s/cm^2, at least 0.
- `PHOTON-INDEX`: the photon index Gamma of the spectrum, no unit.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The luminosity in the rest-frame band, in erg/s. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid or not finite.

**Example:**

```cobol
CALL "rm_cosmo_band_luminosity_erg_s"
    USING RM-COSMO-PARAMS BY VALUE Z FLUX-ERG-S-CM2 PHOTON-INDEX
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### virial_overdensity_bn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z`: the redshift, no unit. Finite and at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The overdensity relative to the critical density at `z`, no unit. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** `z` is not valid, or the model is not flat with a cosmological constant.

**Example:**

```cobol
CALL "rm_cosmo_virial_overdensity_bn98"
    USING RM-COSMO-PARAMS BY VALUE Z
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### halo_radius_kpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z`: the redshift, no unit.
- `MASS-MSUN`: the mass in solar masses, above 0.
- `OVERDENSITY`: relative to the critical density at `z`, above 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The proper radius in kpc. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid, or the result is not finite.

**Example:**

```cobol
CALL "rm_cosmo_halo_radius_kpc"
    USING RM-COSMO-PARAMS BY VALUE Z MASS-MSUN OVERDENSITY
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### halo_mass_msun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Inputs:**
- `c`: the universe model, a `RM-COSMO-PARAMS` record (set `RM-H0` and `RM-OM0`).
- `Z`: the redshift, no unit.
- `RADIUS-KPC`: the proper radius in kpc, above 0.
- `OVERDENSITY`: relative to the critical density at `z`, above 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The mass in solar masses. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid, or the result is not finite.

**Example:**

```cobol
CALL "rm_cosmo_halo_mass_msun"
    USING RM-COSMO-PARAMS BY VALUE Z RADIUS-KPC OVERDENSITY
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### nfw_density_msun_kpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Inputs:**
- `MASS-MSUN`: the mass inside `radius_kpc`, in solar masses, above 0.
- `RADIUS-KPC`: the halo radius in kpc, above 0.
- `CONCENTRATION`: the radius over the scale radius, above 0.
- `R-KPC`: the distance from the centre in kpc, above 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The density in solar masses per kpc^3. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid, or `r_kpc` is 0.

**Example:**

```cobol
CALL "rm_cosmo_nfw_density_msun_kpc3"
    USING BY VALUE MASS-MSUN RADIUS-KPC CONCENTRATION R-KPC
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### nfw_enclosed_mass_msun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Inputs:**
- `mass_msun, radius_kpc, concentration`: as for `nfw_density_msun_kpc3`, all above 0.
- `R-KPC`: the distance from the centre in kpc, at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The enclosed mass in solar masses; 0 at `r_kpc` = 0. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid.

**Example:**

```cobol
CALL "rm_cosmo_nfw_enclosed_mass_msun"
    USING BY VALUE MASS-MSUN RADIUS-KPC CONCENTRATION R-KPC
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### nfw_circular_velocity_km_s

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Inputs:**
- `mass_msun, radius_kpc, concentration`: as for `nfw_density_msun_kpc3`, all above 0.
- `R-KPC`: the distance from the centre in kpc, at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The circular speed in km/s; 0 at `r_kpc` = 0. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid.

**Example:**

```cobol
CALL "rm_cosmo_nfw_circular_velocity_km_s"
    USING BY VALUE MASS-MSUN RADIUS-KPC CONCENTRATION R-KPC
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### nfw_potential_km2_s2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Inputs:**
- `mass_msun, radius_kpc, concentration`: as for `nfw_density_msun_kpc3`, all above 0.
- `R-KPC`: the distance from the centre in kpc, at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The potential in km^2/s^2, negative. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid.

**Example:**

```cobol
CALL "rm_cosmo_nfw_potential_km2_s2"
    USING BY VALUE MASS-MSUN RADIUS-KPC CONCENTRATION R-KPC
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### nfw_convert_concentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Inputs:**
- `CONCENTRATION`: above 0.
- `overdensity_from, overdensity_to`: both relative to the same density, above 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The new concentration, no unit. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** an input is not valid, or no solution is found within the step limit.

**Example:**

```cobol
CALL "rm_cosmo_nfw_convert_concentration"
    USING BY VALUE CONCENTRATION OVERDENSITY-FROM OVERDENSITY-TO
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### halo_concentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Inputs:**
- `KEY`: the name of a concentration relation, for example `duffy2008_200c_full_z0_2`, `duttonmaccio2014_nfw_200c` or `duttonmaccio2014_nfw_vir`.
- `MASS-MSUN-PER-H`: the mass in solar masses per h, above 0.
- `Z`: the redshift, at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The median NFW concentration, no unit. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** the key is unknown, an input is not valid, or the result is not finite.

**Example:**

```cobol
CALL "rm_cosmo_halo_concentration"
    USING BY REFERENCE key-text BY VALUE MASS-MSUN-PER-H Z
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### halo_multiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Inputs:**
- `KEY`: the name of a multiplicity set, for example `tinker2008_table2_delta200`.
- `SIGMA`: the linear rms density fluctuation, above 0.
- `Z`: the redshift, at least 0.
- `RM-COSMO-ERROR-DETAIL`: the error record.

**Result:** The multiplicity f(sigma), no unit. The call returns the status code; 0 is success. Only the `f64` export is called from COBOL.

**It fails when:** the key is unknown, an input is not valid, or the result is not finite.

**Example:**

```cobol
CALL "rm_cosmo_halo_multiplicity"
    USING BY REFERENCE key-text BY VALUE SIGMA Z
    BY REFERENCE RESULT-VALUE RM-COSMO-ERROR-DETAIL RETURNING CODE-VALUE
```

### Named parameter sets

**In plain words:** These four calls give you published sets of cosmological numbers (for example from the Planck papers) by a key.

**Calls:**
- `rm_cosmo_set_count` returns the number of sets.
- `rm_cosmo_set_key` takes an index from 0, a text field and its size. It writes the key and returns 0, or returns an error code when the index is out of range.
- `rm_cosmo_set_values_of` takes a key and fills `RM-COSMO-SET-VALUES` (copybook `rmcosmo-types.cpy`): `h0`, `om0`, `ode0`, `ob_h2`, `oc_h2`, `n_s` and `sigma8` (each with a value and two errors), then `t_cmb0`, `n_eff`, `sum_m_nu_ev` and `ob0`. A value that the set does not give is NaN.
- `rm_cosmo_set_params` takes a key and a radiation flag (1 or 0) and fills `RM-COSMO-PARAMS` for a flat model with a cosmological constant.

A key is a text that ends with a null byte (`X"00"`).

**It fails when:** the key is not known, or the index is out of range.

**Example:**

```cobol
CALL "rm_cosmo_set_params" USING BY REFERENCE key-text BY VALUE use-radiation
    BY REFERENCE RM-COSMO-PARAMS RM-COSMO-ERROR-DETAIL RETURNING code-value
```

## Uncertain inputs

Plain calls above do not change. This section is for programs that know how exact their inputs are.

Each function has an uncertain call, named `RM-<FUNCTION>-U` (for example `RM-COMOVING-DISTANCE-U`). It is a paragraph that calls the `_propagate` function of the C library with arrays passed by reference. Copy `rmcosmo-uncertain.cpy` in WORKING-STORAGE, `rmcosmo-uncertain-linkage.cpy` in LINKAGE SECTION and `rmcosmo-uncertain-calls.cpy` at the end of the PROCEDURE DIVISION. The files are generated by `tools/oracle/gen_cobol_measured.py`.

```text
MOVE 1 TO RM-U-IN-VALUE(1)
MOVE 0.01 TO RM-U-IN-STD-DEV(1)
PERFORM RM-COMOVING-DISTANCE-U
```

- Put the measured inputs in `RM-U-IN-VALUE` and `RM-U-IN-STD-DEV`, in plain argument order. A standard deviation of 0 marks an exact input. The model fields stay in `RM-COSMO-PARAMS`; their deviations are in `RM-U-MODEL-STD-DEV` (0 by default).
- Inputs are independent by default. To give a correlation, fill `RM-U-IN-CORR(i j)` and set `RM-U-USE-CORR` to 1.
- Read `RM-U-CODE` (0 is good; 7 is a bad `std_dev`; 8 a bad correlation; 9 no valid output; 1 to 6 are the plain codes), then `RM-U-OUT-VALUE`, `RM-U-OUT-STD-DEV` and the partial derivatives in `RM-U-GRAD`. The value is the same, bit for bit, as the plain call.
- Read the note after each call: status 0 does not say that the result has no note. `RM-U-NOTE-KIND` is 1 for `near_limit` (an input is near a limit of the method) and 2 for `unavailable`. `PERFORM RM-U-NOTE-TEXT` puts the text of the note in `RM-U-NOTE-TEXT-OUT`.
- The example `cobol/examples/uncertain.cob` shows a result and a `near_limit` note.

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

## Release notes

First version of the COBOL binding: copybooks for the structs and codes, all functions of the C library, and an example.

Source folder: https://github.com/ricemath/ricemath-cosmo/tree/main/cobol

## Growth and horizons

### growth_factor

**In plain words:** Gives the relative size of matter fluctuations at a redshift.

Use `COMP-2` for `z`, `answer`. Fill the model as above.

```cobol
CALL "rm_cosmo_growth_factor" USING RM-COSMO-PARAMS
    BY VALUE z BY REFERENCE answer
    RM-COSMO-ERROR-DETAIL RETURNING code-value
```

### growth_rate

**In plain words:** Gives the rate at which matter fluctuations grow.

Use `COMP-2` for `z`, `answer`. Fill the model as above.

```cobol
CALL "rm_cosmo_growth_rate" USING RM-COSMO-PARAMS
    BY VALUE z BY REFERENCE answer
    RM-COSMO-ERROR-DETAIL RETURNING code-value
```

### particle_horizon

**In plain words:** Gives the comoving distance light could travel since the start of the model, in Mpc.

Use `COMP-2` for `z`, `answer`. Fill the model as above.

```cobol
CALL "rm_cosmo_particle_horizon" USING RM-COSMO-PARAMS
    BY VALUE z BY REFERENCE answer
    RM-COSMO-ERROR-DETAIL RETURNING code-value
```

### sound_horizon

**In plain words:** Gives the comoving distance sound could travel before the chosen redshift, in Mpc.

Use `COMP-2` for `z`, `answer` and the baryon density fraction `ob0`. Fill the model as above.

```cobol
CALL "rm_cosmo_sound_horizon" USING RM-COSMO-PARAMS
    BY VALUE z ob0 BY REFERENCE answer
    RM-COSMO-ERROR-DETAIL RETURNING code-value
```

## Settings

Copy `rmcosmo-settings.cpy` into WORKING-STORAGE beside `rmcosmo-types.cpy`.
Copy `rmcosmo-settings-calls.cpy` after your main program's terminating paragraph.
`PERFORM RM-SETTINGS-ALLOCATE` asks C for the size and alignment, allocates the
opaque record, and initializes its defaults. Check `RM-S-CODE` after each call;
0 means success. Allocation supports alignment up to 8 bytes. Use these
copybooks with the 64-bit C ABI (`size_t` is eight bytes), as with the other
copybooks. At the end, `FREE RM-S-POINTER` releases the record.

Pass the pointer BY VALUE, numbers as `COMP-2` BY VALUE, and outputs BY REFERENCE.
Text inputs in `RM-S-KEY`, `RM-S-NAME` and `RM-S-TEXT` must end with `X"00"`;
`MOVE Z"parameters.h0" TO RM-S-KEY` is one example. All strings in `RM-S-INFO`
and the YAML output also end with a null byte. The metadata copybook includes
the C padding. Each call uses the caller's `RM-COSMO-ERROR-DETAIL`.

### settings_default

Initializes an allocated record with the library defaults.

`PERFORM RM-SETTINGS-DEFAULT` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_default"
        USING BY VALUE RM-S-POINTER RETURNING RM-S-CODE
```

### settings_get

Reads the numeric key in RM-S-KEY into RM-S-RESULT.

`PERFORM RM-SETTINGS-GET` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_get"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-S-KEY RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_set

Sets the numeric key in RM-S-KEY to RM-S-X.

`PERFORM RM-SETTINGS-SET` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_set"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-S-KEY
        BY VALUE RM-S-X
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_set_with_sd

Sets the key to RM-S-X with standard deviation RM-S-SD.

`PERFORM RM-SETTINGS-SET-WITH-SD` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_set_with_sd"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-S-KEY
        BY VALUE RM-S-X RM-S-SD
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_set_named

Chooses RM-S-NAME for the key in RM-S-KEY.

`PERFORM RM-SETTINGS-SET-NAMED` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_set_named"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-S-KEY RM-S-NAME
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_apply_yaml

Applies the YAML text in RM-S-TEXT and returns its count in RM-S-APPLIED. An invalid document leaves the record unchanged.

`PERFORM RM-SETTINGS-APPLY-YAML` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_apply_yaml"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-S-TEXT RM-S-APPLIED
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_yaml

Writes YAML to RM-S-BUFFER. RM-S-CAPACITY must not exceed its storage size; RM-S-NEEDED excludes the final null byte. A short buffer returns an error.

`PERFORM RM-SETTINGS-YAML` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_yaml"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-S-BUFFER
        BY VALUE RM-S-CAPACITY BY REFERENCE RM-S-NEEDED
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_fingerprint

Writes a 64-bit fingerprint to RM-S-FINGERPRINT.

`PERFORM RM-SETTINGS-FINGERPRINT` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_fingerprint"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-S-FINGERPRINT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_validate

Checks that the settings are valid together.

`PERFORM RM-SETTINGS-VALIDATE` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_validate"
        USING BY VALUE RM-S-POINTER
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_info

Reads the zero-based RM-S-INDEX into RM-S-INFO, including limits, units and citations.

`PERFORM RM-SETTINGS-INFO` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_info"
        USING BY VALUE RM-S-INDEX BY REFERENCE RM-S-INFO
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_cosmology

Builds the flat model in RM-COSMO-PARAMS from the settings.

`PERFORM RM-SETTINGS-COSMOLOGY` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_cosmology"
        USING BY VALUE RM-S-POINTER BY REFERENCE RM-COSMO-PARAMS
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_comoving_distance

Uses redshift RM-S-X and writes the result in Mpc to RM-S-RESULT.

`PERFORM RM-SETTINGS-COMOVING-DISTANCE` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_comoving_distance"
        USING BY VALUE RM-S-POINTER RM-S-X
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_luminosity_distance

Uses redshift RM-S-X and writes the result in Mpc to RM-S-RESULT.

`PERFORM RM-SETTINGS-LUMINOSITY-DISTANCE` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_luminosity_distance"
        USING BY VALUE RM-S-POINTER RM-S-X
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_angular_diameter_distance

Uses redshift RM-S-X and writes the result in Mpc to RM-S-RESULT.

`PERFORM RM-SETTINGS-ANGULAR-DIAMETER-DISTANCE` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_angular_diameter_distance"
        USING BY VALUE RM-S-POINTER RM-S-X
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_distance_modulus

Uses redshift RM-S-X and writes the result in magnitudes to RM-S-RESULT.

`PERFORM RM-SETTINGS-DISTANCE-MODULUS` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_distance_modulus"
        USING BY VALUE RM-S-POINTER RM-S-X
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_lookback_time

Uses redshift RM-S-X and writes the result in Gyr to RM-S-RESULT.

`PERFORM RM-SETTINGS-LOOKBACK-TIME` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_lookback_time"
        USING BY VALUE RM-S-POINTER RM-S-X
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_age

Uses redshift RM-S-X and writes the result in Gyr to RM-S-RESULT.

`PERFORM RM-SETTINGS-AGE` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_age"
        USING BY VALUE RM-S-POINTER RM-S-X
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_proper_kpc_per_arcsec

Uses redshift RM-S-X and writes the result in kpc per arcsecond to RM-S-RESULT.

`PERFORM RM-SETTINGS-PROPER-KPC-PER-ARCSEC` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_proper_kpc_per_arcsec"
        USING BY VALUE RM-S-POINTER RM-S-X
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_luminosity_erg_s

Uses redshift RM-S-X and flux RM-S-Y in erg/s/cm^2, returning luminosity in erg/s. The result is RM-S-RESULT.

`PERFORM RM-SETTINGS-LUMINOSITY-ERG-S` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_luminosity_erg_s"
        USING BY VALUE RM-S-POINTER RM-S-X RM-S-Y
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_halo_radius_kpc

Uses redshift RM-S-X and mass RM-S-Y in solar masses, returning radius in kpc. The result is RM-S-RESULT; the halo choices come from the settings.

`PERFORM RM-SETTINGS-HALO-RADIUS-KPC` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_halo_radius_kpc"
        USING BY VALUE RM-S-POINTER RM-S-X RM-S-Y
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_halo_mass_msun

Uses redshift RM-S-X and radius RM-S-Y in kpc, returning mass in solar masses. The result is RM-S-RESULT; the halo choices come from the settings.

`PERFORM RM-SETTINGS-HALO-MASS-MSUN` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_halo_mass_msun"
        USING BY VALUE RM-S-POINTER RM-S-X RM-S-Y
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_halo_concentration

Uses mass RM-S-X in solar masses and redshift RM-S-Y, returning concentration. The result is RM-S-RESULT; the halo choices come from the settings.

`PERFORM RM-SETTINGS-HALO-CONCENTRATION` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_halo_concentration"
        USING BY VALUE RM-S-POINTER RM-S-X RM-S-Y
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_halo_multiplicity

Uses fluctuation sigma RM-S-X and redshift RM-S-Y, returning multiplicity. The result is RM-S-RESULT; the halo choices come from the settings.

`PERFORM RM-SETTINGS-HALO-MULTIPLICITY` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_halo_multiplicity"
        USING BY VALUE RM-S-POINTER RM-S-X RM-S-Y
        BY REFERENCE RM-S-RESULT
        BY REFERENCE RM-COSMO-ERROR-DETAIL RETURNING RM-S-CODE
```

### settings_info_count

Returns the number of keys in RM-S-COUNT; this call has no status or error detail.

`PERFORM RM-SETTINGS-INFO-COUNT` uses this CALL form:

```cobol
CALL "rm_cosmo_settings_info_count" RETURNING RM-S-COUNT
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
