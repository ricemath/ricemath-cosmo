//! The seam rule through the public transfer function: a corner near x = 1e-8, correlated inputs,
//! and no change far from the seam.
use ricemath_cosmo::transfer_eh98::transfer_eh98_propagate;

const BASE: [f64; 5] = [1.0e-5, 0.3, 0.05, 0.7, 2.725];

fn call(
    k: f64,
    rel: f64,
    corr: Option<[[f64; 5]; 5]>,
) -> ricemath_cosmo::uncertain::Propagated<f64, 5> {
    let mut v = BASE;
    v[0] = k;
    let mut sd = [0.0; 5];
    sd[0] = rel * k;
    sd[3] = rel * 0.1;
    transfer_eh98_propagate(v, sd, corr).expect("propagate")
}

/// Finds a k whose interval reaches the seam, by the warning of the result.
fn near_seam_k() -> f64 {
    let mut k = 1.0e-7;
    while k < 1.0e-2 {
        if call(k, 0.4, None).output.warning.is_some() {
            return k;
        }
        k *= 1.3;
    }
    panic!("no k reaches the seam");
}

#[test]
fn corner_near_the_seam_keeps_gradient_and_deviation_consistent() {
    let k = near_seam_k();
    let p = call(k, 0.4, None);
    let sd = [0.4 * k, 0.0, 0.0, 0.04, 0.0];
    let again = (p.gradient[0] * sd[0]).hypot(p.gradient[3] * sd[3]);
    assert!((again - p.output.std_dev).abs() <= 1e-12 * p.output.std_dev.abs() + 1e-300);
}

#[test]
fn correlated_inputs_near_the_seam_follow_the_scaled_gradient() {
    let k = near_seam_k();
    let mut r = [[0.0; 5]; 5];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][3] = 0.5;
    r[3][0] = 0.5;
    let p = call(k, 0.4, Some(r));
    let (a, b) = (p.gradient[0] * 0.4 * k, p.gradient[3] * 0.04);
    let again = (a * a + b * b + 2.0 * 0.5 * a * b).sqrt();
    assert!((again - p.output.std_dev).abs() <= 1e-12 * p.output.std_dev.abs() + 1e-300);
}

#[test]
fn far_from_the_seam_the_result_has_no_warning_and_a_smooth_deviation() {
    let p = call(0.1, 1e-3, None);
    assert!(p.output.warning.is_none());
    let exact = (p.gradient[0] * 1e-4).hypot(p.gradient[3] * 1e-4);
    assert_eq!(exact.to_bits(), p.output.std_dev.to_bits());
}
