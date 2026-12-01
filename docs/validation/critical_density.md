# critical_density

Functions: `critical_density`.

## What each function computes

the critical density at z, in kg/m^3

```
pub fn critical_density<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: rho_c(z) = 3 H(z)^2 / (8 pi G) = CRITICAL_DENSITY_KG_M3_PER_H2 * (h0 E(z))^2 with h0 in km/s/Mpc

Unit: kg/m^3

Range: z finite and at least 0; NoValue where P(a) <= 0 or the result is not finite; fixtures as density_parameters (the f32 file leaves out the rows whose value is outside 1e-30 .. 1e30)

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/density.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/density.rs.

- P = properties (`mono` column, closed-form models, twin column). rho_c(0) = CRITICAL_DENSITY_KG_M3_PER_H2 h0^2; rho_c(z) / rho_c(0) = E(z)^2; the mono and twin columns of the fixture (tests/common/) Test file: tests/density.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| critical_density | f64 | 360 | 5 | 2.372e0 | 16..16 |
| critical_density | f32 | 360 | 5 | 2.834e0 | 16..16 |
