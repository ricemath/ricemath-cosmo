# Perl binding

## Status

`Math::RiceMath::Cosmo` in `perl/` is a local distribution, version 0.1.0.
It is not on CPAN. No upload is part of the gate.

## Why this route

The binding uses FFI::Platypus 2.00 or later to call the shared
[C library](c-api.md). It contains no cosmology formulas: the C library calls the
Rust core. FFI::Platypus is its only runtime dependency beyond Perl 5.20 and core
modules. Tests use Test2::V0. The `_f32` functions call the single precision C
exports; inputs and outputs are rounded to that precision.

## Setup

From the repository root, with the Perl dependencies installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cosmo-capi
perl -Iperl/lib perl/examples/example.pl
```

The default shared library is `target/release/libricemath_cosmo_capi.so`
(`.dylib` on macOS), resolved relative to the module in the checkout. For an
installed distribution or a different location, set `RICEMATH_COSMO_LIB` to the
absolute path of the shared library before the first call:

```sh
RICEMATH_COSMO_LIB=/absolute/path/libricemath_cosmo_capi.so perl -Iperl/lib perl/examples/example.pl
```

The loader defers opening the library until the first computing call. A missing
file throws `Math::RiceMath::Cosmo::Error::LibraryNotFound`. Loading an incompatible
shared library can also produce an FFI loader or missing-symbol error.

To install the local distribution, run `perl Makefile.PL`, `make`, and
`make install` from `perl/`, using your usual local Perl installation prefix.
The C library is built separately and is not bundled in the Perl tarball.

## API

Import functions explicitly with `use Math::RiceMath::Cosmo qw(age model);`.
There are no default exports. Every name in each table row is a separate function
with the same argument list; the `_f32` name selects single precision. Scalar
results are Perl numbers; `model` returns a hash reference.

`$c` is a hash reference of the C parameter fields. Omitted fields are zero:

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

For example, `{ h0 => 70, om0 => 0.3 }` is a flat Lambda model without radiation.
For a curved model also set `kind => 1` and `ode0`. For constant w set
`dark_energy => 1` and `w0`; for CPL set `dark_energy => 2`, `w0`, and `wa`.
The C library validates the model on each call. Redshifts are finite and
nonnegative; between-redshift functions require `z1 <= z2`. The baryon fraction
`ob0` is dimensionless. Inverse targets use the units specified below.

| Functions | Arguments | Result |
| --- | --- | --- |
| `model`, `model_f32` | `$c` | Hash reference: `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0`, `flat` |
| `e_function`, `e_function_f32` | `$c, $z` | E(z), dimensionless |
| `inv_e_function`, `inv_e_function_f32` | `$c, $z` | 1/E(z), dimensionless |
| `hubble_parameter`, `hubble_parameter_f32` | `$c, $z` | km/s/Mpc |
| `omega_matter`, `omega_matter_f32` | `$c, $z` | Matter / critical density |
| `omega_dark_energy`, `omega_dark_energy_f32` | `$c, $z` | Dark energy / critical density |
| `omega_photon`, `omega_photon_f32` | `$c, $z` | Photon / critical density |
| `omega_neutrino`, `omega_neutrino_f32` | `$c, $z` | Massless neutrino / critical density |
| `omega_curvature`, `omega_curvature_f32` | `$c, $z` | Signed curvature fraction |
| `critical_density`, `critical_density_f32` | `$c, $z` | kg/m^3 |
| `dark_energy_density_scale`, `dark_energy_density_scale_f32` | `$c, $z` | Dark energy density relative to today |
| `dark_energy_w`, `dark_energy_w_f32` | `$c, $z` | Equation of state w(z) |
| `growth_factor`, `growth_factor_f32` | `$c, $z` | Dimensionless growth, 1 at z=0 |
| `growth_rate`, `growth_rate_f32` | `$c, $z` | Dimensionless logarithmic growth rate |
| `comoving_distance`, `comoving_distance_f32` | `$c, $z` | Line-of-sight distance, Mpc |
| `luminosity_distance`, `luminosity_distance_f32` | `$c, $z` | Mpc |
| `angular_diameter_distance`, `angular_diameter_distance_f32` | `$c, $z` | Mpc |
| `transverse_comoving_distance`, `transverse_comoving_distance_f32` | `$c, $z` | Mpc |
| `hubble_distance`, `hubble_distance_f32` | `$c` | Mpc |
| `comoving_distance_between`, `comoving_distance_between_f32` | `$c, $z1, $z2` | Line-of-sight distance between redshifts, Mpc |
| `angular_diameter_distance_between`, `angular_diameter_distance_between_f32` | `$c, $z1, $z2` | Mpc |
| `particle_horizon`, `particle_horizon_f32` | `$c, $z` | Comoving horizon, Mpc |
| `sound_horizon`, `sound_horizon_f32` | `$c, $ob0, $z` | Comoving sound horizon, Mpc |
| `comoving_volume`, `comoving_volume_f32` | `$c, $z` | Whole-sky volume, Mpc^3 |
| `comoving_volume_between`, `comoving_volume_between_f32` | `$c, $z1, $z2` | Shell volume, Mpc^3 |
| `differential_comoving_volume`, `differential_comoving_volume_f32` | `$c, $z` | Mpc^3 per redshift per steradian |
| `distance_modulus`, `distance_modulus_f32` | `$c, $z` | Magnitudes |
| `proper_kpc_per_arcmin`, `proper_kpc_per_arcmin_f32` | `$c, $z` | Proper kpc/arcmin |
| `comoving_kpc_per_arcmin`, `comoving_kpc_per_arcmin_f32` | `$c, $z` | Comoving kpc/arcmin |
| `hubble_time`, `hubble_time_f32` | `$c` | Gyr |
| `lookback_time`, `lookback_time_f32` | `$c, $z` | Gyr |
| `age`, `age_f32` | `$c, $z` | Gyr |
| `redshift_at_comoving_distance`, `redshift_at_comoving_distance_f32` | `$c, $value` (Mpc) | Redshift |
| `redshift_at_luminosity_distance`, `redshift_at_luminosity_distance_f32` | `$c, $value` (Mpc) | Redshift |
| `redshift_at_distance_modulus`, `redshift_at_distance_modulus_f32` | `$c, $value` (magnitudes) | Redshift |
| `redshift_at_lookback_time`, `redshift_at_lookback_time_f32` | `$c, $value` (Gyr) | Redshift |
| `redshift_at_age`, `redshift_at_age_f32` | `$c, $value` (Gyr) | Redshift |

All density fractions, density scales and equations of state are dimensionless.
`flat` in the model result is 1 for flat and 0 for curved.
Growth requires Lambda, no radiation and positive matter. The sound horizon
requires photons and a valid baryon fraction. See the [specifications](../spec/)
for the complete function domains and numerical limits.

## Errors

Failures throw objects under `Math::RiceMath::Cosmo::Error`: `InvalidInput`,
`NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, and
`LibraryNotFound`. Catch errors with `eval`, save `$@` immediately, and use `->isa`
to match the class, as in the example below.

C errors expose `status` (the complete encoded code), `kind` (low byte),
`kind_name`, `field` (the original core field), `reason`, and `position`
(zero-based C argument position, or undef). `status` is
`kind + 256 * (position + 1)` when a position exists. `expected`, `found`,
`index`, `expected_value`, and `found_value` are undef unless their detail bits
are set. Stringification gives the error message. `LibraryNotFound` provides a
message; it has no C detail payload.

Each call has its own detail struct. The C library stores no error state, so a
later call cannot overwrite the detail of an exception already caught.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. Its Perl steps check:

- Syntax with `perl -c` and POD with `podchecker -warnings -warnings`.
- Perl::Critic at severity 3 using `perl/.perlcriticrc`.
- Perl::Tidy using `perl/.perltidyrc`, requiring no formatting differences.
- Every `perl/t/` test with Test2::V0 under `prove -I perl/lib -r perl/t`.

A lint exception must name exactly one policy and give a reason, in the form
`## no critic (Policy::Name) -- reason`. The gate reports skipped checks when
optional tools or test dependencies are unavailable.

The gate builds the C library and creates the Rust fixture transcript before
running prove. `10-replay.t` checks every transcript row for equal result bits
and error details in both precisions. `20-docs.t` compares this document's source
block and output with the example, checks output by numbered line, and checks
every export name. `21-dist.t` runs `perl Makefile.PL`, `make distcheck`, and
`make dist` in a temporary copy outside the checkout, then removes it. It skips
with a reason if make is unavailable. The tarball excludes this repository-level
document; the documentation and fixture replay checks run from the checkout.

## Example

[`perl/examples/example.pl`](../perl/examples/example.pl) uses flat Lambda without
radiation, H0 = 70 km/s/Mpc and om0 = 0.3. The complete script is:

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
