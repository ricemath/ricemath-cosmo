//! The replay of a function of two redshifts against `tests/fixtures/values.tsv`.

use std::collections::HashMap;

use ricemath_cosmo::{Cosmology, Error, Float};

use super::check::{Report, finish, pick};
use super::fail::note;
use super::models::{Model, fld, models};
use super::num::num;
use super::table::Table;
use super::twins::twins;
use super::values::{ValueColumns, check_row, check_twin};

/// Replays the rows of `function` (a function of two redshifts, columns `z` and `z2`)
/// through `f(id, model, z1, z2)`.
///
/// - Routes O and X and the twin check of route P as `common::replay`. A row with scale 0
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
