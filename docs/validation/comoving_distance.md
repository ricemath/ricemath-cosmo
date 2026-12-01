# comoving_distance

Functions: `comoving_distance`.

## What each function computes

the comoving distance on the line of sight D_C(z), in Mpc

```
pub fn comoving_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: D_C = D_H chi, D_H = SPEED_OF_LIGHT_KM_S / h0, chi = integral from 0 to z of dz' / E(z') = integral from 0 to ln(1+z) of a / sqrt(P(a)) dx, a = exp(-x); the integration rule of design point C6

Unit: Mpc

Range: z finite and at least 0; NoValue where P(a) <= 0 between 0 and z; NoConvergence at a limit of the integration rule; fixtures as e_function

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/distance.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/distance.rs.

- P = properties (`mono` column, closed-form models, twin column). D_C(0) = 0 exactly; D_C rises with z (mono column); closed forms of the Einstein-de Sitter, Milne and de Sitter models (unit tests); the twin column Test file: tests/distance.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| comoving_distance | f64 | 360 | 10 | 2.671e0 | 16..16 |
| comoving_distance | f32 | 360 | 10 | 8.510e0 | 16..64 |
