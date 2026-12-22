# ricemath.cosmo, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronome <<cut 339 chars by kit>>

This page is for MATLAB and Octave. The package is `ricemath.cosmo`. Each function below is a call such as `ricemath.cosmo.age(c, z)`.

## Install

The package is in this repository only. It is not on Octave Forge, on MATLAB File Exchange or in any other registry. You build it from a checkout of the repository.

- **Supported versions:** Octave 8 or newer with `mkoctfile`. MATLAB with a configured C compiler (the gate does not run MATLAB).
- **Platforms:** the commands below are for Linux. Adjust the system libraries for other platforms. A built Octave package works only on the platform and Octave version that built it.
- **Tools:** a C compiler and the Rust toolchain.
- **Import line:** in Octave, run `pkg('load', 'ricemath-cosmo')` once. In MATLAB, call `addpath` as shown. Then call `ricemath.cosmo.version()` to test the install.

### Build with Octave

Use Octave 8 or newer, `mkoctfile`, a C compiler, and the repository's Rust toolchain. From the repository root on Linux, run the same build commands as the gate:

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

`build_pkg(out_dir, mex_file)` returns `ricemath-cosmo-0.1.2.tar.gz` under `out_dir`. Output must be outside the checkout, including through symlinks. Staging is temporary and removed on return or
error. The archive contains the wrappers, helper, prebuilt gateway, DESCRIPTION, INDEX, COPYING, LICENSE-MIT, and LICENSE-APACHE. The INDEX uses the gateway's generated inventory, which the tests
compare with `python3 tools/matlab/gen_mex.py --list`. Python is not needed by the builder. The archive is specific to the platform and Octave MEX ABI used to build it. `pkg('uninstall', '-local',
'ricemath-cosmo')` removes the installation.

### Build with MATLAB

Build the static C library with the cargo command above. With a configured MATLAB C compiler, run this Linux link command from the repository root in MATLAB:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_cosmo_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_cosmo_mex');
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

Adjust system libraries for other platforms. MATLAB uses its own MEX extension; an Octave MEX file is not a MATLAB binary. The gate does not build or run MATLAB: no MATLAB licence is available to it.
MATLAB `checkcode` remains an owner step (D54). The Octave package builder is for Octave; MATLAB uses the paths above directly.

## Quick start

The first program makes a model, calls five functions and ends with one error. It is the "Example script" under Technical notes. To run it, add the paths as above, then run `eval(fileread('matlab/examples/example.m'))` from the repository r <<cut 81 chars by kit>>

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31);
try
  ricemath.cosmo.age(c, -1);
catch err
  fprintf('%s\n', err.identifier);
end
```

```text
ricemath:cosmo:invalid_input
```

## Functions

`c` is a scalar struct. Missing fields are zero. Its fields are `h0` (km/s/Mpc), `om0`, `ode0`, `t_cmb0` (K), `n_eff`, `w0`, `wa`, `kind`, and `dark_energy`. `kind = 0` is flat (derives `ode0`); `kind
= 1` is curved (uses `ode0`). `dark_energy = 0` is Lambda, `1` is constant w supplied as `w0`, and `2` is w0wa. All other quantities are dimensionless unless a unit is given below. The C library
checks model parameters on each call; it stores no model state.

Each C name below also has an `_f32` export. With double inputs the wrapper uses the double export. Any single model field or single numeric argument selects `_f32` and returns single results,
including every field of a model result. Other real numeric and logical inputs are converted to double. Complex values, unknown model fields, and nonscalar model fields are rejected.

Array arguments retain their shape. Scalars broadcast; nonscalar arguments must have identical shapes. Results are numeric arrays except `model`, which returns a scalar struct with the listed fields.
Inverse `value` arguments use the unit of the corresponding forward quantity (Mpc, Gyr, or magnitudes).

Each function below takes the model `c` first. Scalars broadcast. Arrays of equal size work. Words used on this page:

- **Redshift (`z`)**: A number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Cosmology model**: The set of numbers that describes the universe: its expansion rate, what it holds and how space bends.
- **Hubble constant (`h0`)**: The expansion rate of the universe today, in km/s for each Mpc of distance.
- **Mpc**: A megaparsec. It is a length of about 3.26 million light-years.
- **Gyr**: A gigayear. It is one billion years.
- **Matter share (`om0`)**: The part of the total density of the universe that is matter.
- **Dark energy**: The unknown thing that makes the expansion faster. The model `Lambda` keeps it constant.
- **`w`**: The ratio of pressure to density of dark energy. It is -1 for a constant dark energy.
- **Flat universe**: A universe where space is not bent. Parallel lines stay parallel.
- **Curvature**: How much space bends. It is above 0 for an open universe and below 0 for a closed universe.
- **Comoving distance**: A distance measured as if the expansion of the universe stopped today.
- **Luminosity distance**: The distance that you get from how bright an object looks.
- **Angular diameter distance**: The distance that you get from how large an object looks.
- **Distance modulus**: The difference between how bright an object looks and how bright it is, in magnitudes.
- **Lookback time**: How long ago the light of an object left it.
- **Cosmic microwave background**: The oldest light of the universe. It comes from all directions.

| C export (double) | MATLAB call | Arguments | Result fields or unit |
| --- | --- | --- | --- |
| `rm_cosmo_model` | [`ricemath.cosmo.model(c)`](#model) | `c` | `h0, om0, ode0, ogamma0, onu0, or0, ok0, flat` |
| `rm_cosmo_e_function` | [`ricemath.cosmo.e_function(c, z)`](#e_function) | `c, z` | array, dimensionless |
| `rm_cosmo_inv_e_function` | [`ricemath.cosmo.inv_e_function(c, z)`](#inv_e_function) | `c, z` | array, dimensionless |
| `rm_cosmo_hubble_parameter` | [`ricemath.cosmo.hubble_parameter(c, z)`](#hubble_parameter) | `c, z` | array, km/s/Mpc |
| `rm_cosmo_comoving_distance` | [`ricemath.cosmo.comoving_distance(c, z)`](#comoving_distance) | `c, z` | array, Mpc |
| `rm_cosmo_luminosity_distance` | [`ricemath.cosmo.luminosity_distance(c, z)`](#luminosity_distance) | `c, z` | array, Mpc |
| `rm_cosmo_angular_diameter_distance` | [`ricemath.cosmo.angular_diameter_distance(c, z)`](#angular_diameter_distance) | `c, z` | array, Mpc |
| `rm_cosmo_omega_matter` | [`ricemath.cosmo.omega_matter(c, z)`](#omega_matter) | `c, z` | array, dimensionless |
| `rm_cosmo_omega_dark_energy` | [`ricemath.cosmo.omega_dark_energy(c, z)`](#omega_dark_energy) | `c, z` | array, dimensionless |
| `rm_cosmo_omega_photon` | [`ricemath.cosmo.omega_photon(c, z)`](#omega_photon) | `c, z` | array, dimensionless |
| `rm_cosmo_omega_neutrino` | [`ricemath.cosmo.omega_neutrino(c, z)`](#omega_neutrino) | `c, z` | array, dimensionless |
| `rm_cosmo_omega_curvature` | [`ricemath.cosmo.omega_curvature(c, z)`](#omega_curvature) | `c, z` | array, dimensionless |
| `rm_cosmo_dark_energy_density_scale` | [`ricemath.cosmo.dark_energy_density_scale(c, z)`](#dark_energy_density_scale) | `c, z` | array, dimensionless |
| `rm_cosmo_dark_energy_w` | [`ricemath.cosmo.dark_energy_w(c, z)`](#dark_energy_w) | `c, z` | array, dimensionless |
| `rm_cosmo_critical_density` | [`ricemath.cosmo.critical_density(c, z)`](#critical_density) | `c, z` | array, kg/m^3 |
| `rm_cosmo_lookback_time` | [`ricemath.cosmo.lookback_time(c, z)`](#lookback_time) | `c, z` | array, Gyr |
| `rm_cosmo_age` | [`ricemath.cosmo.age(c, z)`](#age) | `c, z` | array, Gyr |
| `rm_cosmo_transverse_comoving_distance` | [`ricemath.cosmo.transverse_comoving_distance(c, z)`](#transverse_comoving_distance) | `c, z` | array, Mpc |
| `rm_cosmo_comoving_volume` | [`ricemath.cosmo.comoving_volume(c, z)`](#comoving_volume) | `c, z` | array, Mpc^3 |
| `rm_cosmo_differential_comoving_volume` | [`ricemath.cosmo.differential_comoving_volume(c, z)`](#differential_comoving_volume) | `c, z` | array, Mpc^3 per unit redshift per steradian |
| `rm_cosmo_distance_modulus` | [`ricemath.cosmo.distance_modulus(c, z)`](#distance_modulus) | `c, z` | array, mag |
| `rm_cosmo_proper_kpc_per_arcmin` | [`ricemath.cosmo.proper_kpc_per_arcmin(c, z)`](#proper_kpc_per_arcmin) | `c, z` | array, kpc per arcminute |
| `rm_cosmo_comoving_kpc_per_arcmin` | [`ricemath.cosmo.comoving_kpc_per_arcmin(c, z)`](#comoving_kpc_per_arcmin) | `c, z` | array, kpc per arcminute |
| `rm_cosmo_hubble_time` | [`ricemath.cosmo.hubble_time(c)`](#hubble_time) | `c` | array, Gyr |
| `rm_cosmo_hubble_distance` | [`ricemath.cosmo.hubble_distance(c)`](#hubble_distance) | `c` | array, Mpc |
| `rm_cosmo_comoving_distance_between` | [`ricemath.cosmo.comoving_distance_between(c, z1, z2)`](#comoving_distance_between) | `c, z1, z2` | array, Mpc |
| `rm_cosmo_angular_diameter_distance_between` | [`ricemath.cosmo.angular_diameter_distance_between(c, z1, z2)`](#angular_diameter_distance_between) | `c, z1, z2` | array, Mpc |
| `rm_cosmo_redshift_at_comoving_distance` | [`ricemath.cosmo.redshift_at_comoving_distance(c, value)`](#redshift_at_comoving_distance) | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_luminosity_distance` | [`ricemath.cosmo.redshift_at_luminosity_distance(c, value)`](#redshift_at_luminosity_distance) | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_distance_modulus` | [`ricemath.cosmo.redshift_at_distance_modulus(c, value)`](#redshift_at_distance_modulus) | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_lookback_time` | [`ricemath.cosmo.redshift_at_lookback_time(c, value)`](#redshift_at_lookback_time) | `c, value` | array, dimensionless |
| `rm_cosmo_redshift_at_age` | [`ricemath.cosmo.redshift_at_age(c, value)`](#redshift_at_age) | `c, value` | array, dimensionless |
| `rm_cosmo_growth_factor` | [`ricemath.cosmo.growth_factor(c, z)`](#growth_factor) | `c, z` | array, dimensionless |
| `rm_cosmo_growth_rate` | [`ricemath.cosmo.growth_rate(c, z)`](#growth_rate) | `c, z` | array, dimensionless |
| `rm_cosmo_particle_horizon` | [`ricemath.cosmo.particle_horizon(c, z)`](#particle_horizon) | `c, z` | array, Mpc |
| `rm_cosmo_sound_horizon` | [`ricemath.cosmo.sound_horizon(c, ob0, z)`](#sound_horizon
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 66931 bytes)
