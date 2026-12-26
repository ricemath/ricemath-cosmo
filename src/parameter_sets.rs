//! Named cosmological parameter sets from published tables.
//!
//! Each [`CosmologySet`] holds the numbers of one column of one table, with its 68 percent
//! errors. Numbers are never mixed between columns or papers. A set whose source gives no value
//! for the CMB temperature, `n_eff` or the neutrino mass has `None` there.
//!
//! Units: `h0` in km/s/Mpc; densities as fractions of the critical density; `t_cmb0` in K;
//! `sum_m_nu_ev` in eV. Sources: Planck Collaboration 2020 (2018 results VI), A&A 641, A6,
//! arXiv:1807.06209, Table 2 (`read: direct`; the temperature is in the text of the paper).
//!
//! Sets still to add (their sources are not yet in `docs/sources/`): `wmap9_ecmb_bao_h0`, `wmap7_bao_h0_mean`.
//!
//! ```
//! use ricemath_cosmo::parameter_sets::{cosmology_set, cosmology_from_set};
//! let set = cosmology_set("planck2018_ttteee_lowe_lensing").unwrap();
//! let c = cosmology_from_set(set, set.radiation()).unwrap();
//! assert!((c.h0() - 67.36).abs() < 1e-12);
//! ```

use crate::error::Error;
use crate::model::{Cosmology, DarkEnergy, Radiation};
use crate::uncertain::{Measured, MeasuredCosmology, UncertainError};

/// A number with its two 68 percent errors, both given as positive numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SetNumber {
    /// The value.
    pub value: f64,
    /// The upper 68 percent error (at least 0).
    pub err_plus: f64,
    /// The lower 68 percent error (at least 0).
    pub err_minus: f64,
}

impl SetNumber {
    const fn asym(value: f64, err_plus: f64, err_minus: f64) -> Self {
        Self {
            value,
            err_plus,
            err_minus,
        }
    }
    const fn sym(value: f64, err: f64) -> Self {
        Self {
            value,
            err_plus: err,
            err_minus: err,
        }
    }
}

/// One named column of one published parameter table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CosmologySet {
    /// The record key.
    pub key: &'static str,
    /// The citation: paper, journal, arXiv number.
    pub citation: &'static str,
    /// The table and its column.
    pub table: &'static str,
    /// The Hubble constant, in km/s/Mpc.
    pub h0: SetNumber,
    /// The matter density (baryons, cold dark matter, massive neutrinos), fraction of critical.
    pub om0: SetNumber,
    /// The dark energy density, fraction of critical.
    pub ode0: SetNumber,
    /// The baryon density `Omega_b h^2`.
    pub ob_h2: SetNumber,
    /// The cold dark matter density `Omega_c h^2`.
    pub oc_h2: SetNumber,
    /// The scalar spectral index.
    pub n_s: SetNumber,
    /// The matter fluctuation amplitude `sigma_8`.
    pub sigma8: SetNumber,
    /// The CMB temperature today, in K; `None` when the reading gives none.
    pub t_cmb0: Option<f64>,
    /// The effective neutrino number; `None` when the reading gives none.
    pub n_eff: Option<f64>,
    /// The sum of neutrino masses, in eV; `None` when the reading gives none.
    pub sum_m_nu_ev: Option<f64>,
}

impl CosmologySet {
    /// The baryon fraction `ob_h2 / (h0 / 100)^2`, the input of `power_spectrum_eh98`.
    ///
    /// # Usage
    ///
    /// Pass checked inputs in the units named above; call it once per value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::parameter_sets::cosmology_set;
    /// let s = cosmology_set("planck2018_ttteee_lowe_lensing").unwrap();
    /// assert!((s.ob0() - 0.0493).abs() < 1e-3);
    /// ```
    #[must_use]
    ///
    /// # See also
    ///
    /// - [`CosmologySet`]: the set type.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/parameter_sets.md#cosmologysetob0`
    pub fn ob0(&self) -> f64 {
        let h = self.h0.value / 100.0;
        self.ob_h2.value / (h * h)
    }

    /// `Some(Radiation)` when both `t_cmb0` and `n_eff` are present, else `None`.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Pass checked inputs in the units named above; call it once per value.
    ///
    /// # Examples
    ///
    /// See the module example.
    ///
    /// # See also
    ///
    /// - [`cosmology_from_set`]: builds a model.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/parameter_sets.md#cosmologysetradiation`
    pub fn radiation(&self) -> Option<Radiation<f64>> {
        match (self.t_cmb0, self.n_eff) {
            (Some(t), Some(n)) => Some(Radiation::new(t, n)),
            _ => None,
        }
    }
}

const PLANCK2018_CITATION: &str =
    "Planck Collaboration 2020 (2018 results VI), A&A 641, A6, arXiv:1807.06209";

/// Planck 2018 base LCDM, TT,TE,EE+lowE+lensing (Table 2, column TT,TE,EE+lowE+lensing).
/// The neutrino mass sum 0.06 eV is fixed in the model.
pub const PLANCK2018_TTTEEE_LOWE_LENSING: CosmologySet = CosmologySet {
    key: "planck2018_ttteee_lowe_lensing",
    // cited-begin: the citation and table of this set
    citation: PLANCK2018_CITATION,
    table: "Table 2, column TT,TE,EE+lowE+lensing",
    h0: SetNumber::sym(67.36, 0.54),
    om0: SetNumber::sym(0.3153, 0.0073),
    ode0: SetNumber::sym(0.6847, 0.0073),
    ob_h2: SetNumber::sym(0.02237, 0.00015),
    oc_h2: SetNumber::sym(0.1200, 0.0012),
    n_s: SetNumber::sym(0.9649, 0.0042),
    sigma8: SetNumber::sym(0.8111, 0.0060),
    t_cmb0: Some(2.7255),
    n_eff: Some(3.046),
    sum_m_nu_ev: Some(0.06),
    // cited-end
};

/// Planck 2018 base LCDM, TT,TE,EE+lowE+lensing+BAO (Table 2, last column).
/// The neutrino mass sum 0.06 eV is fixed in the model.
pub const PLANCK2018_TTTEEE_LOWE_LENSING_BAO: CosmologySet = CosmologySet {
    key: "planck2018_ttteee_lowe_lensing_bao",
    // cited-begin: the citation and table of this set
    citation: PLANCK2018_CITATION,
    table: "Table 2, column TT,TE,EE+lowE+lensing+BAO",
    h0: SetNumber::sym(67.66, 0.42),
    om0: SetNumber::sym(0.3111, 0.0056),
    ode0: SetNumber::sym(0.6889, 0.0056),
    ob_h2: SetNumber::sym(0.02242, 0.00014),
    oc_h2: SetNumber::sym(0.11933, 0.00091),
    n_s: SetNumber::sym(0.9665, 0.0038),
    sigma8: SetNumber::sym(0.8102, 0.0060),
    t_cmb0: Some(2.7255),
    n_eff: Some(3.046),
    sum_m_nu_ev: Some(0.06),
    // cited-end
};

/// Planck 2015 base LCDM, TT,TE,EE+lowP+lensing+ext (Table 4, last column; arXiv:1502.01589,
/// `read: direct`). The temperature 2.7255 K, `N_eff` 3.046 and one massive neutrino of 0.06 eV
/// are the base-model values stated in the text of the paper.
pub const PLANCK2015_TTTEEE_LOWP_LENSING_EXT: CosmologySet = CosmologySet {
    key: "planck2015_ttteee_lowp_lensing_ext",
    // cited-begin: the citation and table of this set
    citation: "Planck Collaboration 2016 (2015 results XIII), A&A 594, A13, arXiv:1502.01589",
    table: "Table 4, column TT,TE,EE+lowP+lensing+ext",
    h0: SetNumber::sym(67.74, 0.46),
    om0: SetNumber::sym(0.3089, 0.0062),
    ode0: SetNumber::sym(0.6911, 0.0062),
    ob_h2: SetNumber::sym(0.02230, 0.00014),
    oc_h2: SetNumber::sym(0.1188, 0.0010),
    n_s: SetNumber::sym(0.9667, 0.0040),
    sigma8: SetNumber::sym(0.8159, 0.0086),
    t_cmb0: Some(2.7255),
    n_eff: Some(3.046),
    sum_m_nu_ev: Some(0.06),
    // cited-end
};

/// WMAP 9-year LCDM, WMAP+eCMB+BAO+H0 (Table 4, last column; arXiv:1212.5226, `read: direct`).
/// The table has no total matter row, so `om0` is 1 minus `ode0` (the model is flat); its upper
/// error is the lower error of `ode0` and the reverse. `t_cmb0` and `sum_m_nu_ev` are `None`:
/// the reading gives no value for them. `n_eff` is the standard model value 3.046 of the paper.
pub const WMAP9_ECMB_BAO_H0: CosmologySet = CosmologySet {
    key: "wmap9_ecmb_bao_h0",
    // cited-begin: the citation and table of this set
    citation: "Hinshaw et al. 2013 (WMAP9), ApJS 208, 19, arXiv:1212.5226",
    table: "Table 4, column WMAP+eCMB+BAO+H0",
    h0: SetNumber::sym(69.32, 0.80),
    om0: SetNumber::asym(0.2865, 0.0096, 0.0095),
    ode0: SetNumber::asym(0.7135, 0.0095, 0.0096),
    ob_h2: SetNumber::sym(0.02223, 0.00033),
    oc_h2: SetNumber::sym(0.1153, 0.0019),
    n_s: SetNumber::sym(0.9608, 0.0080),
    sigma8: SetNumber::asym(0.820, 0.013, 0.014),
    t_cmb0: None,
    n_eff: Some(3.046),
    sum_m_nu_ev: None,
    // cited-end
};

static SETS: [&CosmologySet; 4] = [
    &PLANCK2018_TTTEEE_LOWE_LENSING,
    &PLANCK2018_TTTEEE_LOWE_LENSING_BAO,
    &PLANCK2015_TTTEEE_LOWP_LENSING_EXT,
    &WMAP9_ECMB_BAO_H0,
];
static KEYS: [&str; 4] = [
    "planck2018_ttteee_lowe_lensing",
    "planck2018_ttteee_lowe_lensing_bao",
    "planck2015_ttteee_lowp_lensing_ext",
    "wmap9_ecmb_bao_h0",
];

/// The keys of all sets, newest paper first.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// # Examples
///
/// ```
/// assert!(ricemath_cosmo::parameter_sets::cosmology_set_keys().len() >= 2);
/// ```
#[must_use]
///
/// # See also
///
/// - [`cosmology_set`]: look up a set.
///
/// # References
///
/// - Method: `docs/methods/parameter_sets.md#cosmology_set_keys`
pub fn cosmology_set_keys() -> &'static [&'static str] {
    &KEYS
}

/// The set with exactly this key.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `key` for an unknown key.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::parameter_sets::cosmology_set;
/// assert!(cosmology_set("nope").is_err());
/// ```
///
/// # See also
///
/// - [`cosmology_set_keys`]: the keys.
///
/// # References
///
/// - Method: `docs/methods/parameter_sets.md#cosmology_set`
pub fn cosmology_set(key: &str) -> Result<&'static CosmologySet, Error> {
    SETS.iter()
        .copied()
        .find(|s| s.key == key)
        .ok_or(Error::InvalidInput {
            name: "key",
            reason: "unknown cosmology set key",
        })
}

/// A flat Lambda model from a set: `Cosmology::flat` with `h0` and `om0` of the set,
/// `DarkEnergy::Lambda` and the radiation the caller gives (usually `set.radiation()`, or
/// `Radiation::NONE` for the growth functions, which accept no radiation). Both an `Option` and
/// a plain `Radiation` are accepted; `None` means no radiation.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// The constructor derives the dark energy density, so it can differ a little from the printed
/// `ode0`. The crate has massless neutrinos only, so the neutrino mass of a set counts as matter
/// at every redshift.
///
/// # Errors
///
/// The errors of [`Cosmology::flat`].
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Radiation, parameter_sets::{cosmology_set, cosmology_from_set}};
/// let s = cosmology_set("planck2018_ttteee_lowe_lensing_bao").unwrap();
/// let c = cosmology_from_set(s, Radiation::NONE).unwrap();
/// assert_eq!(c.om0(), 0.3111);
/// ```
///
/// # See also
///
/// - [`measured_cosmology_from_set`]: with errors.
///
/// # References
///
/// - Method: `docs/methods/parameter_sets.md#cosmology_from_set`
pub fn cosmology_from_set(
    set: &CosmologySet,
    radiation: impl Into<Option<Radiation<f64>>>,
) -> Result<Cosmology<f64>, Error> {
    Cosmology::flat(
        set.h0.value,
        set.om0.value,
        DarkEnergy::Lambda,
        radiation.into().unwrap_or(Radiation::NONE),
    )
}

/// The same model as [`cosmology_from_set`], as a `MeasuredCosmology`. The standard deviation of
/// `h0` and of `om0` is the larger of the two errors; the radiation inputs are exact.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// This treats correlated parameters as independent. A caller with the covariance uses a
/// `_propagate` form.
///
/// # Errors
///
/// [`UncertainError`] from the constructor.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Radiation, parameter_sets::{cosmology_set, measured_cosmology_from_set}};
/// let s = cosmology_set("planck2018_ttteee_lowe_lensing").unwrap();
/// assert!(measured_cosmology_from_set(s, s.radiation()).is_ok());
/// ```
///
/// # See also
///
/// - [`cosmology_from_set`]: the plain model.
///
/// # References
///
/// - Method: `docs/methods/parameter_sets.md#measured_cosmology_from_set`
pub fn measured_cosmology_from_set(
    set: &CosmologySet,
    radiation: impl Into<Option<Radiation<f64>>>,
) -> Result<MeasuredCosmology<f64>, UncertainError> {
    let r = radiation.into().unwrap_or(Radiation::NONE);
    let big = |n: SetNumber| n.err_plus.max(n.err_minus);
    MeasuredCosmology::flat_u(
        Measured::new(set.h0.value, big(set.h0))?,
        Measured::new(set.om0.value, big(set.om0))?,
        DarkEnergy::Lambda,
        Radiation {
            t_cmb0: Measured::exact(r.t_cmb0),
            n_eff: Measured::exact(r.n_eff),
        },
    )
}
