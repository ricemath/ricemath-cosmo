# Math::RiceMath::Cosmo

This module calculates cosmology quantities: distances, ages, volumes, growth
and density parameters. It binds the ricemath C library with FFI::Platypus.

## Install

1. Get the prebuilt C archive from <https://github.com/ricemath/ricemath-cosmo/releases>.
2. Put the shared library in a known place.
3. Set `RICEMATH_COSMO_LIB` to the path of the library.
4. Run `cpanm Math::RiceMath::Cosmo`.

The library file is `libricemath_cosmo_capi.so` on Linux,
`libricemath_cosmo_capi.dylib` on macOS and `ricemath_cosmo_capi.dll` on Windows.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Cosmo qw(luminosity_distance age);

my $c = { h0 => 70, om0 => 0.3 };
printf "%.3f Mpc\n", luminosity_distance( $c, 0.5 );
printf "%.3f Gyr\n", age( $c, 0 );
```

See [docs/perl.md](https://github.com/ricemath/ricemath-cosmo/blob/HEAD/docs/perl.md)
for the full API.

## License

MIT OR Apache-2.0.

## Settings

`Math::RiceMath::Cosmo::Settings` is the settings record: `new`, `from_file`, `from_env`, `get`, `set`, `set_named`, `apply_yaml`, `apply_env_text`, `apply_env_var`, `yaml` (written text), `fingerprint`, `describe`, `validate` and `call`. The order of the sources, last wins: defaults, the file named by `RICEMATH_CONFIG`, the variables `RICEMATH_COSMO_*`, the program, the argument. No folder is searched. Functions with a settings form take `settings => $s` as the last two arguments and then only the numbers (`comoving_distance( 1.0, settings => $s )`). A config error is a `Math::RiceMath::Cosmo::Error::InvalidInput` with `line`, `key`, `start` and `end`.

### C settings names in Perl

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
