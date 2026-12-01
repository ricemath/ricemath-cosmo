# Compute distance modulus and angular scale

Compute cosmological distance modulus (apparent minus absolute magnitude, m − M) in magnitudes and proper or comoving angular scale in kpc per arcminute with `ricemath-cosmo`. The distance modulus uses luminosity distance; angular scales use the FLRW small-angle relation.

## Convert redshift to magnitudes and kpc per arcminute

Use this body in a function returning `Result<(), Box<dyn core::error::Error>>`. It prints all three quantities at dimensionless redshift 1.

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Radiation, comoving_kpc_per_arcmin, distance_modulus,
    proper_kpc_per_arcmin,
};
use std::io::Write;
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
writeln!(
    std::io::stdout(),
    "m-M={} mag proper={} kpc/arcmin comoving={} kpc/arcmin",
    distance_modulus(&model, z)?,
    proper_kpc_per_arcmin(&model, z)?,
    comoving_kpc_per_arcmin(&model, z)?
)?;
let zero_modulus = distance_modulus(&model, 0.0);
assert!(matches!(zero_modulus, Err(Error::NoValue { .. })));
assert_eq!(proper_kpc_per_arcmin(&model, 0.0)?, 0.0);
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
| z | dimensionless | ≥ 0; modulus needs positive luminosity distance | `InvalidInput` if negative/nonfinite; modulus at zero: `NoValue` |

For curvature, `Cosmology::new` takes an extra finite `ode0 ≥ 0` and derives curvature.

## Handle errors

Propagate errors with `?`. For explicit handling, match `Error` with a fallback arm because it is non-exhaustive. Correct the named input for `InvalidInput`. `NoValue` covers zero luminosity distance for modulus, nonpositive expansion squared along the path, closed-model antipodes, or nonfinite results. Check the redshift, model, and numeric type. `NoConvergence` means the distance integration reached a limit; report it rather than using a partial result.

## Check measured accuracy

[Validation report](../validation-report.json): `worst` = maximum measured error / (eps × fixture scale), including conditioning; these are measurements, not domain-wide guarantees.

| Function | worst f64 | worst f32 |
|---|---:|---:|
| `distance_modulus` | 4.432 | 6.017 |
| `proper_kpc_per_arcmin` | 26.53 | 8.837 |
| `comoving_kpc_per_arcmin` | 26.53 | 9.149 |

## Avoid unit and numeric pitfalls

The [modulus formula](../../spec/distance_modulus.yaml) is 5 log10(D_L / Mpc) + 25; pass redshift to the function, not distance or magnitude. The [angular scales](../../spec/angular_scale.yaml) multiply D_A or D_M by 1000 × radians per arcminute. Multiply the returned scale by an angle in arcminutes to obtain kpc, not Mpc. Proper and comoving scales differ by (1 + z); both are zero at z = 0. The smallest positive subnormal redshift can round luminosity distance to zero and give `NoValue` for modulus. Choose `70.0_f32` for f32 throughout, or f64 for more precision and range; finite inputs can still overflow results.

## Related

See [luminosity, angular diameter, and transverse distances](cosmological-distances-from-redshift.md), [expansion and densities](hubble-expansion-and-density-parameters.md), and [comoving volume](comoving-volume-from-redshift.md). The [function index](../../README.md#function-index-compute-cosmological-quantities) also lists `redshift_at_distance_modulus` for the inverse problem.
