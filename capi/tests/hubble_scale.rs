//! Given a model and a deviation on h0, when `hubble_time` and `hubble_distance` propagate,
//! then the value has the plain bits, the deviation is |scale / h0| * u, and the gradient is
//! `-scale / h0` for h0 and zero elsewhere. Errors leave sentinel buffers unchanged.
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
use ricemath_cosmo_capi::{
    RmCosmoErrorDetail, RmCosmoParams, rm_cosmo_hubble_distance_propagate,
    rm_cosmo_hubble_time_propagate,
};

type Export = unsafe extern "C" fn(
    *const RmCosmoParams<f64>,
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmCosmoErrorDetail,
) -> i32;

fn params() -> RmCosmoParams<f64> {
    RmCosmoParams {
        h0: 70.0,
        om0: 0.3,
        ode0: 0.7,
        t_cmb0: 0.0,
        n_eff: 0.0,
        w0: -1.0,
        wa: 0.0,
        kind: 0,
        dark_energy: 0,
    }
}

fn values() -> [f64; 7] {
    [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0]
}

fn run(f: Export, sd: [f64; 7], grad: bool) -> (i32, f64, f64, i32, [f64; 7]) {
    let p = params();
    let v = values();
    let (mut val, mut dev, mut note) = (-7.0, -7.0, -7);
    let mut g = [-7.0; 7];
    // SAFETY: the detail record is plain data; all zero is a valid value.
    let mut detail: RmCosmoErrorDetail = unsafe { core::mem::zeroed() };
    let gp = if grad {
        g.as_mut_ptr()
    } else {
        core::ptr::null_mut()
    };
    // SAFETY: every pointer is valid for the sizes the export reads and writes.
    let code = unsafe {
        f(
            core::ptr::from_ref(&p),
            v.as_ptr(),
            sd.as_ptr(),
            core::ptr::null(),
            core::ptr::from_mut(&mut val),
            core::ptr::from_mut(&mut dev),
            core::ptr::from_mut(&mut note),
            gp,
            core::ptr::from_mut(&mut detail),
        )
    };
    (code, val, dev, note, g)
}

#[test]
fn hubble_scales_propagate_with_chain_rule() {
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let cases: [(Export, f64); 2] = [
        (
            rm_cosmo_hubble_time_propagate,
            ricemath_cosmo::hubble_time(&c),
        ),
        (
            rm_cosmo_hubble_distance_propagate,
            ricemath_cosmo::hubble_distance(&c),
        ),
    ];
    for (f, plain) in cases {
        let (code, val, dev, note, g) = run(f, [0.7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], true);
        assert_eq!(code, 0);
        assert_eq!(val.to_bits(), plain.to_bits());
        assert_eq!(note, 0);
        assert!((dev - plain / 70.0 * 0.7).abs() <= 1e-12 * dev);
        assert!((g[0] + plain / 70.0).abs() <= 1e-12 * g[0].abs());
        assert!(g[1..].iter().all(|x| *x == 0.0));
        let (_, _, dev0, _, g0) = run(f, [0.0; 7], false);
        assert_eq!(dev0, 0.0);
        assert_eq!(g0, [-7.0; 7]);
    }
}

#[test]
fn hubble_scale_errors_leave_outputs() {
    let (code, val, dev, note, g) = run(
        rm_cosmo_hubble_time_propagate,
        [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        true,
    );
    assert_ne!(code, 0);
    assert_eq!((val, dev, note, g), (-7.0, -7.0, -7, [-7.0; 7]));
}
