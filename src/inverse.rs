//! The redshift at which a distance has a given value, and the private bracketing solver.
//!
//! Status: planned. Row `REDSHIFT-FROM-DISTANCE` writes this module and its test file
//! `tests/inverse.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn redshift_at_comoving_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! pub fn redshift_at_luminosity_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! pub fn redshift_at_distance_modulus<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/redshift_at_distance.yaml` | `redshift_at_comoving_distance`, `redshift_at_luminosity_distance`, `redshift_at_distance_modulus` | `inverse.tsv redshift_at_comoving_distance` |
//!
//! Method (design point C10 of `PLAN.md`). The row writes one crate-internal solver and
//! three public functions that use it:
//!
//! ```text
//! pub(crate) fn solve_rising<T: Float, F: Fn(T) -> Result<T, Error>>(f: F, target: T) -> Result<T, Error>
//! ```
//!
//! `solve_rising` returns the redshift `z >= 0` with `f(z) = target` for a function that
//! rises with `z`. Its rule, in this order:
//!
//! 1. `f0 = f(0)?`. `target < f0`: `Error::NoValue`. `target == f0`: return 0.
//! 2. Bracket: `lo = 0`, `hi = 1`. While `f(hi)? < target`: when `hi` is `1e12` (the search
//!    limit), return `Error::NoValue` (no redshift up to the limit has the value); else
//!    `lo = hi` and `hi` becomes the smaller of `4 * hi + 3` and `1e12` (so `1 + hi` grows by
//!    the factor 4).
//! 3. Refine the bracket `lo..hi` with a method that never leaves it (bisection in
//!    `x = ln(1 + z)`, with a secant step of the Illinois rule when that step is inside the
//!    bracket). Stop when `f(z) == target`, when `hi - lo <= 2 * EPSILON * hi`, or when the
//!    new point is not inside the bracket (rounding); return the end whose value is nearer to
//!    `target`. After 200 steps: `Error::NoConvergence`.
//! 4. An error of `f` passes through unchanged.
//!
//! ```text
//! redshift_at_comoving_distance   = solve_rising(|z| comoving_distance(c, z), value)
//! redshift_at_luminosity_distance = solve_rising(|z| luminosity_distance(c, z), value)
//! redshift_at_distance_modulus    = redshift_at_luminosity_distance(c, d),
//!                                   d = T::from_f64(10.0).powf((value - 25) / 5)
//! ```
//!
//! Input checks first: `value` finite and at least 0 for the two distances, `value` finite
//! for the modulus (`InvalidInput` with the name `"value"`). `redshift_at_distance_modulus`
//! returns `Error::NoValue` when `d` is not a finite value of the type. The solver uses no
//! allocation and no other crate. A closed model whose luminosity distance does not rise with
//! `z` up to the answer is outside the contract of the function.
