//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! - [`replay_models`]: the constructors against `tests/fixtures/models.tsv`.
//! - [`replay`]: a function of the model and one redshift against `values.tsv`.
//! - [`replay_model_only`]: a function of the model only (`hubble_distance`, `hubble_time`).
//! - [`replay_between`]: a function of two redshifts.
//! - [`replay_inverse`]: a function that returns the redshift of a value (`inverse.tsv`).
//!
//! Each file has an `_f32` twin; a helper reads the file of the type `T`. The rules of the
//! routes O, X and P are written in the header of each fixture file and in the doc of each
//! helper. A helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/replay_guard.rs` proves that the helpers reject wrong
//! results.
//!
//! A function under test is given as a closure whose first argument is the id of the model
//! (a test of a function of the crate ignores it: `|_, c, z| e_function(c, z)`).
//!
//! The helpers live in submodules (`fail.rs`, `table.rs`, `read.rs`, `num.rs`, `opt.rs`,
//! `models.rs`, `check.rs`, `values.rs`, `replay.rs`, `replay_inverse.rs`,
//! `replay_models.rs`, `replay_model_only.rs`, `replay_between.rs`). A test file that
//! uses only some of them includes those files with `#[path]` in an inline `mod common`, so
//! its test crate compiles only what it uses. This module includes all of them.
//!
//! Items here are used by some test files and not by others, so dead-code warnings are
//! switched off for this module only.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "each test crate includes this module and uses a different subset of its items; removing it makes clippy fail in every crate that skips some helpers, so it stays"
    )
)]

mod check;
pub(crate) mod fail;
mod models;
mod num;
mod opt;
mod read;
mod replay;
mod replay_between;
mod replay_inverse;
mod replay_model_only;
mod replay_models;
mod table;
mod twins;
mod values;

use ricemath_cosmo::{Cosmology, Error, Float};

pub(crate) use check::{Report, eps, finish, within};
pub(crate) use models::{Model, fld, models};
pub(crate) use num::num;
pub(crate) use table::Table;

// The helpers below are wrappers, not re-exports: a test file that does not call one of
// them then gets a dead-code finding (which its `mod common;` attribute expects), not an
// unused-import finding.

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    opt::opt(field)
}

/// The model of one row of `models.tsv`, made by the constructor that the row names.
pub(crate) fn build<T: Float>(t: &Table, r: &[String]) -> Result<Cosmology<T>, Error> {
    models::build(t, r)
}

/// Replays every row of `function` (a function of the model and one redshift); see
/// [`replay::replay`].
pub(crate) fn replay<T: Float, F: Fn(&str, &Cosmology<T>, T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    replay::replay(function, f)
}

/// Replays the rows of `function` of `inverse.tsv`; see [`replay_inverse::replay_inverse`].
pub(crate) fn replay_inverse<T: Float, F: Fn(&str, &Cosmology<T>, T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    replay_inverse::replay_inverse(function, f)
}

/// Replays `models.tsv` through `make` (a test gives [`build`]); see
/// [`replay_models::replay_models`].
pub(crate) fn replay_models<T: Float, F: Fn(&Table, &[String]) -> Result<Cosmology<T>, Error>>(
    make: F,
) -> Report {
    replay_models::replay_models(make)
}

/// Replays the rows of `function` (a function of the model only); see
/// [`replay_model_only::replay_model_only`].
pub(crate) fn replay_model_only<T: Float, F: Fn(&str, &Cosmology<T>) -> T>(
    function: &str,
    f: F,
) -> Report {
    replay_model_only::replay_model_only(function, f)
}

/// Replays the rows of `function` (a function of two redshifts); see
/// [`replay_between::replay_between`].
pub(crate) fn replay_between<T: Float, F: Fn(&str, &Cosmology<T>, T, T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    replay_between::replay_between(function, f)
}
