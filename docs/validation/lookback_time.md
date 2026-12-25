# lookback_time

Functions: `hubble_time`, `lookback_time`, `lookback_time_between`.

## What each function computes

the Hubble time 1 / H0 and the lookback time to z, in Gyr

```
pub fn lookback_time_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error>
pub fn hubble_time<T: Float>(c: &Cosmology<T>) -> T
pub fn lookback_time<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: t_H = HUBBLE_TIME_GYR_KM_S_MPC / h0; t_L(z) = t_H * integral from 0 to z of dz' / ((1 + z') E(z')) = t_H * integral from 0 to ln(1+z) of a^2 / sqrt(P(a)) dx, a = exp(-x)

Unit: Gyr

Range: z finite and at least 0; NoValue where P(a) <= 0 between 0 and z; NoConvergence at a limit of the integration rule; rows lookback_time (z) and hubble_time (model only: z is '-')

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/time.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/time.rs.

- P = properties (`mono` column, closed-form models, twin column). t_L(0) = 0 exactly; t_L(z) is below age(0) and rises with z (mono column); the twin column; age(0) - t_L(z) = age(z) (in tests/time.rs) Test file: tests/time.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| hubble_time | f64 | 24 | 0 | 5.727e-1 | 16..16 |
| hubble_time | f32 | 24 | 0 | 3.138e-1 | 16..16 |
| lookback_time | f64 | 360 | 10 | 2.276e0 | 16..16 |
| lookback_time | f32 | 360 | 10 | 5.337e0 | 16..32 |
