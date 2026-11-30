//! The comoving volume to a redshift and the differential comoving volume.
//!
//! Status: planned. Row `COMOVING-VOLUME` writes this module and its test file
//! `tests/volume.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn differential_comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/comoving_volume.yaml` | `comoving_volume`, `differential_comoving_volume` | `values.tsv comoving_volume` |
//!
//! Method (design point C8 of `PLAN.md`; keep the form, the tolerance factors of the fixture
//! rows were measured for it). With `d_h = c.hubble_distance_mpc()`, `x = chi(c, z)` of
//! `src/distance.rs` and `v = 4 * c.ok0() * x * x`:
//!
//! ```text
//! comoving_volume              = 4 * PI / 3 * d * d * d * g(v),  d = d_h * x     (whole sky)
//! differential_comoving_volume = d_h * m * m * (1 / e),  m = d_h * transverse_ratio(c, z),
//!                                e = y * y * P(1 / y).sqrt(),  y = 1 + z         (per unit z, per steradian)
//! g(v) = 6 * (sinh(t) / t - 1) / v,  t = sqrt(v)       for v > 4
//!      = 6 * (sin(t) / t - 1) / v,   t = sqrt(-v)      for v < -4; NoValue when t >= 2 * PI
//!      = 1 + v / 20 + v^2 / 840 + ...                  for |v| <= 4
//! ```
//!
//! The series of `g`: `term_0 = 1`, `term_(n+1) = term_n * v / ((2n + 4) (2n + 5))`; add the
//! terms until `|term| <= 0.25 * EPSILON * |sum|` (at most 40 terms). The usual closed forms
//! of the volume of a curved model cancel near zero curvature; this form does not, and it is
//! continuous at `ok0 = 0`, where `g = 1` gives the flat volume `(4 PI / 3) D_C^3`. Each
//! function first calls `crate::error::check_z(z)`, returns `Error::NoValue` when `P` is not
//! greater than 0, and passes its result through `crate::error::value`.
