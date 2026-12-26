//! Given / When / Then checks of the `_u` forms of the power spectrum, `sigma8` and sound horizon.

use ricemath_cosmo::power_spectrum::{
    amplitude_from_sigma8, amplitude_from_sigma8_propagate, amplitude_from_sigma8_u,
    power_spectrum_eh98, power_spectrum_eh98_propagate, power_spectrum_eh98_u,
    sigma8_from_amplitude, sigma8_from_amplitude_propagate, sigma8_from_amplitude_u,
};
use ricemath_cosmo::transverse::{sound_horizon, sound_horizon_propagate, sound_horizon_u};
use ricemath_cosmo::uncertain::{Measured as M, MeasuredCosmology};
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};

fn flat(h: f64, om: f64) -> Cosmology<f64> {
    Cosmology::flat(h, om, DarkEnergy::Lambda, Radiation::NONE).unwrap()
}

/// Central differences of `f` in input `i` of `v` with a relative step.
fn numeric(f: &dyn Fn(&[f64]) -> f64, v: &[f64], i: usize) -> f64 {
    let h = 1e-4 * v[i].abs().max(0.05);
    let (mut a, mut b) = (v.to_vec(), v.to_vec());
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()).max(1e-30)
}

const VP: [f64; 13] = [
    70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.1, 0.5, 0.96, 2.0, 0.05, 2.725,
];

#[test]
fn power_spectrum_gradient_matches_central_differences() {
    let c = flat(70.0, 0.3);
    let p = power_spectrum_eh98_propagate(&c, VP, [0.0; 13], None).unwrap();
    let f = |w: &[f64]| {
        let c = flat(w[0], w[1]);
        power_spectrum_eh98(&c, w[7], w[8], w[9], w[10], w[11], w[12]).unwrap()
    };
    for i in [0_usize, 1, 7, 8, 9, 10, 11, 12] {
        let n = numeric(&f, &VP, i);
        assert!(
            close(p.gradient[i], n, 2e-5),
            "input {i}: {} vs {n}",
            p.gradient[i]
        );
    }
    assert_eq!(p.gradient[2], 0.0);
    assert_eq!(p.output.std_dev, 0.0);
}

#[test]
fn power_spectrum_u_bits_std_dev_and_warning() {
    let c = flat(70.0, 0.3);
    let mc = MeasuredCosmology::exact(c);
    let k = M::new(0.1, 0.001).unwrap();
    let u = power_spectrum_eh98_u(
        &mc,
        k,
        M::exact(0.5),
        M::exact(0.96),
        M::exact(2.0),
        M::exact(0.05),
        M::exact(2.725),
    )
    .unwrap();
    let plain = power_spectrum_eh98(&c, 0.1, 0.5, 0.96, 2.0, 0.05, 2.725).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0 && u.warning.is_none());
    let w = power_spectrum_eh98_u(
        &mc,
        M::exact(0.1),
        M::exact(0.5),
        M::exact(0.96),
        M::exact(2.0),
        M::new(0.05, 0.03).unwrap(),
        M::exact(2.725),
    )
    .unwrap();
    assert_eq!(w.warning.unwrap().input, "omega_b");
    let e = power_spectrum_eh98_u(
        &mc,
        M::exact(0.1),
        M::exact(0.5),
        M::exact(0.96),
        M::exact(2.0),
        M::exact(0.05),
        M::exact(2.725),
    )
    .unwrap();
    assert_eq!(e.std_dev, 0.0);
    assert!(M::new(1.0, -1.0).is_err());
}

#[test]
fn power_spectrum_at_k_zero_has_no_slope_for_a_small_index() {
    let mc = MeasuredCosmology::exact(flat(70.0, 0.3));
    let r = power_spectrum_eh98_u(
        &mc,
        M::new(0.0, 0.001).unwrap(),
        M::exact(0.0),
        M::exact(0.5),
        M::exact(1.0),
        M::exact(0.05),
        M::exact(2.725),
    );
    assert!(r.is_err());
    let exact = power_spectrum_eh98_u(
        &mc,
        M::exact(0.0),
        M::exact(0.0),
        M::exact(0.5),
        M::exact(1.0),
        M::exact(0.05),
        M::exact(2.725),
    )
    .unwrap();
    assert_eq!((exact.value, exact.std_dev), (0.0, 0.0));
}

#[test]
fn power_spectrum_rejects_a_bad_correlation_matrix() {
    let c = flat(70.0, 0.3);
    let bad = power_spectrum_eh98_propagate(&c, VP, [0.0; 13], Some([[0.0; 13]; 13]));
    assert!(bad.is_err());
}

#[test]
fn sigma8_pair_gradients_inverse_and_bits() {
    let c = flat(70.0, 0.3);
    let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.96, 0.8, 0.05, 2.725];
    let a = amplitude_from_sigma8_propagate(&c, v, [0.0; 11], None).unwrap();
    let f = |w: &[f64]| {
        let c = flat(w[0], w[1]);
        amplitude_from_sigma8(&c, w[7], w[8], w[9], w[10]).unwrap()
    };
    for i in [0_usize, 1, 7, 8, 9, 10] {
        let n = numeric(&f, &v, i);
        assert!(
            close(a.gradient[i], n, 1e-4),
            "amplitude input {i}: {} vs {n}",
            a.gradient[i]
        );
    }
    let amp = a.output.value;
    let mut w = v;
    w[8] = amp;
    let s = sigma8_from_amplitude_propagate(&c, w, [0.0; 11], None).unwrap();
    let g = |x: &[f64]| {
        let c = flat(x[0], x[1]);
        sigma8_from_amplitude(&c, x[7], x[8], x[9], x[10]).unwrap()
    };
    for i in [0_usize, 1, 7, 8, 9, 10] {
        let n = numeric(&g, &w, i);
        assert!(
            close(s.gradient[i], n, 1e-4),
            "sigma8 input {i}: {} vs {n}",
            s.gradient[i]
        );
    }
    let mc = MeasuredCosmology::exact(c);
    let u = sigma8_from_amplitude_u(
        &mc,
        M::exact(0.96),
        M::new(amp, 0.01 * amp).unwrap(),
        M::exact(0.05),
        M::exact(2.725),
    )
    .unwrap();
    assert_eq!(u.value.to_bits(), s.output.value.to_bits());
    assert!(close(u.std_dev, 0.01 * amp * s.gradient[8].abs(), 1e-12));
    let r = amplitude_from_sigma8_u(
        &mc,
        M::exact(0.96),
        M::exact(0.8),
        M::exact(0.05),
        M::exact(2.725),
    )
    .unwrap();
    assert_eq!(r.std_dev, 0.0);
    // An amplitude of 0 has no slope in sigma8.
    let z = sigma8_from_amplitude_u(
        &mc,
        M::exact(0.96),
        M::new(0.0, 0.1).unwrap(),
        M::exact(0.05),
        M::exact(2.725),
    );
    assert!(z.is_err());
}

#[test]
fn sound_horizon_gradient_bits_and_limit_warning() {
    let r = Radiation::new(2.725, 3.046);
    let c = Cosmology::flat(67.5, 0.31, DarkEnergy::Lambda, r).unwrap();
    let v = [67.5, 0.31, 0.69, 2.725, 3.046, -1.0, 0.0, 0.049, 1100.0];
    let p = sound_horizon_propagate(&c, v, [0.0; 9], None).unwrap();
    let f = |w: &[f64]| {
        let r = Radiation::new(w[3], w[4]);
        let c = Cosmology::flat(w[0], w[1], DarkEnergy::Lambda, r).unwrap();
        sound_horizon(&c, w[7], w[8]).unwrap()
    };
    for i in [0_usize, 1, 3, 4, 7, 8] {
        let n = numeric(&f, &v, i);
        assert!(
            close(p.gradient[i], n, 1e-5),
            "input {i}: {} vs {n}",
            p.gradient[i]
        );
    }
    let mc = MeasuredCosmology::exact(c);
    let u = sound_horizon_u(&mc, M::new(0.049, 0.001).unwrap(), M::exact(1100.0)).unwrap();
    let plain = sound_horizon(&c, 0.049, 1100.0).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(close(u.std_dev, 0.001 * p.gradient[7].abs(), 1e-9));
    let w = sound_horizon_u(&mc, M::new(0.049, 0.03).unwrap(), M::exact(1100.0)).unwrap();
    assert_eq!(w.warning.unwrap().input, "ob0");
}
