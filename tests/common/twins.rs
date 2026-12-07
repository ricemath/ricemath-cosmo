//! The twin models of `models.tsv`, for the twin check of route P.

use std::collections::HashMap;

use ricemath_cosmo::Float;

use super::models::fld;
use super::num::num;
use super::table::Table;

/// For each good model of `models.tsv` (a row with no error) that has a twin: the id of the
/// model that gives nearly the same values, and the band of the fixture, by the model id.
pub(crate) fn twins<T: Float>() -> HashMap<String, (String, f64)> {
    let t = Table::read::<T>("models");
    let (id, twin, band, error) = (
        t.col("id"),
        t.col("twin"),
        t.col("twin_band"),
        t.col("error"),
    );
    t.rows
        .iter()
        .filter(|r| fld(r, error) == "-" && fld(r, twin) != "-")
        .map(|r| {
            let pair = (fld(r, twin).to_string(), num(fld(r, band)));
            (fld(r, id).to_string(), pair)
        })
        .collect()
}
