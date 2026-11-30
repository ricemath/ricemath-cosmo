# Changelog

## Unreleased

- Repository seeded from the ricemath-orthopoly seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, the model types `Cosmology`, `DarkEnergy`
  and `Radiation` with their input checks, the module `constants`, and the crate-internal integration rule
  (8-point Gauss-Legendre with bisection, no allocation).
- `e_function`, `inv_e_function`, `hubble_parameter`, `comoving_distance`, `luminosity_distance` and
  `angular_diameter_distance` for every model type, with unit tests and the replay of every fixture row
  (f64 and f32).
- Stub modules and specs for the other 25 functions; fixtures for all of them with an mpmath oracle and
  scipy values; fixture and spec checks in the gate.
