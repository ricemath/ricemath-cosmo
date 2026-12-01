//! Batch Hubble functions with scalar-equivalent lanes and bounded stack storage.

use crate::error::{check_z, value};
use crate::{Cosmology, DarkEnergy, Error, Float};
use core::fmt;

pub(crate) mod kernel;

/// Maximum number of lanes processed together on the stack.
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

/// The lane kernel currently in use.
#[must_use]
pub fn batch_kernel() -> &'static str {
    crate::simd::kernel_name()
}

/// Compute [`crate::e_function`] for each redshift, preserving its exact bits and errors.
/// Empty slices succeed. Storage is bounded by [`BATCH_CHUNK`]; no allocation is used.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before writing any output if lengths differ.
/// Each output lane carries the errors documented by [`crate::e_function`].
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, batch::e_function_batch};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// let mut out = [Ok(0.0); 2];
/// e_function_batch(&c, &[0.0, 3.0], &mut out)?;
/// assert_eq!(out, [Ok(1.0), Ok(8.0)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn e_function_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(c, z, out, T::k_e_value)
}

/// Compute [`crate::inv_e_function`] for each redshift with the same bits and errors.
/// A result that underflows is zero. Empty slices succeed.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before writing any output if lengths differ.
/// Each output lane carries the errors documented by [`crate::inv_e_function`].
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, batch::inv_e_function_batch};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// let mut out = [Ok(0.0)];
/// inv_e_function_batch(&c, &[3.0], &mut out)?;
/// assert_eq!(out, [Ok(0.125)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn inv_e_function_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(c, z, out, T::k_inv_e_value)
}

/// Compute [`crate::hubble_parameter`] in km/s/Mpc for each redshift, with identical bits
/// and errors. Empty slices succeed.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before writing any output if lengths differ.
/// Each output lane carries the errors documented by [`crate::hubble_parameter`].
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, batch::hubble_parameter_batch};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// let mut out = [Ok(0.0)];
/// hubble_parameter_batch(&c, &[3.0], &mut out)?;
/// assert_eq!(out, [Ok(560.0)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn hubble_parameter_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(c, z, out, |y, p, out| {
        T::k_hubble_value(c.h0(), y, p, out);
    })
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
