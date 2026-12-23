"""Writes the repetitive `_u` and `_propagate` wrappers of part 3 into the source modules."""

import sys
from pathlib import Path

COSMO = """
/// Propagates a measured redshift and the model uncertainties through [`NAME`].
/// # Usage
/// One measured redshift. The value keeps the plain bits; model uncertainties come from the
/// measured model. A curvature within two standard deviations of zero carries a near_limit warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::{Measured, MeasuredCosmology};
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let flat = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let c = MeasuredCosmology::exact(flat);
/// let r = ricemath_cosmo::MOD::NAME_u(&c, Measured::new(0.5, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`NAME_propagate`] accepts linked inputs and returns the full gradient.
pub fn NAME_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::KIND, NAME)
}
/// Propagates arrays through [`NAME`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, t_cmb0, n_eff, w0, wa and z. `None` means independent inputs.
/// The gradient holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5];
/// let p = ricemath_cosmo::MOD::NAME_propagate(&c, v, [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`NAME_u`] accepts individual measured inputs.
pub fn NAME_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 8],
    std_dev: [T; 8],
    correlation: Option<[[T; 8]; 8]>,
) -> Result<crate::uncertain::Propagated<T, 8>, crate::uncertain::UncertainError> {
    crate::uncertain::propagate(
        c,
        values,
        std_dev,
        correlation,
        crate::uncertain::Function::KIND,
        NAME,
        true,
    )
}
"""

TRANSFER = """
/// Propagates measured inputs through [`NAME`].
/// # Usage
/// One measured number for each real input, in the order of the plain function. The value keeps
/// the plain bits. A two-standard-deviation interval that crosses a lower limit carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured as M;
/// let t = ricemath_cosmo::transfer_eh98::NAME_u(
///     M::new(0.1_f64, 0.001)?, M::exact(0.3), M::exact(0.05), M::exact(0.7), M::exact(2.725))?;
/// assert!(t.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`NAME_propagate`] accepts linked inputs and returns the full gradient.
pub fn NAME_u<T: Float>(
    k: crate::uncertain::Measured<T>,
    omega_m: crate::uncertain::Measured<T>,
    omega_b: crate::uncertain::Measured<T>,
    h: crate::uncertain::Measured<T>,
    t_cmb: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::transfer_propagate(
        [k.value(), omega_m.value(), omega_b.value(), h.value(), t_cmb.value()],
        [k.std_dev(), omega_m.std_dev(), omega_b.std_dev(), h.std_dev(), t_cmb.std_dev()],
        None,
        WIGGLE,
        false,
    )
    .map(|p| p.output)
}
/// Propagates arrays through [`NAME`] and returns the full gradient.
/// # Usage
/// Arrays hold k, omega_m, omega_b, h and t_cmb. `None` means independent inputs. The gradient
/// holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// let p = ricemath_cosmo::transfer_eh98::NAME_propagate(
///     [0.1_f64, 0.3, 0.05, 0.7, 2.725], [0.0; 5], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`NAME_u`] accepts individual measured inputs.
pub fn NAME_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<crate::uncertain::Propagated<T, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::transfer_propagate(values, std_dev, correlation, WIGGLE, true)
}
"""


def add(path: str, text: str) -> None:
    """Append text to a source file."""
    with Path(path).open("a", encoding="utf-8") as f:
        f.write(text)


def main(root: str) -> None:
    """Write all wrappers under root."""
    for name, kind, mod, path in (
        ("transverse_comoving_distance", "Transverse", "transverse", "transverse.rs"),
        ("particle_horizon", "Horizon", "transverse", "transverse.rs"),
        ("comoving_volume", "Volume", "volume", "volume.rs"),
        ("differential_comoving_volume", "DifferentialVolume", "volume", "volume.rs"),
    ):
        body = COSMO.replace("NAME", name).replace("KIND", kind).replace("MOD", mod)
        add(f"{root}/src/{path}", body)
    for name, wig in (("transfer_eh98", "true"), ("transfer_eh98_nowiggle", "false")):
        add(f"{root}/src/transfer_eh98.rs", TRANSFER.replace("NAME", name).replace("WIGGLE", wig))


main(sys.argv[1])
