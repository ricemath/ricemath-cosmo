
## Install

The module is in this repository only. It is not on CPAN. Build it from a checkout.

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
@@CODE@@
```

<!-- expected output of perl/examples/example.pl -->
```text
@@OUT@@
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
@@OUT@@
```

## Functions

Every function takes a model `$c` as its first argument. `$c` is a hash reference. Omitted fields are zero:
@@FIELDS@@

For example, `{ h0 => 70, om0 => 0.3 }` is a flat Lambda model without radiation. For a curved model also set `kind => 1` and `ode0`. For a constant `w` set `dark_energy => 1` and `w0`. For `w0` and `wa` set `dark_energy => 2`, `w0` and `wa`. The C library checks the model on each call.

Units: distances in Mpc, the Hubble parameter in km/s/Mpc, densities in kg/m^3, times in Gyr, volumes in Mpc^3, angular scales in kpc/arcmin and the distance modulus in magnitudes. Other results have no unit. Each function has a `_f32` twin for single precision. The examples below use `my $c = { h0 => 70, om0 => 0.3 };`.

@@INDEX@@

@@SECS@@
## Errors

A failed call throws an object. Its class is under `Math::RiceMath::Cosmo::Error`:

| Class | Meaning |
| --- | --- |
| `InvalidInput` | An input is not a number, or is outside its range. |
| `NoValue` | The inputs are valid, but the result has no finite value there. |
| `NoConvergence` | A repeated calculation did not finish within its limit. |
| `NullPointer`, `Panic`, `UnknownError` | A fault in the C library or in the call. |
| `LibraryNotFound` | The C library file is missing. It has a message and no other field. |

Catch an error with `eval`. Save `$@` at once. Use `->isa` to find the class:

```perl
my $ok = eval { distance_modulus( { h0 => 70, om0 => 0.3 }, 0 ); 1 };
my $error = $@;
print $error->isa('Math::RiceMath::Cosmo::Error::NoValue') ? "no value\n" : "other\n";
```

```text
@@OUT@@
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
printf "%.6f\n", age( { h0 => 70, om0 => 0.3 }, 1 );
printf "%.6f\n", age_f32( { h0 => 70, om0 => 0.3 }, 1 );
```

```text
@@OUT@@
```

## Accuracy

The tests replay a table of reference values through the module. The reference values come from a computer algebra program that works with 60 digits. Every result must have the same bits as the Rust core, in both precisions. Every error row must give the same error and details.

The largest error of the Rust core in the validation report is 51.04, in the unit `eps * scale`. `eps` is the rounding step of the number type. `scale` is the size of the terms in the sum. The module adds no error of its own, because it uses the same C library. See the [validation report](@@U@@docs/validation-report.json).

## Release notes

The Perl module is not in a package registry. The list below has what a Perl user can see.

- Unreleased: a C library is in the `capi/` folder. It gives every function for `f64` and `f32`. The module calls it.
- Module version 0.1.1: `Math::RiceMath::Cosmo` gives the 31 functions of the Rust crate. It also gives `model`, `growth_factor`, `growth_rate`, `particle_horizon`, `sound_horizon` and `comoving_volume_between`, each with a `_f32` twin.

For all changes of the library, read the [full change log](@@U@@CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

@@TECH@@

@@FOOTER@@
