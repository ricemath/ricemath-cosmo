# Worked examples

These examples show how common astronomy tasks use cosmology functions.

## Estimate a source distance

A source has redshift `z = 1.0`. Use `H0 = 70 km/s/Mpc` and matter density `0.3`. The luminosity distance is in Mpc.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;
println!("{:.1} Mpc", luminosity_distance(&model, 1.0)?);
```

```python
import pyrmathcosmo as pc
model = pc.Cosmology.flat(70.0, 0.3, t_cmb0=2.725, n_eff=3.046)
print(f"{pc.luminosity_distance(model, 1.0):.1f} Mpc")
```

```text
6607.1 Mpc
```

This distance helps turn a measured flux into an intrinsic luminosity.

## Find how long ago the light left

A source has redshift `z = 1.0` in the same model. Lookback time is measured in Gyr.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, lookback_time};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;
println!("{:.3} Gyr", lookback_time(&model, 1.0)?);
```

```python
import pyrmathcosmo as pc
model = pc.Cosmology.flat(70.0, 0.3, t_cmb0=2.725, n_eff=3.046)
print(f"{pc.lookback_time(model, 1.0):.3f} Gyr")
```

```text
7.715 Gyr
```

The light has travelled for about 7.715 billion years.

## Count a survey volume

A survey covers `100 square degrees` between redshifts `0.5` and `1.0`. The result is a comoving volume in Mpc³.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, survey_comoving_volume};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;
println!("{:.4e} Mpc^3", survey_comoving_volume(&model, 0.5, 1.0, 100.0)?);
```

```python
import pyrmathcosmo as pc
model = pc.Cosmology.flat(70.0, 0.3, t_cmb0=2.725, n_eff=3.046)
print(f"{pc.survey_comoving_volume(model, 0.5, 1.0, 100.0):.4e}".replace("e+0", "e") + " Mpc^3")
```

```text
2.9768e8 Mpc^3
```

This volume sets the space covered when estimating the number of objects in the survey.
