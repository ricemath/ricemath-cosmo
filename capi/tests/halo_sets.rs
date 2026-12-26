//! Replays `tests/data/halo.tsv` through the C ABI and checks the set functions and one invalid input each.
#![expect(
    clippy::borrow_as_ptr,
    clippy::multiple_unsafe_ops_per_block,
    clippy::undocumented_unsafe_blocks,
    clippy::cast_possible_truncation,
    reason = "a test of the C ABI passes references as pointers; one SAFETY note covers each block of calls"
)]

use core::ptr;
use std::ffi::CString;

use ricemath_cosmo_capi::*;

const HALO: &str = include_str!("../../tests/data/halo.tsv");

fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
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
        let a = |i: usize| num(f[3 + i]);
        let (mut out, mut d) = (0.0_f64, detail());
        let p = params(a(0), a(1));
        let key = CString::new(f[2]).unwrap();
        // SAFETY: every pointer is valid for the call.
        let status = unsafe {
            match f[0] {
                "virial_overdensity_bn98" => {
                    rm_cosmo_virial_overdensity_bn98(&p, a(2), &mut out, &mut d)
                }
                "halo_radius_kpc" => {
                    rm_cosmo_halo_radius_kpc(&p, a(2), a(3), a(4), &mut out, &mut d)
                }
                "halo_mass_msun" => rm_cosmo_halo_mass_msun(&p, a(2), a(3), a(4), &mut out, &mut d),
                "nfw_density_msun_kpc3" => {
                    rm_cosmo_nfw_density_msun_kpc3(a(0), a(1), a(2), a(3), &mut out, &mut d)
                }
                "nfw_enclosed_mass_msun" => {
                    rm_cosmo_nfw_enclosed_mass_msun(a(0), a(1), a(2), a(3), &mut out, &mut d)
                }
                "nfw_circular_velocity_km_s" => {
                    rm_cosmo_nfw_circular_velocity_km_s(a(0), a(1), a(2), a(3), &mut out, &mut d)
                }
                "nfw_potential_km2_s2" => {
                    rm_cosmo_nfw_potential_km2_s2(a(0), a(1), a(2), a(3), &mut out, &mut d)
                }
                "nfw_convert_concentration" => {
                    rm_cosmo_nfw_convert_concentration(a(0), a(1), a(2), &mut out, &mut d)
                }
                "halo_concentration" => {
                    rm_cosmo_halo_concentration(key.as_ptr(), a(0), a(1), &mut out, &mut d)
                }
                "halo_multiplicity" => {
                    rm_cosmo_halo_multiplicity(key.as_ptr(), a(0), a(1), &mut out, &mut d)
                }
                name => panic!("unexpected function {name}"),
            }
        };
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
        let a = |i: usize| num(f[3 + i]) as f32;
        let (mut out, mut d) = (0.0_f32, detail());
        let p = RmCosmoParams::<f32> {
            h0: a(0),
            om0: a(1),
            ode0: 0.0,
            t_cmb0: 0.0,
            n_eff: 0.0,
            w0: 0.0,
            wa: 0.0,
            kind: RM_COSMO_KIND_FLAT,
            dark_energy: RM_COSMO_DE_LAMBDA,
        };
        let key = CString::new(f[2]).unwrap();
        // SAFETY: every pointer is valid for the call.
        let status = unsafe {
            match f[0] {
                "virial_overdensity_bn98" => {
                    rm_cosmo_virial_overdensity_bn98_f32(&p, a(2), &mut out, &mut d)
                }
                "halo_radius_kpc" => {
                    rm_cosmo_halo_radius_kpc_f32(&p, a(2), a(3), a(4), &mut out, &mut d)
                }
                "halo_mass_msun" => {
                    rm_cosmo_halo_mass_msun_f32(&p, a(2), a(3), a(4), &mut out, &mut d)
                }
                "nfw_density_msun_kpc3" => {
                    rm_cosmo_nfw_density_msun_kpc3_f32(a(0), a(1), a(2), a(3), &mut out, &mut d)
                }
                "nfw_enclosed_mass_msun" => {
                    rm_cosmo_nfw_enclosed_mass_msun_f32(a(0), a(1), a(2), a(3), &mut out, &mut d)
                }
                "nfw_circular_velocity_km_s" => rm_cosmo_nfw_circular_velocity_km_s_f32(
                    a(0),
                    a(1),
                    a(2),
                    a(3),
                    &mut out,
                    &mut d,
                ),
                "nfw_potential_km2_s2" => {
                    rm_cosmo_nfw_potential_km2_s2_f32(a(0), a(1), a(2), a(3), &mut out, &mut d)
                }
                "nfw_convert_concentration" => {
                    rm_cosmo_nfw_convert_concentration_f32(a(0), a(1), a(2), &mut out, &mut d)
                }
                "halo_concentration" => {
                    rm_cosmo_halo_concentration_f32(key.as_ptr(), a(0), a(1), &mut out, &mut d)
                }
                "halo_multiplicity" => {
                    rm_cosmo_halo_multiplicity_f32(key.as_ptr(), a(0), a(1), &mut out, &mut d)
                }
                name => panic!("unexpected function {name}"),
            }
        };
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
    // SAFETY: every pointer is valid for the call.
    unsafe {
        let s = rm_cosmo_halo_radius_kpc(&p, 0.0, -1.0, 200.0, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
        let s = rm_cosmo_nfw_convert_concentration(-5.0, 200.0, 500.0, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
        let s = rm_cosmo_proper_kpc_per_arcsec(&p, -1.0, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
        let s = rm_cosmo_lookback_time_between(&p, 1.0, -1.0, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
        let s = rm_cosmo_survey_comoving_volume(&p, 0.5, 1.0, 0.0, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
        let s = rm_cosmo_luminosity_erg_s(&p, -1.0, 1e-12, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
        let key = CString::new("no_such_key").unwrap();
        let s = rm_cosmo_halo_concentration(key.as_ptr(), 1e12, 0.0, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
        let s = rm_cosmo_halo_multiplicity(ptr::null(), 0.3, 0.0, &mut out, &mut d);
        assert_eq!(s & 255, RM_COSMO_NULL_POINTER);
        assert_eq!(
            rm_cosmo_set_params(key.as_ptr(), 0, ptr::null_mut(), &mut d) & 255,
            RM_COSMO_NULL_POINTER
        );
        let mut v = core::mem::MaybeUninit::<RmCosmoSetValues>::uninit();
        let s = rm_cosmo_set_values_of(key.as_ptr(), v.as_mut_ptr(), &mut d);
        assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
    }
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
    // SAFETY: every pointer is valid for the call.
    unsafe {
        assert_eq!(
            rm_cosmo_proper_kpc_per_arcsec(&p, 1.0, &mut out, &mut d),
            RM_COSMO_OK
        );
        assert_eq!(
            out.to_bits(),
            ricemath_cosmo::scale::proper_kpc_per_arcsec(&c, 1.0)
                .unwrap()
                .to_bits()
        );
        assert_eq!(
            rm_cosmo_survey_comoving_volume(&p, 0.5, 1.0, 100.0, &mut out, &mut d),
            RM_COSMO_OK
        );
        assert_eq!(
            out.to_bits(),
            ricemath_cosmo::volume::survey_comoving_volume(&c, 0.5, 1.0, 100.0)
                .unwrap()
                .to_bits()
        );
        assert_eq!(
            rm_cosmo_band_luminosity_erg_s(&p, 0.1, 1e-12, 1.8, &mut out, &mut d),
            RM_COSMO_OK
        );
        assert_eq!(
            out.to_bits(),
            ricemath_cosmo::distance::band_luminosity_erg_s(&c, 0.1, 1e-12, 1.8)
                .unwrap()
                .to_bits()
        );
        assert_eq!(
            rm_cosmo_flux_erg_s_cm2(&p, 0.1, 1e43, &mut out, &mut d),
            RM_COSMO_OK
        );
        assert_eq!(
            out.to_bits(),
            ricemath_cosmo::distance::flux_erg_s_cm2(&c, 0.1, 1e43)
                .unwrap()
                .to_bits()
        );
    }
}

#[test]
fn named_sets_are_listed_and_build_a_model() {
    let mut buffer = [core::ffi::c_char::default(); 64];
    let mut d = detail();
    let n = rm_cosmo_set_count();
    assert!(n >= 3);
    for i in 0..n {
        // SAFETY: the buffer is valid for 64 bytes; the key is zero-terminated by the call.
        unsafe {
            assert_eq!(
                rm_cosmo_set_key(i, buffer.as_mut_ptr(), buffer.len()),
                RM_COSMO_OK
            );
            let mut v = core::mem::MaybeUninit::<RmCosmoSetValues>::uninit();
            assert_eq!(
                rm_cosmo_set_values_of(buffer.as_ptr(), v.as_mut_ptr(), &mut d),
                RM_COSMO_OK
            );
            let v = v.assume_init();
            let mut p = core::mem::MaybeUninit::<RmCosmoParams<f64>>::uninit();
            assert_eq!(
                rm_cosmo_set_params(buffer.as_ptr(), 1, p.as_mut_ptr(), &mut d),
                RM_COSMO_OK
            );
            let p = p.assume_init();
            assert_eq!(p.h0.to_bits(), v.h0.value.to_bits());
            assert_eq!(p.om0.to_bits(), v.om0.value.to_bits());
            let mut out = 0.0;
            assert_eq!(rm_cosmo_age(&p, 0.0, &mut out, &mut d), RM_COSMO_OK);
            assert!(out > 12.0 && out < 15.0);
        }
    }
    // SAFETY: the buffer is valid; index n is out of range.
    assert_eq!(
        unsafe { rm_cosmo_set_key(n, buffer.as_mut_ptr(), buffer.len()) },
        RM_COSMO_INVALID_INPUT
    );
}
