//! The replay of the constructors against `tests/fixtures/models.tsv`.

use core::cmp::Ordering;

use ricemath_cosmo::{Cosmology, Error, Float};

use super::check::{Report, eps, finish, within};
use super::fail::note;
use super::models::fld;
use super::num::num;
use super::table::Table;

/// `a == b` for `f64`, with the semantics of `==` (so `0.0` equals `-0.0`, NaN equals nothing).
fn exact(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}

/// Replays `models.tsv` through `make` (a test gives `common::build`).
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

