//! Replays fixture inputs through the C ABI and compares them with the Rust core.

use core::ptr;
use std::collections::BTreeMap;

use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};
use ricemath_cosmo_capi::*;

/// Fixture and harness problems are reported as a message, so a test fails without a panic.
type Checked<X> = Result<X, String>;

struct Table {
    name: &'static str,
    columns: Vec<&'static str>,
    rows: Vec<Vec<&'static str>>,
}

impl Table {
    fn new(name: &'static str, text: &'static str) -> Checked<Self> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines
            .next()
            .ok_or_else(|| format!("{name}: no column names"))?
            .split('\t')
            .collect();
        let rows = lines
            .map(|l| {
                let row: Vec<_> = l.split('\t').collect();
                if row.len() == columns.len() {
                    Ok(row)
                } else {
                    Err(format!("{name}: bad row {l}"))
                }
            })
            .collect::<Checked<Vec<_>>>()?;
        Ok(Self {
            name,
            columns,
            rows,
        })
    }

    fn get(&self, row: &[&'static str], column: &str) -> Checked<&'static str> {
        let index = self
            .columns
            .iter()
            .position(|&c| c == column)
            .ok_or_else(|| format!("{}: no column {column}", self.name))?;
        row.get(index)
            .copied()
            .ok_or_else(|| format!("{}: short row at {column}", self.name))
    }
}

fn number<T: Float>(s: &str) -> Checked<Option<T>> {
    if s == "-" {
        return Ok(None);
    }
    let value = s
        .parse::<f64>()
        .map_err(|e| format!("fixture number {s}: {e}"))?;
    Ok(Some(T::from_f64(value)))
}

fn params<T: Float>(t: &Table, row: &[&'static str]) -> Checked<RmCosmoParams<T>> {
    let n = |key: &str| -> Checked<T> { Ok(number::<T>(t.get(row, key)?)?.unwrap_or(T::ZERO)) };
    let kind = match t.get(row, "kind")? {
        "flat" => RM_COSMO_KIND_FLAT,
        "curved" => RM_COSMO_KIND_CURVED,
        other => return Err(format!("unknown kind {other}")),
    };
    let dark_energy = match t.get(row, "de")? {
        "lambda" => RM_COSMO_DE_LAMBDA,
        "w" => RM_COSMO_DE_CONSTANT_W,
        "w0wa" => RM_COSMO_DE_W0WA,
        other => return Err(format!("unknown dark energy {other}")),
    };
    Ok(RmCosmoParams {
        h0: n("h0")?,
        om0: n("om0")?,
        ode0: n("ode0")?,
        t_cmb0: n("t_cmb0")?,
        n_eff: n("n_eff")?,
        w0: n("w0")?,
        wa: n("wa")?,
        kind,
        dark_energy,
    })
}

// Independent constructor route matching the fixture helper, without using C params.
fn direct<T: Float>(t: &Table, row: &[&'static str]) -> Checked<Result<Cosmology<T>, Error>> {
    let n = |key: &str| -> Checked<T> {
        number::<T>(t.get(row, key)?)?.ok_or_else(|| format!("required constructor number {key}"))
    };
    let de = match t.get(row, "de")? {
        "lambda" => DarkEnergy::Lambda,
        "w" => DarkEnergy::ConstantW { w: n("w0")? },
        "w0wa" => DarkEnergy::W0Wa {
            w0: n("w0")?,
            wa: n("wa")?,
        },
        other => return Err(format!("unknown dark energy {other}")),
    };
    let radiation = Radiation::new(n("t_cmb0")?, n("n_eff")?);
    match t.get(row, "kind")? {
        "flat" => Ok(Cosmology::flat(n("h0")?, n("om0")?, de, radiation)),
        "curved" => Ok(Cosmology::new(
            n("h0")?,
            n("om0")?,
            n("ode0")?,
            de,
            radiation,
        )),
        other => Err(format!("unknown kind {other}")),
    }
}

// Independent encoding from core errors and this harness's C argument lists.
fn expected_code(error: &Error, function: &str) -> i32 {
    let (kind, name) = match error {
        Error::InvalidInput { name, .. } => (1, *name),
        Error::NoValue { .. } => (2, ""),
        Error::NoConvergence { .. } => (3, ""),
        _ => (6, ""),
    };
    let arguments = arguments(function);
    let name = match name {
        "kind" | "dark_energy" | "h0" | "om0" | "ode0" | "t_cmb0" | "n_eff" | "w" | "w0" | "wa" => {
            "params"
        }
        other => other,
    };
    kind + 256
        * arguments
            .iter()
            .position(|&a| a == name)
            .and_then(|i| i32::try_from(i + 1).ok())
            .unwrap_or(0)
}

fn arguments(function: &str) -> &[&str] {
    if function == "model" || matches!(function, "hubble_time" | "hubble_distance") {
        &["params", "out"]
    } else if function == "sound_horizon" {
        &["params", "ob0", "z", "out"]
    } else if function.ends_with("_between") {
        &["params", "z1", "z2", "out"]
    } else if function.starts_with("redshift_at_") {
        &["params", "value", "out"]
    } else {
        &["params", "z", "out"]
    }
}

fn detail_marker() -> RmCosmoErrorDetail {
    RmCosmoErrorDetail {
        code: -99,
        set: 31,
        expected: 1,
        found: 2,
        index: 3,
        expected_value: -4.0,
        found_value: -5.0,
        field: [85; 32],
        reason: [85; 128],
    }
}

fn check_detail<T>(result: &Result<T, Error>, function: &str, detail: RmCosmoErrorDetail) {
    let zero = RmCosmoErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    let mut expected = zero;
    if let Err(error) = result {
        expected.code = expected_code(error, function);
        let (field, reason) = match error {
            Error::InvalidInput { name, reason } => (*name, *reason),
            Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
            _ => ("", ""),
        };
        assert!(field.len() < expected.field.len() && reason.len() < expected.reason.len());
        for (dst, byte) in expected.field.iter_mut().zip(field.bytes()) {
            *dst = core::ffi::c_char::from_ne_bytes([byte]);
        }
        for (dst, byte) in expected.reason.iter_mut().zip(reason.bytes()) {
            *dst = core::ffi::c_char::from_ne_bytes([byte]);
        }
    }
    assert_eq!(detail, expected, "{function}");
}

trait Abi: Float {
    fn bits(self) -> u64;
    fn model(p: &RmCosmoParams<Self>, out: &mut RmCosmoModelValues<Self>) -> i32;
    fn dispatch(
        name: &str,
        c: &Cosmology<Self>,
        p: &RmCosmoParams<Self>,
        z: Option<Self>,
        z2: Option<Self>,
        out: &mut Self,
    ) -> Checked<(Result<Self, Error>, i32)>;
}

macro_rules! core_result {
    (fallible, $value:expr) => {
        $value
    };
    (infallible, $value:expr) => {
        Ok($value)
    };
}

/// Widens the bits of a float to 64 bits; generic, so no cast is trivial for `f64`.
fn widen<B: Into<u64>>(bits: B) -> u64 {
    bits.into()
}

macro_rules! impl_dispatch {
    ($t:ident, $model:ident; $( $module:ident::$function:ident, $c:ident, ($($arg:ident),*), $mode:ident; )*) => {
        impl Abi for $t {
            fn bits(self) -> u64 { widen(self.to_bits()) }
            fn model(p: &RmCosmoParams<Self>, out: &mut RmCosmoModelValues<Self>) -> i32 {
                let mut detail = detail_marker();
                // SAFETY: params, out and detail are live, correctly typed and disjoint.
                let status = unsafe { $model(p, out, &raw mut detail) };
                check_detail(&build(p), "model", detail);
                // SAFETY: params and out refer to live values; null detail is supported.
                assert_eq!(status, unsafe { $model(p, out, ptr::null_mut()) });
                status
            }
            fn dispatch(name: &str, c: &Cosmology<Self>, p: &RmCosmoParams<Self>,
                z: Option<Self>, z2: Option<Self>, out: &mut Self) -> Checked<(Result<Self, Error>, i32)> {
                match name {
                    $(stringify!($function) => {
                        assert_eq!((z.is_some(), z2.is_some()), impl_dispatch!(@shape $($arg),*));
                        $(let $arg = impl_dispatch!(@arg $arg, z, z2).ok_or("required redshift")?;)*
                        let core = core_result!($mode, ricemath_cosmo::$module::$function(c, $($arg),*));
                        let mut detail = detail_marker();
                        // SAFETY: params, out and detail are live, correctly typed and disjoint.
                        let status = unsafe { $c(p, $($arg,)* out, &raw mut detail) };
                        check_detail(&core, name, detail);
                        // SAFETY: params and out are live; null detail is supported.
                        assert_eq!(status, unsafe { $c(p, $($arg,)* out, ptr::null_mut()) });
                        Ok((core, status))
                    },)*
                    _ => Err(format!("unknown function {name}")),
                }
            }
        }
    };
    (@arg z, $z:expr, $z2:expr) => { $z };
    (@arg z2, $z:expr, $z2:expr) => { $z2 };
    (@shape) => { (false, false) };
    (@shape z) => { (true, false) };
    (@shape z, z2) => { (true, true) };
}

macro_rules! forward_functions {
    ($( $module:ident::$function:ident, $c64:ident, $c32:ident, ($($arg:ident),*), $mode:ident; )*) => {
        const FUNCTIONS: &[&str] = &[$(stringify!($function)),*];
        impl_dispatch!(f64, rm_cosmo_model; $( $module::$function, $c64, ($($arg),*), $mode; )*);
        impl_dispatch!(f32, rm_cosmo_model_f32; $( $module::$function, $c32, ($($arg),*), $mode; )*);
    };
}

forward_functions! {
    hubble::e_function, rm_cosmo_e_function, rm_cosmo_e_function_f32, (z), fallible;
    hubble::inv_e_function, rm_cosmo_inv_e_function, rm_cosmo_inv_e_function_f32, (z), fallible;
    hubble::hubble_parameter, rm_cosmo_hubble_parameter, rm_cosmo_hubble_parameter_f32, (z), fallible;
    distance::comoving_distance, rm_cosmo_comoving_distance, rm_cosmo_comoving_distance_f32, (z), fallible;
    distance::luminosity_distance, rm_cosmo_luminosity_distance, rm_cosmo_luminosity_distance_f32, (z), fallible;
    distance::angular_diameter_distance, rm_cosmo_angular_diameter_distance, rm_cosmo_angular_diameter_distance_f32, (z), fallible;
    density::omega_matter, rm_cosmo_omega_matter, rm_cosmo_omega_matter_f32, (z), fallible;
    density::omega_dark_energy, rm_cosmo_omega_dark_energy, rm_cosmo_omega_dark_energy_f32, (z), fallible;
    density::omega_photon, rm_cosmo_omega_photon, rm_cosmo_omega_photon_f32, (z), fallible;
    density::omega_neutrino, rm_cosmo_omega_neutrino, rm_cosmo_omega_neutrino_f32, (z), fallible;
    density::omega_curvature, rm_cosmo_omega_curvature, rm_cosmo_omega_curvature_f32, (z), fallible;
    density::dark_energy_density_scale, rm_cosmo_dark_energy_density_scale, rm_cosmo_dark_energy_density_scale_f32, (z), fallible;
    density::dark_energy_w, rm_cosmo_dark_energy_w, rm_cosmo_dark_energy_w_f32, (z), fallible;
    density::critical_density, rm_cosmo_critical_density, rm_cosmo_critical_density_f32, (z), fallible;
    time::lookback_time, rm_cosmo_lookback_time, rm_cosmo_lookback_time_f32, (z), fallible;
    time::age, rm_cosmo_age, rm_cosmo_age_f32, (z), fallible;
    transverse::transverse_comoving_distance, rm_cosmo_transverse_comoving_distance, rm_cosmo_transverse_comoving_distance_f32, (z), fallible;
    volume::comoving_volume, rm_cosmo_comoving_volume, rm_cosmo_comoving_volume_f32, (z), fallible;
    volume::differential_comoving_volume, rm_cosmo_differential_comoving_volume, rm_cosmo_differential_comoving_volume_f32, (z), fallible;
    scale::distance_modulus, rm_cosmo_distance_modulus, rm_cosmo_distance_modulus_f32, (z), fallible;
    scale::proper_kpc_per_arcmin, rm_cosmo_proper_kpc_per_arcmin, rm_cosmo_proper_kpc_per_arcmin_f32, (z), fallible;
    scale::comoving_kpc_per_arcmin, rm_cosmo_comoving_kpc_per_arcmin, rm_cosmo_comoving_kpc_per_arcmin_f32, (z), fallible;
    time::hubble_time, rm_cosmo_hubble_time, rm_cosmo_hubble_time_f32, (), infallible;
    transverse::hubble_distance, rm_cosmo_hubble_distance, rm_cosmo_hubble_distance_f32, (), infallible;
    transverse::comoving_distance_between, rm_cosmo_comoving_distance_between, rm_cosmo_comoving_distance_between_f32, (z, z2), fallible;
    transverse::angular_diameter_distance_between, rm_cosmo_angular_diameter_distance_between, rm_cosmo_angular_diameter_distance_between_f32, (z, z2), fallible;
}

fn model_bits<T: Abi>(m: &RmCosmoModelValues<T>) -> ([u64; 7], i32) {
    (
        [m.h0, m.om0, m.ode0, m.ogamma0, m.onu0, m.or0, m.ok0].map(T::bits),
        m.flat,
    )
}

fn marker<T: Abi>() -> RmCosmoModelValues<T> {
    let v = T::from_f64(-12345.5);
    RmCosmoModelValues {
        h0: v,
        om0: v,
        ode0: v,
        ogamma0: v,
        onu0: v,
        or0: v,
        ok0: v,
        flat: -99,
    }
}

type Models<T> = BTreeMap<&'static str, (RmCosmoParams<T>, Cosmology<T>)>;

fn check_valid<T: Abi>(
    id: &str,
    c: &Cosmology<T>,
    d: &Cosmology<T>,
    out: &RmCosmoModelValues<T>,
    status: i32,
) {
    assert_eq!(c, d, "{id}: constructors");
    assert_eq!(status, RM_COSMO_OK, "{id}");
    let getters = RmCosmoModelValues {
        h0: d.h0(),
        om0: d.om0(),
        ode0: d.ode0(),
        ogamma0: d.ogamma0(),
        onu0: d.onu0(),
        or0: d.or0(),
        ok0: d.ok0(),
        flat: i32::from(d.is_flat()),
    };
    assert_eq!(model_bits(&model_of(c)), model_bits(&getters), "{id}");
    assert_eq!(model_bits(out), model_bits(&getters), "{id}");
}

fn check_invalid<T: Abi>(
    id: &str,
    expected_name: &str,
    (e, d): (&Error, &Error),
    out: &RmCosmoModelValues<T>,
    status: i32,
) {
    assert_eq!(e, d, "{id}");
    assert_eq!(status, expected_code(e, "model"), "{id}");
    assert_eq!(status, 257, "{id}");
    assert_eq!(model_bits(out), model_bits(&marker::<T>()), "{id}");
    assert!(
        matches!(e, Error::InvalidInput { name, .. } if *name == expected_name),
        "{id}"
    );
}

fn check_models<T: Abi>(models: &Table) -> Checked<Models<T>> {
    let mut by_id = BTreeMap::new();
    let (mut good, mut bad) = (0, 0);
    for row in &models.rows {
        let id = models.get(row, "id")?;
        let expected = models.get(row, "error")?;
        let p = params::<T>(models, row)?;
        let core = build(&p);
        let independent = direct::<T>(models, row)?;
        let mut out = marker();
        let status = T::model(&p, &mut out);
        match (core, independent) {
            (Ok(c), Ok(d)) => {
                assert_eq!(expected, "-", "{id}");
                check_valid(id, &c, &d, &out, status);
                assert!(by_id.insert(id, (p, c)).is_none(), "duplicate {id}");
                good += 1;
            }
            (Err(e), Err(d)) => {
                check_invalid::<T>(id, expected, (&e, &d), &out, status);
                bad += 1;
            }
            _ => return Err(format!("{} {id}: constructors disagree", models.name)),
        }
    }
    assert_eq!((models.rows.len(), good, bad), (44, 24, 20));
    Ok(by_id)
}

/// True when the C result has the bits of the core result, or the same error.
fn row_matches<T: Abi>(function: &str, core: &Result<T, Error>, status: i32, out: T) -> bool {
    match core {
        Ok(v) => status == RM_COSMO_OK && out.bits() == v.bits(),
        Err(e) => {
            status == expected_code(e, function) && out.bits() == T::from_f64(-12345.5).bits()
        }
    }
}

/// Replays each value row; returns the rows per function and the number of error rows.
fn check_values<T: Abi>(
    values: &Table,
    by_id: &Models<T>,
) -> Checked<(BTreeMap<&'static str, usize>, usize)> {
    let mut counts: BTreeMap<&'static str, usize> = FUNCTIONS.iter().map(|&f| (f, 0)).collect();
    assert_eq!(counts.len(), 26);
    let (mut errors, mut differences) = (0, 0);
    let mut failures = Vec::new();
    for row in &values.rows {
        let function = values.get(row, "function")?;
        let id = values.get(row, "model")?;
        let z = values.get(row, "z")?;
        let z2 = values.get(row, "z2")?;
        *counts
            .get_mut(function)
            .ok_or_else(|| format!("unknown function {function}"))? += 1;
        let (p, c) = by_id.get(id).ok_or_else(|| format!("unknown model {id}"))?;
        let mut out = T::from_f64(-12345.5);
        let (core, status) = T::dispatch(function, c, p, number(z)?, number(z2)?, &mut out)?;
        errors += usize::from(core.is_err());
        if !row_matches(function, &core, status, out) {
            differences += 1;
            if failures.len() < 20 {
                failures.push(format!(
                    "{} {function} {id} z={z} z2={z2}: core={core:?}, status={status}, out={out:?}",
                    values.name
                ));
            }
        }
    }
    assert_eq!(
        differences,
        0,
        "C/core differences:\n{}",
        failures.join("\n")
    );
    Ok((counts, errors))
}

fn replay<T: Abi>(models: &Table, values: &Table, expected_rows: usize) -> Checked<()> {
    let by_id = check_models::<T>(models)?;
    let (counts, errors) = check_values(values, &by_id)?;
    assert_eq!(values.rows.len(), expected_rows);
    assert_eq!(errors, 261, "{}", values.name);
    for (function, count) in counts {
        assert!(count > 0, "{}: missing {function}", values.name);
    }
    Ok(())
}

#[test]
fn replay_f64() -> Checked<()> {
    replay::<f64>(
        &Table::new(
            "models.tsv",
            include_str!("../../tests/fixtures/models.tsv"),
        )?,
        &Table::new(
            "values.tsv",
            include_str!("../../tests/fixtures/values.tsv"),
        )?,
        8400,
    )
}

#[test]
fn replay_f32() -> Checked<()> {
    replay::<f32>(
        &Table::new(
            "models_f32.tsv",
            include_str!("../../tests/fixtures/models_f32.tsv"),
        )?,
        &Table::new(
            "values_f32.tsv",
            include_str!("../../tests/fixtures/values_f32.tsv"),
        )?,
        8390,
    )
}

type One<T> =
    unsafe extern "C" fn(*const RmCosmoParams<T>, T, *mut T, *mut RmCosmoErrorDetail) -> i32;
type Two<T> =
    unsafe extern "C" fn(*const RmCosmoParams<T>, T, T, *mut T, *mut RmCosmoErrorDetail) -> i32;

struct Inv<T> {
    name: &'static str,
    core: fn(&Cosmology<T>, T) -> Result<T, Error>,
    c: One<T>,
}

fn apply_one<T: Copy>(
    f: One<T>,
    p: &RmCosmoParams<T>,
    x: T,
    out: &mut T,
) -> (i32, RmCosmoErrorDetail) {
    let mut detail = detail_marker();
    // SAFETY: params, out and detail are live, correctly typed and disjoint.
    let status = unsafe { f(p, x, out, &raw mut detail) };
    // SAFETY: params and out are live; null detail is supported.
    assert_eq!(status, unsafe { f(p, x, out, ptr::null_mut()) });
    (status, detail)
}

fn apply_two<T: Copy>(
    f: Two<T>,
    p: &RmCosmoParams<T>,
    z1: T,
    z2: T,
    out: &mut T,
) -> (i32, RmCosmoErrorDetail) {
    let mut detail = detail_marker();
    // SAFETY: params, out and detail are live, correctly typed and disjoint.
    let status = unsafe { f(p, z1, z2, out, &raw mut detail) };
    // SAFETY: params and out are live; null detail is supported.
    assert_eq!(status, unsafe { f(p, z1, z2, out, ptr::null_mut()) });
    (status, detail)
}

macro_rules! inverses {
    ($t:ty; $($name:ident, $core:path, $c:ident;)*) => {
        &[$(Inv::<$t> {
            name: stringify!($name),
            core: $core,
            c: $c,
        }),*]
    };
}

const INV_F64: &[Inv<f64>] = inverses!(f64;
    redshift_at_comoving_distance, ricemath_cosmo::inverse::redshift_at_comoving_distance::<f64>, rm_cosmo_redshift_at_comoving_distance;
    redshift_at_luminosity_distance, ricemath_cosmo::inverse::redshift_at_luminosity_distance::<f64>, rm_cosmo_redshift_at_luminosity_distance;
    redshift_at_distance_modulus, ricemath_cosmo::inverse::redshift_at_distance_modulus::<f64>, rm_cosmo_redshift_at_distance_modulus;
    redshift_at_lookback_time, ricemath_cosmo::inverse_time::redshift_at_lookback_time::<f64>, rm_cosmo_redshift_at_lookback_time;
    redshift_at_age, ricemath_cosmo::inverse_time::redshift_at_age::<f64>, rm_cosmo_redshift_at_age;
);

const INV_F32: &[Inv<f32>] = inverses!(f32;
    redshift_at_comoving_distance, ricemath_cosmo::inverse::redshift_at_comoving_distance::<f32>, rm_cosmo_redshift_at_comoving_distance_f32;
    redshift_at_luminosity_distance, ricemath_cosmo::inverse::redshift_at_luminosity_distance::<f32>, rm_cosmo_redshift_at_luminosity_distance_f32;
    redshift_at_distance_modulus, ricemath_cosmo::inverse::redshift_at_distance_modulus::<f32>, rm_cosmo_redshift_at_distance_modulus_f32;
    redshift_at_lookback_time, ricemath_cosmo::inverse_time::redshift_at_lookback_time::<f32>, rm_cosmo_redshift_at_lookback_time_f32;
    redshift_at_age, ricemath_cosmo::inverse_time::redshift_at_age::<f32>, rm_cosmo_redshift_at_age_f32;
);

macro_rules! ones {
    ($($c:ident),* $(,)?) => {
        &[$((stringify!($c), $c)),*]
    };
}

const ONE_F64: &[(&str, One<f64>)] = ones!(
    rm_cosmo_e_function,
    rm_cosmo_omega_matter,
    rm_cosmo_age,
    rm_cosmo_transverse_comoving_distance,
    rm_cosmo_comoving_volume,
    rm_cosmo_distance_modulus,
);

const ONE_F32: &[(&str, One<f32>)] = ones!(
    rm_cosmo_e_function_f32,
    rm_cosmo_omega_matter_f32,
    rm_cosmo_age_f32,
    rm_cosmo_transverse_comoving_distance_f32,
    rm_cosmo_comoving_volume_f32,
    rm_cosmo_distance_modulus_f32,
);

/// Replays each inverse row. Returns the row count after the part-4 compare rule holds.
fn check_inverse<T: Abi>(table: &Table, by_id: &Models<T>, inv: &[Inv<T>]) -> Checked<usize> {
    let mut counts: BTreeMap<&str, usize> = inv.iter().map(|f| (f.name, 0)).collect();
    assert_eq!(counts.len(), 5);
    let (mut errors, mut differences) = (0_usize, 0_usize);
    let mut failures = Vec::new();
    for row in &table.rows {
        let function = table.get(row, "function")?;
        let id = table.get(row, "model")?;
        let shown = table.get(row, "value")?;
        let value = number::<T>(shown)?.ok_or_else(|| format!("{function}: empty value"))?;
        let f = inv
            .iter()
            .find(|item| item.name == function)
            .ok_or_else(|| format!("unknown function {function}"))?;
        *counts
            .get_mut(function)
            .ok_or_else(|| format!("unknown function {function}"))? += 1;
        let (p, c) = by_id.get(id).ok_or_else(|| format!("unknown model {id}"))?;
        let mut out = T::from_f64(-12345.5);
        let core = (f.core)(c, value);
        let (status, detail) = apply_one(f.c, p, value, &mut out);
        check_detail(&core, f.name, detail);
        errors += usize::from(core.is_err());
        if !row_matches(function, &core, status, out) {
            differences += 1;
            if failures.len() < 20 {
                failures.push(format!(
                    "{} {function} {id} value={shown}: core={core:?}, status={status}, out={out:?}",
                    table.name
                ));
            }
        }
    }
    assert_eq!(
        differences,
        0,
        "C/core differences:\n{}",
        failures.join("\n")
    );
    assert_eq!(table.rows.len(), 287, "{}", table.name);
    assert_eq!(errors, 21, "{}", table.name);
    assert!(counts.values().all(|&n| n > 0), "{counts:?}");
    Ok(table.rows.len())
}

fn reject<T: Abi>(id: &str, fun: &str, status: i32, out: T, want: &'static str, marker: T) {
    let error = Error::InvalidInput {
        name: want,
        reason: "",
    };
    assert_eq!(
        status,
        expected_code(&error, fun),
        "{id} {fun} status {status}"
    );
    assert_eq!(out.bits(), marker.bits(), "{id} {fun} wrote out");
}

fn reject_between<T: Abi>(
    id: &str,
    p: &RmCosmoParams<T>,
    c: &Cosmology<T>,
    between: Two<T>,
    marker: T,
) {
    let cases = [
        (T::from_f64(-1.0), T::ONE, "z1"),
        (T::from_f64(2.0), T::ONE, "z2"),
    ];
    for (z1, z2, want) in cases {
        let mut out = marker;
        let (status, detail) = apply_two(between, p, z1, z2, &mut out);
        check_detail(
            &ricemath_cosmo::comoving_distance_between(c, z1, z2),
            "comoving_distance_between",
            detail,
        );
        reject(
            id,
            "rm_cosmo_comoving_distance_between",
            status,
            out,
            want,
            marker,
        );
    }
}

fn check_names<T: Abi>(
    by_id: &Models<T>,
    ones: &[(&str, One<T>)],
    inv: &[Inv<T>],
    between: Two<T>,
) {
    let marker = T::from_f64(-12345.5);
    let zs = [-0.001_f64, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(T::from_f64);
    let values = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(T::from_f64);
    for (id, (p, c)) in by_id {
        for z in zs {
            for &(name, f) in ones {
                let mut out = marker;
                let (status, detail) = apply_one(f, p, z, &mut out);
                check_detail(&ricemath_cosmo::e_function(c, z), name, detail);
                reject(id, name, status, out, "z", marker);
            }
        }
        reject_between(id, p, c, between, marker);
        for value in values {
            for f in inv {
                let mut out = marker;
                let (status, detail) = apply_one(f.c, p, value, &mut out);
                check_detail(&(f.core)(c, value), f.name, detail);
                reject(id, f.name, status, out, "value", marker);
            }
        }
    }
}

#[test]
fn replay_inverse_f64() -> Checked<()> {
    let models = Table::new(
        "models.tsv",
        include_str!("../../tests/fixtures/models.tsv"),
    )?;
    let rows = Table::new(
        "inverse.tsv",
        include_str!("../../tests/fixtures/inverse.tsv"),
    )?;
    let count = check_inverse(&rows, &check_models::<f64>(&models)?, INV_F64)?;
    eprintln!("inverse.tsv: {count} replayed rows");
    Ok(())
}

#[test]
fn replay_inverse_f32() -> Checked<()> {
    let models = Table::new(
        "models_f32.tsv",
        include_str!("../../tests/fixtures/models_f32.tsv"),
    )?;
    let rows = Table::new(
        "inverse_f32.tsv",
        include_str!("../../tests/fixtures/inverse_f32.tsv"),
    )?;
    let count = check_inverse(&rows, &check_models::<f32>(&models)?, INV_F32)?;
    eprintln!("inverse_f32.tsv: {count} replayed rows");
    Ok(())
}

#[test]
fn input_checks() -> Checked<()> {
    let models = Table::new(
        "models.tsv",
        include_str!("../../tests/fixtures/models.tsv"),
    )?;
    check_names(
        &check_models::<f64>(&models)?,
        ONE_F64,
        INV_F64,
        rm_cosmo_comoving_distance_between,
    );
    check_names(
        &check_models::<f32>(&models)?,
        ONE_F32,
        INV_F32,
        rm_cosmo_comoving_distance_between_f32,
    );
    Ok(())
}

// Given independent rounded-input references, when each C numeric export runs in both
// precisions, then it meets the oracle bound (including every F31 and F5 function).
fn fresh_numeric<T: FreshAbi>(precision: &str, model_text: &'static str) -> Checked<()> {
    let models = Table::new("models", model_text)?;
    let mut by_id = check_models::<T>(&models)?;
    let table = Table::new(
        "fresh",
        include_str!("../../tests/sverif/generated/fresh_points.tsv"),
    )?;
    let mut seen = std::collections::BTreeSet::new();
    for row in &table.rows {
        if table.get(row, "type")? != precision {
            continue;
        }
        let n = |key| -> Checked<T> {
            number(table.get(row, key)?)?.ok_or_else(|| format!("missing {key}"))
        };
        let (p, _) = by_id
            .get_mut(table.get(row, "model")?)
            .ok_or("missing model")?;
        p.h0 = n("h0")?;
        let c = build(p).map_err(|e| e.to_string())?;
        let name = table.get(row, "function")?;
        let mut out = T::from_f64(-12345.5);
        let (core, status) =
            T::fresh_dispatch(name, &c, p, [n("z")?, n("z2")?, n("ob0")?], &mut out)?;
        assert!(row_matches(name, &core, status, out), "{precision} {name}");
        let real =
            |key| -> Checked<f64> { table.get(row, key)?.parse().map_err(|e| format!("{e}")) };
        let oracle = real("o")?;
        let bound = real("k")? * T::EPSILON.to_f64() * real("scale")?;
        let error = (out.to_f64() - oracle).abs();
        assert!(
            error <= bound,
            "{precision} {row:?}: {out:?}, bound {bound}"
        );
        if table.get(row, "x")? != "-" {
            let x = real("x")?;
            assert!(
                (out.to_f64() - x).abs() <= bound + (x - oracle).abs(),
                "{row:?}"
            );
        }
        seen.insert(name);
    }
    assert_eq!(seen.len(), 36, "{precision}: {seen:?}");
    Ok(())
}

#[test]
fn independent_numeric_replay() -> Checked<()> {
    fresh_numeric::<f64>("f64", include_str!("../../tests/fixtures/models.tsv"))?;
    fresh_numeric::<f32>("f32", include_str!("../../tests/fixtures/models_f32.tsv"))
}

trait FreshAbi: Abi {
    fn fresh_dispatch(
        name: &str,
        c: &Cosmology<Self>,
        p: &RmCosmoParams<Self>,
        args: [Self; 3],
        out: &mut Self,
    ) -> Checked<(Result<Self, Error>, i32)>;
}

macro_rules! fresh_abi {
    ($t:ty, $inv:ident; $($module:ident::$name:ident, $export:ident, [$($i:literal),*];)*) => {
        impl FreshAbi for $t {
            fn fresh_dispatch(name: &str, c: &Cosmology<Self>, p: &RmCosmoParams<Self>,
                args: [Self; 3], out: &mut Self) -> Checked<(Result<Self, Error>, i32)> {
                let [z, z2, _] = args;
                match name {
                    $(stringify!($name) => {
                        let core = ricemath_cosmo::$module::$name(c, $(args[$i]),*);
                        let mut detail = detail_marker();
                        // SAFETY: params, out and detail are live, typed and disjoint.
                        let status = unsafe { $export(p, $(args[$i],)* out, &raw mut detail) };
                        check_detail(&core, name, detail);
                        Ok((core, status))
                    },)*
                    _ => {
                        if let Some(f) = $inv.iter().find(|f| f.name == name) {
                            let core = (f.core)(c, z);
                            let (status, detail) = apply_one(f.c, p, z, out);
                            check_detail(&core, name, detail);
                            return Ok((core, status));
                        }
                        let (a, b) = if matches!(name, "hubble_time" | "hubble_distance") {
                            (None, None)
                        } else { (Some(z), name.ends_with("_between").then_some(z2)) };
                        Self::dispatch(name, c, p, a, b, out)
                    }
                }
            }
        }
    };
}
fresh_abi!(f64, INV_F64;
    density::growth_factor, rm_cosmo_growth_factor, [0];
    density::growth_rate, rm_cosmo_growth_rate, [0];
    transverse::particle_horizon, rm_cosmo_particle_horizon, [0];
    transverse::sound_horizon, rm_cosmo_sound_horizon, [2, 0];
    volume::comoving_volume_between, rm_cosmo_comoving_volume_between, [0, 1];
);
fresh_abi!(f32, INV_F32;
    density::growth_factor, rm_cosmo_growth_factor_f32, [0];
    density::growth_rate, rm_cosmo_growth_rate_f32, [0];
    transverse::particle_horizon, rm_cosmo_particle_horizon_f32, [0];
    transverse::sound_horizon, rm_cosmo_sound_horizon_f32, [2, 0];
    volume::comoving_volume_between, rm_cosmo_comoving_volume_between_f32, [0, 1];
);

// Given ordinary public failures, when successes follow, then details match the core,
// failed calls preserve output, and previously returned details remain independent.
fn public_errors<T: FreshAbi>(
    model_text: &'static str,
    age: One<T>,
    modulus: One<T>,
    horizon: One<T>,
) -> Checked<()> {
    let models = Table::new("models", model_text)?;
    let by_id = check_models::<T>(&models)?;
    let (base, _) = by_id.get("flat_lcdm_rad").ok_or("missing base")?;
    // A positive, very small matter component regularizes the horizon, but the
    // transition lies beyond the integration rule's finite bisection budget.
    let mut extreme = *base;
    extreme.kind = RM_COSMO_KIND_CURVED;
    extreme.ode0 = T::from_f64(0.7);
    extreme.om0 = T::from_f64(1e-40);
    extreme.t_cmb0 = T::ZERO;
    extreme.n_eff = T::ZERO;
    let cases = [
        (*base, "age", age, T::from_f64(-1.0), 1),
        (*base, "distance_modulus", modulus, T::ZERO, 2),
        (extreme, "particle_horizon", horizon, T::ZERO, 3),
    ];
    for (p, name, call, z, kind) in cases {
        let c = build(&p).map_err(|e| e.to_string())?;
        let mut out = T::from_f64(-12345.5);
        let (core, _) = T::fresh_dispatch(name, &c, &p, [z, T::ZERO, T::ZERO], &mut out)?;
        let (status, saved) = apply_one(call, &p, z, &mut out);
        check_detail(&core, name, saved);
        assert_eq!(rm_cosmo_error_kind(status), kind, "{core:?}");
        assert!(row_matches(name, &core, status, out));
        let good = build(base).map_err(|e| e.to_string())?;
        let success = ricemath_cosmo::age(&good, T::ONE);
        let (status, cleared) = apply_one(age, base, T::ONE, &mut out);
        assert!(row_matches("age", &success, status, out));
        assert_eq!(status, 0);
        check_detail(&success, "age", cleared);
        check_detail(&core, name, saved);
    }
    Ok(())
}

#[test]
fn ordinary_public_errors_then_success() -> Checked<()> {
    public_errors::<f64>(
        include_str!("../../tests/fixtures/models.tsv"),
        rm_cosmo_age,
        rm_cosmo_distance_modulus,
        rm_cosmo_particle_horizon,
    )?;
    public_errors::<f32>(
        include_str!("../../tests/fixtures/models_f32.tsv"),
        rm_cosmo_age_f32,
        rm_cosmo_distance_modulus_f32,
        rm_cosmo_particle_horizon_f32,
    )
}
