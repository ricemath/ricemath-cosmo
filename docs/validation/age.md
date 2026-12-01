# age

Functions: `age`.

## What each function computes

the age of the universe at z, in Gyr

```
pub fn age<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: t(z) = t_H * integral from z to infinity of dz' / ((1 + z') E(z')) = t_H * integral from 0 to (1+z)^(-1/2) of 2 s^3 / sqrt(P(s^2)) ds

Unit: Gyr

Range: z finite and at least 0; NoValue when the integral has no finite value (a model with only dark energy of w <= -1: the rule in the module doc) or P(a) <= 0 between z and infinity; the value is the integral as written, also for a model with P <= 0 at smaller redshifts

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

- P = properties (`mono` column, closed-form models, twin column). age falls with z (mono column); Einstein-de Sitter: age(0) = (2/3) t_H; the twin column; age(0) - lookback_time(z) = age(z) Test file: tests/time.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| age | f64 | 360 | 25 | 1.023e1 | 16..64 |
| age | f32 | 360 | 25 | 7.435e0 | 16..32 |
