# dark_energy

Functions: `dark_energy_density_scale`, `dark_energy_w`.

## What each function computes

the dark energy density at z divided by its value today, and the equation of state at z

```
pub fn dark_energy_density_scale<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn dark_energy_w<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: rho_de(z) / rho_de(0) = 1 (Lambda), (1+z)^(3 (1+w)) (constant w), (1+z)^(3 (1+w0+wa)) exp(-3 wa z / (1+z)) (w0, wa); w(z) = -1, w, w0 + wa z / (1+z)

Unit: the density scale is a ratio to the value today (dimensionless); w is dimensionless

Range: z finite and at least 0; the functions do not use E(z), so they have a value also where P(a) <= 0; NoValue when the scale is not a finite value of the type; rows dark_energy_density_scale and dark_energy_w

## Where this comes from

- The Friedmann equation and the distance and time integrals of a Friedmann-Lemaitre-Robertson-Walker model, as the textbooks give them; no source text was read in the seed session
- locator: "missing"
- read: none

- Hogg, D. W. (1999), Distance measures in cosmology (the source that the plan row ASTRO-3 names)
- locator: "missing"
- read: none

- Chevallier and Polarski (2001) and Linder (2003): the form w(a) = w0 + wa (1 - a)
- locator: "missing"
- read: none

- scipy.integrate.quad (BSD-3-Clause), scipy 1.16.3
- locator: "route X values only; source not read"
- read: none

## How we know it is right

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/density.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/density.rs.

- P = properties (`mono` column, closed-form models, twin column). both are exactly 1 and -1 for Lambda; scale(0) = 1; ConstantW with w = -1 and W0Wa with (-1, 0) give the Lambda values (twin column); the mono column Test file: tests/density.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| dark_energy_density_scale | f64 | 360 | 0 | 1.203e1 | 16..64 |
| dark_energy_density_scale | f32 | 359 | 0 | 2.080e1 | 16..128 |
| dark_energy_w | f64 | 360 | 0 | 8.333e-1 | 16..16 |
| dark_energy_w | f32 | 360 | 0 | 5.574e-1 | 16..16 |
