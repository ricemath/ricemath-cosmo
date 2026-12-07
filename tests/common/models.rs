//! The good models of `models.tsv`, and the field of a row.

use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};

use super::fail::fail;
use super::num::num;
use super::table::Table;

/// The field `i` of a row, or a stop with a message when the row is too short.
pub(crate) fn fld(r: &[String], i: usize) -> &str {
    r.get(i).map_or_else(
        || fail(&format!("row {r:?} has no field {i}")),
        String::as_str,
    )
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
