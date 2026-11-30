# ricemath-cosmo

Distances and times of Friedmann-Lemaitre-Robertson-Walker cosmology in Rust for `f32` and `f64`: the Hubble
function `E(z)`, the comoving, transverse, luminosity and angular diameter distances, the distance modulus,
the comoving volume, the lookback time and the age, the density parameters at a redshift, and the redshift
of a given distance or time, for flat and curved LCDM, wCDM and w0wa models with radiation and massless
neutrinos. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the model types, the constants, the integration rule, `E(z)`, `H(z)` and the
comoving, luminosity and angular diameter distances, the oracle fixtures of every planned function and the
gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the
crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (two independent integrations that must
agree), against `scipy.integrate.quad`, and by properties (the relation of the luminosity distance and the
angular diameter distance, the values today, the limit of zero curvature, the models that must agree).
There is no comparison with another cosmology package yet.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};

let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046)).unwrap();
let d_l = luminosity_distance(&c, 1.0).unwrap(); // Mpc
```

Units: the Hubble constant in km/s/Mpc, distances in Mpc, times in Gyr, densities in kg/m^3.

## Functions

The release row fills this table (function, models, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
