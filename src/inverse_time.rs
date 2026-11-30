//! The redshift at which the lookback time or the age has a given value.
//!
//! Status: planned. Row `REDSHIFT-FROM-TIME` writes this module and its test file
//! `tests/inverse_time.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn redshift_at_lookback_time<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! pub fn redshift_at_age<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/redshift_at_time.yaml` | `redshift_at_lookback_time`, `redshift_at_age` | `inverse.tsv redshift_at_lookback_time` |
//!
//! Method (design point C10 of `PLAN.md`), with `crate::inverse::solve_rising` and the
//! functions of `src/time.rs`:
//!
//! ```text
//! redshift_at_lookback_time = solve_rising(|z| lookback_time(c, z), value)
//! redshift_at_age           = solve_rising(|z| age(c, z).map(|t| -t), -value)
//! ```
//!
//! The age falls with `z`, so the solver gets its negative. Input checks first: `value` finite
//! and at least 0 for the lookback time, finite and greater than 0 for the age
//! (`InvalidInput` with the name `"value"`). A lookback time at or above the age of the model
//! today, and an age above the age today, have no redshift at or above 0: `Error::NoValue`
//! (rule 1 or rule 2 of the solver).
