//! Replays the structure and recombination files of `tests/data/` through the C ABI.

use core::ptr;

use ricemath_cosmo_capi::*;

type Res = (i32, f64);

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
    s.parse().expect("number in the data file")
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

fn zero_detail() -> RmCosmoErrorDetail {
    // SAFETY: the detail struct holds integers, floats and byte arrays, so zero bits are valid.
    unsafe { core::mem::zeroed() }
}

fn power(p: &RmCosmoParams<f64>, a: [f64; 6]) -> Res {
    let mut out = 0.0;
    let mut d = zero_detail();
    // SAFETY: params, out and detail are live, correctly typed and disjoint.
    let status = unsafe {
        rm_cosmo_power_spectrum_eh98(
            p,
            a[0],
            a[1],
            a[2],
            a[3],
            a[4],
            a[5],
            &raw mut out,
            &raw mut d,
        )
    };
    (status, out)
}

fn sigma8(p: &RmCosmoParams<f64>, a: [f64; 4]) -> Res {
    let mut out = 0.0;
    // SAFETY: params and out are live; null detail is supported.
    let status = unsafe {
        rm_cosmo_sigma8_from_amplitude(p, a[0], a[1], a[2], a[3], &raw mut out, ptr::null_mut())
    };
    (status, out)
}

fn amplitude(p: &RmCosmoParams<f64>, a: [f64; 4]) -> Res {
    let mut out = 0.0;
    // SAFETY: params and out are live; null detail is supported.
    let status = unsafe {
        rm_cosmo_amplitude_from_sigma8(p, a[0], a[1], a[2], a[3], &raw mut out, ptr::null_mut())
    };
    (status, out)
}

fn transfer(wiggle: bool, a: [f64; 5]) -> Res {
    let mut out = 0.0;
    let f = if wiggle {
        rm_cosmo_transfer_eh98
    } else {
        rm_cosmo_transfer_eh98_nowiggle
    };
    // SAFETY: out is live; null detail is supported.
    let status = unsafe { f(a[0], a[1], a[2], a[3], a[4], &raw mut out, ptr::null_mut()) };
    (status, out)
}

fn recombination(drag: bool, wb: f64, wm: f64) -> Res {
    let mut out = -1.0;
    let f = if drag {
        rm_cosmo_drag_redshift_eh98
    } else {
        rm_cosmo_recombination_redshift_hs96
    };
    // SAFETY: out is live; null detail is supported.
    let status = unsafe { f(wb, wm, &raw mut out, ptr::null_mut()) };
    (status, out)
}

#[test]
fn power_spectrum_file_agrees_through_c() {
    let mut n = 0;
    for r in rows(POWER) {
        let p = lambda(num(r[3]), num(r[1]));
        let (ob, tc, ns, a1, a2) = (num(r[2]), num(r[4]), num(r[5]), num(r[6]), num(r[7]));
        let (status, out) = match r[0] {
            "power" => power(&p, [a1, a2, ns, AMPLITUDE, ob, tc]),
            "sigma8" => sigma8(&p, [ns, a1, ob, tc]),
            _ => amplitude(&p, [ns, a1, ob, tc]),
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
        let a = [num(r[5]), num(r[1]), num(r[2]), num(r[3]), num(r[4])];
        let (status, out) = transfer(r[0] == "transfer_eh98", a);
        assert_eq!(status, RM_COSMO_OK, "{r:?}");
        let o = num(r[6]);
        assert!(
            (out - o).abs() <= num(r[7]) * (o.abs() + 1e-3),
            "{r:?}: {out}"
        );
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn recombination_file_agrees_through_c() {
    let mut n = 0;
    for r in rows(RECOMB).filter(|r| r[1] == "f64") {
        let (status, out) = recombination(r[0] == "drag_redshift_eh98", num(r[2]), num(r[3]));
        assert_eq!(status, RM_COSMO_OK, "{r:?}");
        let o = num(r[4]);
        assert!(
            (out - o).abs() <= num(r[6]) * f64::EPSILON * o.abs(),
            "{r:?}: {out}"
        );
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn invalid_input_gives_status_and_position() {
    let (status, out) = recombination(false, 0.5, 0.1);
    assert_eq!(status & 255, RM_COSMO_INVALID_INPUT);
    assert_eq!(status >> 8, 1, "argument position of baryon_h2");
    assert!(
        (out + 1.0).abs() < f64::EPSILON,
        "out is not written on failure"
    );
    let (status, _) = power(&lambda(0.7, 0.3), [-1.0, 0.0, 0.96, AMPLITUDE, 0.05, 2.725]);
    assert_eq!(status & 255, RM_COSMO_INVALID_INPUT);
    // SAFETY: a null out pointer is the case under test; null detail is supported.
    let status =
        unsafe { rm_cosmo_drag_redshift_eh98(0.02, 0.14, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(status & 255, RM_COSMO_NULL_POINTER);
}
