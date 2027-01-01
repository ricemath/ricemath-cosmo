# ricemath-cosmo for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

## In plain words

`ricemath_cosmo` is a Fortran module that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. The module calls the same C library as the other languages, so the results are the same.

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

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### angular_diameter_distance_between

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### distance_modulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### proper_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### comoving_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### comoving_volume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### differential_comoving_volume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### hubble_time

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

### lookback_time

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

### redshift_at_comoving_distance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `value`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

### redshift_at_luminosity_distance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `value`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

### redshift_at_distance_modulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `value`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

### redshift_at_lookback_time

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `value`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

### redshift_at_age

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `value`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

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

The functions above work in `f64` and `f32` through the Fortran binding. Each result shows the error of the C library: a status code and a detail record.

### proper_kpc_per_arcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** A length in kpc for each arcsecond, at the time of emission. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** `z` is not finite or is below 0, or the result has no finite value.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
scale = proper_kpc_per_arcsec(p, 0.5_c_double, status)
```

### lookback_time_between

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z1`: the first redshift, at least 0.
- `z2`: the second redshift, at least `z1`.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** A time in Gyr. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid or `z2` is below `z1`.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
t = lookback_time_between(p, 0.5_c_double, 1.0_c_double, status)
```

### survey_comoving_volume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z1`: the first redshift, at least 0.
- `z2`: the second redshift, at least `z1`.
- `area_deg2`: the survey area in square degrees, above 0 and at most the whole sky.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** A volume in Mpc^3. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is out of range.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
v = survey_comoving_volume(p, 0.5_c_double, 1.0_c_double, 100.0_c_double, status)
```

### luminosity_erg_s

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Above 0.
- `flux_erg_s_cm2`: the flux in erg/s/cm^2, at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The luminosity in erg/s. On an error the result is NaN and the program continues. The function works in `f64` only.

**It fails when:** the flux is below 0 or not finite, or `z` is not valid.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
l = luminosity_erg_s(p, 0.1_c_double, 1.0e-12_c_double, status)
```

### flux_erg_s_cm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Above 0.
- `luminosity_erg_s`: the luminosity in erg/s, at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The flux in erg/s/cm^2. On an error the result is NaN and the program continues. The function works in `f64` only.

**It fails when:** the luminosity is below 0, or `z` is 0.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
f = flux_erg_s_cm2(p, 0.1_c_double, l, status)
```

### band_luminosity_erg_s

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Above 0.
- `flux_erg_s_cm2`: the flux in the band, in erg/s/cm^2, at least 0.
- `photon_index`: the photon index Gamma of the spectrum, no unit.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The luminosity in the rest-frame band, in erg/s. On an error the result is NaN and the program continues. The function works in `f64` only.

**It fails when:** an input is not valid or not finite.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
l = band_luminosity_erg_s(p, 0.5_c_double, 1.0e-13_c_double, 1.8_c_double, status)
```

### virial_overdensity_bn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit. Finite and at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The overdensity relative to the critical density at `z`, no unit. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** `z` is not valid, or the model is not flat with a cosmological constant.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
d = virial_overdensity_bn98(p, 0.0_c_double, status)
```

### halo_radius_kpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit.
- `mass_msun`: the mass in solar masses, above 0.
- `overdensity`: relative to the critical density at `z`, above 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The proper radius in kpc. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid, or the result is not finite.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
r = halo_radius_kpc(p, 0.0_c_double, 1.0e12_c_double, 200.0_c_double, status)
```

### halo_mass_msun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Inputs:**
- `params`: the universe model, a `cosmo_params` value.
- `z`: the redshift, no unit.
- `radius_kpc`: the proper radius in kpc, above 0.
- `overdensity`: relative to the critical density at `z`, above 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The mass in solar masses. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid, or the result is not finite.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
m = halo_mass_msun(p, 0.0_c_double, 200.0_c_double, 200.0_c_double, status)
```

### nfw_density_msun_kpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Inputs:**
- `mass_msun`: the mass inside `radius_kpc`, in solar masses, above 0.
- `radius_kpc`: the halo radius in kpc, above 0.
- `concentration`: the radius over the scale radius, above 0.
- `r_kpc`: the distance from the centre in kpc, above 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The density in solar masses per kpc^3. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid, or `r_kpc` is 0.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
rho = nfw_density_msun_kpc3(1.0e12_c_double, 200.0_c_double, 10.0_c_double, 20.0_c_double, status)
```

### nfw_enclosed_mass_msun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Inputs:**
- `mass_msun, radius_kpc, concentration`: as for `nfw_density_msun_kpc3`, all above 0.
- `r_kpc`: the distance from the centre in kpc, at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The enclosed mass in solar masses; 0 at `r_kpc` = 0. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
m = nfw_enclosed_mass_msun(1.0e12_c_double, 200.0_c_double, 10.0_c_double, 20.0_c_double, status)
```

### nfw_circular_velocity_km_s

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Inputs:**
- `mass_msun, radius_kpc, concentration`: as for `nfw_density_msun_kpc3`, all above 0.
- `r_kpc`: the distance from the centre in kpc, at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The circular speed in km/s; 0 at `r_kpc` = 0. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
v = nfw_circular_velocity_km_s(1.0e12_c_double, 200.0_c_double, 10.0_c_double, 20.0_c_double, status)
```

### nfw_potential_km2_s2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Inputs:**
- `mass_msun, radius_kpc, concentration`: as for `nfw_density_msun_kpc3`, all above 0.
- `r_kpc`: the distance from the centre in kpc, at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The potential in km^2/s^2, negative. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
phi = nfw_potential_km2_s2(1.0e12_c_double, 200.0_c_double, 10.0_c_double, 20.0_c_double, status)
```

### nfw_convert_concentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Inputs:**
- `concentration`: above 0.
- `overdensity_from, overdensity_to`: both relative to the same density, above 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The new concentration, no unit. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** an input is not valid, or no solution is found within the step limit.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
c2 = nfw_convert_concentration(5.0_c_double, 200.0_c_double, 500.0_c_double, status)
```

### halo_concentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Inputs:**
- `key`: the name of a concentration relation, for example `duffy2008_200c_full_z0_2`, `duttonmaccio2014_nfw_200c` or `duttonmaccio2014_nfw_vir`.
- `mass_msun_per_h`: the mass in solar masses per h, above 0.
- `z`: the redshift, at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The median NFW concentration, no unit. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** the key is unknown, an input is not valid, or the result is not finite.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
c = halo_concentration("duttonmaccio2014_nfw_200c", 1.0e12_c_double, 0.0_c_double, status)
```

### halo_multiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Inputs:**
- `key`: the name of a multiplicity set, for example `tinker2008_table2_delta200`.
- `sigma`: the linear rms density fluctuation, above 0.
- `z`: the redshift, at least 0.
- `status` (optional): the status code of the C library; 0 is success. `detail` (optional): a `cosmo_error_detail` record.

**Result:** The multiplicity f(sigma), no unit. On an error the result is NaN and the program continues. The function works in `f64` and `f32`.

**It fails when:** the key is unknown, an input is not valid, or the result is not finite.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
! p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
f = halo_multiplicity("tinker2008_table2_delta200", 0.8_c_double, 0.0_c_double, status)
```

### Named parameter sets

**In plain words:** These four functions give you published sets of cosmological numbers (for example from the Planck papers) by a key.

**Functions:**
- `cosmology_set_count()` gives the number of sets.
- `cosmology_set_key(index, status)` gives the key of set number `index`, from 1. An index out of range gives an empty text and a status.
- `cosmology_set_values(key, status, detail)` gives a `cosmo_set_values` record: `h0`, `om0`, `ode0`, `ob_h2`, `oc_h2`, `n_s` and `sigma8` (each a `cosmo_set_number` with `value`, `err_plus` and `err_minus`), then `t_cmb0`, `n_eff`, `sum_m_nu_ev` and `ob0`. A value that the set does not give is NaN. h0 is in km/s/Mpc; the densities are fractions of the critical density.
- `cosmology_set_params(key, use_radiation, status, detail)` gives a `cosmo_params` value for a flat model with a cosmological constant. When `use_radiation` is true and the set gives radiation, the radiation numbers are set.

**It fails when:** the key is not known, or the index is out of range.

**Example:**

```fortran
use ricemath_cosmo
use ricemath_cosmo_halo
type(cosmo_params) :: p
type(cosmo_set_values) :: v
integer :: status

v = cosmology_set_values(cosmology_set_key(1), status)
p = cosmology_set_params(cosmology_set_key(1), .false., status)
print *, v%h0%value, p%om0
```

## Uncertain inputs

This section is optional. The plain calls above do not change: same names, same arguments, same results to the last bit.

The module `ricemath_cosmo_uncertain` adds a second call with the same name. Give each input as a `measured` value: the number and its standard deviation (the size of the measurement error). The call returns a `measured_out` with the result, its standard deviation and a note.

```fortran
use ricemath_cosmo
use ricemath_cosmo_uncertain
type(cosmo_params) :: p
type(measured_out) :: r
real(c_double) :: d, grad(1)

p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
d = comoving_distance(p, 1.0_c_double)                                    ! plain call
r = comoving_distance(p, measured(1.0_c_double, 0.01_c_double), grad=grad) ! measured call
print *, d, r%value, r%std_dev, grad(1)
```

`r%value` is the same number as `d`. `r%std_dev` is the standard deviation of the result. A standard deviation of 0 marks an exact input. The model parameters are exact. Add `corr=` (a square matrix, one row for each measured input) when the inputs are correlated; the default is independent inputs. `grad=` receives the partial derivative of the result for each measured input. A negative, infinite or NaN standard deviation gives an error that names `std_dev`.

A note tells you about a result that is valid but needs care. `r%note_kind` is 0 (no note), 1 (near a limit: an input is in range but two standard deviations away from it leave the range) or 2 (not available). `cosmo_note_text(r%note)` gives the text, which names the input. Look at the note after each call: status 0 alone does not say that the result has no note.

The measured call exists for the double precision functions, except `hubble_time` and `hubble_distance` (they have no input that you measure). The page of each function above gives the order of the inputs.

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

## Release notes

### 0.1.1

First Fortran module, with all the functions of the C library.

## Source

[The source folder](https://github.com/ricemath/ricemath-cosmo/tree/main/fortran)

## Settings

The module `ricemath_cosmo_settings` has the settings of the library. Make a value with `settings_default`; it holds the block that the library owns (type `cosmo_settings`). Each function has an optional `status` (0 is success) and an optional `detail`. A key is a text; trailing blanks are ignored.

- Keys: `settings_get`, `settings_set`, `settings_set_with_sd` (a value and its standard deviation), `settings_set_named` (the value of a named set).
- Config text: `settings_apply_yaml` (nothing changes on an error), `settings_yaml`, `settings_fingerprint`, `settings_validate`.
- Facts of the keys: `settings_info_count` and `settings_info` (index from 1, a `cosmo_key_info` value).
- Model: `settings_cosmology` gives the `cosmo_params` of the settings.
- Functions that use the settings: `settings_comoving_distance`, `settings_luminosity_distance`, `settings_angular_diameter_distance`, `settings_distance_modulus`, `settings_lookback_time`, `settings_age`, `settings_proper_kpc_per_arcsec`, `settings_luminosity_erg_s`, `settings_halo_radius_kpc`, `settings_halo_mass_msun`, `settings_halo_concentration`, `settings_halo_multiplicity`.

```fortran
use ricemath_cosmo_settings
type(cosmo_settings) :: s
s = settings_default(status)
call settings_set(s, "parameters.h0", 68.0_c_double, status)
d = settings_comoving_distance(s, 0.5_c_double, status)
```

The test `fortran/test/settings.f90` compares each function with the plain function that uses `settings_cosmology`, and checks the keys, the config text, the fingerprint and one invalid input.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
