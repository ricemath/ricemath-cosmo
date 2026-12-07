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
//! `models.rs`, `check.rs`, `values.rs`, `replay.rs`, `replay_inverse.rs`). A test file that
//! uses only some of them includes those files with `#[path]` in an inline `mod common`, so
//! its test crate compiles only what it uses. This module includes all of them.
//!
//! Items here are used by some test files and not by others, so dead-code warnings are
//! switched off for this module only.

#![cfg_attr(
    not(test),
    expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")
)]

mod check;
pub(crate) mod fail;
mod models;
mod num;
mod opt;
mod read;
mod replay;
mod replay_inverse;
mod table;
mod twins;
mod values;

use core::cmp::Ordering;
use std::collections::HashMap;

use ricemath_cosmo::{Cosmology, Error, Float};

use check::pick;
pub(crate) use check::{Report, eps, finish, within};
pub(crate) use fail::fail;
use fail::note;
pub(crate) use models::{Model, fld, models};
pub(crate) use num::num;
pub(crate) use table::Table;
use twins::twins;
use values::{ValueColumns, check_row, check_twin};

// The four helpers below are wrappers, not re-exports: a test file that does not call one of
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

/// `a == b` for `f64`, with the semantics of `==` (so `0.0` equals `-0.0`, NaN equals nothing).
fn exact(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}

/// Replays `models.tsv` through `make` (a test gives [`build`]).
///
/// - A row with an error name: `make` must return `InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` for `ogamma0`, `onu0` (scale: the
///   oracle value), `ode0` (scale `1 + om0 + or0`) and `ok0` (scale `1 + om0 + ode0 + or0`).
/// - Route P: a flat model has `ok0 == 0` exactly and `is_flat()`; a curved model keeps its
///   `ode0` input exactly; `or0 = ogamma0 + onu0`; the getters return the inputs.
pub(crate) fn replay_models<T: Float, F: Fn(&Table, &[String]) -> Result<Cosmology<T>, Error>>(
    make: F,
) -> Report {
    let t = Table::read::<T>("models");
    let col = |c: &str| t.col(c);
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in &t.rows {
        let at = format!("{} {}", t.name, fld(r, col("id")));
        report.rows += 1;
        let got = make(&t, r);
        let error = fld(r, col("error"));
        if error != "-" {
            report.error_rows += 1;
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == error) {
                failures.push(format!("{at}: expected InvalidInput {error}, got {got:?}"));
            }
            continue;
        }
        let c = match got {
            Ok(c) => c,
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        let k = num(fld(r, col("k")));
        let n = |c: &str| num(fld(r, col(c)));
        let (om0, or0) = (n("om0"), n("ogamma0") + n("onu0"));
        let checks = [
            ("ogamma0", c.ogamma0(), n("ogamma0"), n("ogamma0")),
            ("onu0", c.onu0(), n("onu0"), n("onu0")),
            ("ode0", c.ode0(), n("ode0_o"), 1.0 + om0 + or0),
            ("ok0", c.ok0(), n("ok0_o"), 1.0 + om0 + n("ode0_o") + or0),
        ];
        for (name, y, o, scale) in checks {
            let y = y.to_f64();
            if !within((y - o).abs(), k * e * scale) {
                failures.push(format!("{at}: route O: {name} = {y:e}, oracle {o:e}"));
            }
        }
        let flat = fld(r, col("kind")) == "flat";
        let same = |y: T, c: &str| exact(y.to_f64(), T::from_f64(n(c)).to_f64());
        let mut p = c.is_flat() == flat
            && same(c.h0(), "h0")
            && same(c.om0(), "om0")
            && same(c.radiation().t_cmb0, "t_cmb0")
            && same(c.radiation().n_eff, "n_eff")
            && exact(c.or0().to_f64(), (c.ogamma0() + c.onu0()).to_f64());
        p &= if flat {
            exact(c.ok0().to_f64(), 0.0)
        } else {
            same(c.ode0(), "ode0")
        };
        if !p {
            failures.push(format!(
                "{at}: route P: a getter or the flat rule is wrong: {c:?}"
            ));
        }
    }
    finish(&t.name, &failures);
    note(&format!("{}: {report:?}", t.name));
    report
}

/// Replays the rows of `function` (a function of the model only: the columns `z` and `z2`
/// are `-`) through `f(id, model)`. Routes O and X as [`replay`].
pub(crate) fn replay_model_only<T: Float, F: Fn(&str, &Cosmology<T>) -> T>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>("values");
    let c = ValueColumns::of(&t);
    let models = models::<T>();
    let by_id: HashMap<&str, &Model<T>> = models.iter().map(|m| (m.id.as_str(), m)).collect();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| fld(r, c.function) == function) {
        assert!(
            fld(r, c.z) == "-" && fld(r, c.z2) == "-",
            "{function} is not a function of the model only"
        );
        let m = pick(&by_id, fld(r, c.model));
        let at = format!("{} {function} {}", t.name, m.id);
        let got = Ok(f(&m.id, &m.cosmology));
        check_row(&at, r, &c, got, &mut report, &mut failures);
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    note(&format!("{} {function}: {report:?}", t.name));
    report
}

/// Replays the rows of `function` (a function of two redshifts, columns `z` and `z2`)
/// through `f(id, model, z1, z2)`.
///
/// - Routes O and X and the twin check of route P as [`replay`]. A row with scale 0
///   (`z1 = z2`) must give exactly 0.
/// - Input checks, for each model: `(-1, 1)` and `(NaN, 1)` must give `InvalidInput` with
///   the name `z1`; `(1, NaN)`, `(1, inf)` and `(2, 1)` (the order is wrong) the name `z2`.
pub(crate) fn replay_between<T: Float, F: Fn(&str, &Cosmology<T>, T, T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>("values");
    let c = ValueColumns::of(&t);
    let models = models::<T>();
    let by_id: HashMap<&str, &Model<T>> = models.iter().map(|m| (m.id.as_str(), m)).collect();
    let twins = twins::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| fld(r, c.function) == function) {
        assert!(
            fld(r, c.z) != "-" && fld(r, c.z2) != "-",
            "{function} is not a function of two redshifts"
        );
        let m = pick(&by_id, fld(r, c.model));
        let (z1, z2) = (
            T::from_f64(num(fld(r, c.z))),
            T::from_f64(num(fld(r, c.z2))),
        );
        let at = format!(
            "{} {function} {} z1={} z2={}",
            t.name,
            m.id,
            fld(r, c.z),
            fld(r, c.z2)
        );
        let got = f(&m.id, &m.cosmology, z1, z2);
        let Some((y, bound)) = check_row(&at, r, &c, got, &mut report, &mut failures) else {
            continue;
        };
        if let Some((twin, band)) = twins.get(m.id.as_str()) {
            let tm = pick(&by_id, twin);
            let yt = f(&tm.id, &tm.cosmology, z1, z2).map(Float::to_f64);
            let scale = band * num(fld(r, c.scale));
            check_twin(&at, y, yt, scale, bound, &mut report, &mut failures);
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    let bad = [
        (-1.0, 1.0, "z1"),
        (f64::NAN, 1.0, "z1"),
        (1.0, f64::NAN, "z2"),
        (1.0, f64::INFINITY, "z2"),
        (2.0, 1.0, "z2"),
    ];
    for m in &models {
        for (z1, z2, want) in bad {
            let got = f(&m.id, &m.cosmology, T::from_f64(z1), T::from_f64(z2));
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!(
                    "{function} {} ({z1}, {z2}): expected InvalidInput {want}, got {got:?}",
                    m.id
                ));
            }
        }
    }
    finish(&t.name, &failures);
    note(&format!("{} {function}: {report:?}", t.name));
    report
}
