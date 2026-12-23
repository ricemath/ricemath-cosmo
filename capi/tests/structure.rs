//! Replays the structure and recombination files of `tests/data/` through the C ABI.

use core::ptr;

use ricemath_cosmo_capi::*;

const POWER: &str = include_str!("../../tests/data/power_spectrum.tsv");
const TRANSFER: &str = include_str!("../../tests/data/transfer_eh98.tsv");
const RECOMB: &str = include_str!("../../tests/data/recombination.tsv");
/// The amplitude of the `power` rows (see `tools/oracle/gen_power_spectrum.py`).
const AMPLITUDE: f64 = 2.5e4;

fn rows(text: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| l.split('\t').collect())
}

fn num(s: &str) -> f64 {
    s.parse().unwrap()
}

fn lambda(h: f64, om: f64) -> RmCosmoParams<f64> {
    RmCosmoParams {
        h0: h * 100.0,
        om0: om,
        ode0: 0.0,
        t_cmb0: 0.0,
        n_eff: 0.0,
        w0: 0.0,
        wa: 0.0,
        kind: RM_COSMO_KIND_FLAT,
        dark_energy: RM_COSMO_DE_LAMBDA,
    }
}

#[test]
fn power_spectrum_file_agrees_through_c() {
    let mut n = 0;
    for r in rows(POWER) {
        let p = lambda(num(r[3]), num(r[1]));
        let (ob, tc, ns, a1, a2) = (num(r[2]), num(r[4]), num(r[5]), num(r[6]), num(r[7]));
        let mut out = 0.0;
        let mut d: RmCosmoErrorDetail = unsafe { core::mem::zeroed() };
        let status = unsafe {
            match r[0] {
                "power" => rm_cosmo_power_spectrum_eh98(&p, a1, a2, ns, AMPLITUDE, ob, tc, &mut out, &mut d),
                "sigma8" => rm_cosmo_sigma8_from_amplitude(&p, ns, a1, ob, tc, &mut out, &mut d),
                _ => rm_cosmo_amplitude_from_sigma8(&p, ns, a1, ob, tc, &mut out, &mut d),
            }
        };
        assert_eq!(status, RM_COSMO_OK, "{r:?}");
        let (o, rel) = (num(r[8]), num(r[9]));
        assert!((out - o).abs() <= rel * o.abs(), "{r:?}: {out}");
        n += 1;
    }
    assert_eq!(n, 16);
}

#[test]
fn transfer_file_agrees_through_c() {
    let mut n = 0;
    for r in rows(TRANSFER) {
        let (om, ob, h, tc, k) = (num(r[1]), num(r[2]), num(r[3]), num(r[4]), num(r[5]));
        let mut out = 0.0;
        let status = unsafe {
            if r[0] == "transfer_eh98" {
                rm_cosmo_transfer_eh98(k, om, ob, h, tc, &mut out, ptr::null_mut())
            } else {
                rm_cosmo_transfer_eh98_nowiggle(k, om, ob, h, tc, &mut out, ptr::null_mut())
            }
        };
        assert_eq!(status, RM_COSMO_OK, "{r:?}");
        let o = num(r[6]);
        assert!((out - o).abs() <= num(r[7]) * (o.abs() + 1e-3), "{r:?}: {out}");
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn recombination_file_agrees_through_c() {
    let mut n = 0;
    for r in rows(RECOMB).filter(|r| r[1] == "f64") {
        let (wb, wm) = (num(r[2]), num(r[3]));
        let mut out = 0.0;
        let status = unsafe {
            if r[0] == "recombination_redshift_hs96" {
                rm_cosmo_recombination_redshift_hs96(wb, wm, &mut out, ptr::null_mut())
            } else {
                rm_cosmo_drag_redshift_eh98(wb, wm, &mut out, ptr::null_mut())
            }
        };
        assert_eq!(status, RM_COSMO_OK, "{r:?}");
        let o = num(r[4]);
        assert!((out - o).abs() <= num(r[6]) * f64::EPSILON * o.abs(), "{r:?}: {out}");
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn invalid_input_gives_status_and_detail() {
    let mut out = -1.0;
    let mut d: RmCosmoErrorDetail = unsafe { core::mem::zeroed() };
    let status = unsafe { rm_cosmo_recombination_redshift_hs96(0.5, 0.1, &mut out, &mut d) };
    assert_eq!(status & 255, RM_COSMO_INVALID_INPUT);
    assert_eq!(status >> 8, 1, "argument position of baryon_h2");
    assert_eq!(out, -1.0);
    let p = lambda(0.7, 0.3);
    let status = unsafe { rm_cosmo_power_spectrum_eh98(&p, -1.0, 0.0, 0.96, AMPLITUDE, 0.05, 2.725, &mut out, ptr::null_mut()) };
    assert_eq!(status & 255, RM_COSMO_INVALID_INPUT);
    let status = unsafe { rm_cosmo_drag_redshift_eh98(0.02, 0.14, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(status & 255, RM_COSMO_NULL_POINTER);
}
