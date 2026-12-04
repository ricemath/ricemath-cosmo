# MATLAB and Octave

## Status

The `ricemath.cosmo` functions are local bindings to the C library, not published on Octave Forge or MATLAB File
Exchange. One MEX gateway calls the Rust core through the C ABI. No formula is reimplemented in MATLAB. The core and
binding files are MIT OR Apache-2.0; both licence files travel with the package.

## Build with Octave

Use Octave 8 or newer, `mkoctfile`, a C compiler, and the repository's Rust toolchain. From the repository root on
Linux, run the same build commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cosmo-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cosmo_mex.mex
```

In Octave, still in the repository root:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target', 'matlab', 'ricemath_cosmo_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
       fullfile(root, 'target', 'matlab'));
pkg('load', 'ricemath-cosmo');
ricemath.cosmo.version()
```

`build_pkg(out_dir, mex_file)` returns `ricemath-cosmo-0.1.0.tar.gz` under `out_dir`. Output must be outside the
checkout, including through symlinks. Staging is temporary and removed on return or error. The archive contains the
wrappers, helper, prebuilt gateway, DESCRIPTION, INDEX, COPYING, LICENSE-MIT, and LICENSE-APACHE. The INDEX uses the
gateway's generated inventory, which the tests compare with `python3 tools/matlab/gen_mex.py --list`. Python is not
needed by the builder. The archive is specific to the platform and Octave MEX ABI used to build it. `pkg('uninstall',
'-local', 'ricemath-cosmo')` removes the installation.

## Build with MATLAB

Build the static C library with the cargo command above. With a configured MATLAB C compiler, run this Linux link
command from the repository root in MATLAB:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_cosmo_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_cosmo_mex');
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

Adjust system libraries for other platforms. MATLAB uses its own MEX extension; an Octave MEX file is not a MATLAB
binary. The gate does not build or run MATLAB: no MATLAB licence is available to it. MATLAB `checkcode` remains an owner
step (D54). The Octave package builder is for Octave; MATLAB uses the paths above directly.

## API

`c` is a scalar struct. Missing fields are zero. Its fields are `h0` (km/s/Mpc), `om0`, `ode0`, `t_cmb0` (K), `n_eff`,
`w0`, `wa`, `kind`, and `dark_energy`. `kind = 0` is flat (derives `ode0`); `kind = 1` is curved (uses `ode0`).
`dark_energy = 0` is Lambda, `1` is constant w supplied as `w0`, and `2` is w0wa. All other quantities are dimensionless
unless a unit is given below. The C library checks model parameters on each call; it stores no model state.

Each C name below also has an `_f32` export. With double inputs the wrapper uses the double export. Any single model
field or single numeric argument selects `_f32` and returns single results, including every field of a model result.
Other real numeric and logical inputs are converted to double. Complex values, unknown model fields, and nonscalar model
fields are rejected.

Array arguments retain their shape. Scalars broadcast; nonscalar arguments must have identical shapes. Results are
numeric arrays except `model`, which returns a scalar struct with the listed fields. Inverse `value` arguments use the
unit of the corresponding forward quantity (Mpc, Gyr, or magnitudes).

| C export (double) | MATLAB call | Arguments | Result fields or unit |
| --- | --- | --- | --- |
| `rm_cosmo_model` | `ricemath.cosmo.model(c)` | `c` | `h0, om0, ode0, ogamma0, onu0, or0, ok0, flat` |
| `rm_cosmo_e_function` | `ricemath.cosmo.e_function(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_inv_e_function` | `ricemath.cosmo.inv_e_function(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_hubble_parameter` | `ricemath.cosmo.hubble_parameter(c, z)` | `c, z` | array, km/s/Mpc |
| `rm_cosmo_comoving_distance` | `ricemath.cosmo.comoving_distance(c, z)` | `c, z` | array, Mpc |
| `rm_cosmo_luminosity_distance` | `ricemath.cosmo.luminosity_distance(c, z)` | `c, z` | array, Mpc |
| `rm_cosmo_angular_diameter_distance` | `ricemath.cosmo.angular_diameter_distance(c, z)` | `c, z` | array, Mpc |
| `rm_cosmo_omega_matter` | `ricemath.cosmo.omega_matter(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_omega_dark_energy` | `ricemath.cosmo.omega_dark_energy(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_omega_photon` | `ricemath.cosmo.omega_photon(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_omega_neutrino` | `ricemath.cosmo.omega_neutrino(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_omega_curvature` | `ricemath.cosmo.omega_curvature(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_dark_energy_density_scale` | `ricemath.cosmo.dark_energy_density_scale(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_dark_energy_w` | `ricemath.cosmo.dark_energy_w(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_critical_density` | `ricemath.cosmo.critical_density(c, z)` | `c, z` | array, kg/m^3 |
| `rm_cosmo_lookback_time` | `ricemath.cosmo.lookback_time(c, z)` | `c, z` | array, Gyr |
| `rm_cosmo_age` | `ricemath.cosmo.age(c, z)` | `c, z` | array, Gyr |
| `rm_cosmo_transverse_comoving_distance` | `ricemath.cosmo.transverse_comoving_distance(c, z)` | `c, z` | array, Mpc |
| `rm_cosmo_comoving_volume` | `ricemath.cosmo.comoving_volume(c, z)` | `c, z` | array, Mpc^3 |
| `rm_cosmo_differential_comoving_volume` | `ricemath.cosmo.differential_comoving_volume(c, z)` | `c, z` | array, Mpc^3 per unit redshift per steradian |
| `rm_cosmo_distance_modulus` | `ricemath.cosmo.distance_modulus(c, z)` | `c, z` | array, mag |
| `rm_cosmo_proper_kpc_per_arcmin` | `ricemath.cosmo.proper_kpc_per_arcmin(c, z)` | `c, z` | array, kpc per arcminute |
| `rm_cosmo_comoving_kpc_per_arcmin` | `ricemath.cosmo.comoving_kpc_per_arcmin(c, z)` | `c, z` | array, kpc per arcminute |
| `rm_cosmo_hubble_time` | `ricemath.cosmo.hubble_time(c)` | `c` | array, Gyr |
| `rm_cosmo_hubble_distance` | `ricemath.cosmo.hubble_distance(c)` | `c` | array, Mpc |
| `rm_cosmo_comoving_distance_between` | `ricemath.cosmo.comoving_distance_between(c, z1, z2)` | `c, z1, z2` | array, Mpc |
| `rm_cosmo_angular_diameter_distance_between` | `ricemath.cosmo.angular_diameter_distance_between(c, z1, z2)` | `c, z1, z2` | array, Mpc |
| `rm_cosmo_redshift_at_comoving_distance` | `ricemath.cosmo.redshift_at_comoving_distance(c, value)` | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_luminosity_distance` | `ricemath.cosmo.redshift_at_luminosity_distance(c, value)` | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_distance_modulus` | `ricemath.cosmo.redshift_at_distance_modulus(c, value)` | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_lookback_time` | `ricemath.cosmo.redshift_at_lookback_time(c, value)` | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_age` | `ricemath.cosmo.redshift_at_age(c, value)` | `c, value` | array, dimensionless |
| `rm_cosmo_growth_factor` | `ricemath.cosmo.growth_factor(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_growth_rate` | `ricemath.cosmo.growth_rate(c, z)` | `c, z` | array, dimensionless |
| `rm_cosmo_particle_horizon` | `ricemath.cosmo.particle_horizon(c, z)` | `c, z` | array, Mpc |
| `rm_cosmo_sound_horizon` | `ricemath.cosmo.sound_horizon(c, ob0, z)` | `c, ob0, z` | array, Mpc |
| `rm_cosmo_comoving_volume_between` | `ricemath.cosmo.comoving_volume_between(c, z1, z2)` | `c, z1, z2` | array, Mpc^3 |

| `rm_cosmo_version` | `ricemath.cosmo.version()` | none | version string |
| generated inventory (no C export) | `ricemath.cosmo.functions()` | none | cell array of bound names |

The table covers every function from `--list`; version and inventory are extra commands. The C status decoding exports
are used internally by the gateway, not exposed as MATLAB functions. See [the C API](c-api.md) for C details. Growth
functions require Lambda dark energy, no radiation, and positive matter.

The two error forms are:

```octave
out = ricemath.cosmo.age(c, z);
[out, err] = ricemath_cosmo_call('age', c, z);
```

The generated wrappers have one output. On failure they throw with identifier `ricemath:cosmo:<kind_name>`, for example
`ricemath:cosmo:invalid_input`, `ricemath:cosmo:no_value`, or `ricemath:cosmo:no_convergence`. The two-output helper
returns `err = []` on success. A C failure returns `out = []` and an error struct with `status` (the complete C code),
`kind_name`, `message`, `reason`, and `field` when the detail names an input. The input field retains its core name,
such as `h0`, `z2`, or `value`. The status encodes the kind plus `256 * (argument position + 1)` when an argument
position is present. A bad type, shape, or call still throws in either form. An array call stops on its first C error
and returns no partial result in the two-output form.

## Bits

The gateway calls the same C exports as other bindings. All transcendental core math uses libm. The gate creates a
Rust-core transcript and `test_replay.m` compares every fixture result bit for bit in f64 and f32, with complete status
codes and error detail fields. There is no tolerance or independent computation in this binding replay. The oracle
fixtures are generated under `tools/oracle/`.

## Lint and tests

Run `nice -n 10 tools/gate.sh`. Its MATLAB steps check generated files against the C header (`python3 -I
tools/matlab/gen_mex.py --check`), run `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci matlab`, lint the MEX C
gateway with GCC (and clang-tidy/cppcheck when available), build the gateway, and replay the Rust transcript. Lint
exceptions require a reason, written as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style --
<reason>`.

To repeat the Octave tests after building the gateway:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cosmo-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_COSMO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its `%!test` blocks. `test_docs.m` compares the script
and its output below and reports a differing line number, including a deliberate output mutation check. It also checks
the complete `--list` inventory. `test_pkg.m` builds and installs in a temporary prefix with a temporary package list,
removes checkout paths, loads the package, and calls both precisions. Its `onCleanup` restores the path, package prefix,
and list location and uninstalls and removes temporary files even on failure. The Octave tests must finish in under one
minute.

## Example

[`matlab/examples/example.m`](../matlab/examples/example.m) prints five typical calls from distance, time, density, and
inverse modules, then one two-output error. Numeric output uses `%.12g`. After adding the paths above, execute it
without changing the working directory with `eval(fileread('matlab/examples/example.m'))`.

```matlab
% EXAMPLE  Distances, times, density, and inverse redshift in a flat Lambda model.
% Copyright (c) 2026 Kevin J. Rice
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('luminosity distance at z 1: %.12g Mpc\n', ...
        ricemath.cosmo.luminosity_distance(c, 1));
fprintf('age at z 1: %.12g Gyr\n', ricemath.cosmo.age(c, 1));
fprintf('matter density parameter at z 1: %.12g\n', ricemath.cosmo.omega_matter(c, 1));
fprintf('redshift at age 5 Gyr: %.12g\n', ricemath.cosmo.redshift_at_age(c, 5));
fprintf('single luminosity distance at z 1: %.12g Mpc\n', ...
        ricemath.cosmo.luminosity_distance(c, single(1)));
[value, err] = ricemath_cosmo_call('distance_modulus', c, 0);
fprintf('distance modulus at z 0: status %.12g (%s): %s\n', ...
        err.status, err.kind_name, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
luminosity distance at z 1: 6811.53851051 Mpc
age at z 1: 5.87363861204 Gyr
matter density parameter at z 1: 0.781994860881
redshift at age 5 Gyr: 1.24373076312
single luminosity distance at z 1: 6811.53857422 Mpc
distance modulus at z 0: status 2 (no_value): the luminosity distance is not greater than 0
```
