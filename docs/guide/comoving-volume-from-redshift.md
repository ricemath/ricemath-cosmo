# Compute comoving volume from redshift

Compute whole-sky comoving volume in Mpc³ and differential comoving volume per redshift and steradian in Mpc³/sr from FLRW redshift with `ricemath-cosmo`. The volume integral includes curvature; the differential value is dV/(dz dΩ).

## Compute enclosed volume and a differential shell

Use this body in a function returning `Result<(), Box<dyn core::error::Error>>`. It prints both volume quantities at dimensionless redshift 1.

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Radiation, comoving_volume, differential_comoving_volume,
};
use std::io::Write;
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
writeln!(
    std::io::stdout(),
    "V={} Mpc^3 dV/(dz dOmega)={} Mpc^3/sr",
    comoving_volume(&model, z)?,
    differential_comoving_volume(&model, z)?
)?;
assert_eq!(comoving_volume(&model, 0.0)?, 0.0);
let negative_redshift = comoving_volume(&model, -1.0);
assert!(matches!(negative_redshift, Err(Error::InvalidInput { .. })));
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

For curvature use `Cosmology::new` with finite `ode0 ≥ 0`; curvature is derived.

## Handle errors

Propagate with `?` or match non-exhaustive `Error` with a fallback arm. Correct the named input for `InvalidInput`. `NoValue` means nonpositive expansion squared on the path, a closed-model antipode, or a nonfinite volume; check the model, redshift, and numeric type. `NoConvergence` means the integration reached its limit; report it rather than using a partial result.

## Check measured accuracy

[Validation report](../validation-report.json): `worst` = maximum measured error / (eps × fixture scale), including conditioning; these are measurements, not domain-wide guarantees.

| Function | worst f64 | worst f32 |
|---|---:|---:|
| `comoving_volume` | 13.15 | 23.27 |
| `differential_comoving_volume` | 51.04 | 17.93 |

## Avoid volume and numeric pitfalls

Whole-sky volume already includes 4π; do not multiply by it again. Differential volume is per unit redshift and per steradian. The [volume spec](../../spec/comoving_volume.yaml) gives V = (4π/3) D_C³ only for flat models; curved models need the curvature factor. Differential volume is D_H D_M²/E(z), using transverse distance D_M. Both volumes are zero at z = 0. A closed model has no value at or beyond its antipode. Cubic distance scaling can overflow f32; the report has 359 f32 enclosed-volume rows versus 360 f64 rows. Prefer f64 for more range and precision; neither type guarantees a finite volume for every finite input.

## Related

See [comoving and transverse distances](cosmological-distances-from-redshift.md), [E(z) and expansion](hubble-expansion-and-density-parameters.md), and [angular scales](distance-modulus-and-angular-scale.md). The [function index](../../README.md#function-index-compute-cosmological-quantities) lists the complete public API.
