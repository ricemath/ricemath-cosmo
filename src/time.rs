//! The Hubble time, the lookback time and the age at a redshift.
//!
//! Status: planned. Row `LOOKBACK-TIME-AND-AGE` writes this module and its test file
//! `tests/time.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn hubble_time<T: Float>(c: &Cosmology<T>) -> T
//! pub fn lookback_time<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn age<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/lookback_time.yaml` | `hubble_time`, `lookback_time` | `values.tsv lookback_time` |
//! | `spec/age.yaml` | `age` | `values.tsv age` |
//!
//! Method (design points C6 and C7 of `PLAN.md`; keep the variables of integration, the
//! tolerance factors of the fixture rows were measured for them). With
//! `t_h = T::from_f64(HUBBLE_TIME_GYR_KM_S_MPC) / c.h0()` (this is `hubble_time`) and
//! `crate::integrate::integrate`:
//!
//! ```text
//! lookback_time = t_h * integrate(|x| { a = (-x).exp(); a * a / P(a).sqrt() }, 0, z.ln_1p())
//! age           = t_h * integrate(|s| { a = s * s; 2 * s * a / P(a).sqrt() }, 0, 1 / (1 + z).sqrt())
//! ```
//!
//! `P(a)` is `c.scaled_e2(a)`. An integrand returns `T::NAN` where `P(a)` is not greater than
//! 0 (the integration rule then returns `Error::NoValue`), as `comoving_integrand` of
//! `src/distance.rs` does. Each function first calls `crate::error::check_z(z)` and passes its
//! result through `crate::error::value`.
//!
//! `age` returns `Error::NoValue` before it integrates when the integral to `a = 0` has no
//! finite value: `c.or0() == 0`, `c.om0() == 0`, `c.ok0() <= 0`, and `c.ode0() == 0` or the
//! early equation of state (`-1` for Lambda, `w`, `w0 + wa`) is not greater than `-1`. The
//! variable `s = sqrt(a)` makes the integrand smooth at `s = 0` for a model with matter or
//! radiation, so the age needs no cut at a large redshift.
