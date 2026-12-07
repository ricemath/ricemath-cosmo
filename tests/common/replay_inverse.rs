//! The replay of a function that returns the redshift of a value.

#[path = "pick.rs"]
mod pick;

use std::collections::HashMap;

use ricemath_cosmo::{Cosmology, Error, Float};

use super::check::{Report, eps, finish, within};
use super::fail::note;
use super::models::{Model, fld, models};
use super::num::num;
use super::opt::opt;
use super::table::Table;
use pick::pick;

/// Replays the rows of `function` of `inverse.tsv` through `f(id, model, value)`.
///
/// - Route O: `|y - z| <= k * eps * scale`; a row with `z` = `-` must give `NoValue`; a row
///   with scale 0 (value 0) must give exactly 0.
/// - Input checks, for each model of the rows: a value of NaN, inf or -inf must give
///   `InvalidInput` with the name `value`.
pub(crate) fn replay_inverse<T: Float, F: Fn(&str, &Cosmology<T>, T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>("inverse");
    let (cf, cm, cv) = (t.col("function"), t.col("model"), t.col("value"));
    let (cz, cs, ck) = (t.col("z"), t.col("scale"), t.col("k"));
    let models = models::<T>();
    let by_id: HashMap<&str, &Model<T>> = models.iter().map(|m| (m.id.as_str(), m)).collect();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut used: Vec<&str> = Vec::new();
    for r in t.rows.iter().filter(|r| fld(r, cf) == function) {
        let m = pick(&by_id, fld(r, cm));
        if !used.contains(&m.id.as_str()) {
            used.push(m.id.as_str());
        }
        let at = format!("{} {function} {} value={}", t.name, m.id, fld(r, cv));
        report.rows += 1;
        let got = f(&m.id, &m.cosmology, T::from_f64(num(fld(r, cv))));
        let Some(z) = opt(fld(r, cz)) else {
            report.error_rows += 1;
            if !matches!(got, Err(Error::NoValue { .. })) {
                failures.push(format!("{at}: expected NoValue, got {got:?}"));
            }
            continue;
        };
        match got {
            Ok(y) => {
                let unit = eps::<T>() * num(fld(r, cs));
                let (y, bound) = (y.to_f64(), num(fld(r, ck)) * unit);
                if unit > 0.0 {
                    report.worst = report.worst.max((y - z).abs() / unit);
                }
                if !within((y - z).abs(), bound) {
                    failures.push(format!(
                        "{at}: route O: got {y:e}, oracle {z:e}, error {:e}, bound {bound:e}",
                        (y - z).abs()
                    ));
                }
            }
            Err(err) => failures.push(format!("{at}: expected {z:e}, got the error {err:?}")),
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    for id in used {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let got = f(id, &pick(&by_id, id).cosmology, T::from_f64(bad));
            if !matches!(got, Err(Error::InvalidInput { name: "value", .. })) {
                failures.push(format!(
                    "{function} {id} value={bad}: expected InvalidInput value, got {got:?}"
                ));
            }
        }
    }
    finish(&t.name, &failures);
    note(&format!("{} {function}: {report:?}", t.name));
    report
}
