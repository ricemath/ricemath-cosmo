# transverse_comoving_distance

Functions: `hubble_distance`, `transverse_comoving_distance`.

## What each function computes

the Hubble distance c / H0 and the transverse comoving distance D_M(z), in Mpc

```
pub fn hubble_distance<T: Float>(c: &Cosmology<T>) -> T
pub fn transverse_comoving_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: D_H = SPEED_OF_LIGHT_KM_S / h0; D_M = D_H chi S(ok0 chi^2), chi = D_C / D_H, S(u) = sinh(sqrt(u)) / sqrt(u) for u > 0, 1 for u = 0, sin(sqrt(-u)) / sqrt(-u) for u < 0

Unit: Mpc

Range: z finite and at least 0; NoValue where P(a) <= 0 between 0 and z, and at or beyond the antipode of a closed model (sqrt(-u) >= pi); rows transverse_comoving_distance (z) and hubble_distance (model only)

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

- P = properties (`mono` column, closed-form models, twin column). D_M(0) = 0; D_M = D_C for a flat model; D_M = (1 + z) D_A = D_L / (1 + z); the curved result tends to the flat result as the curvature tends to 0 (twin column, models near_flat_* and nearer_flat_*); the mono column Test file: tests/transverse.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| hubble_distance | f64 | 24 | 0 | 9.222e-1 | 16..16 |
| hubble_distance | f32 | 24 | 0 | 6.970e-1 | 16..16 |
| transverse_comoving_distance | f64 | 360 | 17 | 2.573e1 | 16..128 |
| transverse_comoving_distance | f32 | 360 | 17 | 8.510e0 | 16..64 |
