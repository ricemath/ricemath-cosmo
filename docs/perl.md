# Math::RiceMath::Cosmo, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you its distance in Mpc and the age of the universe when its light left.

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

The module needs the C library. Download a prebuilt `libricemath_cosmo_capi.so` (Linux) or `libricemath_cosmo_capi.dylib` (macOS) from [https://github.com/ricemath/ricemath-cosmo/releases](https://github.com/ricemath/ricemath-cosmo/releases). Then do one of these steps:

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
use Math::RiceMath::Cosmo::Error;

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

For example, `{ h0 => 70, om0 => 0.3 }` is a flat Lambda model without radiation. For a curved model also set `kind => 1` and `ode0`. For a constant `w` set `dark_energy => 1` and `w0`. For `w0` and `wa` set `dark_energy => 2`, `w0` and `wa`. The C library checks the model on each call.

Units: distances in Mpc, the Hubble parameter in km/s/Mpc, densities in kg/m^3, times in Gyr, volumes in Mpc^3, angular scales in kpc/arcmin and the distance modulus in magnitudes. Other results have no unit. Each function has a `_f32` twin for single precision. The examples below use `my $c = { h0 => 70, om0 => 0.3 };`.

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
| [`power_spectrum_eh98`](#power_spectrum_eh98) | Tells you how much matter clumps at one scale and redshift, from the Eisenstein-Hu fit. |
| [`sigma8_from_amplitude`](#sigma8_from_amplitude) | Tells you the size of the matter clumps in 8 Mpc/h spheres for a given power amplitude. |
| [`amplitude_from_sigma8`](#amplitude_from_sigma8) | Tells you the power amplitude that gives a chosen sigma8. |
| [`transfer_eh98`](#transfer_eh98) | Tells you how the baryon wiggles change the matter power at one scale. |
| [`transfer_eh98_nowiggle`](#transfer_eh98_nowiggle) | Tells you the smooth matter transfer function, without baryon wiggles. |
| [`recombination_redshift_hs96`](#recombination_redshift_hs96) | Tells you the redshift at which the universe became neutral. |
| [`drag_redshift_eh98`](#drag_redshift_eh98) | Tells you the redshift at which baryons stopped being dragged by light. |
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
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(critical_density);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", critical_density( $c, 1 );
```

```text
0.000000
```

- **Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### `dark_energy_density_scale`

- **In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.
- **Call:** `dark_energy_density_scale($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.
- **Single precision:** `dark_energy_density_scale_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(dark_energy_density_scale);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", dark_energy_density_scale( $c, 1 );
```

```text
1.000000
```

- **Method:** It uses the closed formula of the dark energy model of `c`.

### `dark_energy_w`

- **In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.
- **Call:** `dark_energy_w($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.
- **Single precision:** `dark_energy_w_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(dark_energy_w);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", dark_energy_w( $c, 1 );
```

```text
-1.000000
```

- **Method:** It evaluates the `w` rule of the dark energy model of `c`.

### `omega_curvature`

- **In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.
- **Call:** `omega_curvature($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.
- **Single precision:** `omega_curvature_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(omega_curvature);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", omega_curvature( $c, 1 );
```

```text
0.000000
```

- **Method:** It scales the curvature term to this redshift and divides by the total.

### `omega_dark_energy`

- **In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.
- **Call:** `omega_dark_energy($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A fraction with no unit.
- **Single precision:** `omega_dark_energy_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(omega_dark_energy);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", omega_dark_energy( $c, 1 );
```

```text
0.225806
```

- **Method:** It scales the dark energy density to this redshift and divides by the total.

### `omega_matter`

- **In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.
- **Call:** `omega_matter($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A fraction with no unit.
- **Single precision:** `omega_matter_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(omega_matter);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", omega_matter( $c, 1 );
```

```text
0.774194
```

- **Method:** It scales the matter density of today to this redshift and divides by the total.

### `omega_neutrino`

- **In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.
- **Call:** `omega_neutrino($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A fraction with no unit. It is 0 for a model with no radiation.
- **Single precision:** `omega_neutrino_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(omega_neutrino);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", omega_neutrino( $c, 1 );
```

```text
0.000000
```

- **Method:** It scales the neutrino density to this redshift and divides by the total.

### `omega_photon`

- **In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.
- **Call:** `omega_photon($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A fraction with no unit. It is 0 for a model with no radiation.
- **Single precision:** `omega_photon_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(omega_photon);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", omega_photon( $c, 1 );
```

```text
0.000000
```

- **Method:** It scales the photon density to this redshift and divides by the total.

### `angular_diameter_distance`

- **In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.
- **Call:** `angular_diameter_distance($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The angular diameter distance in Mpc.
- **Single precision:** `angular_diameter_distance_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(angular_diameter_distance);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", angular_diameter_distance( $c, 1 );
```

```text
1651.914403
```

- **Method:** It divides the transverse comoving distance by one plus `z`.

### `comoving_distance`

- **In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.
- **Call:** `comoving_distance($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The comoving distance in Mpc.
- **Single precision:** `comoving_distance_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(comoving_distance);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", comoving_distance( $c, 1 );
```

```text
3303.828806
```

- **Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### `luminosity_distance`

- **In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.
- **Call:** `luminosity_distance($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The luminosity distance in Mpc.
- **Single precision:** `luminosity_distance_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(luminosity_distance);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", luminosity_distance( $c, 1 );
```

```text
6607.657612
```

- **Method:** It multiplies the transverse comoving distance by one plus `z`.

### `e_function`

- **In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.
- **Call:** `e_function($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.
- **Single precision:** `e_function_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(e_function);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", e_function( $c, 1 );
```

```text
1.760682
```

- **Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### `hubble_parameter`

- **In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.
- **Call:** `hubble_parameter($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The Hubble parameter in km/s/Mpc.
- **Single precision:** `hubble_parameter_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(hubble_parameter);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", hubble_parameter( $c, 1 );
```

```text
123.247718
```

- **Method:** It multiplies the Hubble constant of the model by `e_function`.

### `inv_e_function`

- **In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.
- **Call:** `inv_e_function($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.
- **Single precision:** `inv_e_function_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(inv_e_function);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", inv_e_function( $c, 1 );
```

```text
0.567962
```

- **Method:** It computes one divided by `e_function`.

### `redshift_at_comoving_distance`

- **In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.
- **Call:** `redshift_at_comoving_distance($c, $value)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$value` | number | Mpc | the comoving distance to find | finite, at least 0 |

- **Result:** The redshift, no unit.
- **Single precision:** `redshift_at_comoving_distance_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `value` is not finite or is below 0. Give a value in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(redshift_at_comoving_distance);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", redshift_at_comoving_distance( $c, 3000 );
```

```text
0.879440
```

- **Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### `redshift_at_distance_modulus`

- **In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.
- **Call:** `redshift_at_distance_modulus($c, $value)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$value` | number | magnitudes | the distance modulus to find | finite |

- **Result:** The redshift, no unit.
- **Single precision:** `redshift_at_distance_modulus_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `value` is not finite. Give a value in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(redshift_at_distance_modulus);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", redshift_at_distance_modulus( $c, 44 );
```

```text
0.963339
```

- **Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### `redshift_at_luminosity_distance`

- **In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.
- **Call:** `redshift_at_luminosity_distance($c, $value)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$value` | number | Mpc | the luminosity distance to find | finite, at least 0 |

- **Result:** The redshift, no unit.
- **Single precision:** `redshift_at_luminosity_distance_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `value` is not finite or is below 0. Give a value in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(redshift_at_luminosity_distance);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", redshift_at_luminosity_distance( $c, 6000 );
```

```text
0.924888
```

- **Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### `redshift_at_age`

- **In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.
- **Call:** `redshift_at_age($c, $value)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$value` | number | Gyr | the age of the universe to find | finite, above 0 |

- **Result:** The redshift, no unit.
- **Single precision:** `redshift_at_age_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `value` is not finite or is not above 0. Give a value in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(redshift_at_age);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", redshift_at_age( $c, 5 );
```

```text
1.211454
```

- **Method:** It searches for the redshift with a bracket and bisection on `age`.

### `redshift_at_lookback_time`

- **In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.
- **Call:** `redshift_at_lookback_time($c, $value)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$value` | number | Gyr | the lookback time to find | finite, at least 0 |

- **Result:** The redshift, no unit.
- **Single precision:** `redshift_at_lookback_time_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `value` is not finite or is below 0. Give a value in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(redshift_at_lookback_time);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", redshift_at_lookback_time( $c, 5 );
```

```text
0.494310
```

- **Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### `comoving_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.
- **Call:** `comoving_kpc_per_arcmin($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A length in comoving kpc for each arcminute.
- **Single precision:** `comoving_kpc_per_arcmin_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(comoving_kpc_per_arcmin);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", comoving_kpc_per_arcmin( $c, 1 );
```

```text
961.044843
```

- **Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### `distance_modulus`

- **In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.
- **Call:** `distance_modulus($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The distance modulus in magnitudes.
- **Single precision:** `distance_modulus_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(distance_modulus);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", distance_modulus( $c, 1 );
```

```text
44.100238
```

- **Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### `proper_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.
- **Call:** `proper_kpc_per_arcmin($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A length in kpc for each arcminute, at the time of emission.
- **Single precision:** `proper_kpc_per_arcmin_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(proper_kpc_per_arcmin);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", proper_kpc_per_arcmin( $c, 1 );
```

```text
480.522422
```

- **Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### `age`

- **In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.
- **Call:** `age($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The age in Gyr.
- **Single precision:** `age_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(age);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", age( $c, 1 );
```

```text
5.751647
```

- **Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### `hubble_time`

- **In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.
- **Call:** `hubble_time($c)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |

- **Result:** The Hubble time in Gyr (one Gyr is one billion years).
- **Single precision:** `hubble_time_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- None. This function does not fail.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(hubble_time);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", hubble_time( $c );
```

```text
13.968460
```

- **Method:** It divides a fixed constant by the Hubble constant.

### `lookback_time`

- **In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.
- **Call:** `lookback_time($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The lookback time in Gyr.
- **Single precision:** `lookback_time_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(lookback_time);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", lookback_time( $c, 1 );
```

```text
7.715337
```

- **Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### `angular_diameter_distance_between`

- **In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.
- **Call:** `angular_diameter_distance_between($c, $z1, $z2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z1` | number | none | the first redshift | finite, at least 0 |
| `$z2` | number | none | the second redshift | finite, at least `$z1` |

- **Result:** The angular diameter distance in Mpc.
- **Single precision:** `angular_diameter_distance_between_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(angular_diameter_distance_between);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", angular_diameter_distance_between( $c, 1, 2 );
```

```text
625.344423
```

- **Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### `comoving_distance_between`

- **In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.
- **Call:** `comoving_distance_between($c, $z1, $z2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z1` | number | none | the first redshift | finite, at least 0 |
| `$z2` | number | none | the second redshift | finite, at least `$z1` |

- **Result:** The comoving distance between the two redshifts in Mpc.
- **Single precision:** `comoving_distance_between_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(comoving_distance_between);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", comoving_distance_between( $c, 1, 2 );
```

```text
1876.033269
```

- **Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### `hubble_distance`

- **In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.
- **Call:** `hubble_distance($c)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |

- **Result:** The Hubble distance in Mpc.
- **Single precision:** `hubble_distance_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- None. This function does not fail.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(hubble_distance);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", hubble_distance( $c );
```

```text
4282.749400
```

- **Method:** It divides the speed of light by the Hubble constant.

### `transverse_comoving_distance`

- **In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.
- **Call:** `transverse_comoving_distance($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The transverse comoving distance in Mpc.
- **Single precision:** `transverse_comoving_distance_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(transverse_comoving_distance);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", transverse_comoving_distance( $c, 1 );
```

```text
3303.828806
```

- **Method:** It takes the comoving distance and bends it by the curvature of the model.

### `comoving_volume`

- **In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.
- **Call:** `comoving_volume($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The comoving volume in Mpc^3.
- **Single precision:** `comoving_volume_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(comoving_volume);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", comoving_volume( $c, 1 );
```

```text
151057125320.619354
```

- **Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### `differential_comoving_volume`

- **In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.
- **Call:** `differential_comoving_volume($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).
- **Single precision:** `differential_comoving_volume_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give finite redshifts in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(differential_comoving_volume);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", differential_comoving_volume( $c, 1 );
```

```text
26550755712.253189
```

- **Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### `model`

- **In plain words:** Gives you the checked numbers of a model: the shares of matter, dark energy, light, neutrinos and curvature today. Use it to see what the library made from your settings.
- **Call:** `model($c)`, from `Math::RiceMath::Cosmo`. It returns a hash reference.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |

- **Result:** A hash reference with the keys `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` and `flat`. `h0` is in km/s/Mpc. The other shares have no unit. `flat` is 1 for a flat model and 0 for a curved model.
- **Single precision:** `model_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: a field of `$c` is outside its range. Read `field` and correct that field.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(model);
my $c = { h0 => 70, om0 => 0.3 };
my $m = model($c);
printf "%.1f %.1f %.1f %d\n", $m->{h0}, $m->{om0}, $m->{ode0}, $m->{flat};
```

```text
70.0 0.3 0.7 1
```

- **Method:** It asks the C library to check the model and to give back its numbers.

### `growth_factor`

- **In plain words:** Tells you how much matter clumps at a redshift, compared with now. Use it to follow the growth of galaxies and clusters.
- **Call:** `growth_factor($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A number with no unit. It is 1 at redshift 0.
- **Single precision:** `growth_factor_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is not finite or is below 0. Give finite values in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the model has no finite value here. The model must use Lambda, have no radiation and have matter above 0.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(growth_factor);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", growth_factor( $c, 1 );
```

```text
0.611806
```

- **Method:** It solves the growth equation of matter for a Lambda model.

### `growth_rate`

- **In plain words:** Tells you how fast matter clumps at a redshift. Use it to compare a model with the motion of galaxies.
- **Call:** `growth_rate($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A number with no unit: the logarithmic growth rate.
- **Single precision:** `growth_rate_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is not finite or is below 0. Give finite values in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the model has no finite value here. The model must use Lambda, have no radiation and have matter above 0.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(growth_rate);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", growth_rate( $c, 1 );
```

```text
0.869285
```

- **Method:** It takes the logarithmic slope of the growth factor.

### `particle_horizon`

- **In plain words:** Tells you the farthest distance from which light could have reached us by a redshift. Use it to learn how large the visible universe was.
- **Call:** `particle_horizon($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The comoving particle horizon in Mpc.
- **Single precision:** `particle_horizon_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is not finite or is below 0. Give finite values in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the model has no finite value here. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(particle_horizon);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", particle_horizon( $c, 1 );
```

```text
10850.982715
```

- **Method:** It integrates the speed of light over the expansion history up to this redshift.

### `sound_horizon`

- **In plain words:** Tells you how far a sound wave in the early universe could travel by a redshift. Use it as a ruler in the pattern of galaxies.
- **Call:** `sound_horizon($c, $ob0, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$ob0` | number | none | the baryon share of the density | finite, above 0 |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The comoving sound horizon in Mpc.
- **Single precision:** `sound_horizon_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is not finite or is below 0. Give finite values in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the model has no finite value here. The model must have light (`t_cmb0` above 0) and `$ob0` must be valid.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(sound_horizon);
my $r = { h0 => 70, om0 => 0.3, t_cmb0 => 2.725, n_eff => 3.046 };
printf "%.6f Mpc\n", sound_horizon( $r, 0.045, 1100 );
```

```text
142.647190 Mpc
```

- **Method:** It integrates the speed of sound in the matter and light mix over the expansion history.

### `comoving_volume_between`

- **In plain words:** Tells you the volume of the shell of space between two redshifts, over the whole sky. Use it to count how many objects a survey can find.
- **Call:** `comoving_volume_between($c, $z1, $z2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z1` | number | none | the first redshift | finite, at least 0 |
| `$z2` | number | none | the second redshift | finite, at least `$z1` |

- **Result:** The comoving volume of the shell in Mpc^3.
- **Single precision:** `comoving_volume_between_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is not finite or is below 0. Give finite values in the range.
- `Math::RiceMath::Cosmo::Error::NoValue`: the model has no finite value here. Change the redshift or the model.
- `Math::RiceMath::Cosmo::Error::NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(comoving_volume_between);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", comoving_volume_between( $c, 1, 2 );
```

```text
431103993782.548645
```

- **Method:** It takes the difference of the two whole-sky comoving volumes.

### `power_spectrum_eh98`

- **In plain words:** Tells you how much matter clumps at one scale and redshift, from the Eisenstein-Hu fit.
- **Call:** `power_spectrum_eh98($c, $k, $z, $n_s, $amplitude, $omega_b, $t_cmb)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | model fields in the table of model fields; checked on each call |
| `$k` | number | h/Mpc | the wave number | finite, above 0 |
| `$z` | number | none | the redshift | finite, at least 0 |
| `$n_s` | number | none | the spectral index | finite |
| `$amplitude` | number | (Mpc/h)^(3+n_s) | the power amplitude | finite, above 0 |
| `$omega_b` | number | none | the baryon share of the density | finite, at least 0 |
| `$t_cmb` | number | K | the temperature of the light background | finite, above 0 |

- **Result:** The linear matter power in (Mpc/h)^3.
- **Single precision:** `power_spectrum_eh98_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give values in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(power_spectrum_eh98);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.12g\n", power_spectrum_eh98( $c, 0.1, 0, 0.96, 25000, 0.05, 2.725 );
```

```text
45.3764021343
```

- **Method:** It scales the transfer function and the growth factor by the primordial power law.

### `sigma8_from_amplitude`

- **In plain words:** Tells you the size of the matter clumps in 8 Mpc/h spheres for a given power amplitude.
- **Call:** `sigma8_from_amplitude($c, $n_s, $amplitude, $omega_b, $t_cmb)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | model fields in the table of model fields; checked on each call |
| `$n_s` | number | none | the spectral index | finite |
| `$amplitude` | number | (Mpc/h)^(3+n_s) | the power amplitude | finite, above 0 |
| `$omega_b` | number | none | the baryon share of the density | finite, at least 0 |
| `$t_cmb` | number | K | the temperature of the light background | finite, above 0 |

- **Result:** The dimensionless rms mass variance at redshift 0.
- **Single precision:** `sigma8_from_amplitude_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give values in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(sigma8_from_amplitude);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.12g\n", sigma8_from_amplitude( $c, 0.96, 25000, 0.05, 2.725 );
```

```text
0.0730170605086
```

- **Method:** It integrates the power spectrum with a spherical top-hat window.

### `amplitude_from_sigma8`

- **In plain words:** Tells you the power amplitude that gives a chosen sigma8.
- **Call:** `amplitude_from_sigma8($c, $n_s, $sigma8, $omega_b, $t_cmb)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | model fields in the table of model fields; checked on each call |
| `$n_s` | number | none | the spectral index | finite |
| `$sigma8` | number | none | the wanted rms mass variance | finite, above 0 |
| `$omega_b` | number | none | the baryon share of the density | finite, at least 0 |
| `$t_cmb` | number | K | the temperature of the light background | finite, above 0 |

- **Result:** The power amplitude in (Mpc/h)^(3+n_s).
- **Single precision:** `amplitude_from_sigma8_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give values in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(amplitude_from_sigma8);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.12g\n", amplitude_from_sigma8( $c, 0.96, 0.8, 0.05, 2.725 );
```

```text
3001036.60007
```

- **Method:** It scales a unit amplitude by the square of the ratio of the wanted sigma8 to the computed one.

### `transfer_eh98`

- **In plain words:** Tells you how the baryon wiggles change the matter power at one scale.
- **Call:** `transfer_eh98($k, $omega_m, $omega_b, $h, $t_cmb)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$k` | number | h/Mpc | the wave number | finite, above 0 |
| `$omega_m` | number | none | the matter share of the density | finite, above 0 |
| `$omega_b` | number | none | the baryon share of the density | finite, at least 0, at most `$omega_m` |
| `$h` | number | none | the Hubble constant divided by 100 km/s/Mpc | finite, above 0 |
| `$t_cmb` | number | K | the temperature of the light background | finite, above 0 |

- **Result:** The dimensionless baryonic transfer function.
- **Single precision:** `transfer_eh98_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give values in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(transfer_eh98);
printf "%.12g\n", transfer_eh98( 0.1, 0.3, 0.05, 0.7, 2.725 );
```

```text
0.128660437738
```

- **Method:** It uses the full fit of Eisenstein and Hu (1998).

### `transfer_eh98_nowiggle`

- **In plain words:** Tells you the smooth matter transfer function, without baryon wiggles.
- **Call:** `transfer_eh98_nowiggle($k, $omega_m, $omega_b, $h, $t_cmb)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$k` | number | h/Mpc | the wave number | finite, above 0 |
| `$omega_m` | number | none | the matter share of the density | finite, above 0 |
| `$omega_b` | number | none | the baryon share of the density | finite, at least 0, at most `$omega_m` |
| `$h` | number | none | the Hubble constant divided by 100 km/s/Mpc | finite, above 0 |
| `$t_cmb` | number | K | the temperature of the light background | finite, above 0 |

- **Result:** The dimensionless smooth transfer function.
- **Single precision:** `transfer_eh98_nowiggle_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give values in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(transfer_eh98_nowiggle);
printf "%.12g\n", transfer_eh98_nowiggle( 0.1, 0.3, 0.05, 0.7, 2.725 );
```

```text
0.131257063308
```

- **Method:** It uses the no-wiggle fit of Eisenstein and Hu (1998). Zero baryon density is allowed.

### `recombination_redshift_hs96`

- **In plain words:** Tells you the redshift at which the universe became neutral.
- **Call:** `recombination_redshift_hs96($baryon_h2, $matter_h2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$baryon_h2` | number | none | the physical baryon density | from 0.0025 to 0.25, at most `$matter_h2` |
| `$matter_h2` | number | none | the physical matter density | from 0.025 to 0.64 |

- **Result:** The dimensionless recombination redshift.
- **Single precision:** `recombination_redshift_hs96_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give values in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(recombination_redshift_hs96);
printf "%.12g\n", recombination_redshift_hs96( 0.0224, 0.14 );
```

```text
1091.60457934
```

- **Method:** It uses the fit of Hu and Sugiyama (1996).

### `drag_redshift_eh98`

- **In plain words:** Tells you the redshift at which baryons stopped being dragged by light.
- **Call:** `drag_redshift_eh98($baryon_h2, $matter_h2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$baryon_h2` | number | none | the physical baryon density | from 0.0025 to 0.25, at most `$matter_h2` |
| `$matter_h2` | number | none | the physical matter density | from 0.025 to 0.25 |

- **Result:** The dimensionless drag redshift.
- **Single precision:** `drag_redshift_eh98_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give values in the range.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(drag_redshift_eh98);
printf "%.12g\n", drag_redshift_eh98( 0.0224, 0.14 );
```

```text
1020.52315859
```

- **Method:** It uses the fit of Eisenstein and Hu (1998).

### `proper_kpc_per_arcsec`

- **In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.
- **Call:** `proper_kpc_per_arcsec($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** A length in kpc for each arcsecond, at the time of emission.
- **Single precision:** `proper_kpc_per_arcsec_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is not finite or is below 0. Give `z` in its limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(proper_kpc_per_arcsec);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", proper_kpc_per_arcsec( $c, 1 );
```

```text
8.008707
```

- **Method:** It divides `proper_kpc_per_arcmin` by 60.

### `lookback_time_between`

- **In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).
- **Call:** `lookback_time_between($c, $z1, $z2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z1` | number | none | the lower redshift | finite, at least 0 |
| `$z2` | number | none | the higher redshift | finite, at least `z1` |

- **Result:** A time in Gyr.
- **Single precision:** `lookback_time_between_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is not finite, is below 0, or `z2` is below `z1`. Give redshifts in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(lookback_time_between);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", lookback_time_between( $c, 0.5, 1 );
```

```text
2.674699
```

- **Method:** It adds up dz / ((1+z) H(z)) from `z1` to `z2` in one integral.

### `survey_comoving_volume`

- **In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).
- **Call:** `survey_comoving_volume($c, $z1, $z2, $area_deg2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z1` | number | none | the lower redshift | finite, at least 0 |
| `$z2` | number | none | the higher redshift | finite, at least `z1` |
| `$area_deg2` | number | square degrees | the sky area of the survey | above 0, at most the whole sky |

- **Result:** A comoving volume in Mpc^3.
- **Single precision:** `survey_comoving_volume_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is outside its limits. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(survey_comoving_volume);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6e\n", survey_comoving_volume( $c, 0.5, 1, 100 );
```

```text
2.977705e+08
```

- **Method:** It multiplies the volume of the shell between the redshifts by the survey area over the whole sky.

### `luminosity_erg_s`

- **In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.
- **Call:** `luminosity_erg_s($c, $z, $flux_erg_s_cm2)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, above 0 |
| `$flux_erg_s_cm2` | number | erg/s/cm^2 | the observed flux | finite, at least 0 |

- **Result:** A luminosity in erg/s.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: the flux is below 0 or not finite, or `z` is invalid. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(luminosity_erg_s);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6e\n", luminosity_erg_s( $c, 0.1, 1e-12 );
```

```text
2.535087e+43
```

- **Method:** It multiplies the flux by 4 pi times the square of the luminosity distance.

### `flux_erg_s_cm2`

- **In plain words:** The inverse of `luminosity_erg_s`. `f64` only.
- **Call:** `flux_erg_s_cm2($c, $z, $luminosity_erg_s)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, above 0 |
| `$luminosity_erg_s` | number | erg/s | the luminosity | finite, at least 0 |

- **Result:** A flux in erg/s/cm^2.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: the luminosity is below 0 or not finite, or `z` is 0 or invalid. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(flux_erg_s_cm2);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6e\n", flux_erg_s_cm2( $c, 0.1, 1e+40 );
```

```text
3.944639e-16
```

- **Method:** It divides the luminosity by 4 pi times the square of the luminosity distance.

### `band_luminosity_erg_s`

- **In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.
- **Call:** `band_luminosity_erg_s($c, $z, $flux_erg_s_cm2, $photon_index)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, above 0 |
| `$flux_erg_s_cm2` | number | erg/s/cm^2 | the observed flux in the band | finite, at least 0 |
| `$photon_index` | number | none | the slope of the photon spectrum | finite; no default |

- **Result:** A luminosity in erg/s in the same band at the source.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid or not finite. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(band_luminosity_erg_s);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6e\n", band_luminosity_erg_s( $c, 0.5, 1e-13, 1.8 );
```

```text
8.854558e+43
```

- **Method:** It multiplies the flux by 4 pi times the square of the luminosity distance and by (1+z) to the power photon_index minus 2.

### `virial_overdensity_bn98`

- **In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.
- **Call:** `virial_overdensity_bn98($c, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The mean density inside a just-collapsed halo, in multiples of the critical density.
- **Single precision:** `virial_overdensity_bn98_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: `z` is invalid, or the model is not flat with a cosmological constant. Use such a model.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(virial_overdensity_bn98);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", virial_overdensity_bn98( $c, 0 );
```

```text
101.142879
```

- **Method:** It uses the fit of Bryan and Norman (1998).

### `halo_radius_kpc`

- **In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.
- **Call:** `halo_radius_kpc($c, $z, $mass_msun, $overdensity)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |
| `$mass_msun` | number | solar masses | the halo mass | finite, above 0 |
| `$overdensity` | number | none | the mean density inside the radius, in critical densities at `z` | finite, above 0 |

- **Result:** The proper radius in kpc.
- **Single precision:** `halo_radius_kpc_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid, or the result is not finite. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(halo_radius_kpc);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6f\n", halo_radius_kpc( $c, 0, 1e+12, 200 );
```

```text
206.278993
```

- **Method:** The mean density inside the radius is overdensity times the critical density, which gives the radius.

### `halo_mass_msun`

- **In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.
- **Call:** `halo_mass_msun($c, $z, $radius_kpc, $overdensity)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |
| `$z` | number | none | the redshift | finite, at least 0 |
| `$radius_kpc` | number | kpc | the proper halo radius | finite, above 0 |
| `$overdensity` | number | none | the mean density inside the radius, in critical densities at `z` | finite, above 0 |

- **Result:** The mass in solar masses.
- **Single precision:** `halo_mass_msun_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid, or the result is not finite. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(halo_mass_msun);
my $c = { h0 => 70, om0 => 0.3 };
printf "%.6e\n", halo_mass_msun( $c, 0, 200, 200 );
```

```text
9.114335e+11
```

- **Method:** It is the inverse of `halo_radius_kpc`.

### `nfw_density_msun_kpc3`

- **In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.
- **Call:** `nfw_density_msun_kpc3($mass_msun, $radius_kpc, $concentration, $r_kpc)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$mass_msun` | number | solar masses | the mass inside `radius_kpc` | finite, above 0 |
| `$radius_kpc` | number | kpc | the halo radius | finite, above 0 |
| `$concentration` | number | none | the halo radius divided by its scale radius | finite, above 0 |
| `$r_kpc` | number | kpc | the distance from the centre | finite, above 0 |

- **Result:** The density in solar masses per kpc^3.
- **Single precision:** `nfw_density_msun_kpc3_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid, or `r_kpc` is 0. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(nfw_density_msun_kpc3);
printf "%.6e\n", nfw_density_msun_kpc3( 1e+12, 200, 10, 20 );
```

```text
1.670331e+06
```

- **Method:** It uses the profile of Navarro, Frenk and White (1997).

### `nfw_enclosed_mass_msun`

- **In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.
- **Call:** `nfw_enclosed_mass_msun($mass_msun, $radius_kpc, $concentration, $r_kpc)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$mass_msun` | number | solar masses | the mass inside `radius_kpc` | finite, above 0 |
| `$radius_kpc` | number | kpc | the halo radius | finite, above 0 |
| `$concentration` | number | none | the halo radius divided by its scale radius | finite, above 0 |
| `$r_kpc` | number | kpc | the distance from the centre | finite, at least 0 |

- **Result:** The mass inside `r_kpc` in solar masses; 0 at the centre.
- **Single precision:** `nfw_enclosed_mass_msun_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(nfw_enclosed_mass_msun);
printf "%.6e\n", nfw_enclosed_mass_msun( 1e+12, 200, 10, 20 );
```

```text
1.297331e+11
```

- **Method:** It uses the profile of Navarro, Frenk and White (1997).

### `nfw_circular_velocity_km_s`

- **In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.
- **Call:** `nfw_circular_velocity_km_s($mass_msun, $radius_kpc, $concentration, $r_kpc)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$mass_msun` | number | solar masses | the mass inside `radius_kpc` | finite, above 0 |
| `$radius_kpc` | number | kpc | the halo radius | finite, above 0 |
| `$concentration` | number | none | the halo radius divided by its scale radius | finite, above 0 |
| `$r_kpc` | number | kpc | the distance from the centre | finite, at least 0 |

- **Result:** The circular speed in km/s; 0 at the centre.
- **Single precision:** `nfw_circular_velocity_km_s_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(nfw_circular_velocity_km_s);
printf "%.6f\n", nfw_circular_velocity_km_s( 1e+12, 200, 10, 20 );
```

```text
167.028629
```

- **Method:** It takes the square root of G times the enclosed mass over the distance.

### `nfw_potential_km2_s2`

- **In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.
- **Call:** `nfw_potential_km2_s2($mass_msun, $radius_kpc, $concentration, $r_kpc)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$mass_msun` | number | solar masses | the mass inside `radius_kpc` | finite, above 0 |
| `$radius_kpc` | number | kpc | the halo radius | finite, above 0 |
| `$concentration` | number | none | the halo radius divided by its scale radius | finite, above 0 |
| `$r_kpc` | number | kpc | the distance from the centre | finite, at least 0 |

- **Result:** The potential in km^2/s^2; it is negative.
- **Single precision:** `nfw_potential_km2_s2_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(nfw_potential_km2_s2);
printf "%.6e\n", nfw_potential_km2_s2( 1e+12, 200, 10, 20 );
```

```text
-1.001196e+05
```

- **Method:** It uses the potential of the profile of Navarro, Frenk and White (1997).

### `nfw_convert_concentration`

- **In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.
- **Call:** `nfw_convert_concentration($concentration, $overdensity_from, $overdensity_to)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$concentration` | number | none | the concentration at `overdensity_from` | finite, above 0 |
| `$overdensity_from` | number | none | the overdensity that defines the first edge | finite, above 0 |
| `$overdensity_to` | number | none | the overdensity that defines the new edge | finite, above 0 |

- **Result:** The concentration at the new edge.
- **Single precision:** `nfw_convert_concentration_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: an input is invalid, or no solution is found. Give inputs in their limits.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(nfw_convert_concentration);
printf "%.6f\n", nfw_convert_concentration( 5, 200, 500 );
```

```text
3.305156
```

- **Method:** It solves for the new concentration with the same profile.

### `halo_concentration`

- **In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.
- **Call:** `halo_concentration($key, $mass_msun_per_h, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$key` | string | none | the name of the published relation | one of the relation names |
| `$mass_msun_per_h` | number | solar masses per h | the halo mass | finite, above 0 |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The median concentration.
- **Single precision:** `halo_concentration_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: the key is unknown, or an input is invalid. Use a name of the relation list.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(halo_concentration);
printf "%.6f\n", halo_concentration( 'duffy2008_200c_full_z0_2', 2e+12, 0 );
```

```text
5.710000
```

- **Method:** It evaluates the named published relation.

### `halo_multiplicity`

- **In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.
- **Call:** `halo_multiplicity($key, $sigma, $z)`, from `Math::RiceMath::Cosmo`. It returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$key` | string | none | the name of the published multiplicity set | one of the set names |
| `$sigma` | number | none | the rms density fluctuation | finite, above 0 |
| `$z` | number | none | the redshift | finite, at least 0 |

- **Result:** The multiplicity function value.
- **Single precision:** `halo_multiplicity_f32` takes the same arguments. It rounds inputs and result to single precision.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: the key is unknown, or an input is invalid. Use a name of the set list.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(halo_multiplicity);
printf "%.6e\n", halo_multiplicity( 'tinker2008_table2_delta200', 0.8, 0 );
```

```text
1.900586e-01
```

- **Method:** It evaluates the named published multiplicity set.

### `cosmology_set_keys`

- **In plain words:** Tells you the names of the published parameter sets. Use a name with `cosmology_set` or `cosmology_from_set`.
- **Call:** `cosmology_set_keys()`, from `Math::RiceMath::Cosmo`. It returns a list of names.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |

- **Result:** A list of names, newest paper first.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: never, for a valid library.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(cosmology_set_keys);
print "$_\n" for cosmology_set_keys();
```

```text
planck2018_ttteee_lowe_lensing
planck2018_ttteee_lowe_lensing_bao
planck2015_ttteee_lowp_lensing_ext
wmap9_ecmb_bao_h0
```

- **Method:** It lists the names in the library.

### `cosmology_set`

- **In plain words:** Tells you the numbers of one published parameter set, each with its two errors. Use it to see what a paper measured.
- **Call:** `cosmology_set($key)`, from `Math::RiceMath::Cosmo`. It returns a hash reference.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$key` | string | none | the name of the set | one of the names of `cosmology_set_keys` |

- **Result:** The numbers of the set: for each number, its value and its upper and lower error. A number that the paper does not give is missing.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: the key is unknown. Use a name of `cosmology_set_keys`.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(cosmology_set);
my $set = cosmology_set('planck2018_ttteee_lowe_lensing');
printf "h0: %s +%s -%s\n", @{ $set->{h0} };
```

```text
h0: 67.36 +0.54 -0.54
```

- **Method:** It reads the set from the library.

### `cosmology_from_set`

- **In plain words:** Tells you the flat model of the universe that a published parameter set describes. Use it as the model for any function.
- **Call:** `cosmology_from_set($key, $use_radiation)`, from `Math::RiceMath::Cosmo`. It returns a model hash reference.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `$key` | string | none | the name of the set | one of the names of `cosmology_set_keys` |
| `$use_radiation` | true or false | none | whether to add the radiation of the set | optional; true by default |

- **Result:** A flat model with a cosmological constant, ready for any function.
- **Errors:**

- `Math::RiceMath::Cosmo::Error::InvalidInput`: the key is unknown. Use a name of `cosmology_set_keys`.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(cosmology_from_set luminosity_distance);
my $model = cosmology_from_set('planck2018_ttteee_lowe_lensing');
printf "%.6f\n", luminosity_distance( $model, 1 );
```

```text
6804.729813
```

- **Method:** It takes `h0` and `om0` of the set, and its radiation when you ask for it and the set has it.

## Measured inputs and uncertainty

Each function above also takes inputs with an uncertainty. The name is the same. A plain call with
plain numbers does not change: it returns a number, with the same bits, errors and speed as before.
The module looks for records only when an argument is a reference.

Use a record `{ value => ..., std_dev => ... }` for each input that you measured, in the same unit as
the value. Mix numbers and records in the order of the arguments. A plain number is exact, and so is a
record with `std_dev` 0. A temperature deviation is a difference in K. The call returns a hash
reference with `value`, `std_dev`, `gradient` and `warnings`. The `value` has the same bits as the plain
result. The `gradient` holds the partial derivatives in this order: `h0`, `om0`, `ode0`, `t_cmb0`,
`n_eff`, `w0`, `wa`, then the arguments after the model. The inputs are independent unless you say
that they are not.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(luminosity_distance);
my $flat = { h0 => 70, om0 => 0.3 };
printf "plain: %.2f\n", luminosity_distance( $flat, 1 );
my $measured = { h0 => { value => 70, std_dev => 2 }, om0 => { value => 0.3, std_dev => 0.01 } };
my $r = luminosity_distance( $measured, { value => 1, std_dev => 0.01 } );
printf "measured: %.2f +- %.2f\n", $r->{value}, $r->{std_dev};
print join( q{ }, map { sprintf '%.1f', $_ } @{ $r->{gradient} } ), "\n";
```

```text
plain: 6607.66
measured: 6607.66 +- 209.41
-94.4 -3920.6 0.0 0.0 0.0 0.0 0.0 8168.7
```

To link inputs, pass a last argument `{ correlation => $matrix }`. It is a square array reference of
array references, with one row for each coordinate in the order above. The call then uses the full
covariance formula. You can check it with the gradient: the variance is the sum over `i` and `j` of
`gradient[i] * std_dev[i] * correlation[i][j] * gradient[j] * std_dev[j]`.

- **Example:**

```perl
use Math::RiceMath::Cosmo qw(luminosity_distance);
my $measured = { h0 => { value => 70, std_dev => 2 }, om0 => { value => 0.3, std_dev => 0.01 } };
my $z = { value => 1, std_dev => 0.01 };
my @s = ( 2, 0.01, 0, 0, 0, 0, 0, 0.01 );
my @corr = map { my $i = $_; [ map { $i == $_ ? 1 : 0 } 0 .. 7 ] } 0 .. 7;
$corr[0][1] = $corr[1][0] = -0.8;
my $linked = luminosity_distance( $measured, $z, { correlation => \@corr } );
printf "linked: %.2f\n", $linked->{std_dev};
my $variance = 0;
for my $i ( 0 .. 7 ) {
    for my $j ( 0 .. 7 ) {
        $variance += $linked->{gradient}[$i] * $s[$i] * $corr[$i][$j] * $linked->{gradient}[$j] * $s[$j];
    }
}
printf "check: %.2f\n", sqrt $variance;
```

```text
linked: 178.91
check: 178.91
```

An invalid `std_dev` (negative, infinite or NaN) throws a `BadStdDev` error with the field `std_dev`. An
object that came from an earlier uncertain result is refused, because it has lost its correlations.
A value outside the range of the function throws the same error as a plain call. When the interval of two
standard deviations leaves the range of an input, `warnings` holds `near_limit` with the input name, and
the module calls `carp` with the same text. At a seam, a step of at most one hundredth of the deviation is
added to the deviation. A larger step has no single linear deviation, and the call throws `Unavailable`.

## Errors

A failed call throws an object. Its class is under `Math::RiceMath::Cosmo::Error`:

| Class | Meaning |
| --- | --- |
| `InvalidInput` | An input is not a number, or is outside its range. |
| `NoValue` | The inputs are valid, but the result has no finite value there. |
| `NoConvergence` | A repeated calculation did not finish within its limit. |
| `NullPointer`, `Panic`, `UnknownError` | A fault in the C library or in the call. |
| `BadStdDev`, `BadCorrelation`, `Unavailable` | A measured call has a bad `std_dev`, a bad correlation matrix or no valid result. |
| `LibraryNotFound` | The C library file is missing. It has a message and no other field. |

Catch an error with `eval`. Save `$@` at once. Use `->isa` to find the class:

```perl
use Math::RiceMath::Cosmo qw(distance_modulus);
my $ok = eval { distance_modulus( { h0 => 70, om0 => 0.3 }, 0 ); 1 };
my $error = $@;
print $error->isa('Math::RiceMath::Cosmo::Error::NoValue') ? "no value\n" : "other\n";
```

```text
no value
```

An error from the C library has these fields:

- `status`: the full code. It is `kind + 256 * (position + 1)` when a position exists.
- `kind`: the low byte of `status`. `kind_name`: its name, for example `no_value`.
- `field`: the name of the input that failed. `reason`: the cause.
- `position`: the zero-based place of the argument, or undef.
- `expected`, `found`, `index`, `expected_value` and `found_value`: undef unless the C library gives them.

Stringifying the object gives the message. Each call has its own detail. A later call cannot change an error that you already caught.

## Number types

Perl numbers are double precision. The names without a suffix compute in double precision. The names with the suffix `_f32` round inputs and results to single precision.

```perl
use Math::RiceMath::Cosmo qw(age age_f32);
printf "%.6f\n", age( { h0 => 70, om0 => 0.3 }, 1 );
printf "%.6f\n", age_f32( { h0 => 70, om0 => 0.3 }, 1 );
```

```text
5.751647
5.751647
```

## Accuracy

The tests replay a table of reference values through the module. The reference values come from a computer algebra program that works with 60 digits. Every result must have the same bits as the Rust core, in both precisions. Every error row must give the same error and details.

The largest error of the Rust core in the validation report is 51.04, in the unit `eps * scale`. `eps` is the rounding step of the number type. `scale` is the size of the terms in the sum. The module adds no error of its own, because it uses the same C library. See the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json).

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

## Release notes

Install with `cpanm Math::RiceMath::Cosmo`. If the registry does not have this version, build it from the source. The list below has what a Perl user can see.

- Unreleased: a C library is in the `capi/` folder. It gives every function for `f64` and `f32`. The module calls it.
- Module version 0.1.1: `Math::RiceMath::Cosmo` gives the 31 functions of the Rust crate. It also gives `model`, `growth_factor`, `growth_rate`, `particle_horizon`, `sound_horizon` and `comoving_volume_between`, each with a `_f32` twin.

For all changes of the library, read the [full change log](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

The module binds the shared C library with FFI::Platypus 2.00 or later. It contains no formulas. The loader opens the library at the first computing call. A missing file throws `Math::RiceMath::Cosmo::Error::LibraryNotFound`. An incompatible library can also give an FFI loader error or a missing-symbol error. The maintainer document of the C library is [docs/c-api.md](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md).

Run `nice -n 10 tools/gate.sh` from the checkout. Its Perl steps check:

- Syntax with `perl -c` and POD with `podchecker -warnings -warnings`.
- Perl::Critic at severity 3 with `perl/.perlcriticrc`.
- Perl::Tidy with `perl/.perltidyrc`, with no formatting difference.
- Every test in `perl/t/` with Test2::V0, under `prove -I perl/lib -r perl/t`.

A lint exception names exactly one policy and a reason: `## no critic (Policy::Name) -- reason`. The gate reports a skipped check when an optional tool is missing.

The gate builds the C library and makes the Rust transcript before it runs `prove`. `10-replay.t` checks every transcript row for equal result bits and error details in both precisions. `20-docs.t` compares the first Perl block of this page and its output with `perl/examples/example.pl`, and checks every export name. `22-pages.t` runs every other example of this page and compares its output with the block after it. `21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a temporary copy, then removes it. The tarball does not hold this page.

## Settings API

Each C settings function has the following Perl form on
`Math::RiceMath::Cosmo::Settings`. Computing calls return a number and throw the
same structured errors as the ordinary API.

| C name without `rm_cosmo_` | Perl method |
| --- | --- |
| `settings_age` | `call('age', ...)` |
| `settings_angular_diameter_distance` | `call('angular_diameter_distance', ...)` |
| `settings_apply_yaml` | `apply_yaml` |
| `settings_comoving_distance` | `call('comoving_distance', ...)` |
| `settings_cosmology` | `cosmology` |
| `settings_default` | `new` |
| `settings_distance_modulus` | `call('distance_modulus', ...)` |
| `settings_fingerprint` | `fingerprint` |
| `settings_get` | `get` |
| `settings_halo_concentration` | `call('halo_concentration', ...)` |
| `settings_halo_mass_msun` | `call('halo_mass_msun', ...)` |
| `settings_halo_multiplicity` | `call('halo_multiplicity', ...)` |
| `settings_halo_radius_kpc` | `call('halo_radius_kpc', ...)` |
| `settings_info_count` | `info_count` |
| `settings_lookback_time` | `call('lookback_time', ...)` |
| `settings_luminosity_distance` | `call('luminosity_distance', ...)` |
| `settings_luminosity_erg_s` | `call('luminosity_erg_s', ...)` |
| `settings_proper_kpc_per_arcsec` | `call('proper_kpc_per_arcsec', ...)` |
| `settings_set` | `set` |
| `settings_set_named` | `set_named` |
| `settings_set_with_sd` | `set($key, $value, $sd)` |
| `settings_validate` | `validate` |
| `settings_yaml` | `yaml` |

`cosmology` returns a new parameter hash accepted by the ordinary functions.
The model is flat; `ode0` is derived by those functions. `info_count` counts
metadata keys including standard deviations and accepts a class or instance.
The mass argument of `call('halo_concentration', $mass_msun, $z)` is in solar
masses; the settings function converts it to the relation's mass convention.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
