//! Fitted last-scattering and baryon-drag redshifts from physical densities.
//!
//! These empirical fits assume the standard recombination history of their sources.
//! Hu and Sugiyama fix the CMB temperature to 2.726 K, neutrino radiation fraction
//! to 0.405, and helium mass fraction to about 0.23 (Appendix E introduction).
//! They are approximations to that physics, not recombination solvers. The inputs
//! are dimensionless `baryon_h2 = Omega_b h^2` and `matter_h2 = Omega_m h^2`,
//! including baryons in total matter, with `h = H0 / (100 km/s/Mpc)`.

use crate::error::value;
use crate::{Error, Float};

fn check_densities<T: Float>(wb: T, wm: T, matter_max: f64) -> Result<(), Error> {
    if !wb.is_finite() || wb < T::from_f64(0.0025) || wb > T::from_f64(0.25) {
        return Err(Error::InvalidInput {
            name: "baryon_h2",
            reason: "must be finite and in [0.0025, 0.25]",
        });
    }
    if !wm.is_finite() || wm < T::from_f64(0.025) || wm > T::from_f64(matter_max) {
        return Err(Error::InvalidInput {
            name: "matter_h2",
            reason: "must be finite and within the fit's documented matter range",
        });
    }
    if wb > wm {
        return Err(Error::InvalidInput {
            name: "baryon_h2",
            reason: "baryon density must not exceed total matter density",
        });
    }
    Ok(())
}

/// Estimates when the oldest freely travelling light was last scattered.
///
/// Returns the dimensionless last-scattering redshift from the HS96 fit.
///
/// # Usage
/// Call `recombination_redshift_hs96(baryon_h2, matter_h2)` with dimensionless
/// physical densities. The inclusive ranges are `0.0025 <= baryon_h2 <= 0.25`
/// and `0.025 <= matter_h2 <= 0.64`, with baryons no greater than total matter.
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
/// use ricemath_cosmo::recombination::recombination_redshift_hs96;
/// let z = recombination_redshift_hs96(0.0224_f64, 0.143)?;
/// assert!(z > 1000.0 && z < 1200.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # How it fits
///
/// [`drag_redshift_eh98`] gives the redshift when
/// matter stops being dragged by light. The two redshifts are close but not the same.
///
/// Read more: [recombination](https://en.wikipedia.org/wiki/Recombination_(cosmology)).
///
/// # See also
/// [`drag_redshift_eh98`] and [`crate::transverse::sound_horizon`].
///
/// # References
///
/// - Method: `docs/methods/recombination.md#recombination_redshift_hs96`
/// - Hu (1996), formula, locator: Appendix E, Eq. (E-1); read directly.
pub fn recombination_redshift_hs96<T: Float>(baryon_h2: T, matter_h2: T) -> Result<T, Error> {
    check_densities(baryon_h2, matter_h2, 0.64)?;
    // HS96 equation (E–1), read directly; all coefficients are dimensionless.
    let g1 = T::from_f64(0.0783) * baryon_h2.powf(T::from_f64(-0.238))
        / (T::ONE + T::from_f64(39.5) * baryon_h2.powf(T::from_f64(0.763)));
    let g2 = T::from_f64(0.560) / (T::ONE + T::from_f64(21.1) * baryon_h2.powf(T::from_f64(1.81)));
    value(
        T::from_f64(1048.0)
            * (T::ONE + T::from_f64(0.00124) * baryon_h2.powf(T::from_f64(-0.738)))
            * (T::ONE + g1 * matter_h2.powf(g2)),
    )
}

/// Estimates when matter stops being dragged along by light.
///
/// Returns the dimensionless baryon-drag redshift from the EH98 fit.
///
/// # Usage
/// Call `drag_redshift_eh98(baryon_h2, matter_h2)` with dimensionless physical
/// densities. The inclusive API range is `0.0025 <= baryon_h2 <= 0.25` and
/// `0.025 <= matter_h2 <= 0.25`, with baryons no greater than total matter.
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
/// use ricemath_cosmo::recombination::drag_redshift_eh98;
/// let z = drag_redshift_eh98(0.0224_f32, 0.143)?;
/// assert!(z > 900.0 && z < 1100.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # How it fits
///
/// Compare it with
/// [`recombination_redshift_hs96`]. Both
/// functions take the same two densities. [`transfer_eh98`](crate::transfer_eh98::transfer_eh98)
/// uses the same Eisenstein and Hu work.
///
/// Read more: [baryon acoustic
/// oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations).
///
/// # See also
/// [`recombination_redshift_hs96`] and [`crate::transverse::sound_horizon`].
///
/// # References
///
/// - Method: `docs/methods/recombination.md#drag_redshift_eh98`
/// - Eisenstein (1998), formula, locator: Eq. (4) and Section 3.3; read directly.
/// - Hu (1996), range, locator: Appendix E; read directly.
pub fn drag_redshift_eh98<T: Float>(baryon_h2: T, matter_h2: T) -> Result<T, Error> {
    check_densities(baryon_h2, matter_h2, 0.25)?;
    // EH98 equation (4), read directly; all coefficients are dimensionless.
    let b1 = T::from_f64(0.313)
        * matter_h2.powf(T::from_f64(-0.419))
        * (T::ONE + T::from_f64(0.607) * matter_h2.powf(T::from_f64(0.674)));
    let b2 = T::from_f64(0.238) * matter_h2.powf(T::from_f64(0.223));
    value(
        T::from_f64(1291.0) * matter_h2.powf(T::from_f64(0.251))
            / (T::ONE + T::from_f64(0.659) * matter_h2.powf(T::from_f64(0.828)))
            * (T::ONE + b1 * baryon_h2.powf(b2)),
    )
}

/// Propagates measured baryon and matter densities through [`recombination_redshift_hs96`].
/// # Usage
/// Inputs are the dimensionless physical densities of the plain function, in its order.
/// Independent standard deviations combine with exact analytic partial derivatives.
/// `f32` uncertainties are computed in `f64` and rounded once; the value keeps plain bits.
/// A two-standard-deviation interval crossing a density limit or the baryon-to-matter
/// ordering carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let r = ricemath_cosmo::recombination::recombination_redshift_hs96_u(Measured::exact(0.0224_f64), Measured::exact(0.143))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`recombination_redshift_hs96_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `recombination_redshift_hs96`.
pub fn recombination_redshift_hs96_u<T: Float>(
    baryon_h2: crate::uncertain::Measured<T>,
    matter_h2: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::propagate_pair(
        [baryon_h2.value(), matter_h2.value()],
        [baryon_h2.std_dev(), matter_h2.std_dev()],
        None,
        false,
        recombination_redshift_hs96,
        false,
    )
    .map(|p| p.output)
}
/// Propagates two densities through [`recombination_redshift_hs96`] and returns the full gradient.
/// # Usage
/// Arrays hold baryon and matter density. `None` means independent inputs. The gradient
/// holds both partial derivatives, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, nonsymmetric or non-PSD correlation matrices,
/// nominal-domain errors, and unavailable finite gradients or uncertainties.
/// # Examples
/// ```
/// let p = ricemath_cosmo::recombination::recombination_redshift_hs96_propagate(
///     [0.0224_f64, 0.143], [0.0; 2], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`recombination_redshift_hs96_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `recombination_redshift_hs96`.
pub fn recombination_redshift_hs96_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<crate::uncertain::Propagated<T, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::propagate_pair(
        values,
        std_dev,
        correlation,
        false,
        recombination_redshift_hs96,
        true,
    )
}

/// Propagates measured baryon and matter densities through [`drag_redshift_eh98`].
/// # Usage
/// Inputs are the dimensionless physical densities of the plain function, in its order.
/// Independent standard deviations combine with exact analytic partial derivatives.
/// `f32` uncertainties are computed in `f64` and rounded once; the value keeps plain bits.
/// A two-standard-deviation interval crossing a density limit or the baryon-to-matter
/// ordering carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let r = ricemath_cosmo::recombination::drag_redshift_eh98_u(Measured::exact(0.0224_f64), Measured::exact(0.143))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`drag_redshift_eh98_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `drag_redshift_eh98`.
pub fn drag_redshift_eh98_u<T: Float>(
    baryon_h2: crate::uncertain::Measured<T>,
    matter_h2: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::propagate_pair(
        [baryon_h2.value(), matter_h2.value()],
        [baryon_h2.std_dev(), matter_h2.std_dev()],
        None,
        true,
        drag_redshift_eh98,
        false,
    )
    .map(|p| p.output)
}
/// Propagates two densities through [`drag_redshift_eh98`] and returns the full gradient.
/// # Usage
/// Arrays hold baryon and matter density. `None` means independent inputs. The gradient
/// holds both partial derivatives, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, nonsymmetric or non-PSD correlation matrices,
/// nominal-domain errors, and unavailable finite gradients or uncertainties.
/// # Examples
/// ```
/// let p = ricemath_cosmo::recombination::drag_redshift_eh98_propagate(
///     [0.0224_f64, 0.143], [0.0; 2], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`drag_redshift_eh98_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `drag_redshift_eh98`.
pub fn drag_redshift_eh98_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<crate::uncertain::Propagated<T, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::propagate_pair(values, std_dev, correlation, true, drag_redshift_eh98, true)
}

#[rustfmt::skip]
#[path = "generated/recombination.rs"]
mod forms;
pub use forms::*;
