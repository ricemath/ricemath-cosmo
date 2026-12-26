# ricemath.cosmo, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#vb)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you that its luminosity distance is about 6600 Mpc for a flat model with a Hubble constant of 70 and a matter share of 0.3. The answers are the same on every computer.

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

The first program makes a model, calls five functions and ends with one error. It is the "Example script" under Technical notes. To run it, add the paths as above, then run `eval(fileread('matlab/examples/example.m'))` from the repository root. The next program shows how to catch an error. It gives the error identifier.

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
| `rm_cosmo_sound_horizon` | [`ricemath.cosmo.sound_horizon(c, ob0, z)`](#sound_horizon) | `c, ob0, z` | array, Mpc |
| `rm_cosmo_comoving_volume_between` | [`ricemath.cosmo.comoving_volume_between(c, z1, z2)`](#comoving_volume_between) | `c, z1, z2` | array, Mpc^3 |
| `rm_cosmo_version` | `ricemath.cosmo.version()` | none | version string |
| generated inventory (no C export) | `ricemath.cosmo.functions()` | none | cell array of bound names |

Two more commands exist: `ricemath.cosmo.version()` returns the version string, and `ricemath.cosmo.functions()` returns a cell array with the name of each bound function. Growth functions require Lambda dark energy, no radiation, and positive matter.

### `model`

- **In plain words:** Checks a model and tells you its derived density shares. Use it to see what the library computes from your numbers.
- **Call:** `out = ricemath.cosmo.model(c)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('model', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |

- **Result:** A scalar struct with the fields `h0` (km/s/Mpc), `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` (all without unit) and `flat` (logical).
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: A model field is outside its range. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
s = ricemath.cosmo.model(c);
fprintf('h0 %.12g om0 %.12g ode0 %.12g ok0 %.12g flat %d\n', ...
        s.h0, s.om0, s.ode0, s.ok0, s.flat);
```

```text
h0 67.5 om0 0.31 ode0 0.689908243983 ok0 0 flat 1
```

- **Method:** It checks each input and derives the density shares.

### `e_function`

- **In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.
- **Call:** `out = ricemath.cosmo.e_function(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('e_function', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A number with no unit. It is 1 at redshift 0 and grows with `z`. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.e_function(c, 1));
```

```text
1.78083585438
```

- **Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### `inv_e_function`

- **In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.
- **Call:** `out = ricemath.cosmo.inv_e_function(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('inv_e_function', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A number with no unit. It is 1 at redshift 0 and falls with `z`. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.inv_e_function(c, 1));
```

```text
0.561534067016
```

- **Method:** It computes one divided by `e_function`.

### `hubble_parameter`

- **In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.
- **Call:** `out = ricemath.cosmo.hubble_parameter(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('hubble_parameter', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: km/s/Mpc. The Hubble parameter in km/s/Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g km/s/Mpc\n', ricemath.cosmo.hubble_parameter(c, 1));
```

```text
120.206420171 km/s/Mpc
```

- **Method:** It multiplies the Hubble constant of the model by `e_function`.

### `comoving_distance`

- **In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.
- **Call:** `out = ricemath.cosmo.comoving_distance(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('comoving_distance', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc. The comoving distance in Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.comoving_distance(c, 1));
```

```text
3405.76925525 Mpc
```

- **Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### `luminosity_distance`

- **In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.
- **Call:** `out = ricemath.cosmo.luminosity_distance(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('luminosity_distance', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc. The luminosity distance in Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.luminosity_distance(c, 1));
```

```text
6811.53851051 Mpc
```

- **Method:** It multiplies the transverse comoving distance by one plus `z`.

### `angular_diameter_distance`

- **In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.
- **Call:** `out = ricemath.cosmo.angular_diameter_distance(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('angular_diameter_distance', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc. The angular diameter distance in Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.angular_diameter_distance(c, 1));
```

```text
1702.88462763 Mpc
```

- **Method:** It divides the transverse comoving distance by one plus `z`.

### `omega_matter`

- **In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.
- **Call:** `out = ricemath.cosmo.omega_matter(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('omega_matter', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A fraction with no unit. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.omega_matter(c, 1));
```

```text
0.781994860881
```

- **Method:** It scales the matter density of today to this redshift and divides by the total.

### `omega_dark_energy`

- **In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.
- **Call:** `out = ricemath.cosmo.omega_dark_energy(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('omega_dark_energy', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A fraction with no unit. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.omega_dark_energy(c, 1));
```

```text
0.217542218256
```

- **Method:** It scales the dark energy density to this redshift and divides by the total.

### `omega_photon`

- **In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.
- **Call:** `out = ricemath.cosmo.omega_photon(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('omega_photon', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A fraction with no unit. It is 0 for a model with no radiation. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.omega_photon(c, 1));
```

```text
0.000273631266034
```

- **Method:** It scales the photon density to this redshift and divides by the total.

### `omega_neutrino`

- **In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.
- **Call:** `out = ricemath.cosmo.omega_neutrino(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('omega_neutrino', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A fraction with no unit. It is 0 for a model with no radiation. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.omega_neutrino(c, 1));
```

```text
0.000189289597062
```

- **Method:** It scales the neutrino density to this redshift and divides by the total.

### `omega_curvature`

- **In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.
- **Call:** `out = ricemath.cosmo.omega_curvature(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('omega_curvature', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A fraction with no unit. It is above 0 for an open model and below 0 for a closed model. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.omega_curvature(c, 1));
```

```text
0
```

- **Method:** It scales the curvature term to this redshift and divides by the total.

### `dark_energy_density_scale`

- **In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.
- **Call:** `out = ricemath.cosmo.dark_energy_density_scale(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('dark_energy_density_scale', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.dark_energy_density_scale(c, 1));
```

```text
1
```

- **Method:** It uses the closed formula of the dark energy model of `c`.

### `dark_energy_w`

- **In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.
- **Call:** `out = ricemath.cosmo.dark_energy_w(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('dark_energy_w', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. The value of `w`, with no unit. It is -1 for a cosmological constant. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.dark_energy_w(c, 1));
```

```text
-1
```

- **Method:** It evaluates the `w` rule of the dark energy model of `c`.

### `critical_density`

- **In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.
- **Call:** `out = ricemath.cosmo.critical_density(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('critical_density', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: kg/m^3. The critical density in kg/m^3. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g kg/m^3\n', ricemath.cosmo.critical_density(c, 1));
```

```text
2.7141253942e-26 kg/m^3
```

- **Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### `lookback_time`

- **In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.
- **Call:** `out = ricemath.cosmo.lookback_time(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('lookback_time', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Gyr. The lookback time in Gyr. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Gyr\n', ricemath.cosmo.lookback_time(c, 1));
```

```text
7.95868886671 Gyr
```

- **Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### `age`

- **In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.
- **Call:** `out = ricemath.cosmo.age(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('age', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Gyr. The age in Gyr. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Gyr\n', ricemath.cosmo.age(c, 1));
```

```text
5.87363861204 Gyr
```

- **Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### `transverse_comoving_distance`

- **In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.
- **Call:** `out = ricemath.cosmo.transverse_comoving_distance(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('transverse_comoving_distance', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc. The transverse comoving distance in Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.transverse_comoving_distance(c, 1));
```

```text
3405.76925525 Mpc
```

- **Method:** It takes the comoving distance and bends it by the curvature of the model.

### `comoving_volume`

- **In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.
- **Call:** `out = ricemath.cosmo.comoving_volume(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('comoving_volume', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc^3. The comoving volume in Mpc^3. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc^3\n', ricemath.cosmo.comoving_volume(c, 1));
```

```text
165475716919 Mpc^3
```

- **Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### `differential_comoving_volume`

- **In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.
- **Call:** `out = ricemath.cosmo.differential_comoving_volume(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('differential_comoving_volume', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc^3 per unit redshift per steradian. The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area). The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc^3 per unit redshift per steradian\n', ricemath.cosmo.differential_comoving_volume(c, 1));
```

```text
28928337825.6 Mpc^3 per unit redshift per steradian
```

- **Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### `distance_modulus`

- **In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.
- **Call:** `out = ricemath.cosmo.distance_modulus(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('distance_modulus', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: mag. The distance modulus in magnitudes. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g mag\n', ricemath.cosmo.distance_modulus(c, 1));
```

```text
44.1662260817 mag
```

- **Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### `proper_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.
- **Call:** `out = ricemath.cosmo.proper_kpc_per_arcmin(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('proper_kpc_per_arcmin', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: kpc per arcminute. A length in kpc for each arcminute, at the time of emission. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g kpc per arcminute\n', ricemath.cosmo.proper_kpc_per_arcmin(c, 1));
```

```text
495.349058895 kpc per arcminute
```

- **Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### `comoving_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.
- **Call:** `out = ricemath.cosmo.comoving_kpc_per_arcmin(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('comoving_kpc_per_arcmin', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: kpc per arcminute. A length in comoving kpc for each arcminute. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g kpc per arcminute\n', ricemath.cosmo.comoving_kpc_per_arcmin(c, 1));
```

```text
990.698117789 kpc per arcminute
```

- **Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### `hubble_time`

- **In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.
- **Call:** `out = ricemath.cosmo.hubble_time(c)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('hubble_time', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |

- **Result:** An array of the same size as the inputs. Unit: Gyr. The Hubble time in Gyr (one Gyr is one billion years). The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: It does not fail. The model is checked when you make it. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Gyr\n', ricemath.cosmo.hubble_time(c));
```

```text
14.4858106916 Gyr
```

- **Method:** It divides a fixed constant by the Hubble constant.

### `hubble_distance`

- **In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.
- **Call:** `out = ricemath.cosmo.hubble_distance(c)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('hubble_distance', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc. The Hubble distance in Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: It does not fail. The model is checked when you make it. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.hubble_distance(c));
```

```text
4441.36974815 Mpc
```

- **Method:** It divides the speed of light by the Hubble constant.

### `comoving_distance_between`

- **In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.
- **Call:** `out = ricemath.cosmo.comoving_distance_between(c, z1, z2)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('comoving_distance_between', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z1` | double or single, any array size | none | Near redshift. | Finite and at least 0. |
| `z2` | double or single, any array size | none | Far redshift. | Finite and at least `z1`. |

- **Result:** An array of the same size as the inputs. Unit: Mpc. The comoving distance between the two redshifts in Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.comoving_distance_between(c, 0.5, 1.5));
```

```text
2539.54059865 Mpc
```

- **Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### `angular_diameter_distance_between`

- **In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.
- **Call:** `out = ricemath.cosmo.angular_diameter_distance_between(c, z1, z2)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('angular_diameter_distance_between', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z1` | double or single, any array size | none | Near redshift. | Finite and at least 0. |
| `z2` | double or single, any array size | none | Far redshift. | Finite and at least `z1`. |

- **Result:** An array of the same size as the inputs. Unit: Mpc. The angular diameter distance in Mpc. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.angular_diameter_distance_between(c, 0.5, 1.5));
```

```text
1015.81623946 Mpc
```

- **Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### `redshift_at_comoving_distance`

- **In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.
- **Call:** `out = ricemath.cosmo.redshift_at_comoving_distance(c, value)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('redshift_at_comoving_distance', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `value` | double or single, any array size | Mpc | Comoving distance. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. The redshift, no unit. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.redshift_at_comoving_distance(c, 3000));
```

```text
0.844665644967
```

- **Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### `redshift_at_luminosity_distance`

- **In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.
- **Call:** `out = ricemath.cosmo.redshift_at_luminosity_distance(c, value)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('redshift_at_luminosity_distance', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `value` | double or single, any array size | Mpc | Luminosity distance. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. The redshift, no unit. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.redshift_at_luminosity_distance(c, 6000));
```

```text
0.902097903008
```

- **Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### `redshift_at_distance_modulus`

- **In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.
- **Call:** `out = ricemath.cosmo.redshift_at_distance_modulus(c, value)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('redshift_at_distance_modulus', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `value` | double or single, any array size | mag | Distance modulus. | Finite. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. The redshift, no unit. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.redshift_at_distance_modulus(c, 44));
```

```text
0.939742377853
```

- **Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### `redshift_at_lookback_time`

- **In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.
- **Call:** `out = ricemath.cosmo.redshift_at_lookback_time(c, value)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('redshift_at_lookback_time', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `value` | double or single, any array size | Gyr | Lookback time. | Finite, at least 0 and below the age today. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. The redshift, no unit. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.redshift_at_lookback_time(c, 5));
```

```text
0.471812763177
```

- **Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### `redshift_at_age`

- **In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.
- **Call:** `out = ricemath.cosmo.redshift_at_age(c, value)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('redshift_at_age', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `value` | double or single, any array size | Gyr | Age of the universe. | Finite, above 0 and at most the age today. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless. The redshift, no unit. The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g\n', ricemath.cosmo.redshift_at_age(c, 5));
```

```text
1.24373076312
```

- **Method:** It searches for the redshift with a bracket and bisection on `age`.

### `growth_factor`

- **In plain words:** Tells you how much matter clumps have grown at a redshift, compared with today. Use it to follow how galaxies form.
- **Call:** `out = ricemath.cosmo.growth_factor(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('growth_factor', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless.  The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: The model has no Lambda dark energy, or it has radiation, or matter is not positive. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31);
fprintf('%.12g\n', ricemath.cosmo.growth_factor(c, 1));
```

```text
0.608407131354
```

- **Method:** It solves the growth equation of matter in a Lambda universe with no radiation.

### `growth_rate`

- **In plain words:** Tells you how fast matter clumps grow at a redshift. Use it to test models of gravity.
- **Call:** `out = ricemath.cosmo.growth_rate(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('growth_rate', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: dimensionless.  The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: The model has no Lambda dark energy, or it has radiation, or matter is not positive. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31);
fprintf('%.12g\n', ricemath.cosmo.growth_rate(c, 1));
```

```text
0.874293222809
```

- **Method:** It takes the logarithmic slope of the growth factor.

### `particle_horizon`

- **In plain words:** Tells you the farthest distance from which light could have reached us up to a redshift. It is a comoving distance.
- **Call:** `out = ricemath.cosmo.particle_horizon(c, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('particle_horizon', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc.  The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z` is not finite or is below 0, or the integral does not finish. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.particle_horizon(c, 1));
```

```text
10807.8386329 Mpc
```

- **Method:** It integrates the comoving distance from redshift z to the earliest time.

### `sound_horizon`

- **In plain words:** Tells you how far sound waves travelled in the early universe, as a comoving distance. Use it as a standard ruler.
- **Call:** `out = ricemath.cosmo.sound_horizon(c, ob0, z)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('sound_horizon', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `ob0` | double or single, any array size | none | Baryon share of the density today. | Finite, from 0 to `om0`. |
| `z` | double or single, any array size | none | Redshift. | Finite and at least 0. |

- **Result:** An array of the same size as the inputs. Unit: Mpc.  The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `ob0` is outside 0 to `om0`, or the model has no photons (`t_cmb0` is 0), or `z` is not finite or is below 0. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc\n', ricemath.cosmo.sound_horizon(c, 0.049, 1));
```

```text
1137.86920908 Mpc
```

- **Method:** It integrates the sound speed of the photon and baryon fluid from redshift z to the earliest time.

### `comoving_volume_between`

- **In plain words:** Tells you how much space lies between two redshifts, over the whole sky.
- **Call:** `out = ricemath.cosmo.comoving_volume_between(c, z1, z2)`. To get the error as a struct, call `[out, err] = ricemath_cosmo_call('comoving_volume_between', ...)` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | scalar struct | see the model fields | The model of the universe. | Missing fields are 0. |
| `z1` | double or single, any array size | none | Near redshift. | Finite and at least 0. |
| `z2` | double or single, any array size | none | Far redshift. | Finite and at least `z1`. |

- **Result:** An array of the same size as the inputs. Unit: Mpc^3.  The class is double. It is single when an input is single.
- **Errors:** The call throws `ricemath:cosmo:invalid_input` when an input is out of range, `ricemath:cosmo:no_value` when there is no finite result, and `ricemath:cosmo:no_convergence` when a search or an integral does not finish. Cause for this function: `z1` is below 0, or `z2` is below `z1`, or a value is not finite. Correct the input that the message names.
- **Example:**

<!-- example -->
```octave
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('%.12g Mpc^3\n', ricemath.cosmo.comoving_volume_between(c, 0.5, 1.5));
```

```text
348345581943 Mpc^3
```

- **Method:** It takes the difference of the two comoving volumes.

## Measured inputs and uncertainty

Each function that takes a number also takes a measured number. The name is the same. A call with plain
numbers does not change: it has the same signature, errors, result bits and speed as before. The gateway
looks for structs only when an argument is not a plain number.

A measured input is a scalar struct with the fields `value` and `std_dev`, in the unit of the value. A
temperature deviation is a difference in K. Mix numbers and structs in the order of the arguments. A plain
number is exact, and so is a struct with `std_dev` 0. The call returns a struct with `value`, `std_dev`,
`gradient` and `unavailable`. The `value` has the same bits as the plain result. The `gradient` is a row
with one partial derivative for each argument after the model, in argument order. `unavailable` is a cell
array of reasons; it is empty when every output is available. The inputs are independent.

<!-- example -->
```octave
c = struct('h0', 70, 'om0', 0.3, 'ode0', 0.7, 'kind', 0);
d = ricemath.cosmo.comoving_distance(c, 1);
r = ricemath.cosmo.comoving_distance(c, struct('value', 1, 'std_dev', 0.01));
fprintf('plain: %.4f\n', d);
fprintf('measured: %.4f +- %.4f, gradient %.4f\n', r.value, r.std_dev, r.gradient);
```

```text
plain: 3303.8288
measured: 3303.8288 +- 24.3244, gradient 2432.4382
```

To link inputs, pass a last argument: a real square matrix of correlations. It has one row for each model
field (`h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`) and then one for each argument. The call then
uses the full covariance formula. You can check the result with the gradient: the variance is the sum over
`i` and `j` of `gradient(i) * std_dev(i) * correlation(i, j) * gradient(j) * std_dev(j)`.

<!-- example -->
```octave
c = struct('h0', 70, 'om0', 0.3, 'ode0', 0.7, 'kind', 0);
z1 = struct('value', 0.5, 'std_dev', 0.02);
z2 = struct('value', 1, 'std_dev', 0.03);
independent = ricemath.cosmo.comoving_distance_between(c, z1, z2);
corr = eye(9);
corr(8, 9) = -0.7;
corr(9, 8) = -0.7;
linked = ricemath.cosmo.comoving_distance_between(c, z1, z2, corr);
fprintf('independent: %.4f\n', independent.std_dev);
fprintf('linked: %.4f\n', linked.std_dev);
```

```text
independent: 98.0272
linked: 127.6569
```

An invalid `std_dev` (negative, infinite or NaN) throws `ricemath:cosmo:bad_std_dev`. A struct array or a
struct without `value` and `std_dev` throws `ricemath:cosmo:invalid_input`. A result that is valid but
near a limit of the method gives a MATLAB warning with the identifier `ricemath:cosmo:near_limit`. A value
that is a jump gives NaN and the reason in `unavailable`; if no output remains the call throws
`ricemath:cosmo:unavailable`.

Limit: a RiceMath Uncertain handle that you pass as a plain double has lost its uncertainty. The gateway
cannot recognize it, so the call treats it as an exact number. Pass the struct instead.

## Errors

The two error forms are:

```octave
out = ricemath.cosmo.age(c, z);
[out, err] = ricemath_cosmo_call('age', c, z);
```

The generated wrappers have one output. On failure they throw with identifier `ricemath:cosmo:<kind_name>`, for example `ricemath:cosmo:invalid_input`, `ricemath:cosmo:no_value`, or
`ricemath:cosmo:no_convergence`. The two-output helper returns `err = []` on success. A C failure returns `out = []` and an error struct with `status` (the complete C code), `kind_name`, `message`,
`reason`, and `field` when the detail names an input. The input field retains its core name, such as `h0`, `z2`, or `value`. The status encodes the kind plus `256 * (argument position + 1)` when an
argument position is present. A bad type, shape, or call still throws in either form. An array call stops on its first C error and returns no partial result in the two-output form.

Error identifiers:

- `ricemath:cosmo:invalid_input`: an input is outside its range. Correct the input that the message names.
- `ricemath:cosmo:no_value`: the result has no finite value at this input, for example the distance modulus at redshift 0.
- `ricemath:cosmo:no_convergence`: a search or an integral did not finish. Move the input into the range of the model.

To catch an error, use `try ... catch err`, then read `err.identifier` and `err.message`, as the second Quick start program does.

**What differs between MATLAB and Octave:** the build (`mkoctfile` and `build_pkg` for Octave, `mex` for MATLAB) and the install (`pkg install` for Octave, `addpath` for MATLAB). The calls, the results and the error identifiers are the same. A MEX file of one program does not run in the other.

### Structure and recombination

These functions use the C library and support both double and single inputs. The sigma8 conversions use the finite band [1e-5, 30] h/Mpc. It is not an infinite-band accuracy guarantee.

#### power_spectrum_eh98 (`rm_cosmo_power_spectrum_eh98`)

<!-- example -->
```octave
c = struct('h0', 70, 'om0', 0.3);
fprintf('%.12g\n', ricemath.cosmo.power_spectrum_eh98(c, 0.1, 0, 0.96, 25000, 0.05, 2.725));
```

```text
45.3764021343
```

The linear matter power at k and redshift z, in (Mpc/h)^3. Inputs after c are k in h/Mpc, z, spectral index n_s, amplitude in (Mpc/h)^(3+n_s), baryon fraction omega_b and temperature t_cmb in K.

Errors use `ricemath:cosmo:invalid_input` for invalid arguments. Core arithmetic or integration failures use `no_value` or `no_convergence`. A single numeric input selects single precision; otherwise the result is double.

#### sigma8_from_amplitude (`rm_cosmo_sigma8_from_amplitude`)

<!-- example -->
```octave
c = struct('h0', 70, 'om0', 0.3);
fprintf('%.12g\n', ricemath.cosmo.sigma8_from_amplitude(c, 0.96, 25000, 0.05, 2.725));
```

```text
0.0730170605086
```

The dimensionless rms mass variance at z = 0 in spheres of radius 8 Mpc/h. Inputs after c are spectral index n_s, amplitude in (Mpc/h)^(3+n_s), baryon fraction omega_b and temperature t_cmb in K.

Errors use `ricemath:cosmo:invalid_input` for invalid arguments. Core arithmetic or integration failures use `no_value` or `no_convergence`. A single numeric input selects single precision; otherwise the result is double.

#### amplitude_from_sigma8 (`rm_cosmo_amplitude_from_sigma8`)

<!-- example -->
```octave
c = struct('h0', 70, 'om0', 0.3);
fprintf('%.12g\n', ricemath.cosmo.amplitude_from_sigma8(c, 0.96, 0.8, 0.05, 2.725));
```

```text
3001036.60007
```

The amplitude in (Mpc/h)^(3+n_s) for a chosen sigma8. Inputs after c are spectral index n_s, dimensionless sigma8, baryon fraction omega_b and temperature t_cmb in K.

Errors use `ricemath:cosmo:invalid_input` for invalid arguments. Core arithmetic or integration failures use `no_value` or `no_convergence`. A single numeric input selects single precision; otherwise the result is double.

#### transfer_eh98 (`rm_cosmo_transfer_eh98`)

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.transfer_eh98(struct(), 0.1, 0.3, 0.05, 0.7, 2.725));
```

```text
0.128660437738
```

The dimensionless baryonic EH98 transfer function. Inputs after the unused model struct are k in h/Mpc, matter fraction omega_m, baryon fraction omega_b, h = H0/100 and temperature t_cmb in K.

Errors use `ricemath:cosmo:invalid_input` for invalid arguments. Core arithmetic or integration failures use `no_value` or `no_convergence`. A single numeric input selects single precision; otherwise the result is double.

#### transfer_eh98_nowiggle (`rm_cosmo_transfer_eh98_nowiggle`)

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.transfer_eh98_nowiggle(struct(), 0.1, 0.3, 0.05, 0.7, 2.725));
```

```text
0.131257063308
```

The dimensionless smooth EH98 transfer function. Inputs after the unused model struct are k in h/Mpc, matter fraction omega_m, baryon fraction omega_b, h = H0/100 and temperature t_cmb in K. Zero baryon density is supported.

Errors use `ricemath:cosmo:invalid_input` for invalid arguments. Core arithmetic or integration failures use `no_value` or `no_convergence`. A single numeric input selects single precision; otherwise the result is double.

#### recombination_redshift_hs96 (`rm_cosmo_recombination_redshift_hs96`)

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.recombination_redshift_hs96(struct(), 0.0224, 0.14));
```

```text
1091.60457934
```

The dimensionless HS96 recombination redshift. Inputs after the unused model struct are physical densities baryon_h2 = Omega_b h^2 and matter_h2 = Omega_m h^2. Baryons must be in [0.0025, 0.25], matter in [0.025, 0.64], and baryons must not exceed matter.

Errors use `ricemath:cosmo:invalid_input` for invalid arguments. Core arithmetic or integration failures use `no_value` or `no_convergence`. A single numeric input selects single precision; otherwise the result is double.

#### drag_redshift_eh98 (`rm_cosmo_drag_redshift_eh98`)

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.drag_redshift_eh98(struct(), 0.0224, 0.14));
```

```text
1020.52315859
```

The dimensionless EH98 drag redshift. Inputs after the unused model struct are physical densities baryon_h2 = Omega_b h^2 and matter_h2 = Omega_m h^2. Baryons must be in [0.0025, 0.25], matter in [0.025, 0.25], and baryons must not exceed matter.

Errors use `ricemath:cosmo:invalid_input` for invalid arguments. Core arithmetic or integration failures use `no_value` or `no_convergence`. A single numeric input selects single precision; otherwise the result is double.

#### proper_kpc_per_arcsec (`rm_cosmo_proper_kpc_per_arcsec`)

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.proper_kpc_per_arcsec(c, 1));
```

```text
8.2448939769
```

Inputs: model struct `c` and redshift `z` (at least 0). Result: proper scale in kpc per arcsecond. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### lookback_time_between (`rm_cosmo_lookback_time_between`)

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.lookback_time_between(c, 0.5, 2));
```

```text
5.31291208568
```

Inputs: model struct `c` and redshifts `z1`, `z2` (at least 0). Result: time interval in Gyr. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### survey_comoving_volume (`rm_cosmo_survey_comoving_volume`)

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.survey_comoving_volume(c, 0.5, 1.5, 1000));
```

```text
8388250378.58
```

Inputs: model struct `c`, redshifts `z1`, `z2` (at least 0), and sky area `area_deg2` in square degrees. Result: survey comoving volume in Mpc^3. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### luminosity_erg_s (`rm_cosmo_luminosity_erg_s`)

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.luminosity_erg_s(c, 1, 1e-12));
```

```text
5.53670461161e+45
```

Inputs: model struct `c`, redshift `z` (at least 0), and flux in erg/s/cm^2. Result: luminosity in erg/s. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### flux_erg_s_cm2 (`rm_cosmo_flux_erg_s_cm2`)

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.flux_erg_s_cm2(c, 1, 1e45));
```

```text
1.80612850088e-13
```

Inputs: model struct `c`, redshift `z` (positive), and luminosity in erg/s. Result: flux in erg/s/cm^2. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### band_luminosity_erg_s (`rm_cosmo_band_luminosity_erg_s`)

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.band_luminosity_erg_s(c, 1, 1e-12, 1.7));
```

```text
4.49720158869e+45
```

Inputs: model struct `c`, redshift `z`, flux in erg/s/cm^2, and finite photon index. Result: band luminosity in erg/s. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### virial_overdensity_bn98 (`rm_cosmo_virial_overdensity_bn98`)

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.virial_overdensity_bn98(c, 0));
```

```text
103.18310422
```

Inputs: model struct `c` and redshift `z` (at least 0). Result: dimensionless virial overdensity relative to critical density. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### halo_radius_kpc (`rm_cosmo_halo_radius_kpc`)

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.halo_radius_kpc(c, 0, 1e12, 200));
```

```text
211.550358307
```

Inputs: model struct `c`, redshift `z`, mass in solar masses, and positive overdensity. Result: halo radius in kpc. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### halo_mass_msun (`rm_cosmo_halo_mass_msun`)

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

<!-- example -->
```octave
c = struct('h0', 67.4, 'om0', 0.315);
fprintf('%.12g\n', ricemath.cosmo.halo_mass_msun(c, 0, 200, 200));
```

```text
844984400262
```

Inputs: model struct `c`, redshift `z`, radius in kpc, and positive overdensity. Result: halo mass in solar masses. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### nfw_density_msun_kpc3 (`rm_cosmo_nfw_density_msun_kpc3`)

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.nfw_density_msun_kpc3(struct(), 1e12, 200, 10, 10));
```

```text
5938954.43782
```

Inputs after the unused model struct: mass in solar masses, halo radius in kpc, concentration, and radius `r_kpc` in kpc. Result: density in solar masses per kpc^3. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### nfw_enclosed_mass_msun (`rm_cosmo_nfw_enclosed_mass_msun`)

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.nfw_enclosed_mass_msun(struct(), 1e12, 200, 10, 10));
```

```text
48449464908.3
```

Inputs after the unused model struct: mass in solar masses, halo radius in kpc, concentration, and radius `r_kpc` in kpc. Result: enclosed mass in solar masses. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### nfw_circular_velocity_km_s (`rm_cosmo_nfw_circular_velocity_km_s`)

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.nfw_circular_velocity_km_s(struct(), 1e12, 200, 10, 10));
```

```text
144.352741695
```

Inputs after the unused model struct: mass in solar masses, halo radius in kpc, concentration, and radius `r_kpc` in kpc. Result: circular speed in km/s. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### nfw_potential_km2_s2 (`rm_cosmo_nfw_potential_km2_s2`)

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.nfw_potential_km2_s2(struct(), 1e12, 200, 10, 10));
```

```text
-117132.373357
```

Inputs after the unused model struct: mass in solar masses, halo radius in kpc, concentration, and radius `r_kpc` in kpc. Result: potential in km^2/s^2. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### nfw_convert_concentration (`rm_cosmo_nfw_convert_concentration`)

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.nfw_convert_concentration(struct(), 10, 200, 500));
```

```text
6.82950942562
```

Inputs after the unused model struct: positive concentration, source overdensity, and target overdensity. Result: dimensionless converted concentration. Errors use `ricemath:cosmo:invalid_input` for invalid arguments.

#### halo_concentration (`rm_cosmo_halo_concentration`)

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.halo_concentration('duttonmaccio2014_nfw_200c', 1e12, 0));
```

```text
8.03526122186
```

Inputs: relation key string, mass in Msun/h, and redshift `z`. Result: dimensionless concentration. Errors use `ricemath:cosmo:invalid_input` for invalid arguments or unknown keys.

#### halo_multiplicity (`rm_cosmo_halo_multiplicity`)

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

<!-- example -->
```octave
fprintf('%.12g\n', ricemath.cosmo.halo_multiplicity('tinker2008_table2_delta200', 1.0, 0));
```

```text
0.283208268705
```

Inputs: multiplicity set key string, positive `sigma`, and redshift `z`. Result: dimensionless multiplicity value. Errors use `ricemath:cosmo:invalid_input` for invalid arguments or unknown keys.

#### Named parameter sets (`rm_cosmo_set_count`, `rm_cosmo_set_key`, `rm_cosmo_set_values_of`, `rm_cosmo_set_params`)

<!-- example -->
```octave
fprintf('%.12g %s ', ricemath.cosmo.set_count(), ricemath.cosmo.set_key(0));
v = ricemath.cosmo.set_values_of('planck2018_ttteee_lowe_lensing');
p = ricemath.cosmo.set_params('planck2018_ttteee_lowe_lensing', false);
fprintf('%.12g %.12g\n', v.h0(1), p.h0);
```

```text
4 planck2018_ttteee_lowe_lensing 67.36 67.36
```

Use `ricemath.cosmo.set_count()`, `ricemath.cosmo.set_key(index)` (0-based), `ricemath.cosmo.set_values_of(key)` and `ricemath.cosmo.set_params(key, use_radiation)` to list and load published cosmological parameter sets. Errors use `ricemath:cosmo:invalid_input` for out-of-range indices or unknown keys.

## Number types

- **double:** the default. Every input of class double gives a double result.
- **single:** one single model field or one single numeric argument makes the call use the single precision (`f32`) functions. Every result, including every field of a `model` result, is then single.
- Other real numeric and logical inputs are converted to double. Complex values, unknown model fields and nonscalar model fields are rejected.

## Accuracy

The test compares each result of this package with the result of the Rust library, bit for bit, in double and in single precision. The Rust library is compared with values that mpmath computes at 60 digits. The largest measured error is 51.04 times the machine epsilon, scaled by the size of the test values, in double precision, and 23.27 in single precision. These are test measurements, not a guarantee for the whole domain. Read the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only changes that a MATLAB or Octave user can see are listed. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.md) has all changes.

- **Unreleased:** a C library is in the `capi/` folder, and this package calls it. You build the package from a checkout. It has every function in the table above.
- **0.1.1:** the package archive is named `ricemath-cosmo-0.1.1.tar.gz`. There is no MATLAB or Octave release in a registry.
- **0.1.0:** the Rust crate has the 31 functions that the package binds, with the number types `f32` and `f64`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

This part is for maintainers.

### Status

The `ricemath.cosmo` functions are local bindings to the C library, not published on Octave Forge or MATLAB File Exchange. One MEX gateway calls the Rust core through the C ABI. No formula is
reimplemented in MATLAB. The core and binding files are MIT OR Apache-2.0; both licence files travel with the package.

One MEX gateway calls the Rust core through the C ABI. No formula is reimplemented in MATLAB.

### Bits

The gateway calls the same C exports as other bindings. All transcendental core math uses libm. The gate creates a Rust-core transcript and `test_replay.m` compares every fixture result bit for bit in
f64 and f32, with complete status codes and error detail fields. There is no tolerance or independent computation in this binding replay. The oracle fixtures are generated under `tools/oracle/`.

### Lint and tests

Run `nice -n 10 tools/gate.sh`. Its MATLAB steps check generated files against the C header (`python3 -I tools/matlab/gen_mex.py --check`), run `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci
matlab`, lint the MEX C gateway with GCC (and clang-tidy/cppcheck when available), build the gateway, and replay the Rust transcript. Lint exceptions require a reason, written as `%| pragma
Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

To repeat the Octave tests after building the gateway:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cosmo-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_COSMO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its `%!test` blocks. `test_docs.m` compares the script and its output below and reports a differing line number, including a deliberate
output mutation check. It also checks the complete `--list` inventory. `test_pkg.m` builds and installs in a temporary prefix with a temporary package list, removes checkout paths, loads the package,
and calls both precisions. Its `onCleanup` restores the path, package prefix, and list location and uninstalls and removes temporary files even on failure. The Octave tests must finish in under one
minute.

The test `test_docs.m` also runs each example above that has the marker `<!-- example -->` and compares its output with the block after it.

### Example script

[`matlab/examples/example.m`](../matlab/examples/example.m) prints five typical calls from distance, time, density, and inverse modules, then one two-output error. Numeric output uses `%.12g`. After
adding the paths above, execute it without changing the working directory with `eval(fileread('matlab/examples/example.m'))`.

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

## Settings

`ricemath.cosmo.settings(op, ...)` is the settings value (a struct with the field `rm_settings`; an edit gives a new value). The forms are `'default'`, `'from_file', path`, `'from_env'` (optional struct of variables), `'get', s, key`, `'set', s, key, value [, std_dev]`, `'set_named', s, key, name`, `'apply_yaml'`, `'apply_env_text'`, `'apply_env_var'`, `'yaml', s` (written text), `'fingerprint', s` (16 hex digits), `'describe', s` and `'validate', s`. The order of the sources, last wins: defaults, the file named by `RICEMATH_CONFIG`, the variables `RICEMATH_COSMO_*`, the program (an edit), the argument. No folder is searched. A settings value may replace the model (or the key of `halo_concentration` and `halo_multiplicity`) as the first argument of `comoving_distance`, `luminosity_distance`, `angular_diameter_distance`, `distance_modulus`, `lookback_time`, `age`, `proper_kpc_per_arcsec`, `luminosity_erg_s`, `halo_radius_kpc`, `halo_mass_msun`, `halo_concentration` and `halo_multiplicity`: `ricemath.cosmo.age(s, 1)`. A call without it keeps its bits. A config error is `ricemath:cosmo:invalid_input` with the reason, the key and the line.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate
