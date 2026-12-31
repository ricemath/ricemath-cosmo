//! Named halo relations from published fits: concentration against mass, and the halo
//! multiplicity function.
//!
//! Each set is a public `const` record with its key, citation, coefficients (with standard
//! deviations when the reading gives them), the redshift range (`None` when the reading states
//! none) and the halo definition. No function has a hidden default. The sets are read from the
//! papers named in each record (`read: direct`).
//!
//! Outside the redshift range of a set, the functions give the value of the equation. The
//! uncertainty of the coefficients and the scatter are not used by the functions.
//!
//! Masses for [`halo_concentration`] are in `M_sun/h`: multiply a mass in solar masses by
//! `h = h0 / 100`.
//!
//! ```
//! use ricemath_cosmo::halo_relations::{concentration_relation, multiplicity_set};
//! use ricemath_cosmo::{halo_concentration, halo_multiplicity};
//! let rel = concentration_relation("duttonmaccio2014_nfw_200c").unwrap();
//! let c = halo_concentration(rel, 1.0e12_f64, 0.0).unwrap();
//! assert!((c - 10.0_f64.powf(0.905)).abs() < 1e-9);
//! let set = multiplicity_set("tinker2008_table2_delta200").unwrap();
//! assert!(halo_multiplicity(set, 1.0_f64, 0.0).unwrap() > 0.0);
//! ```

pub use crate::uncertain_rest::{halo_concentration_u, halo_multiplicity_u};

use crate::error::Error;
use crate::float::Float;

/// How a halo is defined: the overdensity and the reference density.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HaloDefinition {
    /// The given number times the critical density at the redshift.
    Critical(f64),
    /// The given number times the mean matter density at the redshift.
    Mean(f64),
    /// The virial overdensity of Bryan and Norman (1998), relative to the critical density.
    VirialBn98,
}

/// A coefficient with its 1 sigma error when the reading gives one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coefficient {
    /// The value.
    pub value: f64,
    /// The standard deviation, or `None` when the reading gives none.
    pub std_dev: Option<f64>,
}

const fn coef(value: f64, std_dev: f64) -> Coefficient {
    Coefficient {
        value,
        std_dev: Some(std_dev),
    }
}

/// One equation for the median concentration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConcentrationForm {
    /// `c = a (M/M_pivot)^b (1+z)^d`.
    PowerLaw {
        /// The amplitude `A`.
        a: Coefficient,
        /// The mass exponent `B`.
        b: Coefficient,
        /// The redshift exponent (`C` in the paper).
        d: Coefficient,
    },
    /// `log10 c = a(z) + b(z) log10(M/M_pivot)` with `a(z) = a_inf + (a_0 - a_inf) exp(-k z^p)`
    /// and `b(z) = b_0 + b_1 z`.
    LogLinear {
        /// `a_0`.
        a_0: f64,
        /// `a_inf`.
        a_inf: f64,
        /// `k`.
        k: f64,
        /// `p`.
        p: f64,
        /// `b_0`.
        b_0: f64,
        /// `b_1`.
        b_1: f64,
    },
}

/// A named median concentration-mass relation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConcentrationRelation {
    /// The record key.
    pub key: &'static str,
    /// The citation: paper, journal, arXiv number, table or equation.
    pub citation: &'static str,
    /// The equation.
    pub form: ConcentrationForm,
    /// The pivot mass, in `M_sun/h`.
    pub pivot_mass_msun_per_h: f64,
    /// The redshift range of the fit, or `None` when the reading states none.
    pub z_range: Option<(f64, f64)>,
    /// The halo definition of the mass and the concentration.
    pub definition: HaloDefinition,
    /// The scatter in `log10 c`, or `None`. The functions do not use it.
    pub scatter_log10_c: Option<f64>,
}

/// Duffy et al. 2008, Table 1, row F, z = 0-2, NFW, `A200` block (`read: direct`).
pub const DUFFY2008_200C_FULL_Z0_2: ConcentrationRelation = ConcentrationRelation {
    key: "duffy2008_200c_full_z0_2",
    citation: "Duffy, Schaye, Kay & Dalla Vecchia 2008, MNRAS 390, L64, arXiv:0804.2486, Table 1",
    form: ConcentrationForm::PowerLaw {
        a: coef(5.71, 0.12),    // cited: Duffy et al. 2008, Table 1, row F, A200 block
        b: coef(-0.084, 0.006), // cited: Duffy et al. 2008, Table 1, row F, A200 block
        d: coef(-0.47, 0.04),   // cited: Duffy et al. 2008, Table 1, row F, A200 block
    },
    pivot_mass_msun_per_h: 2.0e12,
    z_range: Some((0.0, 2.0)),
    definition: HaloDefinition::Critical(200.0),
    scatter_log10_c: Some(0.15), // cited: Duffy et al. 2008, Table 1, row F, A200 block
};

/// Dutton and Maccio 2014, Eqs. 8, 10 and 11, NFW, 200 times critical (`read: direct`).
pub const DUTTONMACCIO2014_NFW_200C: ConcentrationRelation = ConcentrationRelation {
    key: "duttonmaccio2014_nfw_200c",
    citation: "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402.7073, Eqs. 8, 10, 11",
    form: ConcentrationForm::LogLinear {
        a_0: 0.905,   // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
        a_inf: 0.520, // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
        k: 0.617,     // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
        p: 1.21,      // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
        b_0: -0.101,  // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
        b_1: 0.026,   // cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
    },
    pivot_mass_msun_per_h: 1.0e12,
    z_range: None,
    definition: HaloDefinition::Critical(200.0),
    scatter_log10_c: None,
};

/// Dutton and Maccio 2014, Eqs. 9, 12 and 13, NFW, virial (`read: direct`).
pub const DUTTONMACCIO2014_NFW_VIR: ConcentrationRelation = ConcentrationRelation {
    key: "duttonmaccio2014_nfw_vir",
    citation: "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402.7073, Eqs. 9, 12, 13",
    form: ConcentrationForm::LogLinear {
        a_0: 1.025,   // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
        a_inf: 0.537, // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
        k: 0.718,     // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
        p: 1.08,      // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
        b_0: -0.097,  // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
        b_1: 0.024,   // cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
    },
    pivot_mass_msun_per_h: 1.0e12,
    z_range: None,
    definition: HaloDefinition::VirialBn98,
    scatter_log10_c: None,
};

static CONCENTRATION_RELATIONS: [&ConcentrationRelation; 3] = [
    &DUFFY2008_200C_FULL_Z0_2,
    &DUTTONMACCIO2014_NFW_200C,
    &DUTTONMACCIO2014_NFW_VIR,
];

static CONCENTRATION_KEYS: [&str; 3] = [
    DUFFY2008_200C_FULL_Z0_2.key,
    DUTTONMACCIO2014_NFW_200C.key,
    DUTTONMACCIO2014_NFW_VIR.key,
];

/// The keys of the concentration relations.
///
/// # Usage
///
/// Pass a checked key; the result is a static record.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_cosmo::halo_relations::concentration_relation_keys().len(), 3);
/// ```
///
/// # See also
///
/// - [`concentration_relation`]: the paired lookup.
///
/// # References
///
/// - Method: `docs/methods/halo_relations.md#concentration_relation_keys`
#[must_use]
pub fn concentration_relation_keys() -> &'static [&'static str] {
    &CONCENTRATION_KEYS
}

/// The concentration relation with exactly this key, or `None`.
///
/// # Usage
///
/// Pass a checked key; the result is a static record.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::halo_relations::concentration_relation;
/// assert!(concentration_relation("duffy2008_200c_full_z0_2").is_some());
/// assert!(concentration_relation("none").is_none());
/// ```
///
/// # See also
///
/// - [`concentration_relation_keys`]: the paired lookup.
///
/// # References
///
/// - Method: `docs/methods/halo_relations.md#concentration_relation`
#[must_use]
pub fn concentration_relation(key: &str) -> Option<&'static ConcentrationRelation> {
    CONCENTRATION_RELATIONS
        .iter()
        .copied()
        .find(|r| r.key == key)
}

/// The parameters of the halo multiplicity function
/// `f(sigma) = A(z) ((sigma/b(z))^(-a(z)) + 1) exp(-c(z)/sigma^2)`.
///
/// `A`, `a`, `b` and `c` are the values at z = 0; each has one exponent of `(1+z)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiplicitySet {
    /// The record key.
    pub key: &'static str,
    /// The citation.
    pub citation: &'static str,
    /// `A` at z = 0.
    pub a_amp: f64,
    /// `a` at z = 0.
    pub a_slope: f64,
    /// `b` at z = 0.
    pub b_scale: f64,
    /// `c` at z = 0.
    pub c_cut: f64,
    /// Exponents of `(1+z)` for `A`, `a`, `b` and `c`.
    pub z_exponents: [f64; 4],
    /// The redshift range of the calibration, or `None` when the reading states none.
    pub z_range: Option<(f64, f64)>,
    /// The halo definition.
    pub definition: HaloDefinition,
}

/// Tinker et al. 2008, Table 2 row 200, with the redshift evolution of Eqs. 5-8
/// (`read: direct`). The exponent of `b` is `-alpha` with `alpha(200) = 10^(-(0.75 /
/// log10(200/75))^1.2)`, a decimal computed by `tools/oracle/gen_halo.py` from the equation.
/// The exponent of `c` is 0.
pub const TINKER2008_TABLE2_DELTA200: MultiplicitySet = MultiplicitySet {
    key: "tinker2008_table2_delta200",
    citation: "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706, Table 2 and Eqs. 2, 3, 5-8",
    a_amp: 0.186,  // cited: Tinker et al. 2008, Table 2 row 200
    a_slope: 1.47, // cited: Tinker et al. 2008, Table 2 row 200
    b_scale: 2.57, // cited: Tinker et al. 2008, Table 2 row 200
    c_cut: 1.19,   // cited: Tinker et al. 2008, Table 2 row 200
    z_exponents: [
        -0.14, // cited: Tinker et al. 2008, Eqs. 5-8
        -0.06, // cited: Tinker et al. 2008, Eqs. 5-8
        // exact-ok-begin: -10^(-(0.75 / log10(200/75))^1.2), one 17-digit constant (tools/oracle/gen_halo.py)
        -0.010_675_628_652_295_906,
        // exact-ok-end
        0.0,
    ],
    z_range: Some((0.0, 2.5)),
    definition: HaloDefinition::Mean(200.0),
};

static MULTIPLICITY_SETS: [&MultiplicitySet; 1] = [&TINKER2008_TABLE2_DELTA200];
static MULTIPLICITY_KEYS: [&str; 1] = [TINKER2008_TABLE2_DELTA200.key];

/// The keys of the multiplicity sets.
///
/// # Usage
///
/// Pass a checked key; the result is a static record.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_cosmo::halo_relations::multiplicity_set_keys().len(), 1);
/// ```
///
/// # See also
///
/// - [`multiplicity_set`]: the paired lookup.
///
/// # References
///
/// - Method: `docs/methods/halo_relations.md#multiplicity_set_keys`
#[must_use]
pub fn multiplicity_set_keys() -> &'static [&'static str] {
    &MULTIPLICITY_KEYS
}

/// The multiplicity set with exactly this key, or `None`.
///
/// # Usage
///
/// Pass a checked key; the result is a static record.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::halo_relations::multiplicity_set;
/// assert!(multiplicity_set("tinker2008_table2_delta200").is_some());
/// ```
///
/// # See also
///
/// - [`multiplicity_set_keys`]: the paired lookup.
///
/// # References
///
/// - Method: `docs/methods/halo_relations.md#multiplicity_set`
#[must_use]
pub fn multiplicity_set(key: &str) -> Option<&'static MultiplicitySet> {
    MULTIPLICITY_SETS.iter().copied().find(|s| s.key == key)
}

/// Tells you the median NFW concentration of a halo of a given mass and redshift, from a named
/// relation. Use it to set the concentration input of the NFW functions.
///
/// The mass is in `M_sun/h` (a mass in solar masses times `h = h0/100`) and uses the
/// `definition` of the relation. Outside the redshift range of the relation the function gives
/// the value of the equation. The scatter and the coefficient errors are not used.
///
/// # Usage
///
/// Pick a relation with `concentration_relation`. `mass_msun_per_h` is finite and above 0; `z`
/// is finite and at least 0. The result has no unit.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `mass_msun_per_h` is not finite and above 0, or `z` is not finite
///   and at least 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::halo_relations::concentration_relation;
/// use ricemath_cosmo::halo_concentration;
/// let rel = concentration_relation("duffy2008_200c_full_z0_2").unwrap();
/// let c = halo_concentration(rel, 2.0e12_f64, 0.0).unwrap();
/// assert!((c - 5.71).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`halo_multiplicity`]: the other relation kind.
///
/// # References
///
/// - Method: `docs/methods/halo_relations.md#halo_concentration`
/// - Duffy (2008), constants, locator: Table 1; read directly.
/// - Dutton (2014), formula, locator: Eqs. 8-13; read directly.
pub fn halo_concentration<T: Float>(
    relation: &ConcentrationRelation,
    mass_msun_per_h: T,
    z: T,
) -> Result<T, Error> {
    if !(mass_msun_per_h.is_finite() && mass_msun_per_h > T::ZERO) {
        return Err(Error::InvalidInput {
            name: "mass_msun_per_h",
            reason: "must be finite and above 0",
        });
    }
    if !(z.is_finite() && z >= T::ZERO) {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be finite and at least 0",
        });
    }
    let ratio = mass_msun_per_h / T::from_f64(relation.pivot_mass_msun_per_h);
    let opz = T::ONE + z;
    let c = match relation.form {
        ConcentrationForm::PowerLaw { a, b, d } => {
            T::from_f64(a.value) * ratio.powf(T::from_f64(b.value)) * opz.powf(T::from_f64(d.value))
        }
        ConcentrationForm::LogLinear {
            a_0,
            a_inf,
            k,
            p,
            b_0,
            b_1,
        } => {
            let a_z = T::from_f64(a_inf)
                + T::from_f64(a_0 - a_inf) * (-(T::from_f64(k) * z.powf(T::from_f64(p)))).exp();
            let b_z = T::from_f64(b_0) + T::from_f64(b_1) * z;
            T::from_f64(10.0).powf(a_z + b_z * ratio.log10())
        }
    };
    if c.is_finite() {
        Ok(c)
    } else {
        Err(Error::NoValue {
            reason: "the concentration is not finite",
        })
    }
}

/// Tells you the halo multiplicity function `f(sigma)` of a named set at a redshift. Use it to
/// build a halo mass function: `dn/dM = f (rho_m/M) d ln(1/sigma)/dM`.
///
/// `f = A(z) ((sigma/b(z))^(-a(z)) + 1) exp(-c(z)/sigma^2)`; each of A, a, b and c is its value at
/// z = 0 times `(1+z)` to the exponent of the set. `sigma` is the linear rms density fluctuation
/// at redshift `z` in the sphere that holds the mass `M` at the mean matter density. The caller
/// gives it. Outside the redshift range of the set the function gives the value of the equation.
///
/// # Usage
///
/// `sigma` is finite and above 0; `z` is finite and at least 0. The result has no unit.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `sigma` is not finite and above 0, or `z` is not finite and at
///   least 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::halo_relations::multiplicity_set;
/// use ricemath_cosmo::halo_multiplicity;
/// let set = multiplicity_set("tinker2008_table2_delta200").unwrap();
/// let f = halo_multiplicity(set, 0.8_f64, 0.0).unwrap();
/// assert!(f > 0.18 && f < 0.20);
/// ```
///
/// # See also
///
/// - [`halo_concentration`]: the other relation kind.
///
/// # References
///
/// - Method: `docs/methods/halo_relations.md#halo_multiplicity`
/// - Tinker (2008), formula, locator: Table 2 and Eqs. 2, 3, 5-8; read directly.
pub fn halo_multiplicity<T: Float>(set: &MultiplicitySet, sigma: T, z: T) -> Result<T, Error> {
    if !(sigma.is_finite() && sigma > T::ZERO) {
        return Err(Error::InvalidInput {
            name: "sigma",
            reason: "must be finite and above 0",
        });
    }
    if !(z.is_finite() && z >= T::ZERO) {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be finite and at least 0",
        });
    }
    let opz = T::ONE + z;
    let at = |v: f64, e: f64| T::from_f64(v) * opz.powf(T::from_f64(e));
    let [ea, ea2, eb, ec] = set.z_exponents;
    let amp = at(set.a_amp, ea);
    let slope = at(set.a_slope, ea2);
    let scale = at(set.b_scale, eb);
    let cut = at(set.c_cut, ec);
    let arg = cut / (sigma * sigma);
    // exp(-arg) is 0 for arg above 800 in both types; skip the power, which could overflow.
    if arg > T::from_f64(800.0) {
        return Ok(T::ZERO);
    }
    let shape = (sigma / scale).powf(-slope) + T::ONE;
    let f = amp * shape * (-arg).exp();
    if f.is_finite() {
        Ok(f)
    } else {
        Err(Error::NoValue {
            reason: "the multiplicity is not finite",
        })
    }
}

#[rustfmt::skip]
#[path = "generated/halo_relations.rs"]
mod forms;
pub use forms::*;
