//! The replay of a function of the model and one redshift.

#[path = "pick.rs"]
mod pick;

use std::collections::HashMap;

use ricemath_cosmo::{Cosmology, Error, Float};

use super::check::{Report, finish, within};
use super::fail::note;
use super::models::{Model, fld, models};
use super::num::num;
use super::table::Table;
use super::twins::twins;
use super::values::{ValueColumns, check_row, check_twin};
use pick::pick;

/// Replays every row of `function` (a function of the model and one redshift) through
/// `f(id, model, z)`.
///
/// - Route O: `|y - o| <= k * eps * scale`; a row with `o` = `-` must give `NoValue`.
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up` or `down`): over the rows of a model in the order of the
///   file (rising z), no step against the direction larger than `2 * k * eps * scale` (the
///   larger bound of the two rows).
/// - Route P, twin model (`models.tsv`): `|y - y_twin| <= twin_band * scale + 2 * k * eps *
///   scale`, where `y_twin` is `f` of the twin model at the same redshift (when it has a value).
/// - Input checks: for each model, z in {-0.001, -1, NaN, inf, -inf} must give
///   `InvalidInput` with the name `z`.
pub(crate) fn replay<T: Float, F: Fn(&str, &Cosmology<T>, T) -> Result<T, Error>>(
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
    let mut last: HashMap<&str, (f64, f64)> = HashMap::new();
    for r in t.rows.iter().filter(|r| fld(r, c.function) == function) {
        assert!(
            fld(r, c.z) != "-" && fld(r, c.z2) == "-",
            "{function} is not a function of one redshift"
        );
        let m = pick(&by_id, fld(r, c.model));
        let z = T::from_f64(num(fld(r, c.z)));
        let at = format!("{} {function} {} z={}", t.name, m.id, fld(r, c.z));
        let got = f(&m.id, &m.cosmology, z);
        let Some((y, bound)) = check_row(&at, r, &c, got, &mut report, &mut failures) else {
            continue;
        };
        let direction = fld(r, c.mono);
        if direction != "-" {
            if let Some(&(py, pb)) = last.get(m.id.as_str()) {
                report.mono_steps += 1;
                let step = if direction == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {direction}: {py:e} then {y:e}"));
                }
            }
            last.insert(m.id.as_str(), (y, bound));
        }
        if let Some((twin, band)) = twins.get(m.id.as_str()) {
            let tm = pick(&by_id, twin);
            let yt = f(&tm.id, &tm.cosmology, z).map(Float::to_f64);
            let scale = band * num(fld(r, c.scale));
            check_twin(&at, y, yt, scale, bound, &mut report, &mut failures);
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    for m in &models {
        for bad in [-1e-3, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let got = f(&m.id, &m.cosmology, T::from_f64(bad));
            if !matches!(got, Err(Error::InvalidInput { name: "z", .. })) {
                failures.push(format!(
                    "{function} {} z={bad}: expected InvalidInput z, got {got:?}",
                    m.id
                ));
            }
        }
    }
    finish(&t.name, &failures);
    note(&format!("{} {function}: {report:?}", t.name));
    report
}
