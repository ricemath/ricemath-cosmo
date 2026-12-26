# Methods: uncertain

Types and constructors for first-order linear uncertainty propagation (`_u` and `_propagate` functions across the crate). Nominal values are computed by the plain function so bits are preserved; gradients are computed in `f64` via forward-mode dual numbers (`Dual`) and implicit differentiation for inverse functions; correlated inputs use the Cholesky factor `L` of the checked symmetric positive-semidefinite correlation matrix `R` to compute `sigma = ||L^T (g * s)||_2` via `libm::hypot`.

## Measured::new
Packs a nominal value `value: T` and a standard deviation `std_dev: T` in the same unit. Checks `std_dev.is_finite() && std_dev >= 0`, returning `UncertainError::BadStdDev` otherwise; does not check the domain of `value`. Definition: a checked value-and-uncertainty record.

## Measured::exact
Packs `value: T` with `std_dev = 0`. No error. Definition: a record constructor.

## Measured::value
Returns the stored nominal value `self.value`. No error. Definition: a getter.

## Measured::std_dev
Returns the stored standard deviation `self.std_dev`. No error. Definition: a getter.

## MeasuredCosmology::exact
Wraps a checked `Cosmology<T>` with all eight coordinate standard deviations set to `0`. No error. Definition: a record constructor.

## MeasuredCosmology::new_u
Extracts nominal values and standard deviations from `h0`, `om0`, `ode0`, `dark_energy`, and `radiation`, constructs the nominal `Cosmology::new(...)` (propagating any `Error` as `UncertainError::Plain`), and stores the eight standard deviations `[h0, om0, ode0, t_cmb0, n_eff, w0, wa, 0]`. Definition: a measured-model constructor delegating to `Cosmology::new`.

## MeasuredCosmology::flat_u
Same as `MeasuredCosmology::new_u` for a flat model: constructs the nominal `Cosmology::flat(...)` and stores `[h0, om0, 0, t_cmb0, n_eff, w0, wa, 0]`. Definition: a measured-model constructor delegating to `Cosmology::flat`.
