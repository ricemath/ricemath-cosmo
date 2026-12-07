//! The checks and the report that every replay helper shares.

use std::collections::HashMap;

use ricemath_cosmo::Float;

use super::fail::fail;
use super::models::Model;

/// `err <= bound` (false for NaN): the form of every bound check of the helpers.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The model with `id` in the map, or a stop with a message when there is none.
pub(crate) fn pick<'a, T>(by_id: &HashMap<&str, &'a Model<T>>, id: &str) -> &'a Model<T> {
    by_id
        .get(id)
        .copied()
        .unwrap_or_else(|| fail(&format!("no good model {id}")))
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue`, or the named `InvalidInput` of `models.tsv`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The steps of the monotonic check.
    pub(crate) mono_steps: usize,
    /// The rows compared with the twin model.
    pub(crate) twin_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}
