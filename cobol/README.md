# RiceMath Cosmo for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#vb)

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

## Release notes

First version of the COBOL binding: copybooks for the structs and codes, all functions of the C library, and an example.

Source folder: https://github.com/ricemath/ricemath-cosmo/tree/main/cobol

## Settings

Settings are not available in this language. Use the C library, Python, R, Perl, Java, C# or MATLAB/Octave for the settings record and the config text.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

Not in this language: proper_kpc_per_arcsec, lookback_time_between, survey_comoving_volume, luminosity_erg_s, flux_erg_s_cm2, band_luminosity_erg_s, virial_overdensity_bn98, halo_radius_kpc, halo_mass_msun, nfw_density_msun_kpc3, nfw_enclosed_mass_msun, nfw_circular_velocity_km_s, nfw_potential_km2_s2, nfw_convert_concentration, halo_concentration, halo_multiplicity
