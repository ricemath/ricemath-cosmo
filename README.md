# ricemath-cosmo

Distances and times of Friedmann-Lemaitre-Robertson-Walker cosmology in Rust for `f32` and `f64`: the Hubble
function `E(z)`, the comoving, transverse, luminosity and angular diameter distances, the distance modulus,
the comoving volume, the lookback time and the age, the density parameters at a redshift, and the redshift
of a given distance or time, for flat and curved LCDM, wCDM and w0wa models with radiation and massless
neutrinos. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All 31 release functions are implemented and validated. Release 0.1.0 is ready for the owner to publish.
Nothing is on crates.io yet; the crate keeps `publish = false`. See the
[release checklist](docs/release-checklist-0.1.md) for owner steps and open validation points.

Validation uses an mpmath oracle at 60 digits (two independent integrations that must agree),
`scipy.integrate.quad` reference values where available, and properties (the relation of the luminosity distance and the
angular diameter distance, the values today, the limit of zero curvature, the models that must agree).
There is no comparison with another cosmology package yet.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, age};

let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046)).unwrap();
let age_at_z = age(&c, 1.0).unwrap(); // Gyr
```

Units: the Hubble constant in km/s/Mpc, distances in Mpc, times in Gyr, densities in kg/m^3.

## Functions

The table covers flat and curved LCDM, wCDM and w0wa models. Descriptions and ranges summarize
[`spec/`](spec/); all inputs must be finite. A valid path requires P(a) > 0 along the integration
interval; transverse quantities also require a point before the antipode of a closed model.
Functions return errors outside their domain or at numerical limits; see the specs for full rules.

The last two columns copy the largest measured route O errors (`worst`) from
[`docs/validation-report.json`](docs/validation-report.json), in units of `eps * scale` of each
fixture row, where eps is 2^-52 for f64 and 2^-23 for f32. These are measured fixture maxima,
not absolute errors or promises over the whole input domain. The fixture scale accounts for
conditioning (including the derivative for inverse functions); each row's bound is `k * eps * scale`.

| Function | What it gives (unit) | Stated range (short form) | Route O f64 | Route O f32 |
|---|---|---|---:|---:|
| `omega_matter` | Matter density / critical density (dimensionless) | z >= 0; P(a) > 0 | 1.667e0 | 1.444e0 |
| `omega_dark_energy` | Dark energy density / critical density (dimensionless) | z >= 0; P(a) > 0 | 3.314e1 | 1.331e1 |
| `omega_photon` | Photon density / critical density (dimensionless) | z >= 0; P(a) > 0 | 1.125e0 | 1.675e0 |
| `omega_neutrino` | Massless neutrino density / critical density (dimensionless) | z >= 0; P(a) > 0 | 1.881e0 | 1.684e0 |
| `omega_curvature` | Curvature density parameter (dimensionless) | z >= 0; P(a) > 0 | 1.539e1 | 6.974e0 |
| `critical_density` | Critical density (kg/m^3) | z >= 0; P(a) > 0; finite result | 2.372e0 | 2.834e0 |
| `dark_energy_density_scale` | Dark energy density / its value today (dimensionless) | z >= 0; finite result; E(z) not required | 1.203e1 | 2.080e1 |
| `dark_energy_w` | Dark energy equation of state (dimensionless) | z >= 0; E(z) not required | 8.333e-1 | 5.574e-1 |
| `comoving_distance` | Line-of-sight comoving distance (Mpc) | z >= 0; P(a) > 0 along path | 2.671e0 | 8.510e0 |
| `luminosity_distance` | Luminosity distance (Mpc) | z >= 0; valid path; before closed antipode | 2.607e1 | 8.605e0 |
| `angular_diameter_distance` | Angular diameter distance (Mpc) | z >= 0; valid path; before closed antipode | 2.624e1 | 8.835e0 |
| `e_function` | E(z) = H(z) / H0 (dimensionless) | z >= 0; P(a) > 0; E representable | 1.061e0 | 1.196e0 |
| `inv_e_function` | 1 / E(z) (dimensionless) | z >= 0; P(a) > 0; may underflow to 0 | 1.141e0 | 1.490e0 |
| `hubble_parameter` | H(z) (km/s/Mpc) | z >= 0; P(a) > 0; finite result | 1.241e0 | 1.286e0 |
| `redshift_at_comoving_distance` | Redshift for a comoving distance in Mpc (dimensionless) | value >= 0; solution in 0 <= z <= 1e12 | 9.885e-1 | 9.432e-1 |
| `redshift_at_luminosity_distance` | Redshift for a luminosity distance in Mpc (dimensionless) | value >= 0; solution in 0 <= z <= 1e12 | 8.751e-1 | 9.179e-1 |
| `redshift_at_distance_modulus` | Redshift for a distance modulus in magnitudes (dimensionless) | Any finite value; solution in 0 <= z <= 1e12 | 2.107e-1 | 2.528e-1 |
| `redshift_at_lookback_time` | Redshift for a lookback time in Gyr (dimensionless) | value >= 0; solution in 0 <= z <= 1e12 | 9.595e-1 | 5.086e0 |
| `redshift_at_age` | Redshift for an age in Gyr (dimensionless) | value > 0; solution in 0 <= z <= 1e12 | 2.202e0 | 5.013e0 |
| `distance_modulus` | Distance modulus m - M (magnitudes) | z > 0; luminosity distance must have a value | 4.432e0 | 6.017e0 |
| `proper_kpc_per_arcmin` | Proper length spanned by one arcminute (kpc/arcmin) | z >= 0; angular diameter distance must have a value | 2.653e1 | 8.837e0 |
| `comoving_kpc_per_arcmin` | Comoving length spanned by one arcminute (kpc/arcmin) | z >= 0; transverse distance must have a value | 2.653e1 | 9.149e0 |
| `hubble_time` | 1 / H0 (Gyr) | Checked model; no redshift argument | 5.727e-1 | 3.138e-1 |
| `lookback_time` | Lookback time to z (Gyr) | z >= 0; P(a) > 0 along path | 2.276e0 | 5.337e0 |
| `age` | Age of the universe at z (Gyr) | z >= 0; finite integral; P(a) > 0 from z to infinity | 1.023e1 | 7.435e0 |
| `hubble_distance` | c / H0 (Mpc) | Checked model; no redshift argument | 9.222e-1 | 6.970e-1 |
| `transverse_comoving_distance` | Transverse comoving distance (Mpc) | z >= 0; valid path; before closed antipode | 2.573e1 | 8.510e0 |
| `comoving_distance_between` | Comoving distance between z1 and z2 (Mpc) | 0 <= z1 <= z2; valid path; before closed antipode; equal gives 0 | 7.451e0 | 4.966e0 |
| `angular_diameter_distance_between` | Angular diameter distance between z1 and z2 (Mpc) | 0 <= z1 <= z2; valid path; before closed antipode; equal gives 0 | 9.601e0 | 5.151e0 |
| `comoving_volume` | Whole-sky comoving volume to z (Mpc^3) | z >= 0; valid path; before closed antipode; finite result | 1.315e1 | 2.327e1 |
| `differential_comoving_volume` | Comoving volume per unit z and steradian (Mpc^3/sr) | z >= 0; valid path; before closed antipode; finite result | 5.104e1 | 1.793e1 |

## C library

The C library `capi/` gives every function to C with the bits of the Rust result. It uses `unsafe` only at
the C boundary; the Rust crate has no unsafe code. It is not published. See
[docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` exposes all functions in f64 and f32 through the JavaScript wrapper
`wasm/js/`, with type declarations. The wrapper is private and not published; see
[docs/wasm.md](docs/wasm.md) for build instructions and a Node example.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle 2 (dev-002) starts from the dev-001 close-out (2f2da54f96a0).
