# density_parameters

Functions: `omega_matter`, `omega_dark_energy`, `omega_photon`, `omega_neutrino`, `omega_curvature`.

## What each function computes

the density parameters at z: each density divided by the critical density at z

```
pub fn omega_matter<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn omega_dark_energy<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn omega_photon<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn omega_neutrino<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn omega_curvature<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: Om(z) = om0 a / P, Ogamma(z) = ogamma0 / P, Onu(z) = onu0 / P, Ok(z) = ok0 a^2 / P, Ode(z) = ode0 d(a) / P, with a = 1 / (1 + z), P(a) = a^4 E(z)^2 and d(a) the dark energy term of P (design point C5)

Unit: dimensionless (each density divided by the critical density at z)

Range: z finite and at least 0 (else InvalidInput z); NoValue where P(a) <= 0; fixtures: 24 models, 15 redshifts from 0 to 1e10 (f32: to 1e9); rows omega_matter, omega_dark_energy, omega_photon, omega_neutrino, omega_curvature

## Where this comes from

- The Friedmann equation and the distance and time integrals of a Friedmann-Lemaitre-Robertson-Walker model, as the textbooks give them; no source text was read in the seed session
- locator: "missing"
- read: none

- Hogg, D. W. (1999), Distance measures in cosmology (the source that the plan row ASTRO-3 names)
- locator: "missing"
- read: none

- scipy.integrate.quad (BSD-3-Clause), scipy 1.16.3
- locator: "route X values only; source not read"
- read: none

## How we know it is right

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/density.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/density.rs.

- P = properties (`mono` column, closed-form models, twin column). the five values add to 1; each value at z = 0 is the parameter of the model; the mono and twin columns of the fixture (tests/common/) Test file: tests/density.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| omega_matter | f64 | 360 | 5 | 1.667e0 | 16..16 |
| omega_matter | f32 | 360 | 5 | 1.444e0 | 16..16 |
| omega_dark_energy | f64 | 360 | 5 | 3.314e1 | 16..256 |
| omega_dark_energy | f32 | 352 | 5 | 1.331e1 | 16..64 |
| omega_photon | f64 | 360 | 5 | 1.125e0 | 16..16 |
| omega_photon | f32 | 360 | 5 | 1.675e0 | 16..16 |
| omega_neutrino | f64 | 360 | 5 | 1.881e0 | 16..16 |
| omega_neutrino | f32 | 360 | 5 | 1.684e0 | 16..16 |
| omega_curvature | f64 | 360 | 5 | 1.539e1 | 16..64 |
| omega_curvature | f32 | 360 | 5 | 6.974e0 | 16..32 |
