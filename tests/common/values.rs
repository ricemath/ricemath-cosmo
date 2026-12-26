//! The columns and the row checks of the replays of `values.tsv`.

use ricemath_cosmo::{Error, Float};

use super::check::{Report, eps, within};
use super::models::fld;
use super::num::num;
use super::opt::opt;
use super::table::Table;

/// The columns of `values.tsv` that the replays of function values share.
pub(crate) struct ValueColumns {
    pub(crate) function: usize,
    pub(crate) model: usize,
    pub(crate) z: usize,
    pub(crate) z2: usize,
    pub(crate) o: usize,
    pub(crate) scale: usize,
    pub(crate) k: usize,
    pub(crate) x: usize,
    pub(crate) mono: usize,
}

impl ValueColumns {
    /// The column indexes of `t`.
    pub(crate) fn of(t: &Table) -> Self {
        Self {
            function: t.col("function"),
            model: t.col("model"),
            z: t.col("z"),
            z2: t.col("z2"),
            o: t.col("o"),
            scale: t.col("scale"),
            k: t.col("k"),
            x: t.col("x"),
            mono: t.col("mono"),
        }
    }
}

/// The checks of the routes O and X of one row. Returns `(y, bound)` of a row with a value
/// that the function also gave, else none.
pub(crate) fn check_row<T: Float>(
    at: &str,
    r: &[String],
    c: &ValueColumns,
    got: Result<T, Error>,
    report: &mut Report,
    failures: &mut Vec<String>,
) -> Option<(f64, f64)> {
    report.rows += 1;
    let Some(o) = opt(fld(r, c.o)) else {
        report.error_rows += 1;
        if !matches!(got, Err(Error::NoValue { .. })) {
            failures.push(format!("{at}: expected NoValue, got {got:?}"));
        }
        return None;
    };
    let y = match got {
        Ok(y) => y.to_f64(),
        Err(err) => {
            failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
            return None;
        }
    };
    let unit = eps::<T>() * num(fld(r, c.scale));
    let bound = num(fld(r, c.k)) * unit;
    if unit > 0.0 {
        report.worst = report.worst.max((y - o).abs() / unit);
    }
    if !within((y - o).abs(), bound) {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
            (y - o).abs()
        ));
    }
    if let Some(x) = opt(fld(r, c.x)) {
        report.x_rows += 1;
        if !within((y - x).abs(), bound + (x - o).abs()) {
            failures.push(format!("{at}: route X: got {y:e}, scipy {x:e}"));
        }
    }
    Some((y, bound))
}

/// The twin check of route P: `|y - y_twin| <= band * scale + 2 * bound`.
pub(crate) fn check_twin(
    at: &str,
    y: f64,
    twin: Result<f64, Error>,
    band_scale: f64,
    bound: f64,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    if let Ok(yt) = twin {
        report.twin_rows += 1;
        if !within((y - yt).abs(), band_scale + 2.0 * bound) {
            failures.push(format!(
                "{at}: route P: got {y:e}, the twin model gives {yt:e}"
            ));
        }
    }
}
