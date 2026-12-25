# luminosity_distance

Functions: `luminosity_distance`, `angular_diameter_distance`, `luminosity_erg_s`, `flux_erg_s_cm2`, `band_luminosity_erg_s`.

## What each function computes

the luminosity distance D_L(z) and the angular diameter distance D_A(z), in Mpc

```
pub fn luminosity_erg_s(c: &Cosmology<f64>, z: f64, flux_erg_s_cm2: f64) -> Result<f64, Error>
pub fn flux_erg_s_cm2(c: &Cosmology<f64>, z: f64, luminosity_erg_s: f64) -> Result<f64, Error>
pub fn band_luminosity_erg_s(c: &Cosmology<f64>, z: f64, flux_erg_s_cm2: f64, photon_index: f64) -> Result<f64, Error>
pub fn luminosity_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn angular_diameter_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: D_L = (1 + z) D_M, D_A = D_M / (1 + z), D_M = D_H chi S(ok0 chi^2), S(u) = sinh(sqrt(u)) / sqrt(u) for u > 0, 1 for u = 0, sin(sqrt(-u)) / sqrt(-u) for u < 0 (design point C8)

Unit: Mpc

Range: z finite and at least 0; NoValue as comoving_distance, and at or beyond the antipode of a closed model (sqrt(-u) >= pi); rows luminosity_distance and angular_diameter_distance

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

- P = properties (`mono` column, closed-form models, twin column). D_L = (1 + z)^2 D_A; both are 0 at z = 0; D_L rises with z where the fixture says so (mono column); the curved result tends to the flat result as the curvature tends to 0 (twin column) Test file: tests/distance.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| luminosity_distance | f64 | 360 | 17 | 2.607e1 | 16..128 |
| luminosity_distance | f32 | 360 | 17 | 8.605e0 | 16..64 |
| angular_diameter_distance | f64 | 360 | 17 | 2.624e1 | 16..128 |
| angular_diameter_distance | f32 | 360 | 17 | 8.835e0 | 16..64 |
