# ricemath-cosmo C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you that its luminosity distance is about 6600 Mpc for a flat model with a Hubble constant of 70 and a matter share of 0.3. The answers are the same on every computer.

The C library `capi/` gives you that library from C. It is a thin layer over the Rust crate `ricemath-cosmo`. It has no formula of its own, so each result has the bits of the Rust result.

## Install

Install the Rust crate with `cargo add ricemath-cosmo`. If the registry does not have this version, build it from a checkout of the repository. You need a Rust toolchain (version 1.85 or later) and a C99 compiler. The build is tested on Linux.

```sh
cargo build --release -p ricemath-cosmo-capi
```

This makes the static library `target/release/libricemath_cosmo_capi.a` and the shared library in `target/release`. The header is [`capi/include/ricemath_cosmo.h`](https://github.com/ricemath/ricemath-cosmo/blob/main/capi/include/ricemath_cosmo.h). Add this line to your program:

```c
#include "ricemath_cosmo.h"
```

The header also works in C++ (C++11 and later).

Compile and link on Linux. Run these commands in the repository root. With the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o prog
./prog
```

With the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cosmo_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Prebuilt archives

Download archives from [GitHub Releases](https://github.com/ricemath/ricemath-cosmo/releases).
Each archive contains the C99 header in `include/` and the libraries in `lib/`.
It also contains `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
You do not need Rust to use these files.
A program finds the shared library through an rpath set by its build, or through a standard folder of the system, never through the folder where the library was built.

The archive name is `ricemath-cosmo-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-cosmo-capi-<version>-<target>.zip`.
A level archive adds the level: `ricemath-cosmo-capi-<version>-<target>-<level>`.
Use the normal archive (the first row of each target) unless you know that you need a level archive.
These archives exist:

| Archive | Target | Level | Libraries | Format |
|---|---|---|---|---|
| `ricemath-cosmo-capi-<version>-x86_64-unknown-linux-gnu` (normal, recommended) | `x86_64-unknown-linux-gnu` | baseline | Shared `.so` and static `.a` | `.tar.gz` |
| `ricemath-cosmo-capi-<version>-aarch64-unknown-linux-gnu` (normal, recommended) | `aarch64-unknown-linux-gnu` | baseline | Shared `.so` and static `.a` | `.tar.gz` |
| `ricemath-cosmo-capi-<version>-x86_64-apple-darwin` (normal, recommended) | `x86_64-apple-darwin` | baseline | Shared `.dylib` and static `.a` | `.tar.gz` |
| `ricemath-cosmo-capi-<version>-aarch64-apple-darwin` (normal, recommended) | `aarch64-apple-darwin` | baseline | Shared `.dylib` and static `.a` | `.tar.gz` |
| `ricemath-cosmo-capi-<version>-x86_64-pc-windows-msvc` (normal, recommended) | `x86_64-pc-windows-msvc` | baseline | Shared `.dll`, import `.dll.lib` and static `.lib` | `.zip` |
| `ricemath-cosmo-capi-<version>-aarch64-pc-windows-msvc` (normal, recommended) | `aarch64-pc-windows-msvc` | baseline | Shared `.dll`, import `.dll.lib` and static `.lib` | `.zip` |
| `ricemath-cosmo-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | `x86-64-v3` | Shared `.so` and static `.a` | `.tar.gz` |
| `ricemath-cosmo-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | `x86-64-v4` | Shared `.so` and static `.a` | `.tar.gz` |
| `ricemath-cosmo-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | `x86-64-v3` | Shared `.dll`, import `.dll.lib` and static `.lib` | `.zip` |
| `ricemath-cosmo-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | `x86-64-v4` | Shared `.dll`, import `.dll.lib` and static `.lib` | `.zip` |

Level archives are built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit.
Each one is checked against the results of the baseline build before it is packed.
If the build processor has no `x86-64-v4`, that archive is built and not run; the release text says so.

To see the level of a processor on Linux, run:

```sh
/lib64/ld-linux-x86-64.so.2 --help
```

The list at the end shows `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.
A program stops on a processor below the level of its archive.
Use the normal archive when you are not sure.

Download `SHA256SUMS.txt` from the same release.
Put all ten archives and `SHA256SUMS.txt` in one directory.
Run this command in that directory before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
On Windows, use a shell that provides `sha256sum`, such as Git Bash.
Extract the archive for your target.
Use its `include/` path to compile your program.
Use its `lib/` path to link your program.
For a shared library, also add its `lib/` path to the runtime library search path.
Linux archives need glibc from Ubuntu 24.04 or a compatible system.

The C archive workflow builds on `v*` and `c-v*` tag pushes.
The tag version must match both Cargo package versions.
A manual workflow run builds archives as workflow artifacts.
Only a tag push attaches archives and checksums to a GitHub Release.

## Quick start

This complete program gets results and shows an error. It uses the flat model `h0 = 70`, `om0 = 0.3`, lambda, `t_cmb0 = 2.725`, `n_eff = 3.046`.

```c
/* The example of docs/c-api.md. The gate compares its output with the document. */
#include <stdio.h>
#include <stdlib.h>

#include "ricemath_cosmo.h"

/* Ends the program when a call that must succeed does not. */
static void check(int32_t status)
{
    if (status != RM_COSMO_OK) {
        (void)fprintf(stderr, "%s\n", rm_cosmo_error_kind_name(status));
        exit(EXIT_FAILURE);
    }
}

int main(void)
{
    /* h0, om0, ode0 (not read when flat), t_cmb0, n_eff, w0, wa, kind, dark_energy */
    const rm_cosmo_params p = {70.0, 0.3, 0.0, 2.725, 3.046, 0.0, 0.0, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
    const rm_cosmo_params_f32 q = {70.0F, 0.3F, 0.0F, 2.725F, 3.046F, 0.0F, 0.0F, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
    rm_cosmo_model_values m;
    double dl = 0.0;
    double x = 0.0;
    float y = 0.0F;
    int32_t status;
    rm_cosmo_error_detail d;

    check(rm_cosmo_model(&p, &m, NULL));
    printf("model: ode0 %.15g, or0 %.15g, ok0 %.15g\n", m.ode0, m.or0, m.ok0);
    check(rm_cosmo_luminosity_distance(&p, 1.0, &dl, NULL));
    printf("luminosity distance at z 1: %.15g Mpc\n", dl);
    check(rm_cosmo_age(&p, 0.0, &x, NULL));
    printf("age at z 0: %.15g Gyr\n", x);
    check(rm_cosmo_distance_modulus(&p, 0.1, &x, NULL));
    printf("distance modulus at z 0.1: %.15g mag\n", x);
    check(rm_cosmo_redshift_at_luminosity_distance(&p, dl, &x, NULL));
    printf("redshift at that luminosity distance: %.15g\n", x);
    check(rm_cosmo_luminosity_distance_f32(&q, 1.0F, &y, NULL));
    printf("f32 luminosity distance at z 1: %.6g Mpc\n", (double)y);

    /* The distance modulus has no value at z 0: x is not written. */
    status = rm_cosmo_distance_modulus(&p, 0.0, &x, &d);
    printf("distance modulus at z 0: status %d (%s)", (int)rm_cosmo_error_kind(status), rm_cosmo_error_kind_name(status));
    if ((status >> 8) != 0) {
        printf(" argument %d", (int)((status >> 8) - 1));
    }
    printf(": %s\n", d.reason);
    return 0;
}
```

Its output:

<!-- expected output of capi/examples/example.c -->
```text
model: ode0 0.699914680948442, or0 8.53190515584357e-05, ok0 0
luminosity distance at z 1: 6607.05237686707 Mpc
age at z 0: 13.4616971036152 Gyr
distance modulus at z 0.1: 38.3151855031058 mag
redshift at that luminosity distance: 1
f32 luminosity distance at z 1: 6607.05 Mpc
distance modulus at z 0: status 2 (no_value): the luminosity distance is not greater than 0
```

This second program shows only the error. Pointers that are `NULL` or invalid inputs give a status that is not 0:

```c
#include <stdio.h>

#include "ricemath_cosmo.h"

int main(void)
{
    const rm_cosmo_params p = {70.0, 0.3, 0.0, 2.725, 3.046, 0.0, 0.0, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
    double x = 0.0;
    rm_cosmo_error_detail d;
    int32_t status = rm_cosmo_age(&p, -1.0, &x, &d);
    printf("code %d, kind %s, field %s: %s\n", (int)status, rm_cosmo_error_kind_name(status), d.field, d.reason);
    return 0;
}
```

```text
code 513, kind invalid_input, field z: must be finite and at least 0
```

## Functions

Each C function is `rm_cosmo_<name>` for `double` and `rm_cosmo_<name>_f32` for `float`. The arguments are, in this order: `params`; then the redshift `z`, the two redshifts `z1` and `z2`, or the `value` of the inverse function (none for `hubble_time` and `hubble_distance`; `sound_horizon` takes `ob0` before `z`); then `out`; then the optional `detail` pointer. Each function returns an `int32_t` status. A redshift is a number that tells how much the light of an object is stretched.

Memory: you own `params`, `out` and `detail`. The library only reads `params` and writes `out` and `detail` during the call. It keeps no pointer and allocates nothing for you. `params` and `out` must not be `NULL`. `detail` may be `NULL`. The strings from `rm_cosmo_status_name`, `rm_cosmo_error_kind_name` and `rm_cosmo_version` are static: do not free them.

| Function | In plain words |
| --- | --- |
| [`rm_cosmo_critical_density`](#critical_density-rm_cosmo_critical_density) | Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. |
| [`rm_cosmo_dark_energy_density_scale`](#dark_energy_density_scale-rm_cosmo_dark_energy_density_scale) | Tells you how much the dark energy density changed since today, at a redshift. |
| [`rm_cosmo_dark_energy_w`](#dark_energy_w-rm_cosmo_dark_energy_w) | Tells you the pressure ratio of dark energy at a redshift. |
| [`rm_cosmo_omega_curvature`](#omega_curvature-rm_cosmo_omega_curvature) | Tells you what share of the total density comes from the bend of space at a redshift. |
| [`rm_cosmo_omega_dark_energy`](#omega_dark_energy-rm_cosmo_omega_dark_energy) | Tells you what share of the total density is dark energy at a redshift. |
| [`rm_cosmo_omega_matter`](#omega_matter-rm_cosmo_omega_matter) | Tells you what share of the total density is matter at a redshift. |
| [`rm_cosmo_omega_neutrino`](#omega_neutrino-rm_cosmo_omega_neutrino) | Tells you what share of the total density is neutrinos at a redshift. |
| [`rm_cosmo_omega_photon`](#omega_photon-rm_cosmo_omega_photon) | Tells you what share of the total density is light from the cosmic microwave background at a redshift. |
| [`rm_cosmo_angular_diameter_distance`](#angular_diameter_distance-rm_cosmo_angular_diameter_distance) | Tells you the distance that links the size of an object to the angle it covers in the sky. |
| [`rm_cosmo_comoving_distance`](#comoving_distance-rm_cosmo_comoving_distance) | Tells you how far away an object is today, along the line of sight, when you know its redshift. |
| [`rm_cosmo_luminosity_distance`](#luminosity_distance-rm_cosmo_luminosity_distance) | Tells you the distance that links how bright an object looks to how bright it really is. |
| [`rm_cosmo_e_function`](#e_function-rm_cosmo_e_function) | Tells you how fast the universe expands at a redshift, compared with now. |
| [`rm_cosmo_hubble_parameter`](#hubble_parameter-rm_cosmo_hubble_parameter) | Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. |
| [`rm_cosmo_inv_e_function`](#inv_e_function-rm_cosmo_inv_e_function) | Tells you the inverse of the expansion ratio at a redshift. |
| [`rm_cosmo_redshift_at_comoving_distance`](#redshift_at_comoving_distance-rm_cosmo_redshift_at_comoving_distance) | Tells you the redshift of an object, when you know its comoving distance. |
| [`rm_cosmo_redshift_at_distance_modulus`](#redshift_at_distance_modulus-rm_cosmo_redshift_at_distance_modulus) | Tells you the redshift of an object, when you know its distance modulus. |
| [`rm_cosmo_redshift_at_luminosity_distance`](#redshift_at_luminosity_distance-rm_cosmo_redshift_at_luminosity_distance) | Tells you the redshift of an object, when you know its luminosity distance. |
| [`rm_cosmo_redshift_at_age`](#redshift_at_age-rm_cosmo_redshift_at_age) | Tells you the redshift at which the universe had a given age. |
| [`rm_cosmo_redshift_at_lookback_time`](#redshift_at_lookback_time-rm_cosmo_redshift_at_lookback_time) | Tells you the redshift of an object, when you know how long ago its light left. |
| [`rm_cosmo_comoving_kpc_per_arcmin`](#comoving_kpc_per_arcmin-rm_cosmo_comoving_kpc_per_arcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. |
| [`rm_cosmo_distance_modulus`](#distance_modulus-rm_cosmo_distance_modulus) | Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. |
| [`rm_cosmo_proper_kpc_per_arcsec`](#proper_kpc_per_arcsec-rm_cosmo_proper_kpc_per_arcsec) | The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60. |
| [`rm_cosmo_lookback_time_between`](#lookback_time_between-rm_cosmo_lookback_time_between) | The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)). |
| [`rm_cosmo_survey_comoving_volume`](#survey_comoving_volume-rm_cosmo_survey_comoving_volume) | The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees). |
| [`rm_cosmo_virial_overdensity_bn98`](#virial_overdensity_bn98-rm_cosmo_virial_overdensity_bn98) | Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge. |
| [`rm_cosmo_halo_radius_kpc`](#halo_radius_kpc-rm_cosmo_halo_radius_kpc) | Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass. |
| [`rm_cosmo_halo_mass_msun`](#halo_mass_msun-rm_cosmo_halo_mass_msun) | Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size. |
| [`rm_cosmo_luminosity_erg_s`](#luminosity_erg_s-rm_cosmo_luminosity_erg_s) | The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only. |
| [`rm_cosmo_flux_erg_s_cm2`](#flux_erg_s_cm2-rm_cosmo_flux_erg_s_cm2) | The inverse of `luminosity_erg_s`. `f64` only. |
| [`rm_cosmo_band_luminosity_erg_s`](#band_luminosity_erg_s-rm_cosmo_band_luminosity_erg_s) | The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only. |
| [`rm_cosmo_nfw_density_msun_kpc3`](#nfw_density_msun_kpc3-rm_cosmo_nfw_density_msun_kpc3) | Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo. |
| [`rm_cosmo_nfw_enclosed_mass_msun`](#nfw_enclosed_mass_msun-rm_cosmo_nfw_enclosed_mass_msun) | Tells you how much mass of an NFW halo lies inside a distance from its centre. |
| [`rm_cosmo_nfw_circular_velocity_km_s`](#nfw_circular_velocity_km_s-rm_cosmo_nfw_circular_velocity_km_s) | Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s. |
| [`rm_cosmo_nfw_potential_km2_s2`](#nfw_potential_km2_s2-rm_cosmo_nfw_potential_km2_s2) | Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2. |
| [`rm_cosmo_nfw_convert_concentration`](#nfw_convert_concentration-rm_cosmo_nfw_convert_concentration) | Tells you the concentration of a halo when you measure its edge at a different overdensity. |
| [`rm_cosmo_halo_concentration`](#halo_concentration-rm_cosmo_halo_concentration) | Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation. |
| [`rm_cosmo_halo_multiplicity`](#halo_multiplicity-rm_cosmo_halo_multiplicity) | Tells you the share of mass in halos of a given size, from a named published mass function fit. |
| [`rm_cosmo_set_key`](#set_key-rm_cosmo_set_key) | Gives the key of a named parameter set. |
| [`rm_cosmo_set_values_of`](#set_values_of-rm_cosmo_set_values_of) | Gives the values of a named parameter set. |
| [`rm_cosmo_set_params`](#set_params-rm_cosmo_set_params) | Builds the model record of a named parameter set. |
| [`rm_cosmo_proper_kpc_per_arcmin`](#proper_kpc_per_arcmin-rm_cosmo_proper_kpc_per_arcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. |
| [`rm_cosmo_age`](#age-rm_cosmo_age) | Tells you how old the universe was when the light of an object left it. |
| [`rm_cosmo_hubble_time`](#hubble_time-rm_cosmo_hubble_time) | Tells you the basic time scale of the model: one divided by the Hubble constant. |
| [`rm_cosmo_lookback_time`](#lookback_time-rm_cosmo_lookback_time) | Tells you how long ago the light of an object left it, when you know its redshift. |
| [`rm_cosmo_angular_diameter_distance_between`](#angular_diameter_distance_between-rm_cosmo_angular_diameter_distance_between) | Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. |
| [`rm_cosmo_comoving_distance_between`](#comoving_distance_between-rm_cosmo_comoving_distance_between) | Tells you how far apart two objects are along the line of sight, when you know both redshifts. |
| [`rm_cosmo_hubble_distance`](#hubble_distance-rm_cosmo_hubble_distance) | Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. |
| [`rm_cosmo_transverse_comoving_distance`](#transverse_comoving_distance-rm_cosmo_transverse_comoving_distance) | Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. |
| [`rm_cosmo_comoving_volume`](#comoving_volume-rm_cosmo_comoving_volume) | Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. |
| [`rm_cosmo_differential_comoving_volume`](#differential_comoving_volume-rm_cosmo_differential_comoving_volume) | Tells you how much space lies in a thin slice of redshift, in one patch of sky. |
| [`rm_cosmo_growth_factor`](#growth_factor-rm_cosmo_growth_factor) | Tells you how much the clumps of matter have grown at a redshift, compared with now. |
| [`rm_cosmo_growth_rate`](#growth_rate-rm_cosmo_growth_rate) | Tells you how fast the clumps of matter grow at a redshift. |
| [`rm_cosmo_particle_horizon`](#particle_horizon-rm_cosmo_particle_horizon) | Tells you how far light could travel from the start of the universe to a redshift. |
| [`rm_cosmo_sound_horizon`](#sound_horizon-rm_cosmo_sound_horizon) | Tells you how far a sound wave could travel in the early hot gas before a redshift. |
| [`rm_cosmo_comoving_volume_between`](#comoving_volume_between-rm_cosmo_comoving_volume_between) | Tells you the volume of space between two redshifts, for the whole sky. |

The examples below use `p` (and `pf` for `f32`) with `h0 = 70`, `om0 = 0.3`, `t_cmb0 = 2.725`, `n_eff = 3.046`. The growth examples use `g` and `gf` with no radiation. Each example prints the `double` result with 15 digits and the `float` result with 6 digits. The helper `check` ends the program when a status is not 0.

**Set-up:**

Each example below is the body of `main` after this block. The block has the includes, the function `check` and the models `p`, `pf`, `g` and `gf`.

```c
#include <stdio.h>
#include <stdlib.h>

#include "ricemath_cosmo.h"

static void check(int32_t s) { if (s != RM_COSMO_OK) { exit(EXIT_FAILURE); } }
const rm_cosmo_params p = {70.0, 0.3, 0.0, 2.725, 3.046, 0.0, 0.0, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
const rm_cosmo_params_f32 pf = {70.0F, 0.3F, 0.0F, 2.725F, 3.046F, 0.0F, 0.0F, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
const rm_cosmo_params g = {70.0, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
const rm_cosmo_params_f32 gf = {70.0F, 0.3F, 0.0F, 0.0F, 0.0F, 0.0F, 0.0F, RM_COSMO_KIND_FLAT, RM_COSMO_DE_LAMBDA};
```

### model (`rm_cosmo_model`)

**In plain words:** Builds the model from `params` and gives you its derived numbers: the dark energy share, the radiation shares and the curvature.

**Call:**

```c
int32_t rm_cosmo_model(const rm_cosmo_params *params, rm_cosmo_model_values *out, rm_cosmo_error_detail *detail);
```

**Inputs:** `params` (not null), `out` (not null) and `detail` (may be null). See [the model](#the-model-rm_cosmo_params).

**Result:** `rm_cosmo_model_values`: each field is in the table in [the model values](#the-model-values-rm_cosmo_model_values). `rm_cosmo_model_f32` writes `rm_cosmo_model_values_f32`.

**Errors:** status `RM_COSMO_INVALID_INPUT` when a model field is out of range. Correct that field. The detail names the field.

**Example:** See the first program in [Quick start](#quick-start).

**Method:** It checks the inputs and derives the dark energy share from the flat condition, and the radiation shares from the temperature of the cosmic microwave background.

### critical_density (`rm_cosmo_critical_density`)

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Call:**

```c
int32_t rm_cosmo_critical_density(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The critical density in kg/m^3. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_critical_density(&p, 1.0, &x, NULL));
check(rm_cosmo_critical_density_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
2.85437881481214e-26
2.85438e-26
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### dark_energy_density_scale (`rm_cosmo_dark_energy_density_scale`)

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Call:**

```c
int32_t rm_cosmo_dark_energy_density_scale(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_dark_energy_density_scale(&p, 1.0, &x, NULL));
check(rm_cosmo_dark_energy_density_scale_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1
1
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It uses the closed formula of the dark energy model of `c`.

### dark_energy_w (`rm_cosmo_dark_energy_w`)

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Call:**

```c
int32_t rm_cosmo_dark_energy_w(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_dark_energy_w(&p, 1.0, &x, NULL));
check(rm_cosmo_dark_energy_w_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
-1
-1
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

### omega_curvature (`rm_cosmo_omega_curvature`)

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Call:**

```c
int32_t rm_cosmo_omega_curvature(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_omega_curvature(&p, 1.0, &x, NULL));
check(rm_cosmo_omega_curvature_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0
0
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the curvature term to this redshift and divides by the total.

### omega_dark_energy (`rm_cosmo_omega_dark_energy`)

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Call:**

```c
int32_t rm_cosmo_omega_dark_energy(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A fraction with no unit. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_omega_dark_energy(&p, 1.0, &x, NULL));
check(rm_cosmo_omega_dark_energy_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.225685758556577
0.225686
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the dark energy density to this redshift and divides by the total.

### omega_matter (`rm_cosmo_omega_matter`)

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Call:**

```c
int32_t rm_cosmo_omega_matter(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_matter_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A fraction with no unit. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_omega_matter(&p, 1.0, &x, NULL));
check(rm_cosmo_omega_matter_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.773874066767408
0.773874
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the matter density of today to this redshift and divides by the total.

### omega_neutrino (`rm_cosmo_omega_neutrino`)

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Call:**

```c
int32_t rm_cosmo_omega_neutrino(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A fraction with no unit. It is 0 for a model with no radiation. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_omega_neutrino(&p, 1.0, &x, NULL));
check(rm_cosmo_omega_neutrino_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.000179988619442696
0.000179989
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the neutrino density to this redshift and divides by the total.

### omega_photon (`rm_cosmo_omega_photon`)

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Call:**

```c
int32_t rm_cosmo_omega_photon(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A fraction with no unit. It is 0 for a model with no radiation. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_omega_photon(&p, 1.0, &x, NULL));
check(rm_cosmo_omega_photon_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.000260186056572403
0.000260186
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It scales the photon density to this redshift and divides by the total.

### angular_diameter_distance (`rm_cosmo_angular_diameter_distance`)

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Call:**

```c
int32_t rm_cosmo_angular_diameter_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The angular diameter distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_angular_diameter_distance(&p, 1.0, &x, NULL));
check(rm_cosmo_angular_diameter_distance_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1651.76309421677
1651.76
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It divides the transverse comoving distance by one plus `z`.

### comoving_distance (`rm_cosmo_comoving_distance`)

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Call:**

```c
int32_t rm_cosmo_comoving_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The comoving distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_comoving_distance(&p, 1.0, &x, NULL));
check(rm_cosmo_comoving_distance_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
3303.52618843354
3303.53
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### luminosity_distance (`rm_cosmo_luminosity_distance`)

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Call:**

```c
int32_t rm_cosmo_luminosity_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The luminosity distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_luminosity_distance(&p, 1.0, &x, NULL));
check(rm_cosmo_luminosity_distance_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
6607.05237686707
6607.05
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

### e_function (`rm_cosmo_e_function`)

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Call:**

```c
int32_t rm_cosmo_e_function(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_e_function(&p, 1.0, &x, NULL));
check(rm_cosmo_e_function_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1.76104508340172
1.76105
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### hubble_parameter (`rm_cosmo_hubble_parameter`)

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Call:**

```c
int32_t rm_cosmo_hubble_parameter(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The Hubble parameter in km/s/Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_hubble_parameter(&p, 1.0, &x, NULL));
check(rm_cosmo_hubble_parameter_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
123.273155838121
123.273
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

### inv_e_function (`rm_cosmo_inv_e_function`)

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Call:**

```c
int32_t rm_cosmo_inv_e_function(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_inv_e_function(&p, 1.0, &x, NULL));
check(rm_cosmo_inv_e_function_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.567844633522017
0.567845
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It computes one divided by `e_function`.

### redshift_at_comoving_distance (`rm_cosmo_redshift_at_comoving_distance`)

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Call:**

```c
int32_t rm_cosmo_redshift_at_comoving_distance(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `double` | Mpc | the target value | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The redshift, no unit. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- status `RM_COSMO_NO_VALUE`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- status `RM_COSMO_NO_CONVERGENCE`: the search does not finish in 200 steps. Choose another target.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_redshift_at_comoving_distance(&p, 3000.0, &x, NULL));
check(rm_cosmo_redshift_at_comoving_distance_f32(&pf, 3000.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.879533378819956
0.879533
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### redshift_at_distance_modulus (`rm_cosmo_redshift_at_distance_modulus`)

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Call:**

```c
int32_t rm_cosmo_redshift_at_distance_modulus(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `double` | mag | the target value | finite |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The redshift, no unit. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- status `RM_COSMO_NO_VALUE`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- status `RM_COSMO_NO_CONVERGENCE`: the search does not finish in 200 steps. Choose another target.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_redshift_at_distance_modulus(&p, 44.0, &x, NULL));
check(rm_cosmo_redshift_at_distance_modulus_f32(&pf, 44.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.963407987608379
0.963408
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### redshift_at_luminosity_distance (`rm_cosmo_redshift_at_luminosity_distance`)

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Call:**

```c
int32_t rm_cosmo_redshift_at_luminosity_distance(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `double` | Mpc | the target value | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The redshift, no unit. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- status `RM_COSMO_NO_VALUE`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- status `RM_COSMO_NO_CONVERGENCE`: the search does not finish in 200 steps. Choose another target.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_redshift_at_luminosity_distance(&p, 6000.0, &x, NULL));
check(rm_cosmo_redshift_at_luminosity_distance_f32(&pf, 6000.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.924951762506034
0.924952
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### redshift_at_age (`rm_cosmo_redshift_at_age`)

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Call:**

```c
int32_t rm_cosmo_redshift_at_age(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `double` | Gyr | the target value | finite, above 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The redshift, no unit. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- status `RM_COSMO_NO_VALUE`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- status `RM_COSMO_NO_CONVERGENCE`: the search does not finish in 200 steps. Choose another target.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_redshift_at_age(&p, 5.0, &x, NULL));
check(rm_cosmo_redshift_at_age_f32(&pf, 5.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1.210039469699
1.21004
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

### redshift_at_lookback_time (`rm_cosmo_redshift_at_lookback_time`)

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Call:**

```c
int32_t rm_cosmo_redshift_at_lookback_time(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `value` | `double` | Gyr | the target value | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The redshift, no unit. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `value` is not finite or is out of its range. Give a finite value in the unit of the target.
- status `RM_COSMO_NO_VALUE`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside that range.
- status `RM_COSMO_NO_CONVERGENCE`: the search does not finish in 200 steps. Choose another target.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_redshift_at_lookback_time(&p, 5.0, &x, NULL));
check(rm_cosmo_redshift_at_lookback_time_f32(&pf, 5.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.494339421929506
0.494339
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### comoving_kpc_per_arcmin (`rm_cosmo_comoving_kpc_per_arcmin`)

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Call:**

```c
int32_t rm_cosmo_comoving_kpc_per_arcmin(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A length in comoving kpc for each arcminute. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_comoving_kpc_per_arcmin(&p, 1.0, &x, NULL));
check(rm_cosmo_comoving_kpc_per_arcmin_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
960.95681523373
960.957
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### distance_modulus (`rm_cosmo_distance_modulus`)

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Call:**

```c
int32_t rm_cosmo_distance_modulus(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The distance modulus in magnitudes. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_distance_modulus(&p, 1.0, &x, NULL));
check(rm_cosmo_distance_modulus_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
44.1000387482797
44.1
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### proper_kpc_per_arcmin (`rm_cosmo_proper_kpc_per_arcmin`)

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Call:**

```c
int32_t rm_cosmo_proper_kpc_per_arcmin(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A length in kpc for each arcminute, at the time of emission. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_proper_kpc_per_arcmin(&p, 1.0, &x, NULL));
check(rm_cosmo_proper_kpc_per_arcmin_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
480.478407616865
480.478
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### age (`rm_cosmo_age`)

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Call:**

```c
int32_t rm_cosmo_age(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The age in Gyr. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_age(&p, 1.0, &x, NULL));
check(rm_cosmo_age_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
5.74697651456171
5.74698
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### hubble_time (`rm_cosmo_hubble_time`)

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Call:**

```c
int32_t rm_cosmo_hubble_time(const rm_cosmo_params *params, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_time_f32(const rm_cosmo_params_f32 *params, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The Hubble time in Gyr (one Gyr is one billion years). It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: the model is not valid. Correct the model fields. For a valid model this function does not fail.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_hubble_time(&p, &x, NULL));
check(rm_cosmo_hubble_time_f32(&pf, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
13.9684603097256
13.9685
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It divides a fixed constant by the Hubble constant.

### lookback_time (`rm_cosmo_lookback_time`)

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Call:**

```c
int32_t rm_cosmo_lookback_time(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The lookback time in Gyr. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_lookback_time(&p, 1.0, &x, NULL));
check(rm_cosmo_lookback_time_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
7.71472058905346
7.71472
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### angular_diameter_distance_between (`rm_cosmo_angular_diameter_distance_between`)

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Call:**

```c
int32_t rm_cosmo_angular_diameter_distance_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `double` | no unit | the first redshift | finite, at least 0, not above z2 |
| `z2` | `double` | no unit | the second redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The angular diameter distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`, or the model is not valid. Give finite redshifts with `z1` not above `z2`.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_angular_diameter_distance_between(&p, 0.5, 1.0, &x, NULL));
check(rm_cosmo_angular_diameter_distance_between_f32(&pf, 0.5F, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
707.494242854218
707.494
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### comoving_distance_between (`rm_cosmo_comoving_distance_between`)

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Call:**

```c
int32_t rm_cosmo_comoving_distance_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `double` | no unit | the first redshift | finite, at least 0, not above z2 |
| `z2` | `double` | no unit | the second redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The comoving distance between the two redshifts in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`, or the model is not valid. Give finite redshifts with `z1` not above `z2`.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_comoving_distance_between(&p, 0.5, 1.0, &x, NULL));
check(rm_cosmo_comoving_distance_between_f32(&pf, 0.5F, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1414.98848570844
1414.99
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### hubble_distance (`rm_cosmo_hubble_distance`)

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Call:**

```c
int32_t rm_cosmo_hubble_distance(const rm_cosmo_params *params, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_distance_f32(const rm_cosmo_params_f32 *params, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The Hubble distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: the model is not valid. Correct the model fields. For a valid model this function does not fail.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_hubble_distance(&p, &x, NULL));
check(rm_cosmo_hubble_distance_f32(&pf, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
4282.7494
4282.75
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It divides the speed of light by the Hubble constant.

### transverse_comoving_distance (`rm_cosmo_transverse_comoving_distance`)

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Call:**

```c
int32_t rm_cosmo_transverse_comoving_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The transverse comoving distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_transverse_comoving_distance(&p, 1.0, &x, NULL));
check(rm_cosmo_transverse_comoving_distance_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
3303.52618843354
3303.53
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

### comoving_volume (`rm_cosmo_comoving_volume`)

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Call:**

```c
int32_t rm_cosmo_comoving_volume(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The comoving volume in Mpc^3. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_comoving_volume(&p, 1.0, &x, NULL));
check(rm_cosmo_comoving_volume_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
151015620443.951
1.51016e+11
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### differential_comoving_volume (`rm_cosmo_differential_comoving_volume`)

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Call:**

```c
int32_t rm_cosmo_differential_comoving_volume(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area). It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_differential_comoving_volume(&p, 1.0, &x, NULL));
check(rm_cosmo_differential_comoving_volume_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
26540414220.7823
2.65404e+10
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### growth_factor (`rm_cosmo_growth_factor`)

**In plain words:** Tells you how much the clumps of matter have grown at a redshift, compared with now. Use it to scale the size of structure from one time to another.

**Call:**

```c
int32_t rm_cosmo_growth_factor(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A number with no unit. It is 1 at redshift 0 and gets smaller as `z` grows. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_INVALID_INPUT`: the model has radiation, is not a Lambda model, or has no matter. Use a Lambda model with `t_cmb0` 0.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_growth_factor(&g, 1.0, &x, NULL));
check(rm_cosmo_growth_factor_f32(&gf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.611805753300607
0.611806
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It solves the equation for the growth of small density changes in matter.

### growth_rate (`rm_cosmo_growth_rate`)

**In plain words:** Tells you how fast the clumps of matter grow at a redshift. Use it to model how galaxies move toward each other.

**Call:**

```c
int32_t rm_cosmo_growth_rate(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A number with no unit: the logarithmic growth rate. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_INVALID_INPUT`: the model has radiation, is not a Lambda model, or has no matter. Use a Lambda model with `t_cmb0` 0.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_growth_rate(&g, 1.0, &x, NULL));
check(rm_cosmo_growth_rate_f32(&gf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.869285121185007
0.869285
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes the logarithmic change of the growth factor with the scale of the universe.

### particle_horizon (`rm_cosmo_particle_horizon`)

**In plain words:** Tells you how far light could travel from the start of the universe to a redshift. Use it to know which regions could have talked to each other.

**Call:**

```c
int32_t rm_cosmo_particle_horizon(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The comoving distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_particle_horizon(&p, 1.0, &x, NULL));
check(rm_cosmo_particle_horizon_f32(&pf, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
10590.6603828169
10590.7
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the speed of light over the expansion history, from the start of the universe to `z`.

### sound_horizon (`rm_cosmo_sound_horizon`)

**In plain words:** Tells you how far a sound wave could travel in the early hot gas before a redshift. Use it as a ruler for large patterns in the sky.

**Call:**

```c
int32_t rm_cosmo_sound_horizon(const rm_cosmo_params *params, double ob0, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_f32(const rm_cosmo_params_f32 *params, float ob0, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `ob0` | `double` | no unit | the baryon share of the density today | above 0 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The comoving distance in Mpc. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `ob0` or `z` is out of range, or the model is not valid. Give a baryon share `ob0` above 0 and a finite `z` of at least 0.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_sound_horizon(&p, 0.05, 1.0, &x, NULL));
check(rm_cosmo_sound_horizon_f32(&pf, 0.05F, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1077.04070809122
1077.04
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the speed of sound in the gas of photons and baryons over the expansion history.

### comoving_volume_between (`rm_cosmo_comoving_volume_between`)

**In plain words:** Tells you the volume of space between two redshifts, for the whole sky. Use it to count how many objects a survey can hold.

**Call:**

```c
int32_t rm_cosmo_comoving_volume_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `double` | no unit | the first redshift | finite, at least 0, not above z2 |
| `z2` | `double` | no unit | the second redshift | finite, at least 0 |
| `out` | `double *` | see Result | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The comoving volume in Mpc^3. It goes to `*out` as a `double`. The `_f32` call takes `rm_cosmo_params_f32` and `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`, or the model is not valid. Give finite redshifts with `z1` not above `z2`.
- status `RM_COSMO_NO_VALUE`: the result has no value at this redshift, for example when a density is not above 0 or the result does not fit in the number type. Choose another redshift or model.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_comoving_volume_between(&p, 0.5, 1.0, &x, NULL));
check(rm_cosmo_comoving_volume_between_f32(&pf, 0.5F, 1.0F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
122801560300.336
1.22802e+11
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It takes the difference of the two comoving volumes.

### power_spectrum_eh98 (`rm_cosmo_power_spectrum_eh98`)

**In plain words:** Gives the power of matter fluctuations at a wave number and redshift. It uses the transfer function of Eisenstein and Hu (1998) and the growth of the model.

**Call:**

```c
int32_t rm_cosmo_power_spectrum_eh98(const rm_cosmo_params *params, double k, double z, double n_s, double amplitude, double omega_b, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_f32(const rm_cosmo_params_f32 *params, float k, float z, float n_s, float amplitude, float omega_b, float t_cmb, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | ``const rm_cosmo_params *`` | none | the model of the universe. Not null | h0 above 0; om0 above 0; no radiation (t_cmb0 and n_eff 0) |
| `k` | ``double`` | h/Mpc | the wave number | finite, above 0 |
| `z` | ``double`` | no unit | the redshift | finite, at least 0 |
| `n_s` | ``double`` | no unit | the slope of the primordial spectrum | finite |
| `amplitude` | ``double`` | (Mpc/h)^(3+n_s) | the amplitude of the spectrum | finite, above 0 |
| `omega_b` | ``double`` | no unit | the density of baryons | above 0, below om0 |
| `t_cmb` | ``double`` | K | the temperature of the CMB | above 0 |
| `out` | ``double *`` | see Result | where the result goes. Not null | valid and writable |
| `detail` | ``rm_cosmo_error_detail *`` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The power in (Mpc/h)^3. It goes to `*out` as a `double`. The `_f32` call takes `float` values and `rm_cosmo_params_f32` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: an input is not finite or outside its limits, or the model is not valid. Give valid values.
- status `RM_COSMO_NO_VALUE`: the result has no value or does not fit in the number type. Choose other values.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_power_spectrum_eh98(&g, 0.1, 0.0, 0.96, 25000.0, 0.05, 2.725, &x, NULL));
check(rm_cosmo_power_spectrum_eh98_f32(&gf, 0.1F, 0.0F, 0.96F, 25000.0F, 0.05F, 2.725F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
45.3764021342702
45.3764
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It multiplies the amplitude, k to the power n_s, the squared transfer function and the squared growth factor.

### sigma8_from_amplitude (`rm_cosmo_sigma8_from_amplitude`)

**In plain words:** Gives sigma8, the size of the fluctuations in spheres of 8 Mpc/h, for a given amplitude of the spectrum.

**Call:**

```c
int32_t rm_cosmo_sigma8_from_amplitude(const rm_cosmo_params *params, double n_s, double amplitude, double omega_b, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_f32(const rm_cosmo_params_f32 *params, float n_s, float amplitude, float omega_b, float t_cmb, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | ``const rm_cosmo_params *`` | none | the model of the universe. Not null | h0 above 0; om0 above 0; no radiation (t_cmb0 and n_eff 0) |
| `n_s` | ``double`` | no unit | the slope of the primordial spectrum | finite |
| `amplitude` | ``double`` | (Mpc/h)^(3+n_s) | the amplitude of the spectrum | finite, above 0 |
| `omega_b` | ``double`` | no unit | the density of baryons | above 0, below om0 |
| `t_cmb` | ``double`` | K | the temperature of the CMB | above 0 |
| `out` | ``double *`` | see Result | where the result goes. Not null | valid and writable |
| `detail` | ``rm_cosmo_error_detail *`` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** Sigma8, with no unit. It goes to `*out` as a `double`. The `_f32` call takes `float` values and `rm_cosmo_params_f32` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: an input is not finite or outside its limits, or the model is not valid. Give valid values.
- status `RM_COSMO_NO_VALUE`: the result has no value or does not fit in the number type. Choose other values.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_sigma8_from_amplitude(&g, 0.96, 25000.0, 0.05, 2.725, &x, NULL));
check(rm_cosmo_sigma8_from_amplitude_f32(&gf, 0.96F, 25000.0F, 0.05F, 2.725F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.0730170605085762
0.0730171
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It integrates the power spectrum with a top-hat window of radius 8 Mpc/h.

### amplitude_from_sigma8 (`rm_cosmo_amplitude_from_sigma8`)

**In plain words:** Gives the amplitude of the spectrum for a given sigma8. It is the inverse of `sigma8_from_amplitude`.

**Call:**

```c
int32_t rm_cosmo_amplitude_from_sigma8(const rm_cosmo_params *params, double n_s, double sigma8, double omega_b, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_f32(const rm_cosmo_params_f32 *params, float n_s, float sigma8, float omega_b, float t_cmb, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | ``const rm_cosmo_params *`` | none | the model of the universe. Not null | h0 above 0; om0 above 0; no radiation (t_cmb0 and n_eff 0) |
| `n_s` | ``double`` | no unit | the slope of the primordial spectrum | finite |
| `sigma8` | ``double`` | no unit | the wanted sigma8 | finite, above 0 |
| `omega_b` | ``double`` | no unit | the density of baryons | above 0, below om0 |
| `t_cmb` | ``double`` | K | the temperature of the CMB | above 0 |
| `out` | ``double *`` | see Result | where the result goes. Not null | valid and writable |
| `detail` | ``rm_cosmo_error_detail *`` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The amplitude in (Mpc/h)^(3+n_s). It goes to `*out` as a `double`. The `_f32` call takes `float` values and `rm_cosmo_params_f32` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: an input is not finite or outside its limits, or the model is not valid. Give valid values.
- status `RM_COSMO_NO_VALUE`: the result has no value or does not fit in the number type. Choose other values.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_amplitude_from_sigma8(&g, 0.96, 0.8, 0.05, 2.725, &x, NULL));
check(rm_cosmo_amplitude_from_sigma8_f32(&gf, 0.96F, 0.8F, 0.05F, 2.725F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
3001036.60006757
3.00104e+06
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** The spectrum is linear in the amplitude, so it scales the amplitude by the square of the ratio of the wanted sigma8 to the sigma8 of amplitude 1.

### transfer_eh98 (`rm_cosmo_transfer_eh98`)

**In plain words:** Gives the transfer function of matter, with the baryon wiggles, of Eisenstein and Hu (1998).

**Call:**

```c
int32_t rm_cosmo_transfer_eh98(double k, double omega_m, double omega_b, double h, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_f32(float k, float omega_m, float omega_b, float h, float t_cmb, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | ``double`` | h/Mpc | the wave number | finite, above 0 |
| `omega_m` | ``double`` | no unit | the matter density | above 0 |
| `omega_b` | ``double`` | no unit | the density of baryons | above 0, below omega_m |
| `h` | ``double`` | no unit | the Hubble parameter over 100 km/s/Mpc | above 0 |
| `t_cmb` | ``double`` | K | the temperature of the CMB | above 0 |
| `out` | ``double *`` | see Result | where the result goes. Not null | valid and writable |
| `detail` | ``rm_cosmo_error_detail *`` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The transfer function, with no unit. It is 1 at very small k. It goes to `*out` as a `double`. The `_f32` call takes `float` values and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: an input is not finite or outside its limits. Give valid values.
- status `RM_COSMO_NO_VALUE`: the result has no value or does not fit in the number type. Choose other values.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_transfer_eh98(0.1, 0.3, 0.05, 0.7, 2.725, &x, NULL));
check(rm_cosmo_transfer_eh98_f32(0.1F, 0.3F, 0.05F, 0.7F, 2.725F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.128660437738144
0.12866
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the fitting formulas of the paper for cold dark matter and baryons.

### transfer_eh98_nowiggle (`rm_cosmo_transfer_eh98_nowiggle`)

**In plain words:** Gives the smooth transfer function of Eisenstein and Hu (1998), without the baryon wiggles.

**Call:**

```c
int32_t rm_cosmo_transfer_eh98_nowiggle(double k, double omega_m, double omega_b, double h, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_f32(float k, float omega_m, float omega_b, float h, float t_cmb, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | ``double`` | h/Mpc | the wave number | finite, above 0 |
| `omega_m` | ``double`` | no unit | the matter density | above 0 |
| `omega_b` | ``double`` | no unit | the density of baryons | above 0, below omega_m |
| `h` | ``double`` | no unit | the Hubble parameter over 100 km/s/Mpc | above 0 |
| `t_cmb` | ``double`` | K | the temperature of the CMB | above 0 |
| `out` | ``double *`` | see Result | where the result goes. Not null | valid and writable |
| `detail` | ``rm_cosmo_error_detail *`` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The transfer function, with no unit. It is 1 at very small k. It goes to `*out` as a `double`. The `_f32` call takes `float` values and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: an input is not finite or outside its limits. Give valid values.
- status `RM_COSMO_NO_VALUE`: the result has no value or does not fit in the number type. Choose other values.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_transfer_eh98_nowiggle(0.1, 0.3, 0.05, 0.7, 2.725, &x, NULL));
check(rm_cosmo_transfer_eh98_nowiggle_f32(0.1F, 0.3F, 0.05F, 0.7F, 2.725F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
0.1312570633083
0.131257
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the no-wiggle fitting formula of the paper.

### recombination_redshift_hs96 (`rm_cosmo_recombination_redshift_hs96`)

**In plain words:** Gives the redshift of recombination, when the hydrogen becomes neutral. It uses the fit of Hu and Sugiyama (1996).

**Call:**

```c
int32_t rm_cosmo_recombination_redshift_hs96(double baryon_h2, double matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_f32(float baryon_h2, float matter_h2, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `baryon_h2` | ``double`` | no unit | the physical baryon density, Omega_b h^2 | above 0 |
| `matter_h2` | ``double`` | no unit | the physical matter density, Omega_m h^2 | above 0 |
| `out` | ``double *`` | see Result | where the result goes. Not null | valid and writable |
| `detail` | ``rm_cosmo_error_detail *`` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The redshift, with no unit. It goes to `*out` as a `double`. The `_f32` call takes `float` values and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: an input is not finite or is not above 0. Give valid values.
- status `RM_COSMO_NO_VALUE`: the result has no value or does not fit in the number type. Choose other values.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_recombination_redshift_hs96(0.0224, 0.143, &x, NULL));
check(rm_cosmo_recombination_redshift_hs96_f32(0.0224F, 0.143F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1091.86359170862
1091.86
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the fitting formula of the paper.

### drag_redshift_eh98 (`rm_cosmo_drag_redshift_eh98`)

**In plain words:** Gives the redshift of the drag epoch, when the baryons stop to feel the photons. It uses the fit of Eisenstein and Hu (1998).

**Call:**

```c
int32_t rm_cosmo_drag_redshift_eh98(double baryon_h2, double matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_f32(float baryon_h2, float matter_h2, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `baryon_h2` | ``double`` | no unit | the physical baryon density, Omega_b h^2 | above 0 |
| `matter_h2` | ``double`` | no unit | the physical matter density, Omega_m h^2 | above 0 |
| `out` | ``double *`` | see Result | where the result goes. Not null | valid and writable |
| `detail` | ``rm_cosmo_error_detail *`` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The redshift, with no unit. It goes to `*out` as a `double`. The `_f32` call takes `float` values and writes a `float`. `*out` changes only when the status is 0.

**Errors:**

- status `RM_COSMO_INVALID_INPUT`: an input is not finite or is not above 0. Give valid values.
- status `RM_COSMO_NO_VALUE`: the result has no value or does not fit in the number type. Choose other values.

**Example:**

```c
double x = 0.0;
float y = 0.0F;
check(rm_cosmo_drag_redshift_eh98(0.0224, 0.143, &x, NULL));
check(rm_cosmo_drag_redshift_eh98_f32(0.0224F, 0.143F, &y, NULL));
printf("%.15g\n%.6g\n", x, (double)y);
```

```text
1020.78208811562
1020.78
```

The first line is the `f64` result. The second line is the `f32` result.

**Method:** It evaluates the fitting formula of the paper.

### proper_kpc_per_arcsec (`rm_cosmo_proper_kpc_per_arcsec`)

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Call:**

```c
int32_t rm_cosmo_proper_kpc_per_arcsec(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcsec_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | kpc per arcsecond | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A length in kpc for each arcsecond, at the time of emission. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not finite or is below 0, or the model is not valid. Give a finite `z` of at least 0.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_proper_kpc_per_arcsec(&p, 1.0, &x, NULL));
printf("%.15g\n", x);
```

```text
8.00797346028109
```

**Method:** It divides the proper kpc per arcminute by 60.

### lookback_time_between (`rm_cosmo_lookback_time_between`)

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Call:**

```c
int32_t rm_cosmo_lookback_time_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `double` | no unit | the first redshift | finite, at least 0 |
| `z2` | `double` | no unit | the second redshift | finite, at least 0 |
| `out` | `double *` | Gyr | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A time in Gyr. It is the lookback time of `z2` minus that of `z1`. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z1` or `z2` is not finite or is below 0, or the model is not valid.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_lookback_time_between(&p, 0.5, 1.0, &x, NULL));
printf("%.15g\n", x);
```

```text
2.67429959122135
```

**Method:** It integrates dz / ((1+z) H(z)) from `z1` to `z2` with the same rule as the lookback time.

### survey_comoving_volume (`rm_cosmo_survey_comoving_volume`)

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Call:**

```c
int32_t rm_cosmo_survey_comoving_volume(const rm_cosmo_params *params, double z1, double z2, double area_deg2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_survey_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float area_deg2, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z1` | `double` | no unit | the lower redshift | finite, at least 0 |
| `z2` | `double` | no unit | the upper redshift | finite, at least 0 |
| `area_deg2` | `double` | square degrees | the area of the survey | above 0 and at most the whole sky |
| `out` | `double *` | Mpc^3 | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A volume in Mpc^3. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `area_deg2` is not above 0 or is larger than the whole sky, a redshift is not valid, or the model is not valid.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_survey_comoving_volume(&p, 0.5, 1.0, 1000.0, &x, NULL));
printf("%.15g\n", x);
```

```text
2976793824.76002
```

**Method:** It takes the comoving volume between `z1` and `z2` and scales it by the area over the whole sky.

### virial_overdensity_bn98 (`rm_cosmo_virial_overdensity_bn98`)

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Call:**

```c
int32_t rm_cosmo_virial_overdensity_bn98(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_virial_overdensity_bn98_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | no unit | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The overdensity, a number without unit. It is 18 pi squared at redshift 0 when om0 is 1. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: The model is not flat with a cosmological constant (status `RM_COSMO_NO_VALUE`), or `z` is not valid.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_virial_overdensity_bn98(&p, 0.0, &x, NULL));
printf("%.15g\n", x);
```

```text
101.142879219608
```

**Method:** It uses the fit of Bryan and Norman (1998) to the mean density, as a multiple of the critical density.

### halo_radius_kpc (`rm_cosmo_halo_radius_kpc`)

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Call:**

```c
int32_t rm_cosmo_halo_radius_kpc(const rm_cosmo_params *params, double z, double mass_msun, double overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_radius_kpc_f32(const rm_cosmo_params_f32 *params, float z, float mass_msun, float overdensity, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `mass_msun` | `double` | solar masses | the mass of the halo | finite, above 0 |
| `overdensity` | `double` | no unit | the multiple of the critical density | finite, above 0 |
| `out` | `double *` | kpc | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A radius in kpc. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `mass_msun` or `overdensity` is not above 0, `z` is not valid, or the model is not valid.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_halo_radius_kpc(&p, 0.0, 1.0e12, 200.0, &x, NULL));
printf("%.15g\n", x);
```

```text
206.278993139937
```

**Method:** It sets the mass equal to the overdensity times the critical density at `z` times the volume of a sphere, and solves for the radius.

### halo_mass_msun (`rm_cosmo_halo_mass_msun`)

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Call:**

```c
int32_t rm_cosmo_halo_mass_msun(const rm_cosmo_params *params, double z, double radius_kpc, double overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_mass_msun_f32(const rm_cosmo_params_f32 *params, float z, float radius_kpc, float overdensity, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `radius_kpc` | `double` | kpc | the radius of the halo | finite, above 0 |
| `overdensity` | `double` | no unit | the multiple of the critical density | finite, above 0 |
| `out` | `double *` | solar masses | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A mass in solar masses. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `radius_kpc` or `overdensity` is not above 0, `z` is not valid, or the model is not valid.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_halo_mass_msun(&p, 0.0, 206.0, 200.0, &x, NULL));
printf("%.15g\n", x);
```

```text
995947973666.526
```

**Method:** It multiplies the overdensity, the critical density at `z` and the volume of a sphere of the given radius.

### luminosity_erg_s (`rm_cosmo_luminosity_erg_s`)

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Call:**

```c
int32_t rm_cosmo_luminosity_erg_s(const rm_cosmo_params *params, double z, double flux_erg_s_cm2, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `flux_erg_s_cm2` | `double` | erg per second per cm^2 | the flux | finite, at least 0 |
| `out` | `double *` | erg per second | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A luminosity in erg/s. There is no `_f32` call. It goes to `*out` as a `double`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` or the flux is not valid, or the model is not valid.

The line is the `f64` result.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_luminosity_erg_s(&p, 0.5, 1.0e-13, &x, NULL));
printf("%.15g\n", x);
```

```text
9.60162613553017e+43
```

**Method:** It multiplies the flux by 4 pi times the square of the luminosity distance.

### flux_erg_s_cm2 (`rm_cosmo_flux_erg_s_cm2`)

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Call:**

```c
int32_t rm_cosmo_flux_erg_s_cm2(const rm_cosmo_params *params, double z, double luminosity_erg_s, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `luminosity_erg_s` | `double` | erg per second | the luminosity | finite, at least 0 |
| `out` | `double *` | erg per second per cm^2 | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A flux in erg/s/cm^2. There is no `_f32` call. It goes to `*out` as a `double`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` or the luminosity is not valid, or the model is not valid.

The line is the `f64` result.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_flux_erg_s_cm2(&p, 0.5, 1.0e44, &x, NULL));
printf("%.15g\n", x);
```

```text
1.04149024955217e-13
```

**Method:** It divides the luminosity by 4 pi times the square of the luminosity distance.

### band_luminosity_erg_s (`rm_cosmo_band_luminosity_erg_s`)

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Call:**

```c
int32_t rm_cosmo_band_luminosity_erg_s(const rm_cosmo_params *params, double z, double flux_erg_s_cm2, double photon_index, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cosmo_params *` | none | the model of the universe. Not null | h0 above 0; om0 at least 0; om0 plus the radiation share at most 1 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `flux_erg_s_cm2` | `double` | erg per second per cm^2 | the flux in the band | finite, at least 0 |
| `photon_index` | `double` | no unit | the photon index | finite |
| `out` | `double *` | erg per second | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A luminosity in erg/s. There is no `_f32` call. It goes to `*out` as a `double`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z`, the flux or the photon index is not valid, or the model is not valid.

The line is the `f64` result.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_band_luminosity_erg_s(&p, 0.5, 1.0e-13, 1.7, &x, NULL));
printf("%.15g\n", x);
```

```text
8.501927825789e+43
```

**Method:** It multiplies the flux by 4 pi times the square of the luminosity distance and by the K-correction (1+z) to the power of (photon index minus 2).

### nfw_density_msun_kpc3 (`rm_cosmo_nfw_density_msun_kpc3`)

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Call:**

```c
int32_t rm_cosmo_nfw_density_msun_kpc3(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_density_msun_kpc3_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `double` | solar masses | the mass of the halo | finite, above 0 |
| `radius_kpc` | `double` | kpc | the radius of the halo | finite, above 0 |
| `concentration` | `double` | no unit | the concentration | finite, above 0 |
| `r_kpc` | `double` | kpc | the radius of the point | finite, above 0 |
| `out` | `double *` | solar masses per kpc^3 | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A density in solar masses per kpc^3. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: An input is not finite or not above 0.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_nfw_density_msun_kpc3(1.0e12, 200.0, 10.0, 20.0, &x, NULL));
printf("%.15g\n", x);
```

```text
1670330.93563628
```

**Method:** It sets the density to rho_s / ((r/r_s)(1+r/r_s)^2), where r_s is the radius divided by the concentration and rho_s comes from the mass.

### nfw_enclosed_mass_msun (`rm_cosmo_nfw_enclosed_mass_msun`)

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Call:**

```c
int32_t rm_cosmo_nfw_enclosed_mass_msun(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_enclosed_mass_msun_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `double` | solar masses | the mass of the halo | finite, above 0 |
| `radius_kpc` | `double` | kpc | the radius of the halo | finite, above 0 |
| `concentration` | `double` | no unit | the concentration | finite, above 0 |
| `r_kpc` | `double` | kpc | the radius of the point | finite, above 0 |
| `out` | `double *` | solar masses | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A mass in solar masses. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: An input is not finite or not above 0.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_nfw_enclosed_mass_msun(1.0e12, 200.0, 10.0, 20.0, &x, NULL));
printf("%.15g\n", x);
```

```text
129733083317.25
```

**Method:** It uses the mass inside r of the NFW profile, in proportion to ln(1+x) - x/(1+x) with x = r/r_s.

### nfw_circular_velocity_km_s (`rm_cosmo_nfw_circular_velocity_km_s`)

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Call:**

```c
int32_t rm_cosmo_nfw_circular_velocity_km_s(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_circular_velocity_km_s_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `double` | solar masses | the mass of the halo | finite, above 0 |
| `radius_kpc` | `double` | kpc | the radius of the halo | finite, above 0 |
| `concentration` | `double` | no unit | the concentration | finite, above 0 |
| `r_kpc` | `double` | kpc | the radius of the point | finite, above 0 |
| `out` | `double *` | km per second | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A speed in km/s. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: An input is not finite or not above 0.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_nfw_circular_velocity_km_s(1.0e12, 200.0, 10.0, 20.0, &x, NULL));
printf("%.15g\n", x);
```

```text
167.028629063136
```

**Method:** It takes the square root of G times the enclosed mass divided by r.

### nfw_potential_km2_s2 (`rm_cosmo_nfw_potential_km2_s2`)

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Call:**

```c
int32_t rm_cosmo_nfw_potential_km2_s2(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_potential_km2_s2_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `double` | solar masses | the mass of the halo | finite, above 0 |
| `radius_kpc` | `double` | kpc | the radius of the halo | finite, above 0 |
| `concentration` | `double` | no unit | the concentration | finite, above 0 |
| `r_kpc` | `double` | kpc | the radius of the point | finite, above 0 |
| `out` | `double *` | km^2 per second^2 | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A potential in km^2/s^2. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: An input is not finite or not above 0.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_nfw_potential_km2_s2(1.0e12, 200.0, 10.0, 20.0, &x, NULL));
printf("%.15g\n", x);
```

```text
-100119.55741866
```

**Method:** It uses the potential of the NFW profile, proportional to -ln(1+x)/x with x = r/r_s.

### nfw_convert_concentration (`rm_cosmo_nfw_convert_concentration`)

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Call:**

```c
int32_t rm_cosmo_nfw_convert_concentration(double concentration, double overdensity_from, double overdensity_to, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_convert_concentration_f32(float concentration, float overdensity_from, float overdensity_to, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `concentration` | `double` | no unit | the concentration at the first overdensity | finite, above 0 |
| `overdensity_from` | `double` | no unit | the first overdensity | finite, above 0 |
| `overdensity_to` | `double` | no unit | the second overdensity | finite, above 0 |
| `out` | `double *` | no unit | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The concentration at the second overdensity. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: An input is not finite or not above 0, or no solution exists.

**Example:**

```c
double x = 0.0;
check(rm_cosmo_nfw_convert_concentration(5.0, 200.0, 500.0, &x, NULL));
printf("%.15g\n", x);
```

```text
3.30515572185149
```

**Method:** It solves for the concentration that gives the same NFW profile at the other overdensity.

### halo_concentration (`rm_cosmo_halo_concentration`)

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Call:**

```c
int32_t rm_cosmo_halo_concentration(const char *key, double mass_msun_per_h, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_concentration_f32(const char *key, float mass_msun_per_h, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `const char *` | text | the name of the relation, for example `duffy2008_200c_full_z0_2` | a known key |
| `mass_msun_per_h` | `double` | solar masses per h | the halo mass over the small h | finite, above 0 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | no unit | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The concentration, a number without unit. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: The key is unknown, or an input is not valid (status `RM_COSMO_INVALID_INPUT`); the key is null (status `RM_COSMO_NULL_POINTER`).

**Example:**

```c
double x = 0.0;
check(rm_cosmo_halo_concentration("duffy2008_200c_full_z0_2", 2.0e12, 0.0, &x, NULL));
printf("%.15g\n", x);
```

```text
5.71
```

**Method:** It evaluates the power law of the named relation in mass and in (1+z).

### halo_multiplicity (`rm_cosmo_halo_multiplicity`)

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Call:**

```c
int32_t rm_cosmo_halo_multiplicity(const char *key, double sigma, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_multiplicity_f32(const char *key, float sigma, float z, float *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `const char *` | text | the name of the set, for example `tinker2008_table2_delta200` | a known key |
| `sigma` | `double` | no unit | the rms of the density field | finite, above 0 |
| `z` | `double` | no unit | the redshift | finite, at least 0 |
| `out` | `double *` | no unit | where the result goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The multiplicity f, a number without unit. It goes to `*out` as a `double`. The `_f32` call takes `float` and writes a `float`. `*out` changes only when the status is 0.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: The key is unknown, or an input is not valid (status `RM_COSMO_INVALID_INPUT`); the key is null (status `RM_COSMO_NULL_POINTER`).

**Example:**

```c
double x = 0.0;
check(rm_cosmo_halo_multiplicity("tinker2008_table2_delta200", 0.8, 0.0, &x, NULL));
printf("%.15g\n", x);
```

```text
0.190058564553905
```

**Method:** It evaluates the fit of the named set to the multiplicity function, with its coefficients at redshift `z`.

### set_key (`rm_cosmo_set_key`)

**In plain words:** Gives the key of a named parameter set by its index. `rm_cosmo_set_count()` gives the number of sets.

**Call:**

```c
int32_t rm_cosmo_set_key(size_t index, char *buffer, size_t capacity);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index` | `size_t` | none | the index of the set | below `rm_cosmo_set_count()` |
| `buffer` | `char *` | none | where the key goes, zero-terminated. Not null | writable for `capacity` bytes |
| `capacity` | `size_t` | bytes | the size of the buffer | at least 1 |

**Result:** The key goes to `buffer`, cut to fit. There is no `out` or `detail` argument.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `index` is out of range.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

The lines are in the order of the `printf` call.

**Example:**

```c
char key[64];
check(rm_cosmo_set_key(0, key, sizeof key));
printf("%s\n", key);
```

```text
planck2018_ttteee_lowe_lensing
```

**Method:** It copies the key of the set at the index and ends it with a zero.

### set_values_of (`rm_cosmo_set_values_of`)

**In plain words:** Gives the values of the named parameter set `key`: each value with its two errors, and the optional values (NaN when the table gives none).

**Call:**

```c
int32_t rm_cosmo_set_values_of(const char *key, rm_cosmo_set_values *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `const char *` | text | the key of the set. Not null | a known key |
| `out` | `rm_cosmo_set_values *` | see Result | where the values go. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The struct `rm_cosmo_set_values`: `h0` in km/s/Mpc, `om0`, `ode0`, `ob_h2`, `oc_h2`, `n_s`, `sigma8`, each as value with `err_plus` and `err_minus`; `t_cmb0` in K, `n_eff`, `sum_m_nu_ev` in eV; `ob0`.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: The key is unknown.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

The lines are in the order of the `printf` call.

**Example:**

```c
rm_cosmo_set_values v;
check(rm_cosmo_set_values_of("planck2018_ttteee_lowe_lensing", &v, NULL));
printf("%.15g %.15g\n", v.h0.value, v.om0.value);
```

```text
67.36 0.3153
```

**Method:** It looks up the table row of the key and copies each value with its two errors. A value that the table does not give is NaN.

### set_params (`rm_cosmo_set_params`)

**In plain words:** Builds the parameter record of the flat model of the named set. With `use_radiation` not 0 the record has the temperature and neutrino number of the set when the set has both.

**Call:**

```c
int32_t rm_cosmo_set_params(const char *key, int32_t use_radiation, rm_cosmo_params *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `const char *` | text | the key of the set. Not null | a known key |
| `use_radiation` | `int32_t` | none | 0 for no radiation, else the radiation of the set | any |
| `out` | `rm_cosmo_params *` | see Result | where the record goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A model record that the other functions take as `params`.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: The key is unknown, or the set gives a model that is not valid.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
rm_cosmo_params q;
check(rm_cosmo_set_params("planck2018_ttteee_lowe_lensing", 0, &q, NULL));
printf("%.15g %.15g\n", q.h0, q.om0);
```

```text
67.36 0.3153
```

**Method:** It looks up the row of the key and builds the model, with the radiation shares only when `use_radiation` is not 0.

### Settings

The settings are an opaque block of the caller. Give `rm_cosmo_settings_size()` bytes with the alignment `rm_cosmo_settings_align()`, and call `rm_cosmo_settings_default` first. The C library reads no file and no variable: read them in the caller and give the text to `rm_cosmo_settings_apply_yaml`, `rm_cosmo_settings_apply_env_text` or `rm_cosmo_settings_apply_env_var`. `rm_cosmo_settings_info_count()` gives the number of keys that `rm_cosmo_settings_info` documents. The functions with `settings` in the name use the model and the constants of the settings.

### settings_default (`rm_cosmo_settings_default`)

**In plain words:** Writes the default settings into a block of the caller.

**Call:**

```c
int32_t rm_cosmo_settings_default(void *settings);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |

**Result:** The block holds the default settings, with the cited defaults of the Rust crate.

**Errors:**
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double h0;
check(rm_cosmo_settings_get(b, "parameters.h0", &h0, NULL));
printf("%.15g\n", h0);
```

```text
67.36
```

**Method:** It writes `Settings::DEFAULT` into the block.

### settings_get (`rm_cosmo_settings_get`)

**In plain words:** Reads one number of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_get(void *settings, const char *key, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `key` | `const char *` | text | the key, or the key with `_sd`. Not null | a key of the settings |
| `out` | `double *` | see Result | where the number goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The value, or the standard deviation for a key with `_sd`, in the unit of the key.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double w0;
check(rm_cosmo_settings_get(b, "w0", &w0, NULL));
printf("%.15g\n", w0);
```

```text
-1
```

**Method:** It calls `Settings::get`.

### settings_set (`rm_cosmo_settings_set`)

**In plain words:** Sets one number of the settings. A key with `_sd` sets the standard deviation.

**Call:**

```c
int32_t rm_cosmo_settings_set(void *settings, const char *key, double value, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `key` | `const char *` | text | the key, or the key with `_sd`. Not null | a key of the settings |
| `value` | `double` | the unit of the key | the new number | inside the range of the key |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The number is set.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double w0;
check(rm_cosmo_settings_set(b, "w0", -0.9, NULL));
check(rm_cosmo_settings_get(b, "w0", &w0, NULL));
printf("%.15g\n", w0);
```

```text
-0.9
```

**Method:** It calls `Settings::set`.

### settings_set_with_sd (`rm_cosmo_settings_set_with_sd`)

**In plain words:** Sets one number and its standard deviation. Nothing changes on an error.

**Call:**

```c
int32_t rm_cosmo_settings_set_with_sd(void *settings, const char *key, double value, double std_dev, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `key` | `const char *` | text | the key, or the key with `_sd`. Not null | a key of the settings |
| `value` | `double` | the unit of the key | the new number | inside the range of the key |
| `std_dev` | `double` | the unit of the key | the new standard deviation | at least 0 |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The number and its standard deviation are set.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double sd;
check(rm_cosmo_settings_set_with_sd(b, "parameters.h0", 68.0, 0.5, NULL));
check(rm_cosmo_settings_get(b, "parameters.h0_sd", &sd, NULL));
printf("%.15g\n", sd);
```

```text
0.5
```

**Method:** It calls `Settings::set` for the key and for the key with `_sd`, on a copy.

### settings_set_named (`rm_cosmo_settings_set_named`)

**In plain words:** Sets a set or a choice of the settings by its name.

**Call:**

```c
int32_t rm_cosmo_settings_set_named(void *settings, const char *key, const char *name, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `key` | `const char *` | text | the key, or the key with `_sd`. Not null | a key of the settings |
| `name` | `const char *` | text | the name of the set or the choice. Not null | a known name |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The set or the choice is set.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double om0;
check(rm_cosmo_settings_set_named(b, "parameters", "planck2018_ttteee_lowe_lensing_bao", NULL));
check(rm_cosmo_settings_get(b, "parameters.om0", &om0, NULL));
printf("%.15g\n", om0);
```

```text
0.3111
```

**Method:** It calls `Settings::set_named`.

### settings_apply_yaml (`rm_cosmo_settings_apply_yaml`)

**In plain words:** Applies the text of a `.yml` file. C reads no file: the caller gives the text.

**Call:**

```c
int32_t rm_cosmo_settings_apply_yaml(void *settings, const char *text, size_t *applied, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `text` | `const char *` | text | the config text. Not null | zero-terminated UTF-8 |
| `applied` | `size_t *` | none | where the number of lines applied goes. May be null | valid and writable, or NULL |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The settings have the values of the text; `applied` has the number of lines.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
size_t n;
check(rm_cosmo_settings_apply_yaml(b, "cosmo:\n  parameters.h0: 70\n  w0: -0.9\n", &n, NULL));
printf("%zu\n", n);
```

```text
2
```

**Method:** It calls `Settings::apply_yaml`.

### settings_apply_env_text (`rm_cosmo_settings_apply_env_text`)

**In plain words:** Applies the text of a `.env` file. A name without the prefix `RICEMATH_COSMO_` is ignored.

**Call:**

```c
int32_t rm_cosmo_settings_apply_env_text(void *settings, const char *text, size_t *applied, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `text` | `const char *` | text | the config text. Not null | zero-terminated UTF-8 |
| `applied` | `size_t *` | none | where the number of lines applied goes. May be null | valid and writable, or NULL |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The settings have the values of the text; `applied` has the number of lines.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
size_t n;
check(rm_cosmo_settings_apply_env_text(b, "RICEMATH_COSMO_W0=-0.9\nOTHER=1\n", &n, NULL));
printf("%zu\n", n);
```

```text
1
```

**Method:** It calls `Settings::apply_env_text`.

### settings_apply_env_var (`rm_cosmo_settings_apply_env_var`)

**In plain words:** Applies one environment variable that the caller read.

**Call:**

```c
int32_t rm_cosmo_settings_apply_env_var(void *settings, const char *name, const char *value, int32_t *applied, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `name` | `const char *` | text | the name of the variable. Not null | zero-terminated UTF-8 |
| `value` | `const char *` | text | the value. Not null | zero-terminated UTF-8 |
| `applied` | `int32_t *` | none | 1 when the name has the prefix, else 0. May be null | valid and writable, or NULL |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The settings have the value when `applied` is 1.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
int32_t used;
check(rm_cosmo_settings_apply_env_var(b, "RICEMATH_COSMO_HALO_OVERDENSITY", "500", &used, NULL));
printf("%d\n", used);
```

```text
1
```

**Method:** It calls `Settings::apply_env_var`.

### settings_yaml (`rm_cosmo_settings_yaml`)

**In plain words:** Writes the settings as `.yml` text into a buffer of the caller.

**Call:**

```c
int32_t rm_cosmo_settings_yaml(void *settings, char *buffer, size_t capacity, size_t *needed, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `buffer` | `char *` | text | where the text goes. Null only with capacity 0 | valid for `capacity` bytes |
| `capacity` | `size_t` | bytes | the size of the buffer | any |
| `needed` | `size_t *` | bytes | the length of the whole text without the zero. May be null | valid and writable, or NULL |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The text, zero-terminated.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the buffer is too small; it has the cut text and `needed` has the size to use.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
char t[8192];
size_t n;
check(rm_cosmo_settings_yaml(b, t, sizeof t, &n, NULL));
printf("%d\n", t[0] != 0 && n > 6);
```

```text
1
```

**Method:** It writes `Settings::yaml`.

### settings_fingerprint (`rm_cosmo_settings_fingerprint`)

**In plain words:** Gives the 64-bit fingerprint of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_fingerprint(void *settings, uint64_t *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `out` | `uint64_t *` | see Result | where the number goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The FNV-1a hash of the `.yml` text of the settings.

**Errors:**
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
uint64_t f1, f2;
check(rm_cosmo_settings_fingerprint(b, &f1, NULL));
check(rm_cosmo_settings_set(b, "w0", -0.9, NULL));
check(rm_cosmo_settings_fingerprint(b, &f2, NULL));
printf("%d\n", f1 != f2);
```

```text
1
```

**Method:** It calls `Settings::fingerprint`.

### settings_validate (`rm_cosmo_settings_validate`)

**In plain words:** Checks each number of the settings against the range of its key.

**Call:**

```c
int32_t rm_cosmo_settings_validate(void *settings, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** Status 0 when each number is allowed.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the key is unknown or the number is outside its range. The detail has the line (`index`) and the byte range (`expected`, `found`) of a config text; nothing changes.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
printf("%d\n", (int)rm_cosmo_settings_validate(b, NULL));
```

```text
0
```

**Method:** It calls `Settings::validate`.

### settings_info (`rm_cosmo_settings_info`)

**In plain words:** Reads the documentation of one key: unit, citation, locator, limits and default.

**Call:**

```c
int32_t rm_cosmo_settings_info(size_t index, rm_cosmo_key_info *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index` | `size_t` | none | the number of the key | below the count |
| `out` | `rm_cosmo_key_info *` | see Result | where the record goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The record, with zero-terminated text fields.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: the index is out of range.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
rm_cosmo_key_info k;
check(rm_cosmo_settings_info(0, &k, NULL));
printf("%d\n", k.key[0] != 0 && k.citation[0] != 0);
```

```text
1
```

**Method:** It reads the entry of `Settings::info`.

### settings_cosmology (`rm_cosmo_settings_cosmology`)

**In plain words:** Builds the parameter record of the flat model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_cosmology(void *settings, rm_cosmo_params *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `out` | `rm_cosmo_params *` | see Result | where the record goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** A model record that the other functions take as `params`.

**Errors:**
- status `RM_COSMO_NO_VALUE`: the set has no `t_cmb0` or `n_eff` and radiation is on.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
rm_cosmo_params q;
check(rm_cosmo_settings_cosmology(b, &q, NULL));
printf("%.15g %.15g\n", q.h0, q.om0);
```

```text
67.36 0.3153
```

**Method:** It calls `settings::cosmology` and copies the numbers.

### settings_comoving_distance (`rm_cosmo_settings_comoving_distance`)

**In plain words:** Gives the comoving distance in Mpc for the model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_comoving_distance(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `z` | `double` | none | the redshift | at least 0 |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The comoving distance in Mpc.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_comoving_distance(b, 1.0, &v, NULL));
printf("%.6g\n", v);
```

```text
3402.36
```

**Method:** It calls `settings::comoving_distance_with`.

### settings_luminosity_distance (`rm_cosmo_settings_luminosity_distance`)

**In plain words:** Gives the luminosity distance in Mpc for the model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_luminosity_distance(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `z` | `double` | none | the redshift | at least 0 |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The luminosity distance in Mpc.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_luminosity_distance(b, 1.0, &v, NULL));
printf("%.6g\n", v);
```

```text
6804.73
```

**Method:** It calls `settings::luminosity_distance_with`.

### settings_angular_diameter_distance (`rm_cosmo_settings_angular_diameter_distance`)

**In plain words:** Gives the angular diameter distance in Mpc for the model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_angular_diameter_distance(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `z` | `double` | none | the redshift | at least 0 |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The angular diameter distance in Mpc.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_angular_diameter_distance(b, 1.0, &v, NULL));
printf("%.6g\n", v);
```

```text
1701.18
```

**Method:** It calls `settings::angular_diameter_distance_with`.

### settings_distance_modulus (`rm_cosmo_settings_distance_modulus`)

**In plain words:** Gives the distance modulus in mag for the model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_distance_modulus(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `z` | `double` | none | the redshift | at least 0 |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The distance modulus in mag.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_distance_modulus(b, 1.0, &v, NULL));
printf("%.6g\n", v);
```

```text
44.1641
```

**Method:** It calls `settings::distance_modulus_with`.

### settings_lookback_time (`rm_cosmo_settings_lookback_time`)

**In plain words:** Gives the lookback time in Gyr for the model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_lookback_time(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `z` | `double` | none | the redshift | at least 0 |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The lookback time in Gyr.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_lookback_time(b, 1.0, &v, NULL));
printf("%.6g\n", v);
```

```text
7.95344
```

**Method:** It calls `settings::lookback_time_with`.

### settings_age (`rm_cosmo_settings_age`)

**In plain words:** Gives the age in Gyr for the model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_age(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `z` | `double` | none | the redshift | at least 0 |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The age in Gyr.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_age(b, 1.0, &v, NULL));
printf("%.6g\n", v);
```

```text
5.84174
```

**Method:** It calls `settings::age_with`.

### settings_proper_kpc_per_arcsec (`rm_cosmo_settings_proper_kpc_per_arcsec`)

**In plain words:** Gives the proper size of one arcsecond in kpc for the model of the settings.

**Call:**

```c
int32_t rm_cosmo_settings_proper_kpc_per_arcsec(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `z` | `double` | none | the redshift | at least 0 |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The proper size of one arcsecond in kpc.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: `z` is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_proper_kpc_per_arcsec(b, 1.0, &v, NULL));
printf("%.6g\n", v);
```

```text
8.24757
```

**Method:** It calls `settings::proper_kpc_per_arcsec_with`.

### settings_luminosity_erg_s (`rm_cosmo_settings_luminosity_erg_s`)

**In plain words:** Gives the luminosity in erg/s of a flux in erg/s/cm^2 for the settings.

**Call:**

```c
int32_t rm_cosmo_settings_luminosity_erg_s(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `x` | `double` | see the function | the number `z` | allowed by the function |
| `y` | `double` | see the function | the number `flux` | allowed by the function |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The luminosity in erg/s of a flux in erg/s/cm^2.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: an input is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_luminosity_erg_s(b, 1.0, 1e-13, &v, NULL));
printf("%.6g\n", v);
```

```text
5.54029e+44
```

**Method:** It calls `settings::luminosity_erg_s_with`.

### settings_halo_radius_kpc (`rm_cosmo_settings_halo_radius_kpc`)

**In plain words:** Gives the halo radius in kpc for the settings.

**Call:**

```c
int32_t rm_cosmo_settings_halo_radius_kpc(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `x` | `double` | see the function | the number `z` | allowed by the function |
| `y` | `double` | see the function | the number `mass_msun` | allowed by the function |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The halo radius in kpc.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: an input is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_halo_radius_kpc(b, 0.0, 1e12, &v, NULL));
printf("%.6g\n", v);
```

```text
211.634
```

**Method:** It calls `settings::halo_radius_kpc_with`.

### settings_halo_mass_msun (`rm_cosmo_settings_halo_mass_msun`)

**In plain words:** Gives the halo mass in Msun for the settings.

**Call:**

```c
int32_t rm_cosmo_settings_halo_mass_msun(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `x` | `double` | see the function | the number `z` | allowed by the function |
| `y` | `double` | see the function | the number `radius_kpc` | allowed by the function |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The halo mass in Msun.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: an input is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_halo_mass_msun(b, 0.0, 200.0, &v, NULL));
printf("%.6g\n", v);
```

```text
8.43982e+11
```

**Method:** It calls `settings::halo_mass_msun_with`.

### settings_halo_concentration (`rm_cosmo_settings_halo_concentration`)

**In plain words:** Gives the halo concentration for the settings.

**Call:**

```c
int32_t rm_cosmo_settings_halo_concentration(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `x` | `double` | see the function | the number `mass_msun` | allowed by the function |
| `y` | `double` | see the function | the number `z` | allowed by the function |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The halo concentration.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: an input is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_halo_concentration(b, 1e12, 0.0, &v, NULL));
printf("%.6g\n", v);
```

```text
8.36241
```

**Method:** It calls `settings::halo_concentration_with`.

### settings_halo_multiplicity (`rm_cosmo_settings_halo_multiplicity`)

**In plain words:** Gives the halo multiplicity function for the settings.

**Call:**

```c
int32_t rm_cosmo_settings_halo_multiplicity(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `settings` | `void *` | none | the settings block. Not null | written by `rm_cosmo_settings_default`, aligned |
| `x` | `double` | see the function | the number `sigma` | allowed by the function |
| `y` | `double` | see the function | the number `z` | allowed by the function |
| `out` | `double *` | see Result | where the value goes. Not null | valid and writable |
| `detail` | `rm_cosmo_error_detail *` | none | where the error detail goes. May be null | valid and writable, or NULL |

**Result:** The halo multiplicity function.

**Errors:**
- status `RM_COSMO_INVALID_INPUT`: an input is not allowed.
- status `RM_COSMO_NULL_POINTER`: a pointer that must not be null is null.

**Example:**

```c
uint64_t b[256];
check(rm_cosmo_settings_default(b));
double v;
check(rm_cosmo_settings_halo_multiplicity(b, 0.8, 0.0, &v, NULL));
printf("%.6g\n", v);
```

```text
0.190059
```

**Method:** It calls `settings::halo_multiplicity_with`.

## Uncertainty propagation

The optional header `ricemath_cosmo_uncertain.h` declares a `_propagate` call for each function below, in `double` and in `_f32` form (`rm_cosmo_<name>_propagate` and `rm_cosmo_<name>_propagate_f32`). Each call takes the real inputs in plain argument order as the array `value`, a matching array `std_dev` (0 marks an exact input), and an optional row-major correlation matrix `corr` (`NULL` means independent inputs).

Every call writes `*out_value` (the plain result, bit for bit), `*out_std_dev`, `*out_note` (0, `RM_COSMO_NOTE_NEAR_LIMIT` or `RM_COSMO_NOTE_UNAVAILABLE`; read the text with `rm_cosmo_note_text`) and, when `out_grad` is not `NULL`, every partial derivative, also for exact inputs. A call that gives a note returns status 0, so check `*out_note` after each call. The statuses 1 to 6 are those of the plain call. Status 7 `RM_COSMO_BAD_STD_DEV` and status 8 `RM_COSMO_BAD_CORRELATION` name the field `std_dev` or `corr` in the detail, and status 9 `RM_COSMO_UNAVAILABLE` means that no output is valid. With any status other than 0, no result buffer changes. The result is a first-order linear estimate.

A function with a model takes the seven real fields of the model first: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`; `params` gives only `kind` and `dark_energy`. The next arguments follow in plain order.

| Function | Inputs in `value` |
| --- | --- |
| [`rm_cosmo_omega_matter_propagate`](#omega_matter_propagate-rm_cosmo_omega_matter_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_omega_dark_energy_propagate`](#omega_dark_energy_propagate-rm_cosmo_omega_dark_energy_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_omega_photon_propagate`](#omega_photon_propagate-rm_cosmo_omega_photon_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_omega_neutrino_propagate`](#omega_neutrino_propagate-rm_cosmo_omega_neutrino_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_omega_curvature_propagate`](#omega_curvature_propagate-rm_cosmo_omega_curvature_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_critical_density_propagate`](#critical_density_propagate-rm_cosmo_critical_density_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_dark_energy_density_scale_propagate`](#dark_energy_density_scale_propagate-rm_cosmo_dark_energy_density_scale_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_dark_energy_w_propagate`](#dark_energy_w_propagate-rm_cosmo_dark_energy_w_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_growth_factor_propagate`](#growth_factor_propagate-rm_cosmo_growth_factor_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_growth_rate_propagate`](#growth_rate_propagate-rm_cosmo_growth_rate_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_comoving_distance_propagate`](#comoving_distance_propagate-rm_cosmo_comoving_distance_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_luminosity_distance_propagate`](#luminosity_distance_propagate-rm_cosmo_luminosity_distance_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_angular_diameter_distance_propagate`](#angular_diameter_distance_propagate-rm_cosmo_angular_diameter_distance_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_e_function_propagate`](#e_function_propagate-rm_cosmo_e_function_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_inv_e_function_propagate`](#inv_e_function_propagate-rm_cosmo_inv_e_function_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_hubble_parameter_propagate`](#hubble_parameter_propagate-rm_cosmo_hubble_parameter_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_distance_modulus_propagate`](#distance_modulus_propagate-rm_cosmo_distance_modulus_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_proper_kpc_per_arcmin_propagate`](#proper_kpc_per_arcmin_propagate-rm_cosmo_proper_kpc_per_arcmin_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_comoving_kpc_per_arcmin_propagate`](#comoving_kpc_per_arcmin_propagate-rm_cosmo_comoving_kpc_per_arcmin_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_lookback_time_propagate`](#lookback_time_propagate-rm_cosmo_lookback_time_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_age_propagate`](#age_propagate-rm_cosmo_age_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_transverse_comoving_distance_propagate`](#transverse_comoving_distance_propagate-rm_cosmo_transverse_comoving_distance_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_particle_horizon_propagate`](#particle_horizon_propagate-rm_cosmo_particle_horizon_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_comoving_volume_propagate`](#comoving_volume_propagate-rm_cosmo_comoving_volume_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_differential_comoving_volume_propagate`](#differential_comoving_volume_propagate-rm_cosmo_differential_comoving_volume_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z` |
| [`rm_cosmo_redshift_at_comoving_distance_propagate`](#redshift_at_comoving_distance_propagate-rm_cosmo_redshift_at_comoving_distance_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value` |
| [`rm_cosmo_redshift_at_luminosity_distance_propagate`](#redshift_at_luminosity_distance_propagate-rm_cosmo_redshift_at_luminosity_distance_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value` |
| [`rm_cosmo_redshift_at_distance_modulus_propagate`](#redshift_at_distance_modulus_propagate-rm_cosmo_redshift_at_distance_modulus_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value` |
| [`rm_cosmo_redshift_at_lookback_time_propagate`](#redshift_at_lookback_time_propagate-rm_cosmo_redshift_at_lookback_time_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value` |
| [`rm_cosmo_redshift_at_age_propagate`](#redshift_at_age_propagate-rm_cosmo_redshift_at_age_propagate) | 8 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value` |
| [`rm_cosmo_comoving_distance_between_propagate`](#comoving_distance_between_propagate-rm_cosmo_comoving_distance_between_propagate) | 9 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z1`, `z2` |
| [`rm_cosmo_angular_diameter_distance_between_propagate`](#angular_diameter_distance_between_propagate-rm_cosmo_angular_diameter_distance_between_propagate) | 9 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z1`, `z2` |
| [`rm_cosmo_comoving_volume_between_propagate`](#comoving_volume_between_propagate-rm_cosmo_comoving_volume_between_propagate) | 9 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z1`, `z2` |
| [`rm_cosmo_sound_horizon_propagate`](#sound_horizon_propagate-rm_cosmo_sound_horizon_propagate) | 9 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `ob0`, `z` |
| [`rm_cosmo_power_spectrum_eh98_propagate`](#power_spectrum_eh98_propagate-rm_cosmo_power_spectrum_eh98_propagate) | 13 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `k`, `z`, `n_s`, `amplitude`, `omega_b`, `t_cmb` |
| [`rm_cosmo_sigma8_from_amplitude_propagate`](#sigma8_from_amplitude_propagate-rm_cosmo_sigma8_from_amplitude_propagate) | 11 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `n_s`, `amplitude`, `omega_b`, `t_cmb` |
| [`rm_cosmo_amplitude_from_sigma8_propagate`](#amplitude_from_sigma8_propagate-rm_cosmo_amplitude_from_sigma8_propagate) | 11 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `n_s`, `sigma8`, `omega_b`, `t_cmb` |
| [`rm_cosmo_transfer_eh98_propagate`](#transfer_eh98_propagate-rm_cosmo_transfer_eh98_propagate) | 5 numbers: `k`, `omega_m`, `omega_b`, `h`, `t_cmb` |
| [`rm_cosmo_transfer_eh98_nowiggle_propagate`](#transfer_eh98_nowiggle_propagate-rm_cosmo_transfer_eh98_nowiggle_propagate) | 5 numbers: `k`, `omega_m`, `omega_b`, `h`, `t_cmb` |
| [`rm_cosmo_recombination_redshift_hs96_propagate`](#recombination_redshift_hs96_propagate-rm_cosmo_recombination_redshift_hs96_propagate) | 2 numbers: `baryon_h2`, `matter_h2` |
| [`rm_cosmo_hubble_time_propagate`](#hubble_time_propagate-rm_cosmo_hubble_time_propagate) | 7 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa` |
| [`rm_cosmo_hubble_distance_propagate`](#hubble_distance_propagate-rm_cosmo_hubble_distance_propagate) | 7 numbers: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa` |
| [`rm_cosmo_drag_redshift_eh98_propagate`](#drag_redshift_eh98_propagate-rm_cosmo_drag_redshift_eh98_propagate) | 2 numbers: `baryon_h2`, `matter_h2` |

**Example:**

```c
rm_cosmo_params q;
check(rm_cosmo_set_params("planck2018_ttteee_lowe_lensing", 0, &q, NULL));
printf("%.15g %.15g\n", q.h0, q.om0);
```

```text
67.36 0.3153
```

**Method:** It looks up the row of the key and builds the model, with the radiation shares only when `use_radiation` is not 0.

### omega_matter_propagate (`rm_cosmo_omega_matter_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_omega_matter_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_matter_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_omega_matter`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### omega_dark_energy_propagate (`rm_cosmo_omega_dark_energy_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_omega_dark_energy_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_omega_dark_energy`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### omega_photon_propagate (`rm_cosmo_omega_photon_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_omega_photon_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_omega_photon`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### omega_neutrino_propagate (`rm_cosmo_omega_neutrino_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_omega_neutrino_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_omega_neutrino`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### omega_curvature_propagate (`rm_cosmo_omega_curvature_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_omega_curvature_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_omega_curvature`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### critical_density_propagate (`rm_cosmo_critical_density_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_critical_density_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_critical_density`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### dark_energy_density_scale_propagate (`rm_cosmo_dark_energy_density_scale_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_dark_energy_density_scale_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_dark_energy_density_scale`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### dark_energy_w_propagate (`rm_cosmo_dark_energy_w_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_dark_energy_w_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_dark_energy_w`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### growth_factor_propagate (`rm_cosmo_growth_factor_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_growth_factor_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_growth_factor`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### growth_rate_propagate (`rm_cosmo_growth_rate_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_growth_rate_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_growth_rate`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### comoving_distance_propagate (`rm_cosmo_comoving_distance_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_comoving_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_comoving_distance`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### luminosity_distance_propagate (`rm_cosmo_luminosity_distance_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_luminosity_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_luminosity_distance`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### angular_diameter_distance_propagate (`rm_cosmo_angular_diameter_distance_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_angular_diameter_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_angular_diameter_distance`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### e_function_propagate (`rm_cosmo_e_function_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_e_function_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_e_function`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### inv_e_function_propagate (`rm_cosmo_inv_e_function_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_inv_e_function_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_inv_e_function`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### hubble_parameter_propagate (`rm_cosmo_hubble_parameter_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_hubble_parameter_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_hubble_parameter`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### distance_modulus_propagate (`rm_cosmo_distance_modulus_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_distance_modulus_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_distance_modulus`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### proper_kpc_per_arcmin_propagate (`rm_cosmo_proper_kpc_per_arcmin_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_proper_kpc_per_arcmin_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_proper_kpc_per_arcmin`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### comoving_kpc_per_arcmin_propagate (`rm_cosmo_comoving_kpc_per_arcmin_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_comoving_kpc_per_arcmin_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_comoving_kpc_per_arcmin`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### lookback_time_propagate (`rm_cosmo_lookback_time_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_lookback_time_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_lookback_time`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### age_propagate (`rm_cosmo_age_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_age_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_age`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### transverse_comoving_distance_propagate (`rm_cosmo_transverse_comoving_distance_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_transverse_comoving_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_transverse_comoving_distance`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### particle_horizon_propagate (`rm_cosmo_particle_horizon_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_particle_horizon_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_particle_horizon`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### comoving_volume_propagate (`rm_cosmo_comoving_volume_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_comoving_volume_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_comoving_volume`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### differential_comoving_volume_propagate (`rm_cosmo_differential_comoving_volume_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_differential_comoving_volume_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_differential_comoving_volume`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### redshift_at_comoving_distance_propagate (`rm_cosmo_redshift_at_comoving_distance_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_redshift_at_comoving_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_redshift_at_comoving_distance`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### redshift_at_luminosity_distance_propagate (`rm_cosmo_redshift_at_luminosity_distance_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_redshift_at_luminosity_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_redshift_at_luminosity_distance`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### redshift_at_distance_modulus_propagate (`rm_cosmo_redshift_at_distance_modulus_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_redshift_at_distance_modulus_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_redshift_at_distance_modulus`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### redshift_at_lookback_time_propagate (`rm_cosmo_redshift_at_lookback_time_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_redshift_at_lookback_time_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_redshift_at_lookback_time`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### redshift_at_age_propagate (`rm_cosmo_redshift_at_age_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_redshift_at_age_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 8 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `value`. `corr` is 8 x 8 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 8 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_redshift_at_age`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### comoving_distance_between_propagate (`rm_cosmo_comoving_distance_between_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_comoving_distance_between_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 9 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z1`, `z2`. `corr` is 9 x 9 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 9 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_comoving_distance_between`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### angular_diameter_distance_between_propagate (`rm_cosmo_angular_diameter_distance_between_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_angular_diameter_distance_between_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 9 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z1`, `z2`. `corr` is 9 x 9 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 9 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_angular_diameter_distance_between`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### comoving_volume_between_propagate (`rm_cosmo_comoving_volume_between_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_comoving_volume_between_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 9 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `z1`, `z2`. `corr` is 9 x 9 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 9 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_comoving_volume_between`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### sound_horizon_propagate (`rm_cosmo_sound_horizon_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_sound_horizon_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 9 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `ob0`, `z`. `corr` is 9 x 9 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 9 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_sound_horizon`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### power_spectrum_eh98_propagate (`rm_cosmo_power_spectrum_eh98_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_power_spectrum_eh98_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 13 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `k`, `z`, `n_s`, `amplitude`, `omega_b`, `t_cmb`. `corr` is 13 x 13 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 13 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_power_spectrum_eh98`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### sigma8_from_amplitude_propagate (`rm_cosmo_sigma8_from_amplitude_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_sigma8_from_amplitude_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 11 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `n_s`, `amplitude`, `omega_b`, `t_cmb`. `corr` is 11 x 11 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 11 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_sigma8_from_amplitude`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### amplitude_from_sigma8_propagate (`rm_cosmo_amplitude_from_sigma8_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_amplitude_from_sigma8_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 11 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`, `n_s`, `sigma8`, `omega_b`, `t_cmb`. `corr` is 11 x 11 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 11 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_amplitude_from_sigma8`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### transfer_eh98_propagate (`rm_cosmo_transfer_eh98_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_transfer_eh98_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 5 numbers in this order: `k`, `omega_m`, `omega_b`, `h`, `t_cmb`. `corr` is 5 x 5 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 5 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_transfer_eh98`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### transfer_eh98_nowiggle_propagate (`rm_cosmo_transfer_eh98_nowiggle_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_transfer_eh98_nowiggle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 5 numbers in this order: `k`, `omega_m`, `omega_b`, `h`, `t_cmb`. `corr` is 5 x 5 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 5 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_transfer_eh98_nowiggle`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### recombination_redshift_hs96_propagate (`rm_cosmo_recombination_redshift_hs96_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_recombination_redshift_hs96_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 2 numbers in this order: `baryon_h2`, `matter_h2`. `corr` is 2 x 2 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 2 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_recombination_redshift_hs96`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### drag_redshift_eh98_propagate (`rm_cosmo_drag_redshift_eh98_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_drag_redshift_eh98_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 2 numbers in this order: `baryon_h2`, `matter_h2`. `corr` is 2 x 2 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 2 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_drag_redshift_eh98`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.

### hubble_time_propagate (`rm_cosmo_hubble_time_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_hubble_time_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_time_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 7 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`. `corr` is 7 x 7 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 7 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_hubble_time`, its standard deviation, a note, and optionally the partial derivative for each input. Only `h0` has a derivative that is not zero. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** The chain rule on one divided by `h0`, with the checks of the other model calls. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`.

### hubble_distance_propagate (`rm_cosmo_hubble_distance_propagate`)

**In plain words:** Tells you the value with its uncertainty.

**Call:**

```c
int32_t rm_cosmo_hubble_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
```

**Inputs:** `value` and `std_dev` hold 7 numbers in this order: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`. `corr` is 7 x 7 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 7 numbers) and `detail` may be `NULL`.

**Result:** The plain result of `rm_cosmo_hubble_distance`, its standard deviation, a note, and optionally the partial derivative for each input. Only `h0` has a derivative that is not zero. The `_f32` call takes and writes `float`.

**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.

**Method:** The chain rule on one divided by `h0`, with the checks of the other model calls. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`.

## The model: `rm_cosmo_params`

`rm_cosmo_params_f32` has the same fields with `float` in place of `double`.

| Field | Type | Meaning | Which models read it |
|---|---|---|---|
| `h0` | `double` | Hubble constant, km/s/Mpc | all |
| `om0` | `double` | matter density parameter today | all |
| `ode0` | `double` | dark energy density parameter today | curved only (a flat model derives it) |
| `t_cmb0` | `double` | temperature of the cosmic microwave background today, K | all |
| `n_eff` | `double` | effective number of massless neutrino species | all |
| `w0` | `double` | the constant `w`, or `w0` | constant w, and w0 and wa |
| `wa` | `double` | the change `wa` | w0 and wa only |
| `kind` | `int32_t` | kind code | all |
| `dark_energy` | `int32_t` | dark energy code | all |

| Kind code | Value | Model |
|---|---:|---|
| `RM_COSMO_KIND_FLAT` | 0 | flat |
| `RM_COSMO_KIND_CURVED` | 1 | curved, with a given `ode0` |

| Dark energy code | Value | Dark energy |
|---|---:|---|
| `RM_COSMO_DE_LAMBDA` | 0 | cosmological constant |
| `RM_COSMO_DE_CONSTANT_W` | 1 | constant `w`, given in `w0` |
| `RM_COSMO_DE_W0WA` | 2 | `w0` and `wa` |

Each call builds the model again from `params`; the library keeps no model. An invalid model gives
code 257: kind `RM_COSMO_INVALID_INPUT` at argument `params`. An unknown model kind or dark energy
code gives the same code. The detail struct identifies the invalid field within `params`.

## The model values: `rm_cosmo_model_values`

`rm_cosmo_model(params, out, detail)` and `rm_cosmo_model_f32` write the values of the built model. They are not
among the 33 functions of the table below. The f32 struct is `rm_cosmo_model_values_f32`.

| Field | Type | Meaning |
|---|---|---|
| `h0` | `double` | Hubble constant, km/s/Mpc |
| `om0` | `double` | matter density parameter |
| `ode0` | `double` | dark energy density parameter |
| `ogamma0` | `double` | photon density parameter |
| `onu0` | `double` | neutrino density parameter |
| `or0` | `double` | radiation density parameter |
| `ok0` | `double` | curvature density parameter |
| `flat` | `int32_t` | 1 for a flat model, else 0 |

## Errors

A function returns 0 on success. The 7 kinds are the status codes below. The code that a function returns holds the kind and the position of the argument.

| Code | Name in C | Text of `rm_cosmo_status_name` | Meaning |
|---:|---|---|---|
| 0 | `RM_COSMO_OK` | `ok` | the call succeeded |
| 1 | `RM_COSMO_INVALID_INPUT` | `invalid_input` | an input is not valid |
| 2 | `RM_COSMO_NO_VALUE` | `no_value` | the quantity has no value there |
| 3 | `RM_COSMO_NO_CONVERGENCE` | `no_convergence` | an iteration did not converge |
| 4 | `RM_COSMO_NULL_POINTER` | `null_pointer` | a pointer argument is null |
| 5 | `RM_COSMO_PANIC` | `panic` | the library panicked |
| 6 | `RM_COSMO_UNKNOWN_ERROR` | `unknown_error` | an error this version does not know |

`rm_cosmo_status_name` gives `unknown` for any other number. It and `rm_cosmo_version` return static
strings; do not free them.

A computing function returns 0 on success, otherwise `kind + 256 * (position + 1)`.
The position is zero-based among all C arguments, including output pointers. With no applicable
argument the position part is 0 and the code is the kind alone. The same rules apply to `_f32`.

| Function shape | Argument positions |
|---|---|
| `model`, `hubble_time`, `hubble_distance` | `params` 0, `out` 1 |
| One redshift | `params` 0, `z` 1, `out` 2 |
| Five `redshift_at_*` functions | `params` 0, `value` 1, `out` 2 |
| Two redshifts | `params` 0, `z1` 1, `z2` 2, `out` 3 |

The core names `kind`, `dark_energy`, `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w`, `w0`
and `wa` all alias `params`. Any other name absent from the C argument list has no position.
The optional detail struct gives the original field name and reason text.
Null checks keep their order: `params` before `out`. A null pointer gives kind 4 and its position;
a panic gives 5 and an unknown core error gives 6, both without a position.

Use `rm_cosmo_error_kind(code)` (`code & 255`) and `rm_cosmo_error_kind_name(code)` to decode
the kind and its static name. If `code >> 8` is nonzero, `(code >> 8) - 1` is the argument position.
For example, 513 means invalid input at argument 1. The library stores no error state, so another
call cannot change this information and a code can be passed to another thread for decoding.
`rm_cosmo_status_name` continues to accept a kind, rather than an encoded code.

All 68 computing functions take `rm_cosmo_error_detail *detail` as their last argument.
`NULL` is allowed and never changes the returned code. The four functions without this
argument are `rm_cosmo_version`, `rm_cosmo_status_name`, `rm_cosmo_error_kind` and
`rm_cosmo_error_kind_name`.

The struct is shared by both precisions and has size 208 bytes:

| Field | Type | Byte offset |
|---|---|---:|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned code. Each numeric payload is valid only when its bit in
`set` is set: `RM_COSMO_DETAIL_EXPECTED = 1`, `RM_COSMO_DETAIL_FOUND = 2`,
`RM_COSMO_DETAIL_INDEX = 4`, `RM_COSMO_DETAIL_EXPECTED_VALUE = 8` and
`RM_COSMO_DETAIL_FOUND_VALUE = 16`. No cosmology error currently sets any of these bits.

`field` is the core name before the alias rule: a bad model field gives the position of
`params` in the code, and `h0`, `om0` or the other field name in `field`.
`field` and `reason` are UTF-8 texts terminated by a zero byte; long texts are truncated
at a UTF-8 boundary. A successful call clears every byte of the struct.

The library writes the entire struct after the protected call and after writing `out`
on success, then returns the code. It never reads the struct, so no initialization is
needed. Supply one aligned, writable struct per call in progress; it must not overlap
another argument. The library stores no error state.

- Output: status 0 writes `*out`. Another status does not write it.
- Null: a null `params` or `out` gives kind `RM_COSMO_NULL_POINTER` with its position. A pointer that is not null must be valid
  for the read or the write.
- Panic: a panic in the calculation is caught at the boundary and gives `RM_COSMO_PANIC`.
- Thread: there is no stored error state. Decode a code on any thread.

## Numbers with an uncertainty

The plain calls above do not change. This part is optional. Include `ricemath_cosmo_uncertain.h` (it includes the plain header) to get, for each function, a call that takes numbers with a standard deviation. The names end in `_u` for `double` and `_f32_u` for `float`.

Each call keeps the order of the plain call. Each real input becomes a measured number, `{value, std_dev}`, and a model becomes `rm_cosmo_params_u` (or `rm_cosmo_params_f32_u`): its seven real fields are measured, and `kind` and `dark_energy` are the same codes as before. The result is one `rm_measured_out` with `value`, `std_dev` and `note`. The `detail` pointer stays last. The inputs are independent. A `std_dev` of 0 marks an exact input.

| Plain call | Call with an uncertainty |
| --- | --- |
| `rm_cosmo_luminosity_distance(&p, 1.0, &out, &d)` | `rm_cosmo_luminosity_distance_u(&u, z, &m, &d)` |
| `rm_cosmo_age_f32(&q, 0.0F, &y, &d)` | `rm_cosmo_age_f32_u(&v, z32, &m32, &d)` |

The `value` of the result is the plain result, bit for bit. The `std_dev` has the unit of the value: Mpc for distances, Gyr for times, K for a temperature. A deviation of a temperature difference is also in K, because a difference of two temperatures has no offset.

Check `note` after each call. Status 0 does not say that the result has no note. A note of kind `near_limit` (1) says that the result is valid but an input is near a limit of the method. A note of kind `unavailable` (2) says that the value and the deviation are NaN. The note carries the zero-based position of the input in its high bits, as the error code does. `rm_cosmo_note_text(note)` gives a text.

```c
status = rm_cosmo_luminosity_distance_u(&u, z, &m, &d);
if (status != RM_COSMO_OK) { /* d.reason says why; m is unchanged */ }
if (m.note != 0) { printf("note: %s\n", rm_cosmo_note_text(m.note)); }
```

A negative, infinite or NaN `std_dev` gives the error `RM_COSMO_BAD_STD_DEV` with the field `std_dev`. A nominal value outside the range gives the same error as the plain call. After any error, `m` is unchanged. The full example is `capi/examples/example_u.c`.

The lower-level form is the `_propagate` call, listed above. It takes arrays of values and deviations, an optional correlation matrix and gives the partial derivatives. Use it when the inputs are not independent.

## Number types

The plain calls use `double`. Native `_f32` calls use `float` and
`rm_cosmo_params_f32`. The rounded `_f32` calls for `luminosity_erg_s`,
`flux_erg_s_cm2` and `band_luminosity_erg_s` keep `rm_cosmo_params`, as the
model structure in their Rust forms does. Settings calls keep the caller's
opaque settings block. These forms need no allocation.

`_ratio` takes `rm_ratio { int64_t num; int64_t den; }` for each scalar real
input. A zero denominator is an error. Negative denominators are accepted.
The shared [number-form index](number-forms.tsv) marks all current C ratio
results as rounded: they return `double`, with each input ratio rounded once.
An exact result would use `rm_ratio` and must fit its two signed 64-bit fields.

`_i64` takes `int64_t` for each scalar real input and has the same output as
`_ratio`. Use this form to pass integers: C converts `int64_t` to `double`
without a message, including above 2^53. The checked form rejects an integer
that `double` cannot hold exactly. An `int32_t` enters `_i64` without loss.
A ratio that reduces to such an integer is also rejected. An error leaves
the output unchanged and writes the usual caller-owned error detail.

For a flat Lambda model with `h0 = 70` and `om0 = 0.3`, at redshift zero:

```c
/* p is rm_cosmo_params; p32 holds the same model as rm_cosmo_params_f32. */
double value;
float single;
rm_ratio zero = {0, 1};
rm_cosmo_e_function(&p, 0.0, &value, NULL);        /* value = 1 */
rm_cosmo_e_function_f32(&p32, 0.0f, &single, NULL); /* single = 1 */
rm_cosmo_e_function_ratio(&p, zero, &value, NULL); /* value = 1 */
rm_cosmo_e_function_i64(&p, INT64_C(0), &value, NULL); /* value = 1 */
```

The index uses `-` where a form does not exist. In particular, `hubble_time`
and `hubble_distance` have no ratio or integer form because their model
structure has no scalar real parameter. Batch functions have no such forms:
their result is an array, and the present C binding has no batch call.
The [C exceptions table](c-number-form-exceptions.md) names the other absent
forms and the reason for each. A function with a structure or array keeps
its present representation; the library allocates no conversion buffer.

## Accuracy

Every function was compared with reference values from mpmath, a Python library that does maths with 60 digits. The check uses 8,687 rows for `f64` and 8,677 rows for `f32`, for all 31 functions of the Rust crate.

- The largest error for `f64` is 51.04 times the machine epsilon, times the scale of the test value. The machine epsilon is the smallest step between two numbers of the type.
- The largest error for `f32` is 23.27 times the machine epsilon, times the scale of the test value.
- These numbers come from test rows. They are not a promise for the full range of inputs.
- The full list of each function is in the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json).

## Release notes

- **Unreleased:** the C library is in the `capi/` folder. It gives every function for `f64` and `f32`. The header is `capi/include/ricemath_cosmo.h`. Build it from a checkout.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

- The library is the crate `capi/` with the crate types `staticlib`, `cdylib` and `rlib`. A `no_std` build of the C library is not made yet.
- Each call builds the model again from `params`; the library keeps no model.
- Each example of the Functions section is compiled and run by the test `capi/tests/page_examples.rs`, which compares the output with the page. The gate also builds `capi/examples/example.c` with the static and the shared library and compares its output with the block in Quick start.

Not in this language: omega_matter_u, omega_dark_energy_u, omega_photon_u, omega_neutrino_u, omega_curvature_u, critical_density_u, dark_energy_density_scale_u, dark_energy_w_u, growth_factor_u, growth_rate_u, comoving_distance_u, luminosity_distance_u, angular_diameter_distance_u, e_function_u, inv_e_function_u, hubble_parameter_u, redshift_at_comoving_distance_u, redshift_at_luminosity_distance_u, redshift_at_distance_modulus_u, proper_kpc_per_arcmin_u, comoving_kpc_per_arcmin_u, lookback_time_u, age_u, redshift_at_lookback_time_u, redshift_at_age_u, distance_modulus_u, transfer_eh98_u, transfer_eh98_nowiggle_u, transverse_comoving_distance_u, particle_horizon_u, comoving_volume_u, differential_comoving_volume_u, angular_diameter_distance_between_u, comoving_distance_between_u, comoving_volume_between_u., power_spectrum_eh98_u, sigma8_from_amplitude_u, amplitude_from_sigma8_u, sound_horizon_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

