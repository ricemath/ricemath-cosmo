//! A number field of a fixture row.

use super::fail::fail;

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| fail(&format!("bad number {field:?}: {e}")))
}
