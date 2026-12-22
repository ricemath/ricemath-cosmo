# ricemath-cosmo for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

## In plain words

`ricemath_cosmo` is a Fortran module that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Th <<cut 86 chars by kit>>

## Install

You need a Fortran compiler (`gfortran`), the Fortran Package Manager (`fpm`), a Rust toolchain (`cargo`) and the source of this project.

Build the C library in the top folder of the source:

```sh
cargo build --release -p ricemath-cosmo-capi
```

Then run the example. The link flag tells fpm where the library is. `LD_LIBRARY_PATH` tells Linux where to find it when the program runs.

```sh
export LD_LIBRARY_PATH="$PWD/target/release"
cd fortran
fpm run --example distances --link-flag "-L$PWD/../target/release"
```

To use the module in your own fpm project, add this to its `fpm.toml`, with the path to the `fortran` folder. Then run fpm with the same link flag.

```toml
[dependencies]
ricemath_cosmo = { path = "../ricemath-cosmo/fortran" }
```

## Example

H0 is in km/s/Mpc and the matter share has no unit. This is `example/distances.f90`.

```fortran
program distances
    use, intrinsic :: iso_c_binding, only: c_double
    use ricemath_cosmo
    implicit none

    type(cosmo_params) :: p
    type(cosmo_error_detail) :: detail
    real(c_double) :: d
    integer :: status

    p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
    print "(a, f9.3, a)", "comoving distance:   ", comoving_distance(p, 1.0_c_double), " Mpc"
    print "(a, f9.3, a)", "luminosity distance: ", luminosity_distance(p, 1.0_c_double), " Mpc"
    print "(a, f9.3, a)", "age now:             ", age(p, 0.0_c_double), " Gyr"

    d = comoving_distance(p, -2.0_c_double, status, detail)
    if (status /= COSMO_OK) then
        print "(a)", "error: " // cosmo_error_kind_name(status) // ": " &
                // cosmo_detail_field(detail) // ": " // cosmo_detail_reason(detail)
    end if
end program distances
```

Output:

<!-- expected output of fortran/example/distances.f90 -->
```text
comoving distance:    3303.829 Mpc
luminosity distance:  6607.658 Mpc
age now:                13.467 Gyr
error: invalid_input: z: must be finite and at least 0
```

## The model

A `cosmo_params` value holds the model. Set `h0` and `om0`. The other parts have these values if you do not set them.

- `h0`: the Hubble constant in km/s/Mpc. Above 0.
- `om0`: the matter share of the density today, no unit. At least 0.
- `kind`: `COSMO_FLAT` (default) or `COSMO_CURVED`.
- `ode0`: the dark energy share today, no unit. Used by a curved model.
- `t_cmb0`: the temperature of the background light in K. Default 0, so no radiation.
- `n_eff`: the number of neutrino kinds. Default 3.04.
- `dark_energy`: `COSMO_DE_LAMBDA` (default), `COSMO_DE_CONSTANT_W` or `COSMO_DE_W0WA`.
- `w0` and `wa`: the dark energy numbers. Defaults -1 and 0.

`model_values(params)` checks the model and gives its density shares: `h0` in km/s/Mpc, then `om0`, `ode0`, `ogamma0` (light), `onu0` (neutrinos), `or0` (all radiation) and `ok0` (curvature) with no unit, and `flat` (1 if flat).

## Single precision

Use `cosmo_params_f32` with `real(c_float)` inputs. The function names stay the same and the results are `real(c_float)`.

## How to read an error

Each function takes two optional last arguments, `status` and `detail`. `status` is 0 (`COSMO_OK`) on success. On an error the result is NaN and your program continues.

- `cosmo_error_kind(status)`: the kind, for example `COSMO_INVALID_INPUT`, `COSMO_NO_VALUE` or `COSMO_NO_CONVERGENCE`.
- `cosmo_error_kind_name(status)`: the name of the kind.
- `cosmo_status_name(kind)`: the name of a `COSMO_` status constant.
- `cosmo_detail_field(detail)`: the input that was rejected. `detail` is a `cosmo_error_detail` value.
- `cosmo_detail_reason(detail)`: why it was rejected.

`cosmo_version()` gives the version of the library.

## Functions

Each function takes `params` first, then the inputs below, then the optional `status` and `detail`.

### e_function

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### inv_e_function

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### hubble_parameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### omega_matter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

### omega_dark_energy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

### omega_photon

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

### omega_neutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

### omega_curvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

### critical_density

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### dark_energy_density_scale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0. Or the result does not fit in the number type.

### dark_energy_w

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0.

### hubble_distance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

### comoving_distance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### transverse_comoving_distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### luminosity_distance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### angular_diameter_distance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### comoving_distance_between

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both reds
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 9773 bytes)
