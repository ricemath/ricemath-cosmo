//! Fitted last-scattering and baryon-drag redshifts from physical densities.
//!
//! These empirical fits assume the standard recombination history of their sources.
//! Hu and Sugiyama fix the CMB temperature to 2.726 K, neutrino radiation fraction
//! to 0.405, and helium mass fraction to about 0.23 (Appendix E introduction).
//! They are approximations to that physics, not recombination solvers. The inputs
//! are dimensionless `omega_b_h2 = Omega_b h^2` and `omega_m_h2 = Omega_m h^2`,
//! including baryons in total matter, with `h = H0 / (100 km/s/Mpc)`.

use crate::error::value;
use crate::{Error, Float};

fn check_densities<T: Float>(wb: T, wm: T, matter_max: f64) -> Result<(), Error> {
    if !wb.is_finite() || wb < T::from_f64(0.0025) || wb > T::from_f64(0.25) {
        return Err(Error::InvalidInput {
            name: "omega_b_h2",
            reason: "must be finite and in [0.0025, 0.25]",
        });
    }
    if !wm.is_finite() || wm < T::from_f64(0.025) || wm > T::from_f64(matter_max) {
        return Err(Error::InvalidInput {
            name: "omega_m_h2",
            reason: "must be finite and within the fit's documented matter range",
        });
    }
    if wb > wm {
        return Err(Error::InvalidInput {
            name: "omega_b_h2",
            reason: "baryon density must not exceed total matter density",
        });
    }
    Ok(())
}

/// Returns the dimensionless last-scattering redshift from the HS96 fit.
///
/// # Usage
/// Call `recombination_redshift_hs96(omega_b_h2, omega_m_h2)` with dimensionless
/// physical densities. The inclusive ranges are `0.0025 <= omega_b_h2 <= 0.25`
/// and `0.025 <= omega_m_h2 <= 0.64`, with baryons no greater than total matter.
/// Bounds are rounded to the caller's type. There are no integration options.
/// Hu and Sugiyama, *Small Scale Cosmological Perturbations: An Analytic Approach*,
/// Appendix E, equation (E–1), supplies every coefficient below (`read: direct`).
/// Its Appendix E describes percent-level fits under the fixed assumptions in
/// the module documentation; floating-point accuracy is distinct from fit accuracy.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite or out-of-range density, or
/// baryons exceeding total matter. Checks baryon range, matter range, then ordering.
///
/// # Examples
/// ```
/// use ricemath_cosmo::recombination_redshift_hs96;
/// let z = recombination_redshift_hs96(0.0224_f64, 0.143)?;
/// assert!(z > 1000.0 && z < 1200.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # See also
/// [`drag_redshift_eh98`] and [`crate::transverse::sound_horizon`].
pub fn recombination_redshift_hs96<T: Float>(omega_b_h2: T, omega_m_h2: T) -> Result<T, Error> {
    check_densities(omega_b_h2, omega_m_h2, 0.64)?;
    // HS96 equation (E–1), read directly; all coefficients are dimensionless.
    let g1 = T::from_f64(0.0783) * omega_b_h2.powf(T::from_f64(-0.238))
        / (T::ONE + T::from_f64(39.5) * omega_b_h2.powf(T::from_f64(0.763)));
    let g2 = T::from_f64(0.560) / (T::ONE + T::from_f64(21.1) * omega_b_h2.powf(T::from_f64(1.81)));
    value(
        T::from_f64(1048.0)
            * (T::ONE + T::from_f64(0.00124) * omega_b_h2.powf(T::from_f64(-0.738)))
            * (T::ONE + g1 * omega_m_h2.powf(g2)),
    )
}

/// Returns the dimensionless baryon-drag redshift from the EH98 fit.
///
/// # Usage
/// Call `drag_redshift_eh98(omega_b_h2, omega_m_h2)` with dimensionless physical
/// densities. The inclusive API range is `0.0025 <= omega_b_h2 <= 0.25` and
/// `0.025 <= omega_m_h2 <= 0.25`, with baryons no greater than total matter.
/// Bounds are rounded to the caller's type. There are no integration options.
/// Eisenstein and Hu, *Baryonic Features in the Matter Transfer Function*,
/// equation (4), supplies every coefficient below (`read: direct`). This uses
/// their 1291 normalization, rather than the 1345 of HS96 equation (E–2).
/// The API conservatively intersects the HS96 Appendix E density range with
/// EH98 section 3.3's transfer-function matter range. That section does not give
/// a separate accuracy guarantee for the drag redshift. The fixed recombination
/// assumptions in the module documentation apply; this is an empirical estimate.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite or out-of-range density, or
/// baryons exceeding total matter. Checks baryon range, matter range, then ordering.
///
/// # Examples
/// ```
/// use ricemath_cosmo::drag_redshift_eh98;
/// let z = drag_redshift_eh98(0.0224_f32, 0.143)?;
/// assert!(z > 900.0 && z < 1100.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # See also
/// [`recombination_redshift_hs96`] and [`crate::transverse::sound_horizon`].
pub fn drag_redshift_eh98<T: Float>(omega_b_h2: T, omega_m_h2: T) -> Result<T, Error> {
    check_densities(omega_b_h2, omega_m_h2, 0.25)?;
    // EH98 equation (4), read directly; all coefficients are dimensionless.
    let b1 = T::from_f64(0.313)
        * omega_m_h2.powf(T::from_f64(-0.419))
        * (T::ONE + T::from_f64(0.607) * omega_m_h2.powf(T::from_f64(0.674)));
    let b2 = T::from_f64(0.238) * omega_m_h2.powf(T::from_f64(0.223));
    value(
        T::from_f64(1291.0) * omega_m_h2.powf(T::from_f64(0.251))
            / (T::ONE + T::from_f64(0.659) * omega_m_h2.powf(T::from_f64(0.828)))
            * (T::ONE + b1 * omega_b_h2.powf(b2)),
    )
}
