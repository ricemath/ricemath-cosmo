# redshift_at_distance

Functions: `redshift_at_comoving_distance`, `redshift_at_luminosity_distance`, `redshift_at_distance_modulus`.

## What each function computes

the redshift at which the comoving distance, the luminosity distance or the distance modulus has a given value

```
pub fn redshift_at_comoving_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
pub fn redshift_at_luminosity_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
pub fn redshift_at_distance_modulus<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
```

Formula: the z >= 0 with D_C(z) = value, D_L(z) = value, or 5 log10(D_L(z) / Mpc) + 25 = value; a bracketing solver on the forward function (design point C10)

Unit: dimensionless redshift

Range: value finite and at least 0 (the modulus: finite), else InvalidInput value; value 0 gives 0; NoValue when no redshift from 0 to 1e12 has the value; the bound of a row is k eps (|z| + |value / (d value / dz)|) with k = 256 for every row (not measured in the seed)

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), inverse.tsv and its _f32 twin; the bound of the fixture header Test file: tests/inverse.rs.

- X = cross-implementation, scipy and numpy float64. none in the generator for the inverse functions: the round trip through the forward function of the crate, whose own route X is in its spec Test file: tests/inverse.rs.

- P = properties (`mono` column, closed-form models, twin column). the forward function at the result gives the value again (round trip, within the bound of the fixture row); the result rises with the value Test file: tests/inverse.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| redshift_at_comoving_distance | f64 | 63 | 7 | 9.885e-1 | 256..256 |
| redshift_at_comoving_distance | f32 | 63 | 7 | 9.432e-1 | 256..256 |
| redshift_at_luminosity_distance | f64 | 56 | 0 | 8.751e-1 | 256..256 |
| redshift_at_luminosity_distance | f32 | 56 | 0 | 9.179e-1 | 256..256 |
| redshift_at_distance_modulus | f64 | 49 | 0 | 2.107e-1 | 256..256 |
| redshift_at_distance_modulus | f32 | 49 | 0 | 2.528e-1 | 256..256 |
