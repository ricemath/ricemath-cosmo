# ricemath-cosmo C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronome <<cut 339 chars by kit>>

The C library `capi/` gives you that library from C. It is a thin layer over the Rust crate `ricemath-cosmo`. It has no formula of its own, so each result has the bits of the Rust result.

## Install

The library is not in a package registry. Build it from a checkout of the repository. You need a Rust toolchain (version 1.85 or later) and a C99 compiler. The build is tested on Linux.

```sh
cargo build --release -p ricemath-cosmo-capi
```

This makes the static library `target/release/libricemath_cosmo_capi.a` and the shared library in `target/release`. The header is [`capi/include/ricemath_cosmo.h`](https://github.com/ricemath/ricemath-cosmo/blob/main/capi/include/ricemath_c <<cut 39 chars by kit>>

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

The archive name is `ricemath-cosmo-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-cosmo-capi-<version>-<target>.zip`.
These targets are supported:

| Target | Libraries | Archive |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Shared `.so` and static `.a` | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Shared `.so` and static `.a` | `.tar.gz` |
| `x86_64-apple-darwin` | Shared `.dylib` and static `.a` | `.tar.gz` |
| `aarch64-apple-darwin` | Shared `.dylib` and static `.a` | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Shared `.dll`, import `.dll.lib` and static `.lib` | `.zip` |

Download `SHA256SUMS.txt` from the same release.
Put all five archives and `SHA256SUMS.txt` in one directory.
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

Each C function is `rm_cosmo_<name>` for `double` and `rm_cosmo_<name>_f32` for `float`. The arguments are, in this order: `params`; then the redshift `z`, the two redshifts `z1` and `z2`, or the `value` of the inverse function (none for `h <<cut 246 chars by kit>>

Memory: you own `params`, `out` and `detail`. The library only reads `params` and writes `out` and `detail` during the call. It keeps no pointer and allocates nothing for you. `params` and `out` must not be `NULL`. `detail` may be `NULL`. T <<cut 119 chars by kit>>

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
| [`rm_cosmo_proper_kpc_per_arcmin`](#proper_kpc_per_arcmin-rm_cosmo_proper_kpc_per_arcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. |
| [`rm_cosmo_age`](#age-rm_cosmo_age) | Tells you how old the universe was when the light of an object left it. |
| [`rm_cosmo_hubble_time`](#hubble_time-rm_cosmo_hubble_time) | Tells you the basic time scale of the model: one divided by the Hubble constant. |
| [`rm_cosmo_lookback_time`](#lookback_time-rm_cosmo_lookback_time) | Tells you how long ago the light of an object left it, when you know its redshift. |
| [`rm_cosmo_angular_diameter_distance_between`](#angular_diameter_distance_between-rm_cosmo_angular_diameter_distance_between) | Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. |
| [`rm_cosmo_comoving_distance_between`](#comoving_distance_between-rm_cosmo_comoving_distance_between) | Tells you how far apart two objects are along the line of sight, when you know both redshifts. |
| [`rm_cosmo_hubble_distance`](#hubble_distance-rm_cosmo_hubble_distance) | Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. |
| [`rm_cosmo_transverse_comoving_distance`](#transver
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 84533 bytes)
