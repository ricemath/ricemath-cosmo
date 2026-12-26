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
