# distance_modulus

Functions: `distance_modulus`.

## What each function computes

the distance modulus m - M of the luminosity distance, in magnitudes

```
pub fn distance_modulus<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: mu(z) = 5 log10(D_L(z) / 10 pc) = 5 log10(D_L / Mpc) + 25

Unit: magnitudes

Range: z finite and at least 0; NoValue at z = 0 (D_L = 0) and where D_L has no value; the bound of a row uses scale = max(|mu|, 1) (mu passes through 0 near D_L = 10 pc)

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

- P = properties (`mono` column, closed-form models, twin column). mu(z2) - mu(z1) = 5 log10(D_L(z2) / D_L(z1)); the mono and twin columns Test file: tests/scale.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| distance_modulus | f64 | 360 | 41 | 4.432e0 | 16..32 |
| distance_modulus | f32 | 360 | 41 | 6.017e0 | 16..32 |
