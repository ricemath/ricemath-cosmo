# pyrmathcosmo

`pyrmathcosmo` calculates distances, times, volumes and densities of the expanding universe.
It is for scientists and engineers who use Python.
It uses the Friedmann–Lemaître–Robertson–Walker (FLRW) model of a flat or curved universe.
The dark energy can be a cosmological constant (LCDM), a constant w (wCDM) or Chevallier–Polarski–Linder (CPL, w0wa).

## Install

```sh
pip install pyrmathcosmo
```

The package needs Python 3.11 or newer.
There are wheels for these platforms:

- Linux: x86_64 and aarch64.
- macOS: x86_64 and aarch64.
- Windows: x64.

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-notes.md).

## Example

This example uses H0 in km/s/Mpc and the CMB temperature in K.
The matter density and the neutrino count are dimensionless.

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
print(f"luminosity distance at z 1: {pc.luminosity_distance(model, 1.0):.6f} Mpc")
print(f"age at z 1: {pc.age(model, 1.0):.6f} Gyr")
print(f"redshift at age 5 Gyr: {pc.redshift_at_age(model, 5.0):.6f}")
```

Output:

```text
luminosity distance at z 1: 6811.538511 Mpc
age at z 1: 5.873639 Gyr
redshift at age 5 Gyr: 1.243731
```

## What you can calculate

Each function takes a `Cosmology` as the first input. `z`, `z1` and `z2` are redshifts.
Each function also has an `_f32` form, for example `age_f32`.

Models:

- `Cosmology.flat`: a model with zero curvature.
- `Cosmology.curved`: a model with a given dark energy density.
- `Lambda`, `ConstantW`, `W0Wa`: the type of dark energy.
- `model_values`: the checked values of a model, as `ModelValues`.

Expansion:

- `e_function`: E(z) = H(z) / H0.
- `inv_e_function`: 1 / E(z).
- `hubble_parameter`: H(z) in km/s/Mpc.
- `hubble_distance`: c / H0 in Mpc.
- `hubble_time`: 1 / H0 in Gyr.

Densities and dark energy:

- `omega_matter`, `omega_dark_energy`: matter and dark energy density parameters.
- `omega_photon`, `omega_neutrino`: photon and massless neutrino density parameters.
- `omega_curvature`: curvature parameter.
- `critical_density`: critical density in kg/m^3.
- `dark_energy_density_scale`: dark energy density divided by its value today.
- `dark_energy_w`: equation of state w(z).

Distances in Mpc:

- `comoving_distance`: line-of-sight comoving distance.
- `comoving_distance_between`: comoving distance between two redshifts.
- `transverse_comoving_distance`: transverse comoving distance.
- `luminosity_distance`: luminosity distance.
- `angular_diameter_distance`: angular diameter distance.
- `angular_diameter_distance_between`: angular diameter distance between two redshifts.

Magnitudes, angular scales and volumes:

- `distance_modulus`: distance modulus in magnitudes.
- `proper_kpc_per_arcmin`, `comoving_kpc_per_arcmin`: kpc per arcminute.
- `comoving_volume`: comoving volume of the whole sky in Mpc^3.
- `differential_comoving_volume`: Mpc^3 per unit redshift per steradian.

Times in Gyr (10^9 Julian years):

- `age`: age of the universe at z.
- `lookback_time`: time from redshift z to today.

Redshift from a value:

- `redshift_at_comoving_distance`, `redshift_at_luminosity_distance`: from a distance in Mpc.
- `redshift_at_distance_modulus`: from magnitudes.
- `redshift_at_lookback_time`, `redshift_at_age`: from a time in Gyr.

## Errors and number types

`CosmoError` is the base class of the calculation errors. It has three subclasses:

- `InvalidInputError` (status 1): an input is not valid.
- `NoValueError` (status 2): the inputs are valid, but there is no result.
- `NoConvergenceError` (status 3): an iteration reached its limit.

Each error has the fields `status`, `status_name`, `name` and `reason`.
`name` is the model field or the function input that failed.
A `dark_energy` input of an incorrect type causes `TypeError`.
`LibraryNotFoundError` occurs only in a source checkout that cannot load the C library.

You can give a Python `int` or `float` as a number.
Other real numbers, for example `Fraction`, are also accepted.
A string causes `TypeError`.
The functions calculate in double precision (f64) and return a `float`.
The `_f32` functions calculate in single precision.
They also return a Python `float`.

## Accuracy

The validation report of the Rust core has 62 entries: 31 functions in f64 and 31 in f32.
It replays 8,687 rows in f64 and 8,677 rows in f32, with 282 expected-error rows for each type.
The reference values come from mpmath at 60 digits, with cross-checks that include SciPy and NumPy.
These numbers are test measurements, not accuracy guarantees for the full domain.
Read the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json).
The [Python document](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python.md) gives more data.

## Rust core

The package calls the Rust crate [ricemath-cosmo](https://crates.io/crates/ricemath-cosmo).

## Licence

`MIT OR Apache-2.0`
