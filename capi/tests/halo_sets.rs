//! Replays `tests/data/halo.tsv` through the C ABI and checks the set functions and one invalid input each.

use core::ptr;
use std::ffi::CString;

use ricemath_cosmo_capi::{
    RM_COSMO_DE_LAMBDA, RM_COSMO_INVALID_INPUT, RM_COSMO_KIND_FLAT, RM_COSMO_NULL_POINTER,
    RM_COSMO_OK, RmCosmoErrorDetail, RmCosmoParams, RmCosmoSetValues, rm_cosmo_age,
    rm_cosmo_band_luminosity_erg_s, rm_cosmo_flux_erg_s_cm2, rm_cosmo_halo_concentration,
    rm_cosmo_halo_concentration_f32, rm_cosmo_halo_mass_msun, rm_cosmo_halo_mass_msun_f32,
    rm_cosmo_halo_multiplicity, rm_cosmo_halo_multiplicity_f32, rm_cosmo_halo_radius_kpc,
    rm_cosmo_halo_radius_kpc_f32, rm_cosmo_lookback_time_between, rm_cosmo_luminosity_erg_s,
    rm_cosmo_nfw_circular_velocity_km_s, rm_cosmo_nfw_circular_velocity_km_s_f32,
    rm_cosmo_nfw_convert_concentration, rm_cosmo_nfw_convert_concentration_f32,
    rm_cosmo_nfw_density_msun_kpc3, rm_cosmo_nfw_density_msun_kpc3_f32,
    rm_cosmo_nfw_enclosed_mass_msun, rm_cosmo_nfw_enclosed_mass_msun_f32,
    rm_cosmo_nfw_potential_km2_s2, rm_cosmo_nfw_potential_km2_s2_f32,
    rm_cosmo_proper_kpc_per_arcsec, rm_cosmo_set_count, rm_cosmo_set_key, rm_cosmo_set_params,
    rm_cosmo_set_values_of, rm_cosmo_survey_comoving_volume, rm_cosmo_virial_overdensity_bn98,
    rm_cosmo_virial_overdensity_bn98_f32,
};

const HALO: &str = include_str!("../../tests/data/halo.tsv");

fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}

fn num_f32(s: &str) -> f32 {
    s.parse().unwrap_or(f32::NAN)
}

fn params(h0: f64, om0: f64) -> RmCosmoParams<f64> {
    RmCosmoParams {
        h0,
        om0,
        ode0: 0.0,
        t_cmb0: 0.0,
        n_eff: 0.0,
        w0: 0.0,
        wa: 0.0,
        kind: RM_COSMO_KIND_FLAT,
        dark_energy: RM_COSMO_DE_LAMBDA,
    }
}

fn detail() -> RmCosmoErrorDetail {
    // SAFETY: the struct holds integers, floats and bytes, so zero bits are valid.
    unsafe { core::mem::zeroed() }
}

fn call_halo_f64(
    name: &str,
    p: &RmCosmoParams<f64>,
    key: &CString,
    a: [f64; 5],
    out: &mut f64,
    d: &mut RmCosmoErrorDetail,
) -> i32 {
    let pp = ptr::from_ref(p);
    let po = ptr::from_mut(out);
    let pd = ptr::from_mut(d);
    match name {
        "virial_overdensity_bn98" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_virial_overdensity_bn98(pp, a[2], po, pd) }
        }
        "halo_radius_kpc" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_radius_kpc(pp, a[2], a[3], a[4], po, pd) }
        }
        "halo_mass_msun" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_mass_msun(pp, a[2], a[3], a[4], po, pd) }
        }
        "nfw_density_msun_kpc3" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_density_msun_kpc3(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_enclosed_mass_msun" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_enclosed_mass_msun(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_circular_velocity_km_s" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_circular_velocity_km_s(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_potential_km2_s2" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_potential_km2_s2(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_convert_concentration" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_convert_concentration(a[0], a[1], a[2], po, pd) }
        }
        "halo_concentration" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_concentration(key.as_ptr(), a[0], a[1], po, pd) }
        }
        "halo_multiplicity" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_multiplicity(key.as_ptr(), a[0], a[1], po, pd) }
        }
        other => panic!("unexpected function {other}"),
    }
}

fn call_halo_f32(
    name: &str,
    p: &RmCosmoParams<f32>,
    key: &CString,
    a: [f32; 5],
    out: &mut f32,
    d: &mut RmCosmoErrorDetail,
) -> i32 {
    let pp = ptr::from_ref(p);
    let po = ptr::from_mut(out);
    let pd = ptr::from_mut(d);
    match name {
        "virial_overdensity_bn98" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_virial_overdensity_bn98_f32(pp, a[2], po, pd) }
        }
        "halo_radius_kpc" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_radius_kpc_f32(pp, a[2], a[3], a[4], po, pd) }
        }
        "halo_mass_msun" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_mass_msun_f32(pp, a[2], a[3], a[4], po, pd) }
        }
        "nfw_density_msun_kpc3" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_density_msun_kpc3_f32(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_enclosed_mass_msun" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_enclosed_mass_msun_f32(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_circular_velocity_km_s" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_circular_velocity_km_s_f32(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_potential_km2_s2" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_potential_km2_s2_f32(a[0], a[1], a[2], a[3], po, pd) }
        }
        "nfw_convert_concentration" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_nfw_convert_concentration_f32(a[0], a[1], a[2], po, pd) }
        }
        "halo_concentration" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_concentration_f32(key.as_ptr(), a[0], a[1], po, pd) }
        }
        "halo_multiplicity" => {
            // SAFETY: every pointer is valid for the call.
            unsafe { rm_cosmo_halo_multiplicity_f32(key.as_ptr(), a[0], a[1], po, pd) }
        }
        other => panic!("unexpected function {other}"),
    }
}

#[test]
fn halo_rows_match_the_reference_f64() {
    let mut count = 0;
    for line in HALO
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        if f[1] != "f64" || f[0] == "tinker_alpha" {
            continue;
        }
        let a = [num(f[3]), num(f[4]), num(f[5]), num(f[6]), num(f[7])];
        let (mut out, mut d) = (0.0_f64, detail());
        let p = params(a[0], a[1]);
        let key = CString::new(f[2]).unwrap();
        let status = call_halo_f64(f[0], &p, &key, a, &mut out, &mut d);
        assert_eq!(status, RM_COSMO_OK, "{line}");
        let oracle = num(f[8]);
        let bound = num(f[9]) * f64::EPSILON * oracle.abs();
        assert!((out - oracle).abs() <= bound, "{line}: {out}");
        count += 1;
    }
    assert!(count >= 100);
}

#[test]
fn halo_rows_match_the_reference_f32() {
    let mut count = 0;
    for line in HALO
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        if f[1] != "f32" {
            continue;
        }
        let a = [
            num_f32(f[3]),
            num_f32(f[4]),
            num_f32(f[5]),
            num_f32(f[6]),
            num_f32(f[7]),
        ];
        let (mut out, mut d) = (0.0_f32, detail());
        let p = RmCosmoParams::<f32> {
            h0: a[0],
            om0: a[1],
            ode0: 0.0,
            t_cmb0: 0.0,
            n_eff: 0.0,
            w0: 0.0,
            wa: 0.0,
            kind: RM_COSMO_KIND_FLAT,
            dark_energy: RM_COSMO_DE_LAMBDA,
        };
        let key = CString::new(f[2]).unwrap();
        let status = call_halo_f32(f[0], &p, &key, a, &mut out, &mut d);
        assert_eq!(status, RM_COSMO_OK, "{line}");
        let oracle = num(f[8]);
        let bound = num(f[9]) * f64::from(f32::EPSILON) * oracle.abs();
        assert!((f64::from(out) - oracle).abs() <= bound, "{line}: {out}");
        count += 1;
    }
    assert!(count >= 80);
}

#[test]
fn invalid_inputs_give_an_error() {
    let (mut out, mut d) = (0.0_f64, detail());
    let p = params(70.0, 0.3);
    let pp = ptr::from_ref(&p);
    let po = ptr::from_mut(&mut out);
    let pd = ptr::from_mut(&mut d);
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_halo_radius_kpc(pp, 0.0, -1.0, 200.0, po, pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_nfw_convert_concentration(-5.0, 200.0, 500.0, po, pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_proper_kpc_per_arcsec(pp, -1.0, po, pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_lookback_time_between(pp, 1.0, -1.0, po, pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_survey_comoving_volume(pp, 0.5, 1.0, 0.0, po, pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_luminosity_erg_s(pp, -1.0, 1e-12, po, pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
    let key = CString::new("no_such_key").unwrap();
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_halo_concentration(key.as_ptr(), 1e12, 0.0, po, pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
    // SAFETY: null key is intentionally tested; output and detail pointers are valid.
    assert_eq!(
        unsafe { rm_cosmo_halo_multiplicity(ptr::null(), 0.3, 0.0, po, pd) } & 255,
        RM_COSMO_NULL_POINTER
    );
    // SAFETY: null output is intentionally tested; key and detail pointers are valid.
    assert_eq!(
        unsafe { rm_cosmo_set_params(key.as_ptr(), 0, ptr::null_mut(), pd) } & 255,
        RM_COSMO_NULL_POINTER
    );
    let mut v = core::mem::MaybeUninit::<RmCosmoSetValues>::uninit();
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_set_values_of(key.as_ptr(), v.as_mut_ptr(), pd) } & 255,
        RM_COSMO_INVALID_INPUT
    );
}

#[test]
fn observer_functions_agree_with_rust() {
    let c = ricemath_cosmo::Cosmology::flat(
        70.0_f64,
        0.3,
        ricemath_cosmo::DarkEnergy::Lambda,
        ricemath_cosmo::Radiation::NONE,
    )
    .unwrap();
    let p = params(70.0, 0.3);
    let (mut out, mut d) = (0.0_f64, detail());
    let pp = ptr::from_ref(&p);
    let po = ptr::from_mut(&mut out);
    let pd = ptr::from_mut(&mut d);
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_proper_kpc_per_arcsec(pp, 1.0, po, pd) },
        RM_COSMO_OK
    );
    assert_eq!(
        out.to_bits(),
        ricemath_cosmo::scale::proper_kpc_per_arcsec(&c, 1.0)
            .unwrap()
            .to_bits()
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_survey_comoving_volume(pp, 0.5, 1.0, 100.0, po, pd) },
        RM_COSMO_OK
    );
    assert_eq!(
        out.to_bits(),
        ricemath_cosmo::volume::survey_comoving_volume(&c, 0.5, 1.0, 100.0)
            .unwrap()
            .to_bits()
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_band_luminosity_erg_s(pp, 0.1, 1e-12, 1.8, po, pd) },
        RM_COSMO_OK
    );
    assert_eq!(
        out.to_bits(),
        ricemath_cosmo::distance::band_luminosity_erg_s(&c, 0.1, 1e-12, 1.8)
            .unwrap()
            .to_bits()
    );
    // SAFETY: every pointer is valid for the call.
    assert_eq!(
        unsafe { rm_cosmo_flux_erg_s_cm2(pp, 0.1, 1e43, po, pd) },
        RM_COSMO_OK
    );
    assert_eq!(
        out.to_bits(),
        ricemath_cosmo::distance::flux_erg_s_cm2(&c, 0.1, 1e43)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn named_sets_are_listed_and_build_a_model() {
    let mut buffer = [core::ffi::c_char::default(); 64];
    let mut d = detail();
    let n = rm_cosmo_set_count();
    assert!(n >= 3);
    for i in 0..n {
        // SAFETY: the buffer is valid for 64 bytes; the key is zero-terminated by the call.
        assert_eq!(
            unsafe { rm_cosmo_set_key(i, buffer.as_mut_ptr(), buffer.len()) },
            RM_COSMO_OK
        );
        let mut v = core::mem::MaybeUninit::<RmCosmoSetValues>::uninit();
        // SAFETY: every pointer is valid for the call.
        assert_eq!(
            unsafe {
                rm_cosmo_set_values_of(buffer.as_ptr(), v.as_mut_ptr(), ptr::from_mut(&mut d))
            },
            RM_COSMO_OK
        );
        // SAFETY: rm_cosmo_set_values_of returned RM_COSMO_OK, initializing v.
        let v = unsafe { v.assume_init() };
        let mut p = core::mem::MaybeUninit::<RmCosmoParams<f64>>::uninit();
        // SAFETY: every pointer is valid for the call.
        assert_eq!(
            unsafe {
                rm_cosmo_set_params(buffer.as_ptr(), 1, p.as_mut_ptr(), ptr::from_mut(&mut d))
            },
            RM_COSMO_OK
        );
        // SAFETY: rm_cosmo_set_params returned RM_COSMO_OK, initializing p.
        let p = unsafe { p.assume_init() };
        assert_eq!(p.h0.to_bits(), v.h0.value.to_bits());
        assert_eq!(p.om0.to_bits(), v.om0.value.to_bits());
        let mut out = 0.0;
        // SAFETY: every pointer is valid for the call.
        assert_eq!(
            unsafe {
                rm_cosmo_age(
                    ptr::from_ref(&p),
                    0.0,
                    ptr::from_mut(&mut out),
                    ptr::from_mut(&mut d),
                )
            },
            RM_COSMO_OK
        );
        assert!(out > 12.0 && out < 15.0);
    }
    // SAFETY: the buffer is valid; index n is out of range.
    assert_eq!(
        unsafe { rm_cosmo_set_key(n, buffer.as_mut_ptr(), buffer.len()) },
        RM_COSMO_INVALID_INPUT
    );
}
