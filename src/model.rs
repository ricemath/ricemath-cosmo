//! The cosmological model: checked parameters and the scaled Hubble function.
//!
//! Design points C2 to C5 of `PLAN.md`. A [`Cosmology`] is made by [`Cosmology::flat`] (the
//! dark energy density is derived, the curvature is 0) or [`Cosmology::new`] (the curvature is
//! derived). The dark energy model is a [`DarkEnergy`] value; the radiation comes from the
//! temperature of the cosmic microwave background and the number of massless neutrino
//! species ([`Radiation`]).

use crate::constants::{NEUTRINO_DENSITY_PER_PHOTON_DENSITY, PHOTON_DENSITY_H2_PER_K4};
use crate::error::{Error, check_finite, check_non_negative, check_positive};
use crate::float::Float;

/// The equation of state of the dark energy, `w = pressure / (density c^2)`.
///
/// # Precision
///
/// The parameters are dimensionless and stored in the caller's `T`, `f32` or `f64`.
/// Constructors validate them; calculations use that type without widening.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::DarkEnergy;
/// let lambda: DarkEnergy<f32> = DarkEnergy::Lambda;
/// let constant = DarkEnergy::ConstantW { w: -0.9_f32 };
/// let evolving = DarkEnergy::W0Wa { w0: -1.0_f64, wa: 0.2 };
/// assert_ne!(lambda, constant);
/// match evolving {
///     DarkEnergy::W0Wa { w0, wa } => assert_eq!(w0 + wa, -0.8),
///     _ => panic!("expected evolving dark energy"),
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum DarkEnergy<T> {
    /// A cosmological constant: `w = -1` (LCDM). The density does not change.
    Lambda,
    /// A constant `w` (wCDM). The density changes as `(1 + z)^(3 (1 + w))`.
    ConstantW {
        /// The equation of state, dimensionless. Finite.
        w: T,
    },
    /// The linear form `w(a) = w0 + wa (1 - a)` in the scale factor `a = 1 / (1 + z)` (w0wa,
    /// also named CPL). The density changes as
    /// `(1 + z)^(3 (1 + w0 + wa)) exp(-3 wa z / (1 + z))`.
    W0Wa {
        /// The equation of state today, dimensionless. Finite.
        w0: T,
        /// The dimensionless change of the equation of state with `1 - a`. Finite.
        wa: T,
    },
}

/// The radiation content: photons of a black body and massless neutrinos.
///
/// # Precision
///
/// Temperature is in K; the species count is dimensionless. Inputs are stored in the
/// caller's type `T`, `f32` or `f64`, unchanged; model constructors check them.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::Radiation;
/// let single = Radiation::new(2.725_f32, 3.046);
/// let double = Radiation::new(2.725_f64, 3.046);
/// assert!(single.t_cmb0 > 0.0 && double.n_eff > 0.0);
/// assert_eq!(Radiation::<f32>::NONE.t_cmb0, 0.0);
/// assert_eq!(Radiation::<f64>::NONE.n_eff, 0.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radiation<T> {
    /// The temperature of the cosmic microwave background today, in K. Finite and at least 0.
    pub t_cmb0: T,
    /// The effective number of massless neutrino species, dimensionless. Finite and at least 0.
    pub n_eff: T,
}

impl<T: Float> Radiation<T> {
    /// No radiation: temperature 0 K and a dimensionless neutrino count of zero.
    /// Exact for both `f32` and `f64`.
    ///
    /// ```
    /// use ricemath_cosmo::Radiation;
    /// assert_eq!(Radiation::<f32>::NONE, Radiation::new(0.0_f32, 0.0));
    /// assert_eq!(Radiation::<f64>::NONE, Radiation::new(0.0_f64, 0.0));
    /// ```
    pub const NONE: Self = Self {
        t_cmb0: T::ZERO,
        n_eff: T::ZERO,
    };

    /// Photons of temperature `t_cmb0` (K) and `n_eff` massless neutrino species.
    ///
    /// # Usage
    /// Use it to include radiation in a model; use [`Radiation::NONE`] to leave it out.
    /// `t_cmb0` is in K, `n_eff` is a count of species; both finite and at least 0.
    /// This function checks nothing: [`Cosmology::flat`] and [`Cosmology::new`] check.
    /// In `f32` and `f64`, a radiation density that overflows the type is rejected there.
    /// Common mistake: passing the temperature at a redshift, not the one today.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: temperature in K and dimensionless species count.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::Radiation;
    /// let r = Radiation::new(2.725_f64, 3.046);
    /// assert_eq!((r.t_cmb0, r.n_eff), (2.725, 3.046));
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::Radiation;
    /// let r = Radiation::new(2.725_f32, 3.046);
    /// assert_eq!((r.t_cmb0, r.n_eff), (2.725, 3.046));
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::flat`]: takes this value and checks it.
    /// - [`Cosmology::radiation`]: reads it back from a model.
    /// - [`Cosmology::or0`]: the radiation density parameter that results.
    pub fn new(t_cmb0: T, n_eff: T) -> Self {
        Self { t_cmb0, n_eff }
    }
}

/// A Friedmann-Lemaitre-Robertson-Walker model with checked parameters.
///
/// The density parameters are fractions of the critical density today. They obey
/// `om0 + ode0 + ogamma0 + onu0 + ok0 = 1`.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(c.ode0(), 0.7);
/// assert_eq!(c.ok0(), 0.0);
/// assert!(Cosmology::flat(-70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).is_err());
/// ```
///
/// # Precision
///
/// The computation type is the caller's type `T`, `f32` or `f64`, with no hidden
/// widening. H0 is in km/s/Mpc, temperature in K; density and equation-of-state
/// parameters are dimensionless. Derived parameters round in `T`; prefer `f64`
/// when `f32` precision is insufficient.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let single = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let double = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// assert_eq!(single.ok0(), 0.0);
/// assert_eq!(double.ok0(), 0.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cosmology<T> {
    h0: T,
    om0: T,
    ode0: T,
    ogamma0: T,
    onu0: T,
    ok0: T,
    dark_energy: DarkEnergy<T>,
    radiation: Radiation<T>,
    flat: bool,
}

/// Checks the inputs that both constructors share and returns `(ogamma0, onu0)`.
fn checked_radiation<T: Float>(
    h0: T,
    om0: T,
    dark_energy: DarkEnergy<T>,
    radiation: Radiation<T>,
) -> Result<(T, T), Error> {
    check_positive("h0", h0)?;
    check_non_negative("om0", om0)?;
    match dark_energy {
        DarkEnergy::Lambda => {}
        DarkEnergy::ConstantW { w } => check_finite("w", w)?,
        DarkEnergy::W0Wa { w0, wa } => {
            check_finite("w0", w0)?;
            check_finite("wa", wa)?;
        }
    }
    check_non_negative("t_cmb0", radiation.t_cmb0)?;
    check_non_negative("n_eff", radiation.n_eff)?;
    // ogamma0 = K T^4 / h0^2, computed as K (T^2 / h0)^2 so that f32 does not underflow.
    let r = radiation.t_cmb0 * radiation.t_cmb0 / h0;
    let ogamma0 = T::from_f64(PHOTON_DENSITY_H2_PER_K4) * r * r;
    let onu0 = radiation.n_eff * T::from_f64(NEUTRINO_DENSITY_PER_PHOTON_DENSITY) * ogamma0;
    if !(ogamma0 + onu0).is_finite() {
        return Err(Error::InvalidInput {
            name: "t_cmb0",
            reason: "the radiation density is not a finite value of the type",
        });
    }
    Ok((ogamma0, onu0))
}

impl<T: Float> Cosmology<T> {
    /// A flat model: the curvature is 0 and the dark energy density is derived,
    /// `ode0 = 1 - om0 - ogamma0 - onu0`.
    ///
    /// `h0` is the Hubble constant in km/s/Mpc, `om0` the matter density parameter today.
    ///
    /// # Usage
    /// Use it for a spatially flat universe; use [`Cosmology::new`] to set `ode0` yourself.
    /// `h0`: km/s/Mpc, finite, above 0 (not the reduced `h`). `om0`: a fraction of the
    /// critical density, finite, at least 0 (not a percentage, not `om0 h^2`).
    /// `w`, `w0`, `wa`: finite. `t_cmb0` (K) and `n_eff`: finite, at least 0.
    /// `om0` plus the radiation density must be at most 1.
    /// In `f32`, a very large `t_cmb0` (such as `1e12`) overflows and is rejected.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name of the input: `h0` not finite or not greater
    /// than 0; `om0`, `t_cmb0` or `n_eff` not finite or below 0; `w`, `w0` or `wa` not
    /// finite; `om0` when `om0` plus the radiation density is above 1 (the derived dark
    /// energy density would be below 0).
    /// Radiation overflow, including at `t_cmb0 = MAX` or subnormal `h0`, names `t_cmb0`.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: model parameters: H0 in km/s/Mpc, temperature in K, densities and equation of state dimensionless.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    /// assert_eq!((c.ode0(), c.ok0()), (0.7, 0.0));
    /// # Ok::<(), ricemath_cosmo::Error>(())
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    /// assert_eq!((c.ode0(), c.ok0()), (0.7, 0.0));
    /// # Ok::<(), ricemath_cosmo::Error>(())
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::new`]: `ode0` is given and the curvature is derived.
    /// - [`Radiation::new`]: the radiation argument.
    /// - [`Cosmology::is_flat`]: true for a model from this function.
    pub fn flat(
        h0: T,
        om0: T,
        dark_energy: DarkEnergy<T>,
        radiation: Radiation<T>,
    ) -> Result<Self, Error> {
        let (ogamma0, onu0) = checked_radiation(h0, om0, dark_energy, radiation)?;
        let ode0 = T::ONE - om0 - (ogamma0 + onu0);
        if ode0.is_nan() || ode0 < T::ZERO {
            return Err(Error::InvalidInput {
                name: "om0",
                reason: "flat model: om0 plus the radiation density must be at most 1",
            });
        }
        Ok(Self {
            h0,
            om0,
            ode0,
            ogamma0,
            onu0,
            ok0: T::ZERO,
            dark_energy,
            radiation,
            flat: true,
        })
    }

    /// A model with a given dark energy density parameter `ode0`: the curvature is derived,
    /// `ok0 = 1 - om0 - ode0 - ogamma0 - onu0` (above 0: open; below 0: closed).
    ///
    /// # Usage
    /// Use it for an open or closed universe; use [`Cosmology::flat`] for a flat one,
    /// because rounding can leave a small non-zero `ok0` here.
    /// `h0`: km/s/Mpc, finite, above 0. `om0`, `ode0`: fractions of the critical density,
    /// finite, at least 0. `w`, `w0`, `wa`: finite. `t_cmb0` (K), `n_eff`: finite, at least 0.
    /// Do not pass the curvature as `ode0`.
    /// In `f32`, a very large `t_cmb0` (such as `1e12`) overflows and is rejected.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name of the input, as [`Cosmology::flat`]; `ode0`
    /// not finite or below 0.
    /// Radiation overflow, including at `t_cmb0 = MAX` or subnormal `h0`, names `t_cmb0`.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: temperature in K and dimensionless species count.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::new(70.0_f64, 0.25, 0.5, DarkEnergy::Lambda, Radiation::NONE)?;
    /// assert_eq!(c.ok0(), 0.25); // open
    /// # Ok::<(), ricemath_cosmo::Error>(())
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::new(70.0_f32, 0.25, 0.5, DarkEnergy::Lambda, Radiation::NONE)?;
    /// assert_eq!(c.ok0(), 0.25); // open
    /// # Ok::<(), ricemath_cosmo::Error>(())
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::flat`]: `ode0` is derived and the curvature is 0.
    /// - [`Cosmology::ok0`]: the derived curvature.
    /// - [`Radiation::new`]: the radiation argument.
    pub fn new(
        h0: T,
        om0: T,
        ode0: T,
        dark_energy: DarkEnergy<T>,
        radiation: Radiation<T>,
    ) -> Result<Self, Error> {
        let (ogamma0, onu0) = checked_radiation(h0, om0, dark_energy, radiation)?;
        check_non_negative("ode0", ode0)?;
        let ok0 = T::ONE - om0 - ode0 - (ogamma0 + onu0);
        Ok(Self {
            h0,
            om0,
            ode0,
            ogamma0,
            onu0,
            ok0,
            dark_energy,
            radiation,
            flat: false,
        })
    }

    /// The Hubble constant, in km/s/Mpc.
    ///
    /// # Usage
    /// Reads the value given to the constructor (today, finite, above 0).
    /// For `H(z)` at another redshift use [`hubble_parameter`](crate::hubble_parameter).
    /// Common mistake: reading it as the reduced `h = H0 / 100`.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: km/s/Mpc.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.h0(), 70.0);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.h0(), 70.0);
    /// ```
    ///
    /// # See also
    /// - [`hubble_parameter`](crate::hubble_parameter): `H(z)` at any redshift.
    /// - [`hubble_time`](crate::hubble_time): `1 / H0` in Gyr.
    /// - [`hubble_distance`](crate::hubble_distance): `c / H0` in Mpc.
    pub fn h0(&self) -> T {
        self.h0
    }

    /// The matter density parameter today.
    ///
    /// # Usage
    /// Reads the value given to the constructor: a fraction of the critical density today,
    /// at least 0. At another redshift use [`omega_matter`](crate::omega_matter).
    /// Common mistake: using it as the value at `z > 0`.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: dimensionless.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.om0(), 0.3);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.om0(), 0.3);
    /// ```
    ///
    /// # See also
    /// - [`omega_matter`](crate::omega_matter): the matter parameter at redshift `z`.
    /// - [`Cosmology::ode0`]: the dark energy parameter today.
    pub fn om0(&self) -> T {
        self.om0
    }

    /// The dark energy density parameter today.
    ///
    /// # Usage
    /// Reads `ode0`: derived by [`Cosmology::flat`], given to [`Cosmology::new`].
    /// A fraction of the critical density, at least 0.
    /// At another redshift use [`omega_dark_energy`](crate::omega_dark_energy).
    /// Common mistake: expecting exactly `1 - om0` when the model has radiation.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: dimensionless.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.ode0(), 0.7);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.ode0(), 0.7);
    /// ```
    ///
    /// # See also
    /// - [`omega_dark_energy`](crate::omega_dark_energy): the parameter at redshift `z`.
    /// - [`dark_energy_density_scale`](crate::dark_energy_density_scale): density over today's.
    /// - [`Cosmology::dark_energy`]: the equation of state model.
    pub fn ode0(&self) -> T {
        self.ode0
    }

    /// The photon density parameter today, from the temperature `t_cmb0`.
    ///
    /// # Usage
    /// Photons only; for photons plus neutrinos use [`Cosmology::or0`].
    /// Dimensionless; it grows as `t_cmb0^4 / h0^2` and is 0 when `t_cmb0` is 0.
    /// At another redshift use [`omega_photon`](crate::omega_photon).
    /// Common mistake: expecting it to be non-zero with [`Radiation::NONE`].
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: dimensionless.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f64, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert!(c.ogamma0() > 5.3e-5 && c.ogamma0() < 5.5e-5);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f32, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert!(c.ogamma0() > 5.3e-5 && c.ogamma0() < 5.5e-5);
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::onu0`]: the neutrino part.
    /// - [`Cosmology::or0`]: the sum of both.
    /// - [`omega_photon`](crate::omega_photon): the parameter at redshift `z`.
    pub fn ogamma0(&self) -> T {
        self.ogamma0
    }

    /// The density parameter of the massless neutrinos today:
    /// `n_eff (7/8) (4/11)^(4/3) ogamma0`.
    ///
    /// # Usage
    /// Massless neutrinos only; for all radiation use [`Cosmology::or0`].
    /// Dimensionless; 0 when `n_eff` or `t_cmb0` is 0.
    /// At another redshift use [`omega_neutrino`](crate::omega_neutrino).
    /// Common mistake: expecting massive neutrinos; the model has none.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: dimensionless.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// use ricemath_cosmo::constants::NEUTRINO_DENSITY_PER_PHOTON_DENSITY as RATIO;
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f64, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert!((c.onu0() / c.ogamma0() - 3.046 * RATIO).abs() < 1e-15);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// use ricemath_cosmo::constants::NEUTRINO_DENSITY_PER_PHOTON_DENSITY as RATIO;
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f32, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert!((c.onu0() / c.ogamma0() - 3.046 * <f32 as ricemath_cosmo::Float>::from_f64(RATIO)).abs() < 1e-6);
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::ogamma0`]: the photon part.
    /// - [`Cosmology::or0`]: the sum of both.
    /// - [`omega_neutrino`](crate::omega_neutrino): the parameter at redshift `z`.
    pub fn onu0(&self) -> T {
        self.onu0
    }

    /// The radiation density parameter today: `ogamma0 + onu0`.
    ///
    /// # Usage
    /// Use it for all radiation; use [`Cosmology::ogamma0`] or [`Cosmology::onu0`] for one
    /// part. Dimensionless, at least 0. This is the value today, not at redshift `z`.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: dimensionless.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f64, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert_eq!(c.or0(), c.ogamma0() + c.onu0());
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f32, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert_eq!(c.or0(), c.ogamma0() + c.onu0());
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::ogamma0`]: photons only.
    /// - [`Cosmology::onu0`]: neutrinos only.
    /// - [`omega_photon`](crate::omega_photon): the photon parameter at redshift `z`.
    pub fn or0(&self) -> T {
        self.ogamma0 + self.onu0
    }

    /// The curvature density parameter today. It is exactly 0 for a model made by
    /// [`Cosmology::flat`].
    ///
    /// # Usage
    /// Use the sign for the geometry: above 0 open, below 0 closed. Dimensionless.
    /// To ask how the model was built, use [`Cosmology::is_flat`].
    /// At another redshift use [`omega_curvature`](crate::omega_curvature).
    /// Common mistake: testing a model from [`Cosmology::new`] for `ok0 == 0` despite rounding.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: dimensionless.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::new(70.0_f64, 0.25, 0.5, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.ok0(), 0.25);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::new(70.0_f32, 0.25, 0.5, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert_eq!(c.ok0(), 0.25);
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::is_flat`]: how the model was constructed.
    /// - [`omega_curvature`](crate::omega_curvature): the parameter at redshift `z`.
    /// - [`transverse_comoving_distance`](crate::transverse_comoving_distance): uses it.
    pub fn ok0(&self) -> T {
        self.ok0
    }

    /// The dark energy model.
    ///
    /// # Usage
    /// Reads the [`DarkEnergy`] value given to the constructor (parameters finite).
    /// For `w` at a redshift use [`dark_energy_w`](crate::dark_energy_w).
    /// Common mistake: matching without a wildcard arm; the enum is non-exhaustive.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: dimensionless equation-of-state parameters.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let de = DarkEnergy::ConstantW { w: -0.9 };
    /// let c = Cosmology::flat(70.0_f64, 0.3, de, Radiation::NONE).unwrap();
    /// assert_eq!(c.dark_energy(), de);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let de = DarkEnergy::ConstantW { w: -0.9 };
    /// let c = Cosmology::flat(70.0_f32, 0.3, de, Radiation::NONE).unwrap();
    /// assert_eq!(c.dark_energy(), de);
    /// ```
    ///
    /// # See also
    /// - [`dark_energy_w`](crate::dark_energy_w): `w` at redshift `z`.
    /// - [`dark_energy_density_scale`](crate::dark_energy_density_scale): density over today's.
    /// - [`Cosmology::ode0`]: the density parameter today.
    pub fn dark_energy(&self) -> DarkEnergy<T> {
        self.dark_energy
    }

    /// The radiation input (temperature and neutrino number).
    ///
    /// # Usage
    /// Use it to get back `t_cmb0` (K) and `n_eff`, for example to build a second model.
    /// For density parameters use [`Cosmology::or0`]; this returns inputs, not densities.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// Stored inputs are returned unchanged; derived densities round in `T`.
    /// Unit of the result: temperature in K and dimensionless species count.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f64, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert_eq!(c.radiation(), r);
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let r = Radiation::new(2.725, 3.046);
    /// let c = Cosmology::flat(67.5_f32, 0.31, DarkEnergy::Lambda, r).unwrap();
    /// assert_eq!(c.radiation(), r);
    /// ```
    ///
    /// # See also
    /// - [`Radiation::new`]: makes the value.
    /// - [`Cosmology::ogamma0`]: the photon density that follows from it.
    /// - [`Cosmology::onu0`]: the neutrino density that follows from it.
    pub fn radiation(&self) -> Radiation<T> {
        self.radiation
    }

    /// True for a model made by [`Cosmology::flat`].
    ///
    /// # Usage
    /// Tells which constructor made the model, not whether the curvature is small.
    /// For the curvature value use [`Cosmology::ok0`].
    /// Common mistake: expecting `true` from [`Cosmology::new`] when the densities add to 1.
    ///
    /// # Precision
    ///
    /// The computation type is the caller's type `T`: `f32` stays `f32`,
    /// without hidden widening to `f64`. Prefer `f64` for more precision.
    /// The boolean records the constructor choice, independently of rounding.
    /// Unit of the result: boolean.
    ///
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert!(c.is_flat());
    /// ```
    ///
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    /// let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    /// assert!(c.is_flat());
    /// ```
    ///
    /// # See also
    /// - [`Cosmology::ok0`]: the curvature density parameter.
    /// - [`Cosmology::flat`]: the constructor that gives `true`.
    /// - [`Cosmology::new`]: the constructor that gives `false`.
    pub fn is_flat(&self) -> bool {
        self.flat
    }

    /// The dark energy term of [`Cosmology::scaled_e2`] divided by `ode0`:
    /// `a^4 rho_de(a) / rho_de(1)`, that is `a^4`, `a^(1 - 3 w)` or
    /// `a^(1 - 3 (w0 + wa)) exp(-3 wa (1 - a))`. Design point C5.
    pub(crate) fn dark_energy_term(&self, a: T) -> T {
        let three = T::from_f64(3.0);
        match self.dark_energy {
            DarkEnergy::Lambda => {
                let a2 = a * a;
                a2 * a2
            }
            DarkEnergy::ConstantW { w } => a.powf(T::ONE - three * w),
            DarkEnergy::W0Wa { w0, wa } => {
                a.powf(T::ONE - three * (w0 + wa)) * (-three * wa * (T::ONE - a)).exp()
            }
        }
    }

    /// The scaled square of the Hubble function, `P(a) = a^4 E^2` at the scale factor
    /// `a = 1 / (1 + z)`:
    /// `P(a) = or0 + om0 a + ok0 a^2 + ode0 a^4 rho_de(a) / rho_de(1)`. Design point C5.
    /// Every term is bounded for `0 < a <= 1`, so the form does not overflow at a large
    /// redshift. A model with no dark energy does not compute the dark energy term.
    pub(crate) fn scaled_e2(&self, a: T) -> T {
        let p = self.or0() + a * (self.om0 + a * self.ok0);
        if self.ode0 == T::ZERO {
            p
        } else {
            p + self.ode0 * self.dark_energy_term(a)
        }
    }

    /// The Hubble distance `c / H0`, in Mpc.
    pub(crate) fn hubble_distance_mpc(&self) -> T {
        T::from_f64(crate::constants::SPEED_OF_LIGHT_KM_S) / self.h0
    }
}

#[cfg(test)]
mod tests {
    use super::{Cosmology, DarkEnergy, Radiation};
    use crate::error::Error;
    use crate::float::Float;

    fn name(r: Result<Cosmology<f64>, Error>) -> &'static str {
        match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "",
        }
    }

    #[test]
    fn flat_and_curved_sums() {
        let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        assert_eq!((c.ode0(), c.ok0(), c.or0()), (0.7, 0.0, 0.0));
        assert!(c.is_flat());
        let c = Cosmology::new(70.0_f64, 0.25, 0.5, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        assert_eq!((c.ode0(), c.ok0()), (0.5, 0.25));
        assert!(!c.is_flat());
        let c = Cosmology::flat(
            67.5_f64,
            0.31,
            DarkEnergy::Lambda,
            Radiation::new(2.725, 3.046),
        )
        .unwrap();
        assert!(c.ogamma0() > 5.3e-5 && c.ogamma0() < 5.5e-5);
        assert!(Float::abs(c.onu0() / c.ogamma0() - 3.046 * 0.227_107_317_660_238_95) < 1e-15);
        assert!(Float::abs(c.om0() + c.ode0() + c.or0() - 1.0) < 1e-15);
        assert_eq!(c.radiation().n_eff, 3.046);
        assert_eq!(c.h0(), 67.5);
        assert_eq!(c.dark_energy(), DarkEnergy::Lambda);
    }

    #[test]
    fn bad_inputs_name_the_input() {
        let l = DarkEnergy::Lambda;
        let n = Radiation::NONE;
        assert_eq!(name(Cosmology::flat(0.0, 0.3, l, n)), "h0");
        assert_eq!(name(Cosmology::flat(f64::NAN, 0.3, l, n)), "h0");
        assert_eq!(name(Cosmology::flat(70.0, -0.1, l, n)), "om0");
        assert_eq!(name(Cosmology::flat(70.0, 1.5, l, n)), "om0");
        assert_eq!(name(Cosmology::new(70.0, 0.3, -0.7, l, n)), "ode0");
        assert_eq!(name(Cosmology::new(70.0, 0.3, f64::INFINITY, l, n)), "ode0");
        assert_eq!(
            name(Cosmology::flat(70.0, 0.3, l, Radiation::new(-1.0, 3.0))),
            "t_cmb0"
        );
        assert_eq!(
            name(Cosmology::flat(70.0, 0.3, l, Radiation::new(2.7, f64::NAN))),
            "n_eff"
        );
        assert_eq!(
            name(Cosmology::flat(
                70.0,
                0.3,
                DarkEnergy::ConstantW { w: f64::NAN },
                n
            )),
            "w"
        );
        assert_eq!(
            name(Cosmology::flat(
                70.0,
                0.3,
                DarkEnergy::W0Wa {
                    w0: -1.0,
                    wa: f64::INFINITY
                },
                n
            )),
            "wa"
        );
        assert_eq!(
            name(Cosmology::flat(
                70.0,
                0.3,
                DarkEnergy::W0Wa {
                    w0: f64::NAN,
                    wa: 0.0
                },
                n
            )),
            "w0"
        );
        assert!(Cosmology::flat(70.0_f32, 0.3, l_f32(), Radiation::new(1e12, 0.0)).is_err());
    }

    fn l_f32() -> DarkEnergy<f32> {
        DarkEnergy::Lambda
    }

    #[test]
    fn scaled_e2_is_one_today_and_the_models_agree() {
        let r = Radiation::new(2.725_f64, 3.046);
        let lcdm = Cosmology::flat(67.5, 0.31, DarkEnergy::Lambda, r).unwrap();
        let wcdm = Cosmology::flat(67.5, 0.31, DarkEnergy::ConstantW { w: -1.0 }, r).unwrap();
        let cpl = Cosmology::flat(67.5, 0.31, DarkEnergy::W0Wa { w0: -1.0, wa: 0.0 }, r).unwrap();
        assert!(Float::abs(lcdm.scaled_e2(1.0) - 1.0) < 4.0 * f64::EPSILON);
        for a in [1.0, 0.5, 0.01, 1e-6] {
            let p = lcdm.scaled_e2(a);
            assert!(Float::abs(wcdm.scaled_e2(a) - p) <= 4.0 * f64::EPSILON * p);
            assert!(Float::abs(cpl.scaled_e2(a) - p) <= 4.0 * f64::EPSILON * p);
        }
        let matter = Cosmology::flat(
            70.0_f64,
            1.0,
            DarkEnergy::ConstantW { w: 2.0 },
            Radiation::NONE,
        );
        assert_eq!(matter.unwrap().scaled_e2(0.0), 0.0);
        assert_eq!(lcdm.hubble_distance_mpc(), 299_792.458 / 67.5);
    }

    #[test]
    fn radiation_validation_accepts_large_finite_components() {
        // Given finite photon and neutrino densities whose product overflows,
        // when checked independently of flatness, then both components remain valid.
        let (photons, neutrinos) =
            super::checked_radiation(1.0_f64, 0.0, DarkEnergy::Lambda, Radiation::new(1e50, 1.0))
                .unwrap();
        assert!(photons.is_finite() && neutrinos.is_finite());
        assert!(photons > 0.0 && neutrinos > 0.0);
    }

    #[test]
    fn radiation_validation_rejects_overflow_of_the_sum() {
        // Given two finite positive components with an overflowing sum, then reject the input.
        let temperature = 4e77_f64;
        let radiation = Radiation::new(temperature, 4.0);
        let (photons, one_species) = super::checked_radiation(
            1.0,
            0.0,
            DarkEnergy::Lambda,
            Radiation::new(temperature, 1.0),
        )
        .unwrap();
        let neutrinos = 4.0 * one_species;
        assert!(photons.is_finite() && neutrinos.is_finite());
        assert!(!(photons + neutrinos).is_finite());
        assert!(matches!(
            super::checked_radiation(1.0, 0.0, DarkEnergy::Lambda, radiation),
            Err(Error::InvalidInput { name: "t_cmb0", .. })
        ));
    }
}
