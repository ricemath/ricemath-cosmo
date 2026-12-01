# Compute lookback time and universe age

Compute cosmological lookback time (time elapsed since light left a source at redshift z), age of the universe at redshift z, and Hubble time (1 / H0) in Gyr with `ricemath-cosmo`. One Gyr is 10^9 Julian years.

## Compute lookback time and age at a redshift

Use this body in a function returning `Result<(), Box<dyn core::error::Error>>`. It prints the three times at dimensionless redshift 1.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, age, hubble_time, lookback_time};
use std::io::Write;
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
writeln!(
    std::io::stdout(),
    "t_H={} Gyr lookback={} Gyr age={} Gyr",
    hubble_time(&model),
    lookback_time(&model, z)?,
    age(&model, z)?
)?;
assert_eq!(lookback_time(&model, 0.0)?, 0.0);
assert!(age(&model, 0.0)? > age(&model, z)?);
Ok::<(), Box<dyn core::error::Error>>(())
```

## Supply inputs with units

All numeric inputs must be finite. `Radiation::NONE` omits photons and neutrinos.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| H0 | km/s/Mpc | > 0 | `InvalidInput` |
| om0 | density fraction today | ≥ 0; om0 + radiation ≤ 1 for flat | `InvalidInput` |
| t_cmb0, n_eff | K, dimensionless count | ≥ 0 | `InvalidInput` |
| w, w0, wa | dimensionless | Any finite value when used | `InvalidInput` |
| z | dimensionless | ≥ 0 | `InvalidInput` |

`hubble_time` takes only the model and returns Gyr directly, not a `Result`. It can overflow to infinity for a very small H0.

## Handle errors

Propagate errors with `?`. Match `Error` with a fallback arm because it is non-exhaustive. `InvalidInput`: correct the named input. `NoValue`: the expansion rate squared is not positive on the path, or the age integral diverges. `NoConvergence`: the integration reached its limit; report it, do not use a partial result.

## Check measured accuracy

[Validation report](../validation-report.json): `worst` = maximum measured error / (eps × fixture scale), including conditioning. These are fixture measurements, not domain-wide guarantees.

| Function | worst f64 | worst f32 |
|---|---:|---:|
| `hubble_time` | 0.5727 | 0.3138 |
| `lookback_time` | 2.276 | 5.337 |
| `age` | 10.23 | 7.435 |

## Avoid unit and numeric pitfalls

Lookback time grows with z; age falls with z. Times are in Gyr, not years. Choose `70.0_f32` for f32 throughout, or f64 for more precision and range.

## Related

See [expansion and densities](hubble-expansion-and-density-parameters.md) and [redshift from distance or time](redshift-from-distance-or-time.md) for the inverse problem. The [function index](../../README.md#function-index-compute-cosmological-quantities) lists every function.
