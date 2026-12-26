//! An optional number field of a fixture row.

use super::num::num;

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}
