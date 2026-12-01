# Compute Hubble expansion and density parameters

Compute FLRW expansion E(z), H(z) in km/s/Mpc, density parameters (dimensionless), and critical density in kg/m³ with `ricemath-cosmo`. Use the Friedmann equation with LCDM, constant-w wCDM, or Chevallier–Polarski–Linder (CPL, w0wa) dark energy.

## Compute expansion and matter density at a redshift

Use this body in a function returning `Result<(), Box<dyn core::error::Error>>`. It prints expansion, matter fraction, and critical density at dimensionless redshift 1.

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, critical_density, e_function, hubble_parameter,
    omega_matter,
};
use std::io::Write;
let radiation = Radiation::new(2.725, 3.046); // K and massless-neutrino count
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, radiation)?;
let z = 1.0; // dimensionless; H0 above is in km/s/Mpc, temperature in K
writeln!(
    std::io::stdout(),
    "E={} H={} km/s/Mpc Omega_m={} rho_c={} kg/m^3",
    e_function(&model, z)?,
    hubble_parameter(&model, z)?,
    omega_matter(&model, z)?,
    critical_density(&model, z)?
)?;
assert_eq!(e_function(&model, 0.0)?, 1.0);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Supply inputs with units

All numeric inputs must be finite. The constructor checks the model.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| H0 | km/s/Mpc | > 0 | `InvalidInput` |
| om0 | fraction of critical density today | ≥ 0; om0 + radiation ≤ 1 for flat | `InvalidInput` |
| t_cmb0, n_eff | K, dimensionless count | ≥ 0; derived radiation must be finite | `InvalidInput` |
| w, w0, wa | dimensionless | Any finite value when used | `InvalidInput` |
| z | dimensionless | ≥ 0 | `InvalidInput` |

Use `Cosmology::new` for curvature: its extra `ode0` is a finite, nonnegative density fraction. `Cosmology::flat` derives `ode0`; `Radiation::new` alone checks nothing.

## Handle errors

Propagate errors with `?`, as above, or match `Error` with a fallback arm because it is non-exhaustive. Correct the named input for `InvalidInput`. `NoValue` means nonpositive expansion squared or a nonfinite result; check the model and numeric type. `dark_energy_density_scale` and `dark_energy_w` do not require positive expansion squared.

## Check measured accuracy

[Validation report](../validation-report.json): `worst` = maximum measured error / (eps × fixture scale), including conditioning; these are measurements, not domain-wide guarantees.

| Function | worst f64 | worst f32 |
|---|---:|---:|
| `e_function` | 1.061 | 1.196 |
| `inv_e_function` | 1.141 | 1.490 |
| `hubble_parameter` | 1.241 | 1.286 |
| `omega_matter` | 1.667 | 1.444 |
| `omega_dark_energy` | 33.14 | 13.31 |
| `omega_photon` | 1.125 | 1.675 |
| `omega_neutrino` | 1.881 | 1.684 |
| `omega_curvature` | 15.39 | 6.974 |
| `critical_density` | 2.372 | 2.834 |
| `dark_energy_density_scale` | 12.03 | 20.80 |
| `dark_energy_w` | 0.8333 | 0.5574 |

## Avoid unit and numeric pitfalls

H0 is not reduced h; om0 is not a percentage. Use today's CMB temperature. Neutrinos are massless only. `inv_e_function` is a reciprocal, not a redshift solver; underflow may give zero. The [expansion spec](../../spec/e_function.yaml) covers fixtures through z = 1e10 (f64), 1e9 (f32); these are validation limits, not input caps. Prefer f64 for more precision; large results can overflow. Density fractions divide by critical density at z; `dark_energy_density_scale` instead divides by dark energy density today. CPL uses w(a) = w0 + wa (1 − a).

## Related

See the [function index](../../README.md#function-index-compute-cosmological-quantities) for all expansion and density calls, [density specs](../../spec/density_parameters.yaml), [dark energy spec](../../spec/dark_energy.yaml), and [critical density spec](../../spec/critical_density.yaml). Continue with [distances from redshift](cosmological-distances-from-redshift.md) or [comoving volume](comoving-volume-from-redshift.md).
