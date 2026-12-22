# Math::RiceMath::Cosmo, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronome <<cut 244 chars by kit>>

This page is for the Perl module `Math::RiceMath::Cosmo`. It calls the C library of this project, which calls the Rust core. The module has no formulas of its own.

Words used on this page:

- **Redshift (`z`)**: a number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Mpc**: a megaparsec, a length of about 3.26 million light-years.
- **Gyr**: a gigayear, one billion years.
- **Hubble constant (`h0`)**: the expansion rate of the universe today, in km/s for each Mpc of distance.
- **Matter share (`om0`)**: the part of the total density of the universe that is matter.

## Install

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Cosmo
```

The CPAN page is [https://metacpan.org/pod/Math::RiceMath::Cosmo](https://metacpan.org/pod/Math::RiceMath::Cosmo).

The module needs the C library. Download a prebuilt `libricemath_cosmo_capi.so` (Linux) or `libricemath_cosmo_capi.dylib` (macOS) from [https://github.com/ricemath/ricemath-cosmo/releases](https://github.com/ricemath/ricemath-cosmo/releases <<cut 30 chars by kit>>

- Set `RICEMATH_COSMO_LIB` to the absolute path of the library file.
- Install the library in a system folder that the loader searches.

```sh
RICEMATH_COSMO_LIB=/absolute/path/libricemath_cosmo_capi.so perl -MMath::RiceMath::Cosmo -e 'print "ok\n"'
```

To build from source instead, follow the steps below.

Requirements for building from source:

- Perl 5.20 or newer, with the core modules.
- `FFI::Platypus` 2.00 or newer. It is the only runtime dependency. The tests use `Test2::V0`.
- A C library built from the checkout. It needs a Rust toolchain. Linux uses `.so` files and macOS uses `.dylib` files.

From the root of the checkout:

```sh
cargo build --offline --locked --release -p ricemath-cosmo-capi
perl -Iperl/lib perl/examples/example.pl
```

The module looks for `target/release/libricemath_cosmo_capi.so` (`.dylib` on macOS) in the checkout. To use another place, set `RICEMATH_COSMO_LIB` to the absolute path of the library before the first call:

```sh
RICEMATH_COSMO_LIB=/absolute/path/libricemath_cosmo_capi.so perl -Iperl/lib perl/examples/example.pl
```

To install the module, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. The C library is not in the module files. Build it separately.

Import the functions that you need. There are no default exports:

```sh
perl -e 'use Math::RiceMath::Cosmo qw(age luminosity_distance); print "ok\n"'
```

## Quick start

This program gets results and shows an error. It uses a flat Lambda model with no radiation, `h0` 70 km/s/Mpc and `om0` 0.3. The same file is `perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Cosmo qw(
    luminosity_distance age omega_matter comoving_volume hubble_parameter_f32 distance_modulus
);

my $c = { h0 => 70, om0 => 0.3 };
printf "luminosity distance at z 1: %.6f Mpc\n",       luminosity_distance( $c, 1 );
printf "age at z 1: %.6f Gyr\n",                       age( $c, 1 );
printf "matter density at z 1: %.6f\n",                omega_matter( $c, 1 );
printf "comoving volume at z 1: %.6e Mpc^3\n",         comoving_volume( $c, 1 );
printf "f32 Hubble parameter at z 1: %.6f km/s/Mpc\n", hubble_parameter_f32( $c, 1 );

my $ok = eval { distance_modulus( $c, 0 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Cosmo::Error::NoValue');
    printf "distance modulus at z 0: %s: %s\n", $error->kind_name, $error->reason;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
luminosity distance at z 1: 6607.657612 Mpc
age at z 1: 5.751647 Gyr
matter density at z 1: 0.774194
comoving volume at z 1: 1.510571e+11 Mpc^3
f32 Hubble parameter at z 1: 123.247719 km/s/Mpc
distance modulus at z 0: no_value: the luminosity distance is not greater than 0
```

This shorter program shows how to read the fields of an error:

```perl
use strict;
use warnings;
use Math::RiceMath::Cosmo qw(comoving_distance);

my $ok = eval { comoving_distance( { h0 => -70, om0 => 0.3 }, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: field %s: %s\n", $error->kind_name, $error->field, $error->reason;
}
```

```text
invalid_input: field h0: must be finite and greater than 0
```

## Functions

Every function takes a model `$c` as its first argument. `$c` is a hash reference. Omitted fields are zero:


| Field | Meaning |
| --- | --- |
| `h0` | Hubble constant in km/s/Mpc; finite and positive |
| `om0` | Matter density fraction today; finite and nonnegative |
| `ode0` | Dark energy density fraction today for a curved model; flat models derive it |
| `t_cmb0` | CMB temperature in K; zero means no photons |
| `n_eff` | Effective massless neutrino count |
| `kind` | 0 for flat, 1 for curved |
| `dark_energy` | 0 for Lambda, 1 for constant w, 2 for w0wa |
| `w0` | Constant w for code 1, or w0 for code 2 |
| `wa` | Change in equation of state for code 2 |

For example, `{ h0 => 70, om0 => 0.3 }` is a flat Lambda model without radiation. For a curved model also set `kind => 1` and `ode0`. For a constant `w` set `dark_energy => 1` and `w0`. For `w0` and `wa` set `dark_energy => 2`, `w0` and `wa <<cut 47 chars by kit>>

Units: distances in Mpc, the Hubble parameter in km/s/Mpc, densities in kg/m^3, times in Gyr, volumes in Mpc^3, angular scales in kpc/arcmin and the distance modulus in magnitudes. Other results have no unit. Each function has a `_f32` twin <<cut 82 chars by kit>>

| Function | What it gives |
| --- | --- |
| [`critical_density`](#critical_density) | Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. |
| [`dark_energy_density_scale`](#dark_energy_density_scale) | Tells you how much the dark energy density changed since today, at a redshift. |
| [`dark_energy_w`](#dark_energy_w) | Tells you the pressure ratio of dark energy at a redshift. |
| [`omega_curvature`](#omega_curvature) | Tells you what share of the total density comes from the bend of space at a redshift. |
| [`omega_dark_energy`](#omega_dark_energy) | Tells you what share of the total density is dark energy at a redshift. |
| [`omega_matter`](#omega_matter) | Tells you what share of the total density is matter at a redshift. |
| [`omega_neutrino`](#omega_neutrino) | Tells you what share of the total density is neutrinos at a redshift. |
| [`omega_photon`](#omega_photon) | Tells you what share of the total density is light from the cosmic microwave background at a redshift. |
| [`angular_diameter_distance`](#angular_diameter_distance) | Tells you the distance that links the size of an object to the angle it covers in the sky. |
| [`comoving_distance`](#comoving_distance) | Tells you how far away an object is today, along the line of sight, when you know its redshift. |
| [`luminosity_distance`](#luminosity_distance) | Tells you the distance that links how bright an object looks to how bright it really is. |
| [`e_function`](#e_function) | Tells you how fast the universe expands at a redshift, compared with now. |
| [`hubble_parameter`](#hubble_parameter) | Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. |
| [`inv_e_function`](#inv_e_function) | Tells you the inverse of the expansion ratio at a redshift. |
| [`redshift_at_comoving_distance`](#redshift_at_comoving_distance) | Tells you the redshift of an object, when you know its comoving distance. |
| [`redshift_at_distance_modulus`](#redshift_at_distance_modulus) | Tells you the redshift of an object, when you know its distance modulus. |
| [`redshift_at_luminosity_distance`](#redshift_at_luminosity_distance) | Tells you the redshift of an object, when you know its luminosity distance. |
| [`redshift_at_age`](#redshift_at_age) | Tells you the redshift at which the universe had a given age. |
| [`redshift_at_lookback_time`](#redshift_at_lookback_time) | Tells you the redshift of an object, when you know how long ago its light left. |
| [`comoving_kpc_per_arcmin`](#comoving_kpc_per_arcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. |
| [`distance_modulus`](#distance_modulus) | Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. |
| [`proper_kpc_per_arcmin`](#proper_kpc_per_arcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. |
| [`age`](#age) | Tells you how old the universe was when the light of an object left it. |
| [`hubble_time`](#hubble_time) | Tells you the basic time scale of the model: one divided by the Hubble constant. |
| [`lookback_time`](#lookback_time) | Tells you how long ago the light of an object left it, when you know its redshift. |
| [`angular_diameter_distance_between`](#angular_diameter_distance_between) | Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. |
| [`comoving_distance_between`](#comoving_distance_between) | Tells you how far apart two objects are along the line of sight, when you know both redshifts. |
| [`hubble_distance`](#hubble_distance) | Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. |
| [`transverse_comoving_distance`](#transverse_comoving_distance) | Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. |
| [`comoving_volume`](#comoving_volume) | Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. |
| [`differential_comoving_volume`](#differential_comoving_volume) | Tells you how much space lies in a thin slice of redshift, in one patch of sky. |
| [`model`](#model) | Gives you the checked numbers of a model: the shares of matter, dark energy, light, neutrinos and curvature today. |
| [`growth_factor`](#growth_factor) | Tells you how much matter clumps at a redshift, compared with now. |
| [`growth_rate`](#growth_rate) | Tells you how fast matter clumps at a redshift. |
| [`particle_horizon`](#particle_horizon) | Tells you the farthest distance from which light could have reached us by a redshift. |
| [`sound_horizon`](#sound_horizon) | Tells you how far a sound wave in the early universe could travel by a redshift. |
| [`comoving_volume_between`](#comoving_volume_between) | Tells you the volume of the shell of space between two redshifts, over the whole sky. |

### `critical_density`

- **In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.
- **Call:** `critical_density($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The critical density in kg/m^3.
- **Single precision:** `critical_density_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number typ
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 53006 bytes)
