//! The fixture file of the float type `T`.

use ricemath_cosmo::Float;

use super::table::Table;

impl Table {
    /// Reads `tests/fixtures/<base>.tsv` (f64) or `<base>_f32.tsv` (f32).
    pub(crate) fn read<T: Float>(base: &str) -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file(&format!("{base}.tsv"))
        } else {
            Self::read_file(&format!("{base}_f32.tsv"))
        }
    }
}
