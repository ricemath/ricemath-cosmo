# Python package

## Install

```sh
pip install pyrmathcosmo
```

```python
import pyrmathcosmo
```

The package needs Python 3.11 or newer. A wheel has no runtime dependency.
`.github/workflows/wheels.yml` builds wheels with maturin-action for these platforms:

- Linux: x86_64 and aarch64.
- macOS: x86_64 and aarch64.
- Windows: x64.

To build a wheel from the source, you need cargo and maturin. Run this command at the repository root:

```sh
cd python && maturin build --release --locked -o ../target/wheels
```

The wheel is an abi3 wheel, built from `python/pyproject.toml`.
`import pyrmathcosmo` loads the compiled module `pyrmathcosmo._native_pyo3`, from `python/pyo3/`.
It has the same names, parameters, error classes and messages as the ctypes layer.
The package keeps the ctypes layer for a C library that you build.
A checkout without the compiled module uses that layer.
A set `RICEMATH_COSMO_LIB` selects the C library file that the ctypes layer loads.

## Why ctypes

There are two Python layers. The ctypes layer is pure Python.
It uses only the standard library (`ctypes`) and changes no Cargo file.
It binds the C library of [c-api.md](c-api.md).

## Setup

Build the C library, then tell Python where the package or the library is:

```sh
cargo build --release -p ricemath-cosmo-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package loads, in this order, `RICEMATH_COSMO_LIB=<path>` when it is set (then only that file),
the library in `_lib/` next to `_native.py` (installed wheel), and
`target/release/libricemath_cosmo_capi.so` (`.dylib` on macOS, `.dll` on Windows) of the
repository. If the library cannot be loaded, `LibraryNotFoundError` is raised and names all three.

## API

Every function takes a `Cosmology` and floats and returns a float. The C function has the prefix
`rm_cosmo_`. Each function has an `_f32` twin that calls the `rm_cosmo_<name>_f32` function with
single-precision arguments and returns the single-precision result as a Python float.

| Python names | C function | Unit |
| --- | --- | --- |
| `model_values`, `model_values_f32` | `rm_cosmo_model`, `rm_cosmo_model_f32` | `ModelValues` |
| `e_function`, `e_function_f32` | `rm_cosmo_e_function` | dimensionless |
| `inv_e_function`, `inv_e_function_f32` | `rm_cosmo_inv_e_function` | dimensionless |
| `hubble_parameter`, `hubble_parameter_f32` | `rm_cosmo_hubble_parameter` | km/s/Mpc |
| `hubble_time`, `hubble_time_f32` | `rm_cosmo_hubble_time` | Gyr |
| `hubble_distance`, `hubble_distance_f32` | `rm_cosmo_hubble_distance` | Mpc |
| `comoving_distance`, `comoving_distance_f32` | `rm_cosmo_comoving_distance` | Mpc |
| `comoving_distance_between`, `comoving_distance_between_f32` | `rm_cosmo_comoving_distance_between` | Mpc |
| `luminosity_distance`, `luminosity_distance_f32` | `rm_cosmo_luminosity_distance` | Mpc |
| `angular_diameter_distance`, `angular_diameter_distance_f32` | `rm_cosmo_angular_diameter_distance` | Mpc |
| `angular_diameter_distance_between`, `angular_diameter_distance_between_f32` | `rm_cosmo_angular_diameter_distance_between` | Mpc |
| `transverse_comoving_distance`, `transverse_comoving_distance_f32` | `rm_cosmo_transverse_comoving_distance` | Mpc |
| `comoving_volume`, `comoving_volume_f32` | `rm_cosmo_comoving_volume` | Mpc^3 |
| `differential_comoving_volume`, `differential_comoving_volume_f32` | `rm_cosmo_differential_comoving_volume` | Mpc^3 per unit redshift per steradian |
| `omega_matter`, `omega_matter_f32` | `rm_cosmo_omega_matter` | dimensionless |
| `omega_dark_energy`, `omega_dark_energy_f32` | `rm_cosmo_omega_dark_energy` | dimensionless |
| `omega_photon`, `omega_photon_f32` | `rm_cosmo_omega_photon` | dimensionless |
| `omega_neutrino`, `omega_neutrino_f32` | `rm_cosmo_omega_neutrino` | dimensionless |
| `omega_curvature`, `omega_curvature_f32` | `rm_cosmo_omega_curvature` | dimensionless |
| `dark_energy_density_scale`, `dark_energy_density_scale_f32` | `rm_cosmo_dark_energy_density_scale` | dimensionless |
| `dark_energy_w`, `dark_energy_w_f32` | `rm_cosmo_dark_energy_w` | dimensionless |
| `critical_density`, `critical_density_f32` | `rm_cosmo_critical_density` | kg/m^3 |
| `lookback_time`, `lookback_time_f32` | `rm_cosmo_lookback_time` | Gyr |
| `age`, `age_f32` | `rm_cosmo_age` | Gyr |
| `distance_modulus`, `distance_modulus_f32` | `rm_cosmo_distance_modulus` | magnitudes |
| `proper_kpc_per_arcmin`, `proper_kpc_per_arcmin_f32` | `rm_cosmo_proper_kpc_per_arcmin` | kpc per arcminute |
| `comoving_kpc_per_arcmin`, `comoving_kpc_per_arcmin_f32` | `rm_cosmo_comoving_kpc_per_arcmin` | kpc per arcminute |
| `redshift_at_comoving_distance`, `redshift_at_comoving_distance_f32` | `rm_cosmo_redshift_at_comoving_distance` | dimensionless redshift |
| `redshift_at_luminosity_distance`, `redshift_at_luminosity_distance_f32` | `rm_cosmo_redshift_at_luminosity_distance` | dimensionless redshift |
| `redshift_at_distance_modulus`, `redshift_at_distance_modulus_f32` | `rm_cosmo_redshift_at_distance_modulus` | dimensionless redshift |
| `redshift_at_lookback_time`, `redshift_at_lookback_time_f32` | `rm_cosmo_redshift_at_lookback_time` | dimensionless redshift |
| `redshift_at_age`, `redshift_at_age_f32` | `rm_cosmo_redshift_at_age` | dimensionless redshift |

Models and values:

- `Cosmology.flat(h0, om0, dark_energy=Lambda(), t_cmb0=0.0, n_eff=0.0)` derives the dark energy
  density so that the curvature is exactly zero.
- `Cosmology.curved(h0, om0, ode0, dark_energy=Lambda(), t_cmb0=0.0, n_eff=0.0)` takes the dark energy
  density and derives the curvature. A `Cosmology` is checked by the C library when it is made.
- `Lambda()` is a cosmological constant, `ConstantW(w)` has a constant equation of state and
  `W0Wa(w0, wa)` has `w(a) = w0 + wa (1 - a)`.
- `ModelValues` holds `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` and `flat`.
- `__version__` is the version of the C library and `LibraryNotFoundError` is described in Setup.

Error classes: `CosmoError` is the base class. `InvalidInputError` (status 1), `NoValueError`
(status 2) and `NoConvergenceError` (status 3) are its subclasses. Each has the fields `status`
(the kind), `status_name` (for example `invalid_input`), `name` (the core input name, for example
`h0`, `om0`, `z`, `z1`, `z2` or `value`) and `reason` (the text of the detail struct of the call).

## Uncertain numbers

Use this section when an input has an uncertainty. The plain calls above stay unchanged: a float gives
a float, with the same bits, signature and errors as before.

An uncertain input is any object with numeric `nominal` and `std_dev` attributes. The package imports no
uncertainty package. Both calls side by side:

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(70, 0.3)
print(pc.comoving_distance(model, 0.5))        # plain: a float
print(pc.comoving_distance(model, measured))   # measured: the type of `measured`
```

The result is `value + g * (x - x.nominal)`, built with the operators of your own class. `value` is the
plain result bit for bit and `g` is the derivative from the C library. A plain float among the inputs is
exact. An object may offer `covariance(other)`; the package then passes the correlations to C.
If an input is near a limit, `NearLimitWarning` (a `UserWarning`) names it. A bad `std_dev` raises
`CosmoError` with the name `std_dev`. `UnavailableError` marks an output without a usable value.
An array that holds an uncertain sample raises `TypeError`.

## Errors and threads

The C library keeps no state. A failing call returns a code, `kind + 256 * (position + 1)` or the
kind alone, and the code can be decoded on any thread. No call uses stored error data. Each call of
the package makes a new `ErrorDetail`, passes it as the last argument, and the C library writes it
during that call only. `name` is the field of the model or the argument of the call that failed.

ctypes releases the Python lock during each C call, so calls from several threads run at the same
time. `python/tests/test_threads.py` runs 500 transcript lines, error lines included, from 8 threads
4 times and compares each result with the serial result bit for bit. Each exception has the class,
`status`, `name` and `reason` of its own call.

## Equal bits

`python/tests/test_replay.py` replays every row of the transcript that the Rust core writes
(`RICEMATH_COSMO_TRANSCRIPT`): models, values and inverse functions, in f64 and in f32. Each result
has the same bits as the Rust core, and each error has the same kind and input name.

## pyo3 package

The compiled package lives in `python/pyo3/` and imports as `pyrmathcosmo._native_pyo3`.
It has its own `Cargo.lock` and is not in the Rust workspace. Build it with:

```sh
cd python && maturin build --offline --release
```

This produces an abi3 wheel for Python 3.11 and newer. Install that wheel to use the module.
Its scalar functions have the same names, parameters and exception classes as the ctypes package
above, including the `_f32` variants and the fields of `ModelValues` and `CosmoError`.
The fixture replay tests compare every f64 and f32 result and error directly with the Rust-core
transcript and require equal result bits; the E, 1/E and H batch lanes also match that transcript.

The batch functions are `e_function_batch`, `inv_e_function_batch`, `hubble_parameter_batch`,
`comoving_distance_batch`, `luminosity_distance_batch`, `angular_diameter_distance_batch`,
`lookback_time_batch`, `age_batch` and `distance_modulus_batch`, each with an `_f32` twin.
They take `(model, z, values, codes)` and write one value and status code per input redshift.
Pass contiguous one-dimensional buffers: format `d` for f64 inputs and values, `f` for f32,
and `i` for status codes. Output buffers must be writable and all lengths must agree.
The standard library's `array.array` works, as do matching NumPy arrays through the buffer
protocol; NumPy is not needed. The Python lock is released during a batch.
Invalid lanes receive a NaN and a nonzero status; invalid buffer shapes or formats raise before writing.

Run `python3 python/pyo3/bench/overhead.py` with both packages on `PYTHONPATH` and the C library
built to compare call overhead on a Planck-like flat model. The script reports medians of five
repeats in nanoseconds. The first three rows compare ctypes with pyo3. In the batch row the
first numeric column is a pyo3 scalar Python loop over 10 000 redshifts, the second is one
pyo3 batch over those redshifts, and both are per redshift. The ratio is the first timing divided
by the second. `--quick` runs a shorter smoke check.

| function | ctypes ns/call | pyo3 ns/call | ratio |
| --- | ---: | ---: | ---: |
| e_function | 11768.39 | 149.80 | 78.56 |
| luminosity_distance | 13497.95 | 3478.51 | 3.88 |
| redshift_at_age | 21670.45 | 6912.09 | 3.14 |
| inv_e_function_batch (10 000) | 177.98 | 23.78 | 7.48 |

Machine: x86_64, Python 3.12.3, x86-64-v3 avx2

The numbers vary per machine and the gate does not compare them.

## Example

[`python/examples/example.py`](../python/examples/example.py) uses the flat model `h0 = 67.5`,
`om0 = 0.31`, lambda, `t_cmb0 = 2.725`, `n_eff = 3.046`. `python/tests/test_example.py` compares its
output with the block below.

<!-- expected output of python/examples/example.py -->
```text
luminosity distance at z 1: 6811.53851050551 Mpc
age at z 1: 5.87363861204068 Gyr
f32 luminosity distance at z 1: 6811.53857 Mpc
f32 age at z 1: 5.87364244 Gyr
redshift at age 5 Gyr: 1.243730763118
bad model: status 1 (invalid_input) name h0: must be finite and greater than 0
distance modulus at z 0: status 2 (no_value): the luminosity distance is not greater than 0
```

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate, virial_overdensity_bn98, halo_radius_kpc, halo_mass_msun, nfw_density_msun_kpc3, nfw_enclosed_mass_msun, nfw_circular_velocity_km_s, nfw_potential_km2_s2, nfw_convert_concentration, halo_concentration, halo_multiplicity
