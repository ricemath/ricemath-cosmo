# Compute cosmological distances from redshift

Compute FLRW line-of-sight comoving distance, transverse comoving distance, luminosity distance, and angular diameter distance in Mpc from redshift with `ricemath-cosmo`. The distance integrals use adaptive Gauss–Legendre quadrature and include model curvature.

## Compute distances to a source and between redshifts

Use this body in a function returning `Result<(), Box<dyn core::error::Error>>`. It prints distances to redshift 1 and an angular diameter distance from redshift 1 to 2.

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, angular_diameter_distance,
    angular_diameter_distance_between, comoving_distance, luminosity_distance,
    transverse_comoving_distance,
};
use std::io::Write;
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
writeln!(
    std::io::stdout(),
    "D_C={} Mpc D_M={} Mpc D_L={} Mpc D_A={} Mpc D_A12={} Mpc",
    comoving_distance(&model, z)?,
    transverse_comoving_distance(&model, z)?,
    luminosity_distance(&model, z)?,
    angular_diameter_distance(&model, z)?,
    angular_diameter_distance_between(&model, z, 2.0)?
)?;
assert_eq!(comoving_distance(&model, 0.0)?, 0.0);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Supply inputs with units

All numeric inputs must be finite. `Radiation::NONE` omits photons and neutrinos.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| H0 | km/s/Mpc | > 0 | `InvalidInput` |
| om0 | density fraction today | ≥ 0; om0 + radiation ≤ 1 for flat | `InvalidInput` |
| t_cmb0, n_eff | K, dimensionless count | ≥ 0; derived radiation finite | `InvalidInput` |
| w, w0, wa | dimensionless | Any finite value when used | `InvalidInput` |
| z | dimensionless | ≥ 0 | `InvalidInput` |
| z1, z2 (between calls) | dimensionless | 0 ≤ z1 ≤ z2 | `InvalidInput`; reversed pair names z2 |

For a curved model use `Cosmology::new` with finite `ode0 ≥ 0`; it derives curvature.

## Handle errors

Propagate with `?` or match non-exhaustive `Error` with a fallback arm. Correct the named input for `InvalidInput`. `NoValue` means nonpositive expansion squared along the path, a nonfinite result, or a transverse quantity at or beyond a closed model's antipode. Check the model, interval, and numeric type. `NoConvergence` means quadrature reached its limit; report it rather than using a partial integral. `hubble_distance` returns c/H0 directly without `Result`; check finiteness for extremely small H0.

## Check measured accuracy

[Validation report](../validation-report.json): `worst` = maximum measured error / (eps × fixture scale), including conditioning; these are measurements, not domain-wide guarantees.

| Function | worst f64 | worst f32 |
|---|---:|---:|
| `hubble_distance` | 0.9222 | 0.6970 |
| `comoving_distance` | 2.671 | 8.510 |
| `transverse_comoving_distance` | 25.73 | 8.510 |
| `luminosity_distance` | 26.07 | 8.605 |
| `angular_diameter_distance` | 26.24 | 8.835 |
| `comoving_distance_between` | 7.451 | 4.966 |
| `angular_diameter_distance_between` | 9.601 | 5.151 |

## Avoid distance and numeric pitfalls

Use D_A for proper transverse sizes at emission and D_L for luminosity; D_L = (1 + z)² D_A. D_M equals D_C only in flat models. All distances from today are zero at z = 0. Use `comoving_distance_between` for close endpoints: it integrates the interval directly. Equal endpoints give zero; do not subtract two angular diameter distances to get the between-redshift value. The [distance spec](../../spec/comoving_distance.yaml) uses the expansion fixture range through z = 1e10 (f64), 1e9 (f32), not a domain-wide guarantee. Prefer f64 for more precision; finite inputs can still overflow results.

## Related

See [luminosity and angular diameter specs](../../spec/luminosity_distance.yaml), [transverse and Hubble distance specs](../../spec/transverse_comoving_distance.yaml), and [between-redshift specs](../../spec/distance_between.yaml). Continue with [distance modulus and angular scale](distance-modulus-and-angular-scale.md), [comoving volume](comoving-volume-from-redshift.md), or [expansion and densities](hubble-expansion-and-density-parameters.md).
