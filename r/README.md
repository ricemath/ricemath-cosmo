# ricemath-cosmo for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

## In plain words

`ricemathcosmo` is an R package that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astrono <<cut 171 chars by kit>>

## Install

You need R 4.0 or newer, a C compiler and the ricemath cosmo C library (`libricemath_cosmo_capi`). Get the source folder from [the source folder](https://github.com/ricemath/ricemath-cosmo/tree/main/r). Tell the installer where the library  <<cut 52 chars by kit>>

```sh
RICEMATH_COSMO_INCLUDE_DIR=/path/to/include RICEMATH_COSMO_LIB_DIR=/path/to/lib R CMD INSTALL r
```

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

A value that the library does not accept gives an R error of class `ricemath_cosmo_error`. The error also has the class of its kind, such as `invalid_input`, and the field `field` names the input to correct. Catch it with `tryCatch`. Your s <<cut 15 chars by kit>>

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

## Functions

Make a model with `cosmology_flat(h0, om0, dark_energy = "lambda", w0 = -1, wa = 0, t_cmb0 = 0, n_eff = 0)` or `cosmology_curved(h0, om0, ode0, ...)`. `dark_energy` is `"lambda"`, `"constant_w"` or `"w0wa"`. `model_values(model)` returns th <<cut 28 chars by kit>>

Not in this language: Cosmology, Radiation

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

##
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 11608 bytes)
