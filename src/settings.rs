//! A settings record with cited defaults, config text forms and functions that use the settings.
//!
//! Every default is a choice of the library and no judgment about the papers; the documentation of
//! each key names its source. A researcher changes a value as an attribute of [`Settings`], in the
//! section `cosmo:` of a `.yml` text, or in a `RICEMATH_COSMO_*` line of a `.env` text. The core
//! reads no file and no environment, and allocates nothing. The text forms are in
//! `docs/pages/settings.md`.
//!
//! ```
//! use ricemath_cosmo::settings::{Settings, comoving_distance_with};
//! let mut s = Settings::DEFAULT;
//! let d0 = comoving_distance_with(&s, 1.0).unwrap();
//! s.apply_yaml("cosmo:\n  parameters.h0: 70\n").unwrap();
//! assert!(comoving_distance_with(&s, 1.0).unwrap() < d0);
//! ```
//!
//! The model is flat: the dark energy density is derived, as `Cosmology::flat` does it. The
//! settings `ode0`, `oc_h2` and `sum_m_nu_ev` of a set are not keys: the functions here do not use
//! them. Asymmetric errors of a set are written as their larger value (the standard deviation that
//! a function uses). The functions treat correlated parameters as independent.

pub use crate::uncertain_rest::{luminosity_erg_s_with_u, halo_radius_kpc_with_u, halo_mass_msun_with_u, halo_concentration_with_u, halo_multiplicity_with_u};

use crate::config::{
    ConfigError, ConfigErrorKind as Kind, ENV_PREFIX, env_key, err, full_key, scan,
};
use crate::error::Error;
use crate::halo::{halo_mass_msun, halo_radius_kpc, virial_overdensity_bn98};
use crate::halo_relations::{
    ConcentrationForm, ConcentrationRelation, DUTTONMACCIO2014_NFW_200C, HaloDefinition,
    MultiplicitySet, TINKER2008_TABLE2_DELTA200, concentration_relation, halo_concentration,
    halo_multiplicity, multiplicity_set,
};
use crate::model::{Cosmology, DarkEnergy, Radiation};
use crate::parameter_sets::{
    CosmologySet, PLANCK2018_TTTEEE_LOWE_LENSING, SetNumber, cosmology_set,
};
use crate::uncertain::{Measured, MeasuredCosmology, UncertainError};
use core::fmt;

/// The reference density of the halo overdensity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaloReference {
    /// The critical density at the redshift (default).
    Critical,
    /// The mean matter density at the redshift.
    Mean,
    /// The virial overdensity of Bryan and Norman (1998); `halo_overdensity` is not used.
    VirialBn98,
}

impl HaloReference {
    /// The name in config text.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::HaloReference;
    /// assert_eq!(HaloReference::Mean.name(), "mean");
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::set_named`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#haloreferencename`
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::Mean => "mean",
            Self::VirialBn98 => "virial_bn98",
        }
    }
    fn from_name(n: &str) -> Option<Self> {
        match n {
            "critical" => Some(Self::Critical),
            "mean" => Some(Self::Mean),
            "virial_bn98" => Some(Self::VirialBn98),
            _ => None,
        }
    }
}

/// The settings of the cosmology functions. Change a value as an attribute.
///
/// The defaults are choices of the library, not a judgment about the papers. `parameters` is a
/// copy of a [`CosmologySet`] (default: Planck 2018 TT,TE,EE+lowE+lensing, Table 2). The standard
/// deviation that a function uses is the larger of the two errors of a number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The cosmological parameters. `ode0`, `oc_h2` and `sum_m_nu_ev` are not used.
    pub parameters: CosmologySet,
    /// The standard deviation of `parameters.t_cmb0`, in K. Default 0.
    pub t_cmb0_sd: f64,
    /// The standard deviation of `parameters.n_eff`. Default 0.
    pub n_eff_sd: f64,
    /// With `true` (default) the model has photons and massless neutrinos; with `false`, none.
    pub include_radiation: bool,
    /// The dark energy equation of state today (default -1, exact).
    pub w0: Measured<f64>,
    /// The change of the equation of state with `1 - a` (default 0, exact).
    pub wa: Measured<f64>,
    /// The halo overdensity (default 200), above 0.
    pub halo_overdensity: f64,
    /// The reference density of `halo_overdensity` (default critical).
    pub halo_reference: HaloReference,
    /// The concentration relation (default Dutton and Maccio 2014, NFW, 200c).
    pub concentration_relation: ConcentrationRelation,
    /// The halo multiplicity function (default Tinker et al. 2008, Table 2, delta 200).
    pub multiplicity_function: MultiplicitySet,
}

impl Default for Settings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Slot {
    Parameters,
    H0,
    Om0,
    ObH2,
    Ns,
    Sigma8,
    TCmb0,
    NEff,
    IncludeRadiation,
    W0,
    Wa,
    HaloOverdensity,
    HaloReference,
    Concentration,
    CA,
    CB,
    CD,
    CA0,
    CAInf,
    CK,
    CP,
    CB0,
    CB1,
    CPivot,
    CScatter,
    Multiplicity,
    MA,
    MSlope,
    MB,
    MC,
    MZ0,
    MZ1,
    MZ2,
    MZ3,
}

struct Key {
    name: &'static str,
    slot: Slot,
    sd: bool,
    unit: &'static str,
    cite: &'static str,
    loc: &'static str,
    lo: f64,
    lo_open: bool,
    hi: f64,
    text: &'static str,
}

const PL: &str = PLANCK2018_TTTEEE_LOWE_LENSING.citation;
const PL_TABLE: &str = PLANCK2018_TTTEEE_LOWE_LENSING.table;
const DM: &str = DUTTONMACCIO2014_NFW_200C.citation;
const TK: &str = TINKER2008_TABLE2_DELTA200.citation;
const LIB: &str = "choice of the library";
const INF: f64 = f64::INFINITY;

const fn key(
    name: &'static str,
    slot: Slot,
    sd: bool,
    unit: &'static str,
    cite: &'static str,
    loc: &'static str,
    (lo, lo_open, hi): (f64, bool, f64),
    text: &'static str,
) -> Key {
    Key {
        name,
        slot,
        sd,
        unit,
        cite,
        loc,
        lo,
        lo_open,
        hi,
        text,
    }
}

const ANY: (f64, bool, f64) = (-INF, true, INF);
const POS: (f64, bool, f64) = (0.0, true, INF);
const NONNEG: (f64, bool, f64) = (0.0, false, INF);

/// The one table of keys: the setters, the parser and the written text use it, in this order.
static KEYS: [Key; 34] = [
    key(
        "parameters",
        Slot::Parameters,
        false,
        "name",
        PL,
        PL_TABLE,
        ANY,
        "named set of cosmological parameters",
    ),
    key(
        "parameters.h0",
        Slot::H0,
        true,
        "km/s/Mpc",
        PL,
        PL_TABLE,
        POS,
        "Hubble constant",
    ),
    key(
        "parameters.om0",
        Slot::Om0,
        true,
        "1",
        PL,
        PL_TABLE,
        (0.0, true, 1.0),
        "matter density, fraction of critical",
    ),
    key(
        "parameters.ob_h2",
        Slot::ObH2,
        true,
        "1",
        PL,
        PL_TABLE,
        POS,
        "baryon density Omega_b h^2",
    ),
    key(
        "parameters.n_s",
        Slot::Ns,
        true,
        "1",
        PL,
        PL_TABLE,
        ANY,
        "scalar spectral index",
    ),
    key(
        "parameters.sigma8",
        Slot::Sigma8,
        true,
        "1",
        PL,
        PL_TABLE,
        POS,
        "matter fluctuation amplitude sigma_8",
    ),
    key(
        "parameters.t_cmb0",
        Slot::TCmb0,
        true,
        "K",
        PL,
        "text of the paper",
        NONNEG,
        "CMB temperature today",
    ),
    key(
        "parameters.n_eff",
        Slot::NEff,
        true,
        "1",
        PL,
        "text of the paper",
        NONNEG,
        "effective number of neutrino species",
    ),
    key(
        "include_radiation",
        Slot::IncludeRadiation,
        false,
        "1",
        LIB,
        "missing",
        (0.0, false, 1.0),
        "1 with photons and massless neutrinos, 0 without",
    ),
    key(
        "w0",
        Slot::W0,
        true,
        "1",
        LIB,
        "missing",
        ANY,
        "dark energy equation of state today",
    ),
    key(
        "wa",
        Slot::Wa,
        true,
        "1",
        LIB,
        "missing",
        ANY,
        "change of the equation of state with 1 - a",
    ),
    key(
        "halo_overdensity",
        Slot::HaloOverdensity,
        false,
        "1",
        LIB,
        "missing",
        POS,
        "halo overdensity; not used with virial_bn98",
    ),
    key(
        "halo_reference",
        Slot::HaloReference,
        false,
        "name",
        LIB,
        "missing",
        ANY,
        "critical, mean or virial_bn98",
    ),
    key(
        "concentration_relation",
        Slot::Concentration,
        false,
        "name",
        DM,
        "Eqs. 8, 10, 11",
        ANY,
        "named concentration-mass relation",
    ),
    key(
        "concentration_relation.a",
        Slot::CA,
        true,
        "1",
        DM,
        "missing",
        ANY,
        "power law amplitude",
    ),
    key(
        "concentration_relation.b",
        Slot::CB,
        true,
        "1",
        DM,
        "missing",
        ANY,
        "power law mass exponent",
    ),
    key(
        "concentration_relation.d",
        Slot::CD,
        true,
        "1",
        DM,
        "missing",
        ANY,
        "power law redshift exponent",
    ),
    key(
        "concentration_relation.a_0",
        Slot::CA0,
        false,
        "1",
        DM,
        "Eq. 10",
        ANY,
        "log-linear a at z = 0",
    ),
    key(
        "concentration_relation.a_inf",
        Slot::CAInf,
        false,
        "1",
        DM,
        "Eq. 10",
        ANY,
        "log-linear a at high z",
    ),
    key(
        "concentration_relation.k",
        Slot::CK,
        false,
        "1",
        DM,
        "Eq. 10",
        ANY,
        "log-linear rate k",
    ),
    key(
        "concentration_relation.p",
        Slot::CP,
        false,
        "1",
        DM,
        "Eq. 10",
        ANY,
        "log-linear exponent p",
    ),
    key(
        "concentration_relation.b_0",
        Slot::CB0,
        false,
        "1",
        DM,
        "Eq. 11",
        ANY,
        "log-linear b at z = 0",
    ),
    key(
        "concentration_relation.b_1",
        Slot::CB1,
        false,
        "1",
        DM,
        "Eq. 11",
        ANY,
        "log-linear change of b with z",
    ),
    key(
        "concentration_relation.pivot_mass_msun_per_h",
        Slot::CPivot,
        false,
        "M_sun/h",
        DM,
        "missing",
        POS,
        "pivot mass",
    ),
    key(
        "concentration_relation.scatter_log10_c",
        Slot::CScatter,
        false,
        "dex",
        DM,
        "missing",
        NONNEG,
        "scatter in log10 c; not used by the functions",
    ),
    key(
        "multiplicity_function",
        Slot::Multiplicity,
        false,
        "name",
        TK,
        "Table 2",
        ANY,
        "named halo multiplicity function",
    ),
    key(
        "multiplicity_function.a_amp",
        Slot::MA,
        false,
        "1",
        TK,
        "Table 2",
        ANY,
        "amplitude A at z = 0",
    ),
    key(
        "multiplicity_function.a_slope",
        Slot::MSlope,
        false,
        "1",
        TK,
        "Table 2",
        ANY,
        "slope a at z = 0",
    ),
    key(
        "multiplicity_function.b_scale",
        Slot::MB,
        false,
        "1",
        TK,
        "Table 2",
        ANY,
        "scale b at z = 0",
    ),
    key(
        "multiplicity_function.c_cut",
        Slot::MC,
        false,
        "1",
        TK,
        "Table 2",
        ANY,
        "cut c at z = 0",
    ),
    key(
        "multiplicity_function.z_exponents_0",
        Slot::MZ0,
        false,
        "1",
        TK,
        "missing",
        ANY,
        "exponent of (1+z) of A",
    ),
    key(
        "multiplicity_function.z_exponents_1",
        Slot::MZ1,
        false,
        "1",
        TK,
        "missing",
        ANY,
        "exponent of (1+z) of a",
    ),
    key(
        "multiplicity_function.z_exponents_2",
        Slot::MZ2,
        false,
        "1",
        TK,
        "missing",
        ANY,
        "exponent of (1+z) of b",
    ),
    key(
        "multiplicity_function.z_exponents_3",
        Slot::MZ3,
        false,
        "1",
        TK,
        "missing",
        ANY,
        "exponent of (1+z) of c",
    ),
];

fn is_select(s: Slot) -> bool {
    matches!(
        s,
        Slot::Parameters | Slot::HaloReference | Slot::Concentration | Slot::Multiplicity
    )
}

fn lookup(name: &str) -> Option<(&'static Key, bool)> {
    if let Some(k) = KEYS.iter().find(|k| k.name == name) {
        return Some((k, false));
    }
    let base = name.strip_suffix("_sd")?;
    KEYS.iter()
        .find(|k| k.name == base && k.sd)
        .map(|k| (k, true))
}

/// The limit of the size of a numerator and of a denominator of a fraction: 2^53.
const FRACTION_LIMIT: u64 = 1 << 53;

/// The `f64` nearest to the fraction `num / den`.
///
/// Both integers are at most 2^53 in size, so each conversion to `f64` is exact and the one
/// division is correctly rounded: the result is the `f64` nearest to the fraction.
///
/// # Errors
///
/// `None` when `den` is below 1, or when `num` or `den` is above 2^53 in size.
///
/// # Usage
///
/// Use it for an exact number such as 1/3; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::fraction;
/// assert_eq!(fraction(1, 4), Some(0.25));
/// assert_eq!(fraction(1, 0), None);
/// assert_eq!(fraction(i64::MIN, 1), None);
/// ```
///
/// # See also
///
/// - [`Settings::set_fraction`].
///
/// # References
///
/// - Method: `docs/methods/config.md#fraction`
#[must_use]
pub const fn fraction(num: i64, den: i64) -> Option<f64> {
    if den < 1 || den.unsigned_abs() > FRACTION_LIMIT || num.unsigned_abs() > FRACTION_LIMIT {
        return None;
    }
    Some(exact_integer(num) / exact_integer(den))
}

/// Converts an integer already checked by `fraction` to have magnitude at most 2^53.
const fn exact_integer(value: i64) -> f64 {
    let magnitude = value.unsigned_abs();
    if magnitude == 0 {
        return 0.0;
    }
    // Normalize the leading one to bit 63, then discard it and the 11 low zero bits.
    // The bound ensures those discarded low bits are zero, including for 2^53 itself.
    let zeros = magnitude.leading_zeros();
    let significand = ((magnitude << zeros) >> 11) & ((1_u64 << 52) - 1);
    let exponent = (1023 + 63 - zeros as u64) << 52;
    let sign = if value < 0 { 1_u64 << 63 } else { 0 };
    f64::from_bits(sign | exponent | significand)
}

/// Parses the text `p/q`: an optional sign, digits, `/`, digits.
fn parse_fraction(v: &str) -> Result<f64, Kind> {
    let (p, q) = v.split_once('/').ok_or(Kind::BadNumber)?;
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let (neg, p) = match p.as_bytes().first() {
        Some(b'-') => (true, &p[1..]),
        Some(b'+') => (false, &p[1..]),
        _ => (false, p),
    };
    if !digits(p) || !digits(q) {
        return Err(Kind::BadNumber);
    }
    let pn: i64 = p.parse().map_err(|_| Kind::BadNumber)?;
    let qn: i64 = q.parse().map_err(|_| Kind::BadNumber)?;
    fraction(if neg { -pn } else { pn }, qn).ok_or(Kind::BadNumber)
}

fn parse_num(v: &str) -> Result<f64, Kind> {
    if v.contains('/') {
        return parse_fraction(v);
    }
    match v.parse::<f64>() {
        Ok(x) if x.is_finite() => Ok(x),
        _ => Err(Kind::BadNumber),
    }
}

/// The text `p/q` of an exact value, or `None` when the decimal text is better.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::float_cmp,
    reason = "q is at most 100000 and p is at most 9e15 in size: both casts are exact; the integer test compares exactly on purpose"
)]
fn fraction_text(v: f64) -> Option<(i64, i64)> {
    if !v.is_finite() || v.abs() >= 4.5e15 || v == (v as i64) as f64 {
        return None;
    }
    let dec = alloc_free_digits(v);
    if dec <= 15 {
        return None;
    }
    for q in 1..=100_000_i64 {
        let x = v * q as f64;
        if x.abs() > 9.0e15 {
            break;
        }
        // Round half away from zero without `f64::round` (not in no_std core).
        let p = if x < 0.0 {
            (x - 0.5) as i64
        } else {
            (x + 0.5) as i64
        };
        if fraction(p, q).is_some_and(|x| x.to_bits() == v.to_bits()) {
            return Some((p, q));
        }
    }
    None
}

/// The number of significant digits of the shortest decimal text of `v`.
fn alloc_free_digits(v: f64) -> usize {
    use fmt::Write;
    struct Count(usize, bool);
    impl Write for Count {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            for b in s.bytes() {
                if b == b'e' {
                    self.1 = true;
                }
                if !self.1 && b.is_ascii_digit() {
                    self.0 += 1;
                }
            }
            Ok(())
        }
    }
    // `{:e}` prints the shortest digits, one before the point.
    let mut c = Count(0, false);
    let _ = write!(c, "{:e}", v.abs());
    c.0
}

fn set_number_sd(n: SetNumber) -> f64 {
    n.err_plus.max(n.err_minus)
}

fn with_value(n: &mut SetNumber, v: f64) {
    *n = SetNumber {
        value: v,
        err_plus: 0.0,
        err_minus: 0.0,
    };
}

fn with_sd(n: &mut SetNumber, sd: f64) {
    n.err_plus = sd;
    n.err_minus = sd;
}

impl Settings {
    /// The defaults: Planck 2018 TT,TE,EE+lowE+lensing, radiation on, a cosmological constant,
    /// halo overdensity 200 times critical, Dutton and Maccio 2014 (NFW, 200c) and Tinker et al.
    /// 2008 (Table 2, delta 200). Each is a choice of the library.
    pub const DEFAULT: Self = Self {
        parameters: PLANCK2018_TTTEEE_LOWE_LENSING,
        t_cmb0_sd: 0.0,
        n_eff_sd: 0.0,
        include_radiation: true,
        w0: Measured::exact(-1.0),
        wa: Measured::exact(0.0),
        halo_overdensity: 200.0,
        halo_reference: HaloReference::Critical,
        concentration_relation: DUTTONMACCIO2014_NFW_200C,
        multiplicity_function: TINKER2008_TABLE2_DELTA200,
    };

    fn accepts(&self, slot: Slot) -> bool {
        let power = matches!(
            self.concentration_relation.form,
            ConcentrationForm::PowerLaw { .. }
        );
        match slot {
            Slot::CA | Slot::CB | Slot::CD => power,
            Slot::CA0 | Slot::CAInf | Slot::CK | Slot::CP | Slot::CB0 | Slot::CB1 => !power,
            _ => true,
        }
    }

    fn value_of(&self, slot: Slot) -> Option<f64> {
        let m = &self.multiplicity_function;
        let c = &self.concentration_relation;
        match (slot, c.form) {
            (Slot::CA, ConcentrationForm::PowerLaw { a, .. }) => return Some(a.value),
            (Slot::CB, ConcentrationForm::PowerLaw { b, .. }) => return Some(b.value),
            (Slot::CD, ConcentrationForm::PowerLaw { d, .. }) => return Some(d.value),
            (Slot::CA0, ConcentrationForm::LogLinear { a_0, .. }) => return Some(a_0),
            (Slot::CAInf, ConcentrationForm::LogLinear { a_inf, .. }) => return Some(a_inf),
            (Slot::CK, ConcentrationForm::LogLinear { k, .. }) => return Some(k),
            (Slot::CP, ConcentrationForm::LogLinear { p, .. }) => return Some(p),
            (Slot::CB0, ConcentrationForm::LogLinear { b_0, .. }) => return Some(b_0),
            (Slot::CB1, ConcentrationForm::LogLinear { b_1, .. }) => return Some(b_1),
            _ => {}
        }
        match slot {
            Slot::H0 => Some(self.parameters.h0.value),
            Slot::Om0 => Some(self.parameters.om0.value),
            Slot::ObH2 => Some(self.parameters.ob_h2.value),
            Slot::Ns => Some(self.parameters.n_s.value),
            Slot::Sigma8 => Some(self.parameters.sigma8.value),
            Slot::TCmb0 => self.parameters.t_cmb0,
            Slot::NEff => self.parameters.n_eff,
            Slot::IncludeRadiation => Some(f64::from(u8::from(self.include_radiation))),
            Slot::W0 => Some(self.w0.value()),
            Slot::Wa => Some(self.wa.value()),
            Slot::HaloOverdensity => Some(self.halo_overdensity),
            Slot::HaloReference => Some(match self.halo_reference {
                HaloReference::Critical => 0.0,
                HaloReference::Mean => 1.0,
                HaloReference::VirialBn98 => 2.0,
            }),
            Slot::CPivot => Some(c.pivot_mass_msun_per_h),
            Slot::CScatter => c.scatter_log10_c,
            Slot::MA => Some(m.a_amp),
            Slot::MSlope => Some(m.a_slope),
            Slot::MB => Some(m.b_scale),
            Slot::MC => Some(m.c_cut),
            Slot::MZ0 => Some(m.z_exponents[0]),
            Slot::MZ1 => Some(m.z_exponents[1]),
            Slot::MZ2 => Some(m.z_exponents[2]),
            Slot::MZ3 => Some(m.z_exponents[3]),
            _ => None,
        }
    }

    fn sd_of(&self, slot: Slot) -> Option<f64> {
        let p = &self.parameters;
        match (slot, self.concentration_relation.form) {
            (Slot::CA, ConcentrationForm::PowerLaw { a, .. }) => return a.std_dev,
            (Slot::CB, ConcentrationForm::PowerLaw { b, .. }) => return b.std_dev,
            (Slot::CD, ConcentrationForm::PowerLaw { d, .. }) => return d.std_dev,
            _ => {}
        }
        match slot {
            Slot::H0 => Some(set_number_sd(p.h0)),
            Slot::Om0 => Some(set_number_sd(p.om0)),
            Slot::ObH2 => Some(set_number_sd(p.ob_h2)),
            Slot::Ns => Some(set_number_sd(p.n_s)),
            Slot::Sigma8 => Some(set_number_sd(p.sigma8)),
            Slot::TCmb0 => p.t_cmb0.map(|_| self.t_cmb0_sd),
            Slot::NEff => p.n_eff.map(|_| self.n_eff_sd),
            Slot::W0 => Some(self.w0.std_dev()),
            Slot::Wa => Some(self.wa.std_dev()),
            _ => None,
        }
    }

    fn put_value(&mut self, slot: Slot, v: f64) {
        let c = &mut self.concentration_relation;
        let zero = |s: Option<f64>| s.map(|_| 0.0);
        match (slot, &mut c.form) {
            (Slot::CA, ConcentrationForm::PowerLaw { a, .. }) => {
                a.value = v;
                a.std_dev = zero(a.std_dev);
            }
            (Slot::CB, ConcentrationForm::PowerLaw { b, .. }) => {
                b.value = v;
                b.std_dev = zero(b.std_dev);
            }
            (Slot::CD, ConcentrationForm::PowerLaw { d, .. }) => {
                d.value = v;
                d.std_dev = zero(d.std_dev);
            }
            (Slot::CA0, ConcentrationForm::LogLinear { a_0, .. }) => *a_0 = v,
            (Slot::CAInf, ConcentrationForm::LogLinear { a_inf, .. }) => *a_inf = v,
            (Slot::CK, ConcentrationForm::LogLinear { k, .. }) => *k = v,
            (Slot::CP, ConcentrationForm::LogLinear { p, .. }) => *p = v,
            (Slot::CB0, ConcentrationForm::LogLinear { b_0, .. }) => *b_0 = v,
            (Slot::CB1, ConcentrationForm::LogLinear { b_1, .. }) => *b_1 = v,
            _ => self.put_plain(slot, v),
        }
    }

    fn put_plain(&mut self, slot: Slot, v: f64) {
        let m = &mut self.multiplicity_function;
        match slot {
            Slot::H0 => with_value(&mut self.parameters.h0, v),
            Slot::Om0 => with_value(&mut self.parameters.om0, v),
            Slot::ObH2 => with_value(&mut self.parameters.ob_h2, v),
            Slot::Ns => with_value(&mut self.parameters.n_s, v),
            Slot::Sigma8 => with_value(&mut self.parameters.sigma8, v),
            Slot::TCmb0 => {
                self.parameters.t_cmb0 = Some(v);
                self.t_cmb0_sd = 0.0;
            }
            Slot::NEff => {
                self.parameters.n_eff = Some(v);
                self.n_eff_sd = 0.0;
            }
            Slot::IncludeRadiation => self.include_radiation = v != 0.0,
            Slot::W0 => self.w0 = Measured::exact(v),
            Slot::Wa => self.wa = Measured::exact(v),
            Slot::HaloOverdensity => self.halo_overdensity = v,
            Slot::CPivot => self.concentration_relation.pivot_mass_msun_per_h = v,
            Slot::CScatter => self.concentration_relation.scatter_log10_c = Some(v),
            Slot::MA => m.a_amp = v,
            Slot::MSlope => m.a_slope = v,
            Slot::MB => m.b_scale = v,
            Slot::MC => m.c_cut = v,
            Slot::MZ0 => m.z_exponents[0] = v,
            Slot::MZ1 => m.z_exponents[1] = v,
            Slot::MZ2 => m.z_exponents[2] = v,
            Slot::MZ3 => m.z_exponents[3] = v,
            _ => {}
        }
    }

    fn put_sd(&mut self, slot: Slot, sd: f64) -> Result<(), Kind> {
        let p = &mut self.parameters;
        match (slot, &mut self.concentration_relation.form) {
            (Slot::CA, ConcentrationForm::PowerLaw { a, .. }) => a.std_dev = Some(sd),
            (Slot::CB, ConcentrationForm::PowerLaw { b, .. }) => b.std_dev = Some(sd),
            (Slot::CD, ConcentrationForm::PowerLaw { d, .. }) => d.std_dev = Some(sd),
            _ => match slot {
                Slot::H0 => with_sd(&mut p.h0, sd),
                Slot::Om0 => with_sd(&mut p.om0, sd),
                Slot::ObH2 => with_sd(&mut p.ob_h2, sd),
                Slot::Ns => with_sd(&mut p.n_s, sd),
                Slot::Sigma8 => with_sd(&mut p.sigma8, sd),
                Slot::TCmb0 if p.t_cmb0.is_some() => self.t_cmb0_sd = sd,
                Slot::NEff if p.n_eff.is_some() => self.n_eff_sd = sd,
                Slot::W0 => {
                    self.w0 =
                        Measured::new(self.w0.value(), sd).map_err(|_| Kind::NegativeStdDev)?;
                }
                Slot::Wa => {
                    self.wa =
                        Measured::new(self.wa.value(), sd).map_err(|_| Kind::NegativeStdDev)?;
                }
                _ => return Err(Kind::UnknownKey),
            },
        }
        Ok(())
    }

    fn select(&mut self, slot: Slot, name: &str) -> Result<(), Kind> {
        match slot {
            Slot::Parameters => {
                self.parameters = *cosmology_set(name).map_err(|_| Kind::UnknownSet)?;
                self.t_cmb0_sd = 0.0;
                self.n_eff_sd = 0.0;
            }
            Slot::HaloReference => {
                self.halo_reference = HaloReference::from_name(name).ok_or(Kind::UnknownSet)?;
            }
            Slot::Concentration => {
                self.concentration_relation =
                    *concentration_relation(name).ok_or(Kind::UnknownSet)?;
            }
            _ => {
                self.multiplicity_function = *multiplicity_set(name).ok_or(Kind::UnknownSet)?;
            }
        }
        Ok(())
    }

    fn apply_one(&mut self, k: &Key, is_sd: bool, val: &str) -> Result<(), Kind> {
        if is_select(k.slot) {
            return self.select(k.slot, val);
        }
        let v = parse_num(val)?;
        if !self.accepts(k.slot) {
            return Err(Kind::UnknownKey);
        }
        if is_sd {
            if v < 0.0 {
                return Err(Kind::NegativeStdDev);
            }
            return self.put_sd(k.slot, v);
        }
        check_range(k, v)?;
        self.put_value(k.slot, v);
        Ok(())
    }

    /// The number of a numeric key, or the index (0, 1, 2) of `halo_reference`. A key with
    /// `_sd` gives the standard deviation. The set fields have no number.
    ///
    /// # Errors
    ///
    /// `UnknownKey` for a key that is not in the table or has no value now, `NotSupported` for
    /// a set field.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.get("halo_overdensity").unwrap(), 200.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::set`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsget`
    pub fn get(&self, key: &str) -> Result<f64, ConfigError> {
        let e = |k| err(k, 0, 0, 0);
        let (k, sd) = lookup(key).ok_or_else(|| e(Kind::UnknownKey))?;
        if matches!(
            k.slot,
            Slot::Parameters | Slot::Concentration | Slot::Multiplicity
        ) {
            return Err(e(Kind::NotSupported));
        }
        let r = if sd {
            self.sd_of(k.slot)
        } else {
            self.value_of(k.slot)
        };
        r.ok_or_else(|| e(Kind::UnknownKey))
    }

    /// Sets a numeric key (`key_sd` sets its standard deviation). A value makes the standard
    /// deviation 0, as in the config text.
    ///
    /// # Errors
    ///
    /// `UnknownKey`, `BadNumber`, `OutOfRange`, `NegativeStdDev`; `NotSupported` for a set field
    /// (use [`Settings::set_named`]). The settings stay unchanged on an error.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set("halo_overdensity", 500.0).unwrap();
    /// assert_eq!(s.halo_overdensity, 500.0);
    /// assert!(s.set("halo_overdensity", -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::get`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsset`
    pub fn set(&mut self, key: &str, value: f64) -> Result<(), ConfigError> {
        let e = |k| err(k, 0, 0, 0);
        let (k, sd) = lookup(key).ok_or_else(|| e(Kind::UnknownKey))?;
        if is_select(k.slot) {
            return Err(e(Kind::NotSupported));
        }
        if !value.is_finite() {
            return Err(e(Kind::BadNumber));
        }
        let mut w = *self;
        if !w.accepts(k.slot) {
            return Err(e(Kind::UnknownKey));
        }
        if sd {
            if value < 0.0 {
                return Err(e(Kind::NegativeStdDev));
            }
            w.put_sd(k.slot, value).map_err(e)?;
        } else {
            check_range(k, value).map_err(e)?;
            w.put_value(k.slot, value);
        }
        *self = w;
        Ok(())
    }

    /// Sets a numeric key to the fraction `num / den`. The key has a standard deviation of 0
    /// afterwards where it has one.
    ///
    /// # Errors
    ///
    /// `BadNumber` for a refused fraction (see [`fraction`]); the other errors of
    /// [`Settings::set`]. The settings stay unchanged on an error.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_fraction("halo_overdensity", 1000, 3).unwrap();
    /// assert_eq!(s.halo_overdensity, 1000.0 / 3.0);
    /// assert!(s.set_fraction("halo_overdensity", 1, 0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::set`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#settingsset_fraction`
    pub fn set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError> {
        if let Some(v) = fraction(num, den) {
            return self.set(key, v);
        }
        let kind = if lookup(key).is_none() {
            Kind::UnknownKey
        } else {
            Kind::BadNumber
        };
        Err(err(kind, 0, 0, 0))
    }

    /// Selects a named set or choice: `parameters`, `concentration_relation`,
    /// `multiplicity_function` or `halo_reference`.
    ///
    /// # Errors
    ///
    /// `UnknownKey` for another key; `UnknownSet` when `name` is not a named set of the field.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_named("parameters", "planck2018_ttteee_lowe_lensing_bao").unwrap();
    /// assert_eq!(s.parameters.h0.value, 67.66);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::set`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsset_named`
    pub fn set_named(&mut self, key: &str, name: &str) -> Result<(), ConfigError> {
        let e = |k| err(k, 0, 0, 0);
        match lookup(key) {
            Some((k, false)) if is_select(k.slot) => self.select(k.slot, name).map_err(e),
            _ => Err(e(Kind::UnknownKey)),
        }
    }

    /// Checks every value against its range.
    ///
    /// # Errors
    ///
    /// `OutOfRange`, `BadNumber` or `NegativeStdDev` (line 0).
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// assert!(Settings::DEFAULT.validate().is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::set`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsvalidate`
    pub fn validate(&self) -> Result<(), ConfigError> {
        let e = |k| err(k, 0, 0, 0);
        for k in &KEYS {
            if is_select(k.slot) {
                continue;
            }
            if let Some(v) = self.value_of(k.slot) {
                check_range(k, v).map_err(e)?;
            }
            if let Some(sd) = self.sd_of(k.slot) {
                if !sd.is_finite() || sd < 0.0 {
                    return Err(e(Kind::NegativeStdDev));
                }
            }
        }
        Ok(())
    }

    /// The documentation of each key: unit, citation, locator, default, range and a line of text.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// assert!(Settings::info().any(|d| d.key == "parameters.h0"));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::get`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsinfo`
    pub fn info() -> impl Iterator<Item = KeyDoc> {
        KEYS.iter().map(|k| KeyDoc {
            key: k.name,
            unit: k.unit,
            citation: k.cite,
            locator: k.loc,
            default: if is_select(k.slot) {
                None
            } else {
                Self::DEFAULT.value_of(k.slot)
            },
            default_name: Self::DEFAULT.name_of(k.slot),
            min: k.lo,
            min_open: k.lo_open,
            max: k.hi,
            text: k.text,
        })
    }

    fn name_of(&self, slot: Slot) -> Option<&'static str> {
        match slot {
            Slot::Parameters => Some(self.parameters.key),
            Slot::HaloReference => Some(self.halo_reference.name()),
            Slot::Concentration => Some(self.concentration_relation.key),
            Slot::Multiplicity => Some(self.multiplicity_function.key),
            _ => None,
        }
    }

    fn cite_key(&self, name: &str) -> &'static str {
        if name.starts_with("parameters") {
            self.parameters.key
        } else if name.starts_with("concentration_relation") {
            self.concentration_relation.key
        } else if name.starts_with("multiplicity_function") {
            self.multiplicity_function.key
        } else {
            "library_choice"
        }
    }

    fn apply_text(&mut self, text: &str, env: bool) -> Result<usize, ConfigError> {
        let mut work = *self;
        scan(text, env, 0, &mut |e| {
            if e.header {
                return Ok(());
            }
            let mut b = [0u8; 96];
            let k = full_key(text, e, &mut b)?;
            let mut dup = false;
            scan(text, env, e.line, &mut |p| {
                let mut b2 = [0u8; 96];
                if !p.header && full_key(text, p, &mut b2).is_ok_and(|k2| k2 == k) {
                    dup = true;
                }
                Ok(())
            })?;
            if dup {
                return Err(err(Kind::DuplicateKey, e.line, e.ks, e.ke));
            }
            Ok(())
        })?;
        let mut count = 0usize;
        for phase in 1..=3u8 {
            scan(text, env, 0, &mut |e| {
                if e.header {
                    return Ok(());
                }
                let mut b = [0u8; 96];
                let name = full_key(text, e, &mut b)?;
                let (k, sd) =
                    lookup(name).ok_or_else(|| err(Kind::UnknownKey, e.line, e.ks, e.ke))?;
                let p = if is_select(k.slot) {
                    1
                } else if sd {
                    3
                } else {
                    2
                };
                if p != phase {
                    return Ok(());
                }
                let val = text.get(e.vs..e.ve).unwrap_or("");
                work.apply_one(k, sd, val).map_err(|kind| {
                    if kind == Kind::UnknownKey {
                        err(kind, e.line, e.ks, e.ke)
                    } else {
                        err(kind, e.line, e.vs, e.ve)
                    }
                })?;
                count += 1;
                Ok(())
            })?;
        }
        *self = work;
        Ok(count)
    }

    /// Applies the section `cosmo` of `.yml` text; gives the number of `key: value` lines applied.
    /// Nothing changes on an error.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] with the kind, the line and the byte range.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert_eq!(s.apply_yaml("cosmo:\n  w0: -0.9\n").unwrap(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::from_yaml`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsapply_yaml`
    pub fn apply_yaml(&mut self, text: &str) -> Result<usize, ConfigError> {
        self.apply_text(text, false)
    }

    /// Applies the text of a `.env` file; gives the number of lines applied. Lines whose name does
    /// not start with `RICEMATH_COSMO_` are ignored. Nothing changes on an error.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] with the kind, the line and the byte range.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert_eq!(s.apply_env_text("RICEMATH_COSMO_W0=-0.9\n").unwrap(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::apply_env_var`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsapply_env_text`
    pub fn apply_env_text(&mut self, text: &str) -> Result<usize, ConfigError> {
        self.apply_text(text, true)
    }

    /// Applies one environment variable; `false` when the name is not for this library.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] (line 0) when the name has the prefix and the key or value is wrong.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert!(s.apply_env_var("RICEMATH_COSMO_W0", "-0.9").unwrap());
    /// assert!(!s.apply_env_var("HOME", "x").unwrap());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::apply_env_text`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsapply_env_var`
    pub fn apply_env_var(&mut self, name: &str, value: &str) -> Result<bool, ConfigError> {
        let Some(rest) = name.strip_prefix(ENV_PREFIX) else {
            return Ok(false);
        };
        let mut b = [0u8; 96];
        let key = env_key(rest.as_bytes(), &mut b).ok_or_else(|| err(Kind::UnknownKey, 0, 0, 0))?;
        let (k, sd) = lookup(key).ok_or_else(|| err(Kind::UnknownKey, 0, 0, 0))?;
        let mut w = *self;
        w.apply_one(k, sd, value.trim())
            .map_err(|kind| err(kind, 0, 0, 0))?;
        *self = w;
        Ok(true)
    }

    /// The defaults, then [`Settings::apply_yaml`].
    ///
    /// # Errors
    ///
    /// The errors of `apply_yaml`.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let s = Settings::from_yaml("cosmo:\n  halo_overdensity: 500\n").unwrap();
    /// assert_eq!(s.halo_overdensity, 500.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::yaml`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsfrom_yaml`
    pub fn from_yaml(text: &str) -> Result<Self, ConfigError> {
        let mut s = Self::DEFAULT;
        s.apply_yaml(text)?;
        Ok(s)
    }

    /// The full settings as config text: the section `cosmo`, each line with a citation key.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let text = Settings::DEFAULT.yaml().to_string();
    /// assert_eq!(Settings::from_yaml(&text).unwrap(), Settings::DEFAULT);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::fingerprint`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsyaml`
    #[must_use]
    pub fn yaml(&self) -> impl fmt::Display + '_ {
        YamlText(self)
    }

    /// FNV-1a (64 bit) of the bytes of [`Settings::yaml`]. It identifies a set of settings in a
    /// paper or a log. It is not a security hash.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// let f = s.fingerprint();
    /// s.halo_overdensity = 500.0;
    /// assert_ne!(s.fingerprint(), f);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Settings::yaml`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#settingsfingerprint`
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        use fmt::Write;
        struct Fnv(u64);
        impl Write for Fnv {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                for &b in s.as_bytes() {
                    self.0 ^= u64::from(b);
                    self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
                }
                Ok(())
            }
        }
        let mut h = Fnv(0xcbf2_9ce4_8422_2325);
        let _ = write!(h, "{}", self.yaml());
        h.0
    }
}

fn check_range(k: &Key, v: f64) -> Result<(), Kind> {
    if !v.is_finite() {
        return Err(Kind::BadNumber);
    }
    let lo_ok = if k.lo_open { v > k.lo } else { v >= k.lo };
    let flag_ok =
        k.slot != Slot::IncludeRadiation || v.to_bits() == 0 || v.to_bits() == 1.0_f64.to_bits();
    if lo_ok && v <= k.hi && flag_ok {
        Ok(())
    } else {
        Err(Kind::OutOfRange)
    }
}

/// The documentation of one key, from [`Settings::info`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyDoc {
    /// The key.
    pub key: &'static str,
    /// The unit.
    pub unit: &'static str,
    /// The citation.
    pub citation: &'static str,
    /// The locator in the citation, or `missing`.
    pub locator: &'static str,
    /// The default number (`None` for a set, a choice, or a number the default has not).
    pub default: Option<f64>,
    /// The default name of a set or a choice.
    pub default_name: Option<&'static str>,
    /// The lower limit.
    pub min: f64,
    /// `true` when the lower limit is not allowed.
    pub min_open: bool,
    /// The upper limit (allowed).
    pub max: f64,
    /// One line of text.
    pub text: &'static str,
}

struct YamlText<'a>(&'a Settings);

impl fmt::Display for YamlText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.0;
        writeln!(f, "cosmo:")?;
        for k in &KEYS {
            let cite = s.cite_key(k.name);
            let (nested, bare) = match k.name.split_once('.') {
                Some((_, b)) => (true, b),
                None => (false, k.name),
            };
            let ind = if nested { "    " } else { "  " };
            if let Some(n) = s.name_of(k.slot) {
                if is_select(k.slot) && k.slot != Slot::HaloReference {
                    writeln!(f, "  {}:   # {cite}", k.name)?;
                    writeln!(f, "    set: {n}   # {cite}")?;
                } else {
                    writeln!(f, "  {}: {n}   # {cite}", k.name)?;
                }
                continue;
            }
            if s.accepts(k.slot) {
                if let Some(v) = s.value_of(k.slot) {
                    let exact_sd = s.sd_of(k.slot).is_none_or(|sd| sd == 0.0 || !k.sd);
                    match fraction_text(v).filter(|_| exact_sd) {
                        Some((p, q)) => writeln!(f, "{ind}{bare}: {p}/{q}   # {cite}")?,
                        None => writeln!(f, "{ind}{bare}: {v}   # {cite}")?,
                    }
                    if let Some(sd) = s.sd_of(k.slot) {
                        if sd != 0.0 && k.sd {
                            writeln!(f, "{ind}{bare}_sd: {sd}   # {cite}")?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// The `Cosmology<f64>` of the settings.
///
/// # Errors
///
/// `NoValue` when `include_radiation` is on and the set has no `t_cmb0` or `n_eff`; otherwise the
/// errors of `Cosmology::flat`.
///
/// # Usage
///
/// Call it with checked inputs; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::{Settings, cosmology};
/// let c = cosmology(&Settings::DEFAULT).unwrap();
/// assert_eq!(c.h0(), Settings::DEFAULT.parameters.h0.value);
/// ```
///
/// # See also
///
/// - [`measured_cosmology`].
///
/// # References
///
/// - Method: `docs/methods/settings.md#cosmology`
pub fn cosmology(settings: &Settings) -> Result<Cosmology<f64>, Error> {
    let p = &settings.parameters;
    Cosmology::flat(
        p.h0.value,
        p.om0.value,
        dark_energy(settings.w0.value(), settings.wa.value()),
        radiation(settings)?,
    )
}

fn dark_energy<T>(w0: T, wa: T) -> DarkEnergy<T>
where
    T: Copy + PartialEq + From<i8>,
{
    if wa == T::from(0) {
        if w0 == T::from(-1) {
            DarkEnergy::Lambda
        } else {
            DarkEnergy::ConstantW { w: w0 }
        }
    } else {
        DarkEnergy::W0Wa { w0, wa }
    }
}

fn radiation(s: &Settings) -> Result<Radiation<f64>, Error> {
    if !s.include_radiation {
        return Ok(Radiation::NONE);
    }
    match (s.parameters.t_cmb0, s.parameters.n_eff) {
        (Some(t), Some(n)) => Ok(Radiation::new(t, n)),
        _ => Err(Error::NoValue {
            reason: "the set has no t_cmb0 or n_eff: set parameters.t_cmb0 and parameters.n_eff, or include_radiation: 0",
        }),
    }
}

/// The same model as a `MeasuredCosmology<f64>`, with the standard deviations of `h0`, `om0`,
/// `t_cmb0`, `n_eff`, `w0` and `wa`. Correlated parameters are treated as independent.
///
/// # Errors
///
/// As [`cosmology`], and a bad standard deviation.
///
/// # Usage
///
/// Call it with checked inputs; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::{Settings, measured_cosmology};
/// assert!(measured_cosmology(&Settings::DEFAULT).is_ok());
/// ```
///
/// # See also
///
/// - [`cosmology`].
///
/// # References
///
/// - Method: `docs/methods/settings.md#measured_cosmology`
pub fn measured_cosmology(settings: &Settings) -> Result<MeasuredCosmology<f64>, UncertainError> {
    let p = &settings.parameters;
    let r = radiation(settings)?;
    let (t_sd, n_sd) = if settings.include_radiation {
        (settings.t_cmb0_sd, settings.n_eff_sd)
    } else {
        (0.0, 0.0)
    };
    let de = match dark_energy(settings.w0.value(), settings.wa.value()) {
        DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w: settings.w0 },
        DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa {
            w0: settings.w0,
            wa: settings.wa,
        },
        _ => DarkEnergy::Lambda,
    };
    MeasuredCosmology::flat_u(
        Measured::new(p.h0.value, set_number_sd(p.h0))?,
        Measured::new(p.om0.value, set_number_sd(p.om0))?,
        de,
        Radiation {
            t_cmb0: Measured::new(r.t_cmb0, t_sd)?,
            n_eff: Measured::new(r.n_eff, n_sd)?,
        },
    )
}

macro_rules! with_fn {
    ($(#[$m:meta])* $name:ident, $inner:path) => {
        $(#[$m])*
        ///
        /// # Errors
        ///
        /// The errors of [`cosmology`] and of the function.
        pub fn $name(settings: &Settings, z: f64) -> Result<f64, Error> {
            $inner(&cosmology(settings)?, z)
        }
    };
}

with_fn!(
    /// `comoving_distance` for the model of the settings, in Mpc.
    comoving_distance_with,
    crate::comoving_distance
);
with_fn!(
    /// `luminosity_distance` for the model of the settings, in Mpc.
    luminosity_distance_with,
    crate::luminosity_distance
);
with_fn!(
    /// `angular_diameter_distance` for the model of the settings, in Mpc.
    angular_diameter_distance_with,
    crate::angular_diameter_distance
);
with_fn!(
    /// `distance_modulus` for the model of the settings, in mag.
    distance_modulus_with,
    crate::distance_modulus
);
with_fn!(
    /// `lookback_time` for the model of the settings, in Gyr.
    lookback_time_with,
    crate::lookback_time
);
with_fn!(
    /// `age` for the model of the settings, in Gyr.
    age_with,
    crate::age
);
with_fn!(
    /// `proper_kpc_per_arcsec` for the model of the settings, in kpc per arcsecond.
    proper_kpc_per_arcsec_with,
    crate::proper_kpc_per_arcsec
);

/// `luminosity_erg_s` for the model of the settings: the flux in erg/s/cm^2 gives erg/s.
///
/// # Errors
///
/// The errors of [`cosmology`] and of the function.
///
/// # Usage
///
/// Call it with checked inputs; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::{Settings, luminosity_erg_s_with};
/// assert!(luminosity_erg_s_with(&Settings::DEFAULT, 1.0, 1.0e-13).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// - [`cosmology`].
///
/// # References
///
/// - Same method as `luminosity_erg_s`.
pub fn luminosity_erg_s_with(
    settings: &Settings,
    z: f64,
    flux_erg_s_cm2: f64,
) -> Result<f64, Error> {
    crate::luminosity_erg_s(&cosmology(settings)?, z, flux_erg_s_cm2)
}

fn overdensity(s: &Settings, c: &Cosmology<f64>, z: f64) -> Result<f64, Error> {
    match s.halo_reference {
        HaloReference::Critical => Ok(s.halo_overdensity),
        HaloReference::Mean => Ok(s.halo_overdensity * crate::omega_matter(c, z)?),
        HaloReference::VirialBn98 => virial_overdensity_bn98(c, z),
    }
}

/// `halo_radius_kpc` with the overdensity of the settings, mass in solar masses.
///
/// # Errors
///
/// The errors of [`cosmology`] and of the function.
///
/// # Usage
///
/// Call it with checked inputs; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::{Settings, halo_radius_kpc_with};
/// assert!(halo_radius_kpc_with(&Settings::DEFAULT, 0.0, 1.0e13).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// - [`halo_mass_msun_with`].
///
/// # References
///
/// - Same method as `halo_radius_kpc`.
/// - Not complete: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_radius_kpc_with(settings: &Settings, z: f64, mass_msun: f64) -> Result<f64, Error> {
    let c = cosmology(settings)?;
    halo_radius_kpc(&c, z, mass_msun, overdensity(settings, &c, z)?)
}

/// `halo_mass_msun` with the overdensity of the settings, radius in kpc.
///
/// # Errors
///
/// The errors of [`cosmology`] and of the function.
///
/// # Usage
///
/// Call it with checked inputs; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::{Settings, halo_mass_msun_with};
/// assert!(halo_mass_msun_with(&Settings::DEFAULT, 0.0, 300.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// - [`halo_radius_kpc_with`].
///
/// # References
///
/// - Same method as `halo_mass_msun`.
/// - Not complete: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_mass_msun_with(settings: &Settings, z: f64, radius_kpc: f64) -> Result<f64, Error> {
    let c = cosmology(settings)?;
    halo_mass_msun(&c, z, radius_kpc, overdensity(settings, &c, z)?)
}

/// `halo_concentration` of the selected relation; the mass is in solar masses and is multiplied
/// by `h0 / 100`.
///
/// # Errors
///
/// `InvalidInput` when the `definition` of the relation is not the one that `halo_overdensity`
/// and `halo_reference` give; the function does not convert in silence. Otherwise the errors of
/// the function.
///
/// # Usage
///
/// Call it with checked inputs; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::{Settings, halo_concentration_with};
/// assert!(halo_concentration_with(&Settings::DEFAULT, 1.0e13, 0.0).unwrap() > 1.0);
/// ```
///
/// # See also
///
/// - [`halo_multiplicity_with`].
///
/// # References
///
/// - Same method as `halo_concentration`.
pub fn halo_concentration_with(settings: &Settings, mass_msun: f64, z: f64) -> Result<f64, Error> {
    let same = match (
        settings.concentration_relation.definition,
        settings.halo_reference,
    ) {
        (HaloDefinition::Critical(d), HaloReference::Critical)
        | (HaloDefinition::Mean(d), HaloReference::Mean) => {
            d.to_bits() == settings.halo_overdensity.to_bits()
        }
        (HaloDefinition::VirialBn98, HaloReference::VirialBn98) => true,
        _ => false,
    };
    if !same {
        return Err(Error::InvalidInput {
            name: "concentration_relation",
            reason: "its definition differs from halo_overdensity and halo_reference",
        });
    }
    halo_concentration(
        &settings.concentration_relation,
        mass_msun * settings.parameters.h0.value / 100.0,
        z,
    )
}

/// `halo_multiplicity` of the selected multiplicity function.
///
/// # Errors
///
/// The errors of the function.
///
/// # Usage
///
/// Call it with checked inputs; it allocates nothing.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::settings::{Settings, halo_multiplicity_with};
/// assert!(halo_multiplicity_with(&Settings::DEFAULT, 1.0, 0.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// - [`halo_concentration_with`].
///
/// # References
///
/// - Same method as `halo_multiplicity`.
pub fn halo_multiplicity_with(settings: &Settings, sigma: f64, z: f64) -> Result<f64, Error> {
    halo_multiplicity(&settings.multiplicity_function, sigma, z)
}

#[rustfmt::skip]
#[path = "generated/settings.rs"]
mod forms;
pub use forms::*;
