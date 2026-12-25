# comoving_volume

Functions: `comoving_volume`, `differential_comoving_volume`, `survey_comoving_volume`.

## What each function computes

the comoving volume of the whole sky to z (Mpc^3) and its derivative per unit z and steradian

```
pub fn survey_comoving_volume<T: Float>(c: &Cosmology<T>, z1: T, z2: T, area_deg2: T) -> Result<T, Error>
pub fn comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn differential_comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: V(z) = 4 pi D_H^3 * integral from 0 to chi of (x S(ok0 x^2))^2 dx = (4 pi / 3) D_C^3 g(4 ok0 chi^2), g(v) = 6 (sinh(sqrt(v)) / sqrt(v) - 1) / v; dV / (dz dOmega) = D_H D_M^2 / E(z)

Unit: Mpc^3 for the whole-sky volume; Mpc^3 per unit redshift per steradian for the differential

Range: z finite and at least 0; NoValue where P(a) <= 0 between 0 and z, at or beyond the antipode of a closed model, or when the result is not a finite value of the type; rows comoving_volume and differential_comoving_volume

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/volume.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/volume.rs.

- P = properties (`mono` column, closed-form models, twin column). V(0) = 0; flat: V = (4 pi / 3) D_C^3; V rises with z (mono column); the curved result tends to the flat result (twin column); 4 pi * dV/(dz dOmega) is the derivative of V (a difference quotient in tests/volume.rs) Test file: tests/volume.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| comoving_volume | f64 | 360 | 17 | 1.315e1 | 16..64 |
| comoving_volume | f32 | 359 | 17 | 2.327e1 | 16..128 |
| differential_comoving_volume | f64 | 360 | 17 | 5.104e1 | 16..256 |
| differential_comoving_volume | f32 | 360 | 17 | 1.793e1 | 16..128 |
