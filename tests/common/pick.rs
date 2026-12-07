//! The lookup of a model by id, shared by the replay helpers.
//!
//! Each replay file that calls it includes it as its own child module (`#[path = "pick.rs"]`),
//! so a test crate that uses no replay of `values.tsv` or `inverse.tsv` does not compile it.

use std::collections::HashMap;

use super::super::fail::fail;
use super::super::models::Model;

/// The model with `id` in the map, or a stop with a message when there is none.
pub(crate) fn pick<'a, T>(by_id: &HashMap<&str, &'a Model<T>>, id: &str) -> &'a Model<T> {
    by_id
        .get(id)
        .copied()
        .unwrap_or_else(|| fail(&format!("no good model {id}")))
}
