# distance_between

Functions: `comoving_distance_between`, `angular_diameter_distance_between`.

## What each function computes

the comoving distance and the angular diameter distance between two redshifts z1 <= z2, in Mpc

```
pub fn comoving_distance_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error>
pub fn angular_diameter_distance_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error>
```

Formula: D_C12 = D_H chi12, chi12 = integral from z1 to z2 of dz / E(z); D_A12 = D_H chi12 S(ok0 chi12^2) / (1 + z2)

Unit: Mpc

Range: z1 and z2 finite and at least 0, z2 >= z1 (else InvalidInput z1 or z2); z1 = z2 gives 0; NoValue as transverse_comoving_distance; 9 pairs per model (columns z and z2); rows comoving_distance_between and angular_diameter_distance_between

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/transverse.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/transverse.rs.

- P = properties (`mono` column, closed-form models, twin column). z1 = 0 gives comoving_distance(z2) and angular_diameter_distance(z2); D_C12(z1, z2) + D_C12(z2, z3) = D_C12(z1, z3); the twin column Test file: tests/transverse.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| comoving_distance_between | f64 | 216 | 5 | 7.451e0 | 16..32 |
| comoving_distance_between | f32 | 216 | 5 | 4.966e0 | 16..32 |
| angular_diameter_distance_between | f64 | 216 | 6 | 9.601e0 | 16..64 |
| angular_diameter_distance_between | f32 | 216 | 6 | 5.151e0 | 16..32 |
