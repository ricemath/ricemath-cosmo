//! The checks and the report that every replay helper shares.
//!
//! The report and the bound checks are in `report.rs`, which this file includes, so a
//! test that needs only the report (`tests/model.rs`) includes `report.rs` alone.

use std::collections::HashMap;

use super::fail::fail;
use super::models::Model;

#[path = "report.rs"]
mod report;

pub(crate) use report::{Report, eps, finish, within};

/// The model with `id` in the map, or a stop with a message when there is none.
pub(crate) fn pick<'a, T>(by_id: &HashMap<&str, &'a Model<T>>, id: &str) -> &'a Model<T> {
    by_id
        .get(id)
        .copied()
        .unwrap_or_else(|| fail(&format!("no good model {id}")))
}
