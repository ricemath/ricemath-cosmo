# angular_scale

Functions: `proper_kpc_per_arcmin`, `comoving_kpc_per_arcmin`, `proper_kpc_per_arcsec`.

## What each function computes

the proper and the comoving length, in kpc, that one arcminute spans at z

```
pub fn proper_kpc_per_arcsec<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn proper_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn comoving_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: proper = D_A(z) * 1000 * ARCMINUTE_RAD; comoving = D_M(z) * 1000 * ARCMINUTE_RAD (small angle)

Unit: kpc (the proper length and the comoving length of one arcminute)

Range: z finite and at least 0; NoValue where the distance has no value; rows proper_kpc_per_arcmin and comoving_kpc_per_arcmin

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/scale.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/scale.rs.

- P = properties (`mono` column, closed-form models, twin column). comoving = (1 + z) * proper; both are 0 at z = 0; the twin column; the mono column for the comoving scale Test file: tests/scale.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| proper_kpc_per_arcmin | f64 | 360 | 17 | 2.653e1 | 16..128 |
| proper_kpc_per_arcmin | f32 | 360 | 17 | 8.837e0 | 16..64 |
| comoving_kpc_per_arcmin | f64 | 360 | 17 | 2.653e1 | 16..128 |
| comoving_kpc_per_arcmin | f32 | 360 | 17 | 9.149e0 | 16..64 |
