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
//! Items here are used by some test files and not by others, so dead-code warnings are
//! switched off for this module only.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]

use core::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};

/// Stops the test with `message`: writes it to stderr and unwinds with it as the payload, so
/// a test that expects a panic with this text still matches.
pub(crate) fn fail(message: &str) -> ! {
    note(message);
    std::panic::resume_unwind(Box::new(message.to_string()))
}

/// The field `i` of a row, or a stop with a message when the row is too short.
pub(crate) fn fld(r: &[String], i: usize) -> &str {
    r.get(i)
        .map_or_else(|| fail(&format!("row {r:?} has no field {i}")), String::as_str)
}

/// `a == b` for `f64`, with the semantics of `==` (so `0.0` equals `-0.0`, NaN equals nothing).
fn exact(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/<base>.tsv` (f64) or `<base>_f32.tsv` (f32).
    pub(crate) fn read<T: Float>(base: &str) -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file(&format!("{base}.tsv"))
        } else {
            Self::read_file(&format!("{base}_f32.tsv"))
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| fail(&format!("{name}: no column line")))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| fail(&format!("{}: no column {column}", self.name)))
    }
}

/// Writes one line of a replay report to stderr.
fn note(line: &str) {
    use std::io::Write as _;
    writeln!(std::io::stderr(), "{line}").ok();
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| fail(&format!("bad number {field:?}: {e}")))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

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

/// The model of one row of `models.tsv`, made by the constructor that the row names
/// (`flat`: [`Cosmology::flat`]; `curved`: [`Cosmology::new`]).
pub(crate) fn build<T: Float>(t: &Table, r: &[String]) -> Result<Cosmology<T>, Error> {
    let g = |column: &str| T::from_f64(num(fld(r, t.col(column))));
    let dark_energy = match fld(r, t.col("de")) {
        "lambda" => DarkEnergy::Lambda,
        "w" => DarkEnergy::ConstantW { w: g("w0") },
        "w0wa" => DarkEnergy::W0Wa {
            w0: g("w0"),
            wa: g("wa"),
        },
        other => fail(&format!("{}: unknown dark energy {other}", t.name)),
    };
    let radiation = Radiation::new(g("t_cmb0"), g("n_eff"));
    match fld(r, t.col("kind")) {
        "flat" => Cosmology::flat(g("h0"), g("om0"), dark_energy, radiation),
        "curved" => Cosmology::new(g("h0"), g("om0"), g("ode0"), dark_energy, radiation),
        other => fail(&format!("{}: unknown kind {other}", t.name)),
    }
}

/// One good model of `models.tsv`.
pub(crate) struct Model<T> {
    pub(crate) id: String,
    pub(crate) cosmology: Cosmology<T>,
    /// The id of the model that gives nearly the same values, and the band of the fixture.
    pub(crate) twin: Option<(String, f64)>,
}

/// The model with `id` in the map, or a stop with a message when there is none.
fn pick<'a, T>(by_id: &HashMap<&str, &'a Model<T>>, id: &str) -> &'a Model<T> {
    by_id
        .get(id)
        .copied()
        .unwrap_or_else(|| fail(&format!("no good model {id}")))
}

/// The good models of `models.tsv` (the rows with no error), in the order of the file.
pub(crate) fn models<T: Float>() -> Vec<Model<T>> {
    let t = Table::read::<T>("models");
    let (id, twin, band, error) = (
        t.col("id"),
        t.col("twin"),
        t.col("twin_band"),
        t.col("error"),
    );
    t.rows
        .iter()
        .filter(|r| fld(r, error) == "-")
        .map(|r| Model {
            id: fld(r, id).to_string(),
            cosmology: build(&t, r)
                .unwrap_or_else(|e| fail(&format!("{}: model {}: {e}", t.name, fld(r, id)))),
            twin: (fld(r, twin) != "-").then(|| (fld(r, twin).to_string(), num(fld(r, band)))),
        })
        .collect()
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

/// The columns of `values.tsv` that the replays of function values share.
struct ValueColumns {
    function: usize,
    model: usize,
    z: usize,
    z2: usize,
    o: usize,
    scale: usize,
    k: usize,
    x: usize,
    mono: usize,
}

impl ValueColumns {
    fn of(t: &Table) -> Self {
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
fn check_row<T: Float>(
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
fn check_twin(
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
        if let Some((twin, band)) = &m.twin {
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
        if let Some((twin, band)) = &m.twin {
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
