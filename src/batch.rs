//! Batch Hubble functions with scalar-equivalent lanes and bounded stack storage.
//!
//! Batch length is independent of the oracle fixture grid. Calls may contain any
//! number of lanes, including more than [`BATCH_CHUNK`]; the final chunk may be short.

use crate::error::{check_z, value};
use crate::{Cosmology, DarkEnergy, Error, Float};
use core::fmt;

pub(crate) mod kernel;

/// Maximum number of lanes processed together on the stack.
///
/// This bounds temporary storage, not the length accepted by a batch call.
pub const BATCH_CHUNK: usize = 64;

/// A batch call could not start. Individual lane errors are written to the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// Input and output must have the same number of lanes.
    LengthMismatch {
        /// Number of redshifts.
        z: usize,
        /// Number of output lanes.
        out: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { z, out } => {
                write!(f, "batch length mismatch: z has {z} lanes, out has {out}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// Tells you which code path the batch functions use now: the plain scalar loop or a SIMD kernel.
///
/// The lane kernel currently in use.
///
/// # Usage
///
/// Use for diagnostics to identify the lane kernel selected for batch calls.
/// There are no inputs or units. The name depends on the runtime and build target;
/// use the batch functions to compute values rather than branching on this name.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::batch::batch_kernel;
/// assert!(!batch_kernel().is_empty());
/// ```
///
/// # How it fits
///
/// It names the kernel behind [`e_function_batch`] and
/// [`hubble_parameter_batch`].
///
/// # See also
///
/// [`e_function_batch`] computes expansion lanes; [`hubble_parameter_batch`] computes rates.
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
}

/// Computes the expansion ratio for a whole slice of redshifts in one call. Use it when you have
/// many redshifts.
///
/// Compute [`crate::e_function`] for each redshift, preserving its exact bits and errors.
///
/// # Usage
///
/// Use to evaluate dimensionless `E(z)` for many redshifts in one checked model `c`;
/// use [`crate::e_function`] for one redshift. Each `z` is dimensionless, finite and
/// at least 0; `out` must have the same length. Empty slices succeed, without allocation.
/// Inspect each output lane even when the call succeeds; invalid lanes do not stop others.
/// As for the scalar spec, validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// Returns [`BatchError::LengthMismatch`] before writing any output if lengths differ.
/// Each lane returns [`Error::InvalidInput`] for a NaN, infinite or negative redshift,
/// or [`Error::NoValue`] if `P(a)` is not positive or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, batch::e_function_batch};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// let mut out = [Ok(0.0); 2];
/// e_function_batch(&c, &[0.0, 3.0], &mut out)?;
/// assert_eq!(out, [Ok(1.0), Ok(8.0)]);
/// // A larger batch spans two full chunks and a short final chunk.
/// let mut out = [Ok(0.0); 150];
/// e_function_batch(&c, &[3.0; 150], &mut out)?;
/// assert_eq!(out, [Ok(8.0); 150]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # How it fits
///
/// It gives the same bits as [`e_function`](crate::e_function) for each redshift.
/// [`inv_e_function_batch`] gives the reciprocals.
///
/// Read more: [Friedmann equations](https://en.wikipedia.org/wiki/Friedmann_equations).
///
/// # See also
///
/// [`crate::e_function`] handles one redshift; [`inv_e_function_batch`] gives reciprocals;
/// [`hubble_parameter_batch`] gives km/s/Mpc; [`batch_kernel`] identifies the kernel.
///
/// # References
///
/// - Same method as `e_function`.
pub fn e_function_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(c, z, out, |y, p, e| {
        T::k_e_value(y, p, e);
        refill_overflowed(y, p, e, false);
    })
}

/// Computes the inverse expansion ratio for a whole slice of redshifts in one call. Use it when
/// you have many redshifts.
///
/// Compute [`crate::inv_e_function`] for each redshift with the same bits and errors.
///
/// # Usage
///
/// Use for dimensionless `1 / E(z)` at many redshifts in one checked model `c`;
/// use [`crate::inv_e_function`] for a single redshift, not an inverse redshift solver.
/// Each `z` is dimensionless, finite and at least 0; `out` must have the same length.
/// Empty slices succeed; underflow produces zero. Inspect individual lane errors.
/// Scalar validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// Returns [`BatchError::LengthMismatch`] before writing any output if lengths differ.
/// Each lane returns [`Error::InvalidInput`] for a NaN, infinite or negative redshift,
/// or [`Error::NoValue`] if `P(a)` is not positive or the reciprocal is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, batch::inv_e_function_batch};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// let mut out = [Ok(0.0)];
/// inv_e_function_batch(&c, &[3.0], &mut out)?;
/// assert_eq!(out, [Ok(0.125)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # How it fits
///
/// It gives the same bits as [`inv_e_function`](crate::inv_e_function) for each redshift.
/// [`e_function_batch`] gives the ratio itself.
///
/// Read more: [Friedmann equations](https://en.wikipedia.org/wiki/Friedmann_equations).
///
/// # See also
///
/// [`crate::inv_e_function`] handles one redshift; [`e_function_batch`] gives expansion;
/// [`hubble_parameter_batch`] gives km/s/Mpc.
///
/// # References
///
/// - Same method as `inv_e_function`.
pub fn inv_e_function_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(c, z, out, |y, p, e| {
        T::k_inv_e_value(y, p, e);
        refill_overflowed(y, p, e, true);
    })
}

/// Computes the Hubble parameter in km/s/Mpc for a whole slice of redshifts in one call. Use it
/// when you have many redshifts.
///
/// Compute [`crate::hubble_parameter`] in km/s/Mpc for each redshift, with identical bits
/// and errors. Empty slices succeed.
///
/// # Usage
///
/// Use for `H(z)` in km/s/Mpc at many dimensionless redshifts in checked model `c`;
/// use [`crate::hubble_parameter`] for one redshift or [`e_function_batch`] for `H/H0`.
/// Each `z` must be finite and at least 0; `out` must have the same length.
/// Empty slices succeed. Do not treat the output as SI inverse seconds;
/// inspect lane errors even after a successful call.
/// Scalar validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// Returns [`BatchError::LengthMismatch`] before writing any output if lengths differ.
/// Each lane returns [`Error::InvalidInput`] for a NaN, infinite or negative redshift,
/// or [`Error::NoValue`] if `P(a)` is not positive or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, batch::hubble_parameter_batch};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// let mut out = [Ok(0.0)];
/// hubble_parameter_batch(&c, &[3.0], &mut out)?;
/// assert_eq!(out, [Ok(560.0)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # How it fits
///
/// It gives the same bits as [`hubble_parameter`](crate::hubble_parameter) for each redshift.
/// [`e_function_batch`] gives the plain ratio.
///
/// Read more: [Hubble's law](https://en.wikipedia.org/wiki/Hubble%27s_law).
///
/// # See also
///
/// [`crate::hubble_parameter`] handles one redshift; [`e_function_batch`] gives `H/H0`;
/// [`batch_kernel`] identifies the kernel.
///
/// # References
///
/// - Same method as `hubble_parameter`.
pub fn hubble_parameter_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(c, z, out, |y, p, out| {
        T::k_hubble_value(c.h0(), y, p, out);
    })
}

/// Where `(1 + z)^2` overflows, the scalar functions form `E` as `((1 + z) sqrt(P)) (1 + z)`
/// (see `hubble.rs`); the same value is formed here so the bits stay equal to the scalar call.
fn refill_overflowed<T: Float>(y: &[T], p: &[T], e: &mut [T], inverse: bool) {
    for ((&y, &p), e) in y.iter().zip(p).zip(e) {
        if !(y * y).is_finite() && p > T::ZERO {
            let v = (y * p.sqrt()) * y;
            *e = if inverse { T::ONE / v } else { v };
        }
    }
}

fn run<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
    evaluate: impl Fn(&[T], &[T], &mut [T]),
) -> Result<(), BatchError> {
    if z.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            z: z.len(),
            out: out.len(),
        });
    }
    for (z, out) in z.chunks(BATCH_CHUNK).zip(out.chunks_mut(BATCH_CHUNK)) {
        let mut safe = [T::ZERO; BATCH_CHUNK];
        let mut y = [T::ZERO; BATCH_CHUNK];
        let mut a = [T::ZERO; BATCH_CHUNK];
        let mut term = [T::ZERO; BATCH_CHUNK];
        let mut p = [T::ZERO; BATCH_CHUNK];
        let mut values = [T::ZERO; BATCH_CHUNK];
        let (safe, _) = safe.split_at_mut(z.len());
        let (y, _) = y.split_at_mut(z.len());
        let (a, _) = a.split_at_mut(z.len());
        let (term, _) = term.split_at_mut(z.len());
        let (p, _) = p.split_at_mut(z.len());
        let (values, _) = values.split_at_mut(z.len());
        for ((&z, safe), out) in z.iter().zip(safe.iter_mut()).zip(out.iter_mut()) {
            *out = check_z(z).map(|()| T::ZERO);
            if out.is_ok() {
                *safe = z;
            }
        }
        T::k_scale(safe, y, a);
        if c.ode0() != T::ZERO {
            if matches!(c.dark_energy(), DarkEnergy::Lambda) {
                T::k_lambda_term(a, term);
            } else {
                for (&a, term) in a.iter().zip(term.iter_mut()) {
                    *term = c.dark_energy_term(a);
                }
            }
        }
        T::k_scaled_e2(c.or0(), c.om0(), c.ok0(), c.ode0(), a, term, p);
        evaluate(y, p, values);
        for ((out, &p), &v) in out.iter_mut().zip(p.iter()).zip(values.iter()) {
            *out = out.and_then(|_| {
                if p > T::ZERO {
                    value(v)
                } else {
                    Err(Error::NoValue {
                        reason: "E(z)^2 is not greater than 0 at this redshift",
                    })
                }
            });
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
