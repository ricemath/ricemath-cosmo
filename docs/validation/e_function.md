# e_function

Functions: `e_function`, `inv_e_function`, `hubble_parameter`.

## What each function computes

the dimensionless Hubble function E(z) = H(z) / H0, its inverse 1 / E(z), and H(z) in km/s/Mpc

```
pub fn e_function<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn inv_e_function<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
pub fn hubble_parameter<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

Formula: E(z)^2 = or0 (1+z)^4 + om0 (1+z)^3 + ok0 (1+z)^2 + ode0 rho_de(z) / rho_de(0); computed as E = (1+z)^2 sqrt(P(a)), a = 1 / (1+z), P(a) = or0 + om0 a + ok0 a^2 + ode0 d(a), d(a) = a^4 (Lambda), a^(1 - 3w) (constant w), a^(1 - 3 (w0 + wa)) exp(-3 wa (1 - a)) (w0, wa)

Unit: E(z) and 1/E(z) are dimensionless; H(z) is in km/s/Mpc

Range: z finite and at least 0 (else InvalidInput z); NoValue where P(a) <= 0 or E is above the largest value of the type; 1 / E underflows to 0; fixtures: 24 models, 15 redshifts from 0 to 1e10 (f32: to 1e9); rows e_function, inv_e_function, hubble_parameter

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

- O = high-precision oracle, mpmath at 60 digits, with the generator's route S agreement. mpmath at 60 digits (routes O and S of the generator agree), values.tsv and its _f32 twin; the bound of the fixture header Test file: tests/hubble.rs.

- X = cross-implementation, scipy and numpy float64. scipy.integrate.quad (float64) of the integral over z and the formula in numpy float64, the x column; check as in the fixture header Test file: tests/hubble.rs.

- P = properties (`mono` column, closed-form models, twin column). E(0) = 1 and H(0) = h0 within the bound; E * (1 / E) = 1; the mono and twin columns of the fixture (w = -1 and (w0, wa) = (-1, 0) give the Lambda values; curved tends to flat) Test file: tests/hubble.rs.

## Measured

The numbers come from `docs/validation-report.json`, which the gate regenerates and compares, and a row passes when its error is at most `k` in these units.

| function | type | rows | error rows | worst (eps * scale) | k range |
| --- | --- | --- | --- | --- | --- |
| e_function | f64 | 360 | 5 | 1.061e0 | 16..16 |
| e_function | f32 | 360 | 5 | 1.196e0 | 16..16 |
| inv_e_function | f64 | 360 | 5 | 1.141e0 | 16..16 |
| inv_e_function | f32 | 360 | 5 | 1.490e0 | 16..16 |
| hubble_parameter | f64 | 360 | 5 | 1.241e0 | 16..16 |
| hubble_parameter | f32 | 360 | 5 | 1.286e0 | 16..16 |
