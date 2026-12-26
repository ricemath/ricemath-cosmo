# Use numbers with an uncertainty

Use this page when your input is a measurement and you want to know how sure the result is. If you only have plain numbers, you do not need this page: every other guide works without it.

## When to use it

Use an uncertain call when an input has a measured error, for example a redshift of 0.5 that is good to 0.01. The result then comes with a std_dev. The std_dev is one standard deviation of the result. It has the unit of the result. For a temperature it is a difference.

Give one measured number for each input: the value, then its std_dev, in the order of the plain function. A std_dev of 0 means an exact input. If all inputs are exact, the std_dev of the result is 0. A std_dev that is negative, infinite or not a number is an error that names std_dev.

## Without uncertainty nothing changes

The plain call keeps its signature, its type hints, its error messages and its result type. The result has the same bits as before. It is not slower. It takes no new argument, and you install nothing more. The value of an uncertain result has the same bits as the plain result.

## One example: comoving distance

The measured type is shared by the ricemath libraries (`ricemath_core::measured`): a `Measured` of this library goes into another ricemath library with no conversion.

The plain call is on the left. The uncertain call is on the right. Only the redshift changes: it becomes a measured number.

<!-- example-rust -->
```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Measured, MeasuredCosmology, Radiation};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
let plain = ricemath_cosmo::comoving_distance(&model, 0.5)?;
println!("{plain}");
let measured_model = MeasuredCosmology::exact(model);
let z = Measured::new(0.5, 0.01)?;
let result = ricemath_cosmo::comoving_distance_u(&measured_model, z)?;
println!("{result}");
// Near the limit z = 0 the result carries a warning.
let near = Measured::new(0.01, 0.01)?;
let warned = ricemath_cosmo::comoving_distance_u(&measured_model, near)?;
println!("{warned}");
```

Output (Rust):

```text
1888.6253959334058
1888.6253959334058 +/- 32.72708864659019
42.73092581379443 +/- 42.63415376220699 (warning: near_limit: z)
```

The same example in other languages. The call has the same name; you pass a measured number where the plain call has a number.

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `pc.comoving_distance(model, 0.5)` | `pc.comoving_distance(model, Measured(0.5, 0.01))` |
| Java | `Cosmo.comovingDistance(model, 0.5)` | `Cosmo.comovingDistance(model, new Measured(0.5, 0.01))` |
| R | `comoving_distance(model, 0.5)` | `comoving_distance(model, my_class(0.5, 0.01))` |
| JavaScript | `cosmo.f64.comovingDistance(model, 0.5)` | `cosmo.f64.comovingDistance(model, { value: 0.5, stdDev: 0.01 })` |
| C# | `Cosmology.ComovingDistance(p, 0.5)` | `Cosmology.ComovingDistance(model, new Measured(0.5, 0.01))` with `model` a `MeasuredParams` |
| Go | `ComovingDistance(model, 0.5)` | `ComovingDistanceU(measuredModel, z)` with `z` a `Measured` value |
| Excel | `COSMO.COMOVING_DISTANCE` | `COSMO.COMOVING_DISTANCE_U` with cells for the values, then cells for the std_dev |

In JavaScript, Perl and MATLAB the inputs count as independent. In every language the result is `value ± std_dev`.

## How a warning looks

A warning is called near_limit. It appears when the nominal value ± 2 std_dev leaves the range of an input. You get the full result and a warning that names the input. It is not a failure and it is never silent.

- Rust: the result prints `(warning: near_limit: z)`; the field `warning` holds it.
- Python: a `NearLimitWarning` (a `UserWarning`) names the input.
- Java: `warnings()` lists it and `System.Logger` logs it.
- R: a warning of class `near_limit` has the field `input`.
- JavaScript: the `warnings` array of the result holds it.
- C#: `Warnings` of the result holds it, and `ToString` shows `(warning: near_limit: z)`.

A nominal value outside the range is an error, as in the plain call.

Some formulas change at a place, for example where the curvature changes sign. When the nominal value is within 2 std_dev of such a corner, the result carries the warning and the larger of the possible ± is given.

## When an output is unavailable

If the formula jumps near your input, no ± is right. That output is unavailable, with a reason. The other outputs of the same call stay normal. A function with only one output gives an error. Move the nominal value away from the jump, or reduce the std_dev, and call again.

## Correlated inputs

By default the inputs are independent. If two inputs are linked, give the correlation matrix to the `_propagate` form of the function. The matrix is symmetric, with 1 on the diagonal. The variance of the result is the sum over all pairs of inputs of the slope of each, the std_dev of each and their correlation.

## The method is first order

The ± comes from the slope of the result at the nominal point. It is exact for a straight line and good for small std_dev. For a large std_dev or a strongly curved function, sample the inputs instead.

## Related

See the [function reference](../pages/functions.md#values-with-uncertainty) for the limits, corners and jumps of each function, and the [guide index](index.md).
