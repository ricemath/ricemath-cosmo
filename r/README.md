# ricemath-cosmo for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

## In plain words

`ricemathcosmo` is an R package that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys. Students use it to learn how the universe grows. The package calls the same C library as the other languages, so the results are the same.

## Install

You need R 4.0 or newer, a C compiler and Rust (`cargo`). The package builds on the ricemath cosmo C library (`libricemath_cosmo_capi`), which comes from the same repository. The steps below run in a fresh clone, from the first command to the last:

```sh
git clone https://github.com/ricemath/ricemath-cosmo.git
cd ricemath-cosmo
cargo build --release -p ricemath-cosmo-capi
RICEMATH_COSMO_INCLUDE_DIR="$PWD/capi/include" RICEMATH_COSMO_LIB_DIR="$PWD/target/release" R CMD INSTALL r
```

The package links the static library, so you can move or delete the folder after the install.

Then load the package:

```r
library(ricemathcosmo)
```

## Quick start

H0 is in km/s/Mpc, the CMB temperature is in K, and the matter share and the neutrino count have no unit.

```r
library(ricemathcosmo)

model <- cosmology_flat(67.5, 0.31, t_cmb0 = 2.725, n_eff = 3.046)
cat(sprintf("luminosity distance at z 1: %.6f Mpc\n", luminosity_distance(model, 1)))
cat(sprintf("age at z 1: %.6f Gyr\n", age(model, 1)))
cat(sprintf("redshift at age 5 Gyr: %.6f\n", redshift_at_age(model, 5)))
```

Output:

```text
luminosity distance at z 1: 6811.538511 Mpc
age at z 1: 5.873639 Gyr
redshift at age 5 Gyr: 1.243731
```

## How to read an error

A value that the library does not accept gives an R error of class `ricemath_cosmo_error`. The error also has the class of its kind, such as `invalid_input`, and the field `field` names the input to correct. Catch it with `tryCatch`. Your session goes on.

```r
model <- cosmology_flat(67.5, 0.31)
e <- tryCatch(age(model, -1), error = function(e) e)
cat(conditionMessage(e), "\n")
```

Output:

```text
age: invalid_input: z
```

Every function takes the argument `single = TRUE` to use the single precision functions of the C library. A function takes a vector of redshifts and gives a vector of results.

## Uncertainty

Plain calls do not change. `comoving_distance(model, 0.5)` still takes a number and returns a number with the same bits as before. The package has no new required argument and no new dependency.

To carry an uncertainty, pass an S3 object in the same input position. An object counts as uncertain when `nominal(x)` and `std_dev(x)` give numbers. The class `uncertain` reads the list elements of that name, and any other S3 class can add `nominal` and `std_dev` methods. The call gives the plain value and the slope of the result for each uncertain input from the C library, then builds the result with the operators of your own class: the plain value plus each slope times the input minus its nominal value.

```r
library(ricemathcosmo)
model <- cosmology_flat(67.5, 0.31)
plain <- comoving_distance(model, 0.5)
measured <- comoving_distance(model, my_class(0.5, 0.02))
```

| Plain call | Call with an uncertainty |
| --- | --- |
| `comoving_distance(model, 0.5)` | `comoving_distance(model, my_class(0.5, 0.02))` |
| `hubble_parameter(model, 0.5)` | `hubble_parameter(model, my_class(0.5, 0.02))` |

Use the same object in two calls and subtract the results: the shared part cancels. If your class has a `covariance` method for two objects, the package passes the correlation to the C library. An input close to its limit gives the result with a warning of class `near_limit`; its `input` field names the input. A negative deviation, an input out of range or a C failure raises an error of class `ricemath_cosmo_error` with the input name in `field`. When no valid output exists, the error has class `unavailable`. An array that holds uncertain numbers raises an error of class `ricemath_type_error`: pass scalars.

## Functions

Make a model with `cosmology_flat(h0, om0, dark_energy = "lambda", w0 = -1, wa = 0, t_cmb0 = 0, n_eff = 0)` or `cosmology_curved(h0, om0, ode0, ...)`. `dark_energy` is `"lambda"`, `"constant_w"` or `"w0wa"`. `model_values(model)` returns the checked values of a model.

Not in this language: Cosmology, Radiation, omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

### critical_density

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### dark_energy_density_scale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0. Or the result does not fit in the number type.

**Method:** It uses the closed formula of the dark energy model of `c`.

### dark_energy_w

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

### omega_curvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the curvature term to this redshift and divides by the total.

### omega_dark_energy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the dark energy density to this redshift and divides by the total.

### omega_matter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the matter density of today to this redshift and divides by the total.

### omega_neutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the neutrino density to this redshift and divides by the total.

### omega_photon

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the photon density to this redshift and divides by the total.

### angular_diameter_distance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It divides the transverse comoving distance by one plus `z`.

### comoving_distance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### luminosity_distance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

### e_function

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### hubble_parameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

### inv_e_function

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes one divided by `e_function`.

### redshift_at_comoving_distance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `value`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### redshift_at_distance_modulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `value`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### redshift_at_luminosity_distance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `value`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### redshift_at_age

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `value`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

### redshift_at_lookback_time

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `value`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### comoving_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### distance_modulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### proper_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### hubble_time

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides a fixed constant by the Hubble constant.

### lookback_time

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### angular_diameter_distance_between

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### comoving_distance_between

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### hubble_distance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides the speed of light by the Hubble constant.

### transverse_comoving_distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

### comoving_volume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### differential_comoving_volume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Inputs:**
- `cosmo`: the universe model, made with `cosmology_flat` or `cosmology_curved`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### proper_kpc_per_arcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Inputs:** `cosmo`, `z` (redshift, at least 0).

**Result:** Proper scale in kpc per arcsecond.

**It fails when:** `z` is not finite or is below 0.

### lookback_time_between

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Inputs:** `cosmo`, `z1`, `z2` (redshifts, at least 0).

**Result:** Time interval in Gyr.

**It fails when:** `z1` or `z2` is not finite or is below 0.

### survey_comoving_volume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Inputs:** `cosmo`, `z1`, `z2` (redshifts, at least 0), `area_deg2` (sky area in square degrees, positive and at most the whole sky).

**Result:** Survey comoving volume in Mpc^3.

**It fails when:** `z1` or `z2` is below 0, or `area_deg2` is not positive or exceeds the whole sky.

### luminosity_erg_s

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Inputs:** `cosmo`, `z` (redshift, at least 0), `flux_erg_s_cm2` (flux in erg/s/cm^2, non-negative).

**Result:** Luminosity in erg/s.

**It fails when:** `z` or `flux_erg_s_cm2` is not finite or is negative.

### flux_erg_s_cm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Inputs:** `cosmo`, `z` (redshift, positive), `luminosity_erg_s` (luminosity in erg/s, non-negative).

**Result:** Flux in erg/s/cm^2.

**It fails when:** `z` is not positive or `luminosity_erg_s` is negative.

### band_luminosity_erg_s

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Inputs:** `cosmo`, `z` (redshift, at least 0), `flux_erg_s_cm2` (flux in erg/s/cm^2, non-negative), `photon_index` (finite photon index).

**Result:** Band luminosity in erg/s.

**It fails when:** `z` or `flux_erg_s_cm2` is negative, or any input is not finite.

### virial_overdensity_bn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Inputs:** `cosmo`, `z` (redshift, at least 0).

**Result:** Virial overdensity relative to the critical density.

**It fails when:** `z` is not finite or is below 0.

### halo_radius_kpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Inputs:** `cosmo`, `z` (redshift, at least 0), `mass_msun` (mass in solar masses, positive), `overdensity` (positive).

**Result:** Halo radius in kpc.

**It fails when:** `z` is below 0, or `mass_msun` or `overdensity` is not positive.

### halo_mass_msun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Inputs:** `cosmo`, `z` (redshift, at least 0), `radius_kpc` (radius in kpc, positive), `overdensity` (positive).

**Result:** Halo mass in solar masses.

**It fails when:** `z` is below 0, or `radius_kpc` or `overdensity` is not positive.

### nfw_density_msun_kpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Inputs:** `mass_msun`, `radius_kpc`, `concentration`, `r_kpc` (all positive).

**Result:** Density in solar masses per kpc^3.

**It fails when:** Any input is not finite or not positive.

### nfw_enclosed_mass_msun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Inputs:** `mass_msun`, `radius_kpc`, `concentration`, `r_kpc` (all positive).

**Result:** Enclosed mass in solar masses.

**It fails when:** Any input is not finite or not positive.

### nfw_circular_velocity_km_s

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Inputs:** `mass_msun`, `radius_kpc`, `concentration`, `r_kpc` (all positive).

**Result:** Circular speed in km/s.

**It fails when:** Any input is not finite or not positive.

### nfw_potential_km2_s2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Inputs:** `mass_msun`, `radius_kpc`, `concentration`, `r_kpc` (all positive).

**Result:** Gravitational potential in km^2/s^2.

**It fails when:** Any input is not finite or not positive.

### nfw_convert_concentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Inputs:** `concentration`, `overdensity_from`, `overdensity_to` (all positive).

**Result:** Converted concentration, dimensionless.

**It fails when:** Any input is not finite or not positive.

### halo_concentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Inputs:** `key` (relation key string), `mass_msun_per_h` (positive), `z` (at least 0).

**Result:** Halo concentration, dimensionless.

**It fails when:** `key` is unknown, `mass_msun_per_h` is not positive, or `z` is below 0.

### halo_multiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Inputs:** `key` (set key string), `sigma` (positive), `z` (at least 0).

**Result:** Multiplicity function value, dimensionless.

**It fails when:** `key` is unknown, `sigma` is not positive, or `z` is below 0.

### Named parameter sets

Use `set_count()`, `set_key(index)`, `set_values_of(key)` and `set_params(key, use_radiation = FALSE)` to list and load the published parameter sets such as `"planck2018_ttteee_lowe_lensing"` and `"wmap9_ecmb_bao_h0"`.

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

- 0.1.1: the first R package. It has the same functions as the C library.

## Source

The source folder is [r](https://github.com/ricemath/ricemath-cosmo/tree/main/r).

## Settings

`settings_default()`, `settings_from_file(path)` and `settings_from_env()` make a settings object; `settings_get`, `settings_set(s, key, value, std_dev)`, `settings_set_named`, `settings_yaml` (written text), `settings_fingerprint` and `settings_describe` read and change it. The order of the sources, last wins: defaults, the file named by `RICEMATH_CONFIG`, the variables `RICEMATH_COSMO_*`, the program, the argument. No folder is searched. A config error is a condition of class `ricemath_config_error` (also `ricemath_cosmo_error`) with `line` and `key`. Functions that have a `_with` form in Rust (`comoving_distance`, `luminosity_distance`, `angular_diameter_distance`, `distance_modulus`, `lookback_time`, `age`, `proper_kpc_per_arcsec`, `luminosity_erg_s`, `halo_radius_kpc`, `halo_mass_msun`, `halo_concentration`, `halo_multiplicity`) take `settings=`: give the numbers only, the model is in the settings. A call without it gives the same bits as before.


`settings_cosmology(s)` makes a checked `ricemath_cosmology` model from the
settings. The model is flat; it keeps the selected parameter set, radiation
choice, `w0` and `wa`. It works with every function that takes a model.

The settings calls use these R names. Omit the model argument because it is
in `s`; the numeric arguments stay in the order shown.

| C function | R call |
| --- | --- |
| `settings_cosmology` | `settings_cosmology(s)` |
| `settings_age` | `age(z, settings = s)` |
| `settings_angular_diameter_distance` | `angular_diameter_distance(z, settings = s)` |
| `settings_comoving_distance` | `comoving_distance(z, settings = s)` |
| `settings_distance_modulus` | `distance_modulus(z, settings = s)` |
| `settings_halo_concentration` | `halo_concentration(mass_msun, z, settings = s)` |
| `settings_halo_mass_msun` | `halo_mass_msun(z, radius_kpc, settings = s)` |
| `settings_halo_multiplicity` | `halo_multiplicity(sigma, z, settings = s)` |
| `settings_halo_radius_kpc` | `halo_radius_kpc(z, mass_msun, settings = s)` |
| `settings_lookback_time` | `lookback_time(z, settings = s)` |
| `settings_luminosity_distance` | `luminosity_distance(z, settings = s)` |
| `settings_luminosity_erg_s` | `luminosity_erg_s(z, flux_erg_s_cm2, settings = s)` |
| `settings_proper_kpc_per_arcsec` | `proper_kpc_per_arcsec(z, settings = s)` |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
