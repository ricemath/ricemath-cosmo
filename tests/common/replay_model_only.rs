//! The replay of a function of the model only against `tests/fixtures/values.tsv`.

#[path = "pick.rs"]
mod pick;

use std::collections::HashMap;

use ricemath_cosmo::{Cosmology, Float};

use super::fail::note;
use super::values::{ValueColumns, check_row};
use super::{Model, Report, Table, finish, fld, models};
use pick::pick;

/// Replays the rows of `function` (a function of the model only: the columns `z` and `z2`
/// are `-`) through `f(id, model)`. Routes O and X as `common::replay`.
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
