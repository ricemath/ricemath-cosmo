# redshift_at_time

Functions: `redshift_at_lookback_time`, `redshift_at_age`.

## What each function computes

the redshift at which the lookback time or the age has a given value, in Gyr

```
pub fn redshift_at_lookback_time<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
pub fn redshift_at_age<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
```

Formula: the z >= 0 with t_L(z) = value, or with t(z) = value; the bracketing solver of src/inverse.rs on the forward function

Unit: dimensionless redshift (the given time is in Gyr)

Range: value finite and at least 0 (age: greater than 0), else InvalidInput value; lookback time 0 gives 0; NoValue when no redshift from 0 to 1e12 has the value (a lookback time above the age today; an age above the age today); bound k eps (|z| + |value / (d value / dz)|), k = 256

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), inverse.tsv and its _f32 twin; the bound of the fixture header Test file: tests/inverse_time.rs.

- X = cross-implementation, scipy and numpy float64. none in the generator for the inverse functions: the round trip through the forward function of the crate, whose own route X is in its spec Test file: tests/inverse_time.rs.

- P = properties (`mono` column, closed-form models, twin column). the forward function at the result gives the value again (round trip, within the bound of the fixture row); redshift_at_lookback_time rises and redshift_at_age falls with the value Test file: tests/inverse_time.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| redshift_at_lookback_time | f64 | 63 | 7 | 9.059e-1 | 256..256 |
| redshift_at_lookback_time | f32 | 63 | 7 | 5.086e0 | 256..256 |
| redshift_at_age | f64 | 56 | 7 | 2.202e0 | 256..256 |
| redshift_at_age | f32 | 56 | 7 | 5.013e0 | 256..256 |
