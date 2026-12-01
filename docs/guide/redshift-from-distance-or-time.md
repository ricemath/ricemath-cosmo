# Find redshift from distance or time

Find the redshift that matches a given comoving distance (Mpc), luminosity distance (Mpc), distance modulus (magnitudes), lookback time (Gyr) or age of the universe (Gyr) with `ricemath-cosmo`. These functions invert the forward distance and time functions.

## Invert a lookback time to a redshift

Use this body in a function returning `Result<(), Box<dyn core::error::Error>>`. It finds the redshift of a source from its lookback time, then from its luminosity distance.

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Radiation, lookback_time, luminosity_distance, redshift_at_age,
    redshift_at_lookback_time, redshift_at_luminosity_distance,
};
use std::io::Write;
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
let t_gyr = lookback_time(&model, 1.0)?; // Gyr
let d_mpc = luminosity_distance(&model, 1.0)?; // Mpc
let z_time = redshift_at_lookback_time(&model, t_gyr)?;
let z_dist = redshift_at_luminosity_distance(&model, d_mpc)?;
writeln!(
    std::io::stdout(),
    "z from time={} z from distance={}",
    z_time,
    z_dist
)?;
assert!((z_time - 1.0).abs() < 1e-9);
assert!((z_dist - 1.0).abs() < 1e-9);
assert_eq!(redshift_at_lookback_time(&model, 0.0)?, 0.0);
let zero_age = redshift_at_age(&model, 0.0);
assert!(matches!(zero_age, Err(Error::InvalidInput { .. })));
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose the function and supply inputs with units

| Function | Input `value` | Valid range |
|---|---|---|
| `redshift_at_comoving_distance` | line-of-sight comoving distance, Mpc | ≥ 0 |
| `redshift_at_luminosity_distance` | luminosity distance, Mpc | ≥ 0 |
| `redshift_at_distance_modulus` | m − M, magnitudes | any finite value |
| `redshift_at_lookback_time` | lookback time, Gyr | ≥ 0; zero gives redshift 0 |
| `redshift_at_age` | age of the universe at the event, Gyr | > 0 and at most the age today |

The model inputs are the same as in the forward guides: H0 > 0 in km/s/Mpc, nonnegative density fractions, finite dark energy parameters. All inputs must be finite.

## Handle errors

Propagate errors with `?`. Match `Error` with a fallback arm because it is non-exhaustive. `InvalidInput`: a value is not finite or outside its range. `NoValue`: no redshift from 0 to 1e12 gives the value, for example an age above the age today. `NoConvergence`: refinement reached its iteration limit. Errors of the forward function pass through.

## Check measured accuracy

[Validation report](../validation-report.json): `worst` = maximum measured error / (eps × fixture scale). Inverse functions are checked by round trips through the forward functions. These are fixture measurements, not domain-wide guarantees.

| Function | worst f64 | worst f32 |
|---|---:|---:|
| `redshift_at_comoving_distance` | 0.9885 | 0.9432 |
| `redshift_at_luminosity_distance` | 0.8751 | 0.9179 |
| `redshift_at_distance_modulus` | 0.2107 | 0.2528 |
| `redshift_at_lookback_time` | 0.9059 | 5.086 |
| `redshift_at_age` | 2.202 | 5.013 |

## Avoid unit and numeric pitfalls

Do not pass an age to the lookback function or a lookback time to the age function: age falls with redshift, lookback time rises. Pass Gyr, not years, and Mpc, not kpc. Choose `70.0_f32` for f32 throughout, or f64 for more precision.

## Related

See [lookback time and universe age](lookback-time-and-universe-age.md), [distances from redshift](cosmological-distances-from-redshift.md) and [distance modulus](distance-modulus-and-angular-scale.md). The [function index](../../README.md#function-index-compute-cosmological-quantities) lists every function.
