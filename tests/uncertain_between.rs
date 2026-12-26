//! Given / When / Then checks of the `_u` forms of the two-redshift distances.

use ricemath_cosmo::transverse::{
    angular_diameter_distance_between, angular_diameter_distance_between_propagate,
    angular_diameter_distance_between_u, comoving_distance_between,
    comoving_distance_between_propagate, comoving_distance_between_u,
};
use ricemath_cosmo::uncertain::{Measured, MeasuredCosmology};
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};

const V: [f64; 9] = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5, 1.2];

fn open(v: &[f64; 9]) -> Cosmology<f64> {
    Cosmology::new(
        v[0],
        v[1],
        v[2],
        DarkEnergy::Lambda,
        Radiation::new(v[3], v[4]),
    )
    .unwrap()
}

type Plain = fn(&Cosmology<f64>, f64, f64) -> Result<f64, ricemath_cosmo::Error>;

fn check_gradient(plain: Plain, base: &Cosmology<f64>, v: [f64; 9], g: [f64; 9]) {
    // Inputs 2 (ode0, fixed by flatness or constructor) and 5, 6 (not used by Lambda) are skipped
    // when the model is flat; the open model uses all of h0, om0, ode0.
    for i in [0_usize, 1, 2, 7, 8] {
        let step = 1e-5 * v[i].abs().max(0.1);
        let eval = |d: f64| {
            let mut w = v;
            w[i] += d;
            let c = if base.is_flat() {
                Cosmology::flat(w[0], w[1], DarkEnergy::Lambda, Radiation::NONE).unwrap()
            } else {
                open(&w)
            };
            plain(&c, w[7], w[8]).unwrap()
        };
        if base.is_flat() && i == 2 {
            continue;
        }
        let fd = (eval(step) - eval(-step)) / (2.0 * step);
        let tol = 1e-6 * fd.abs().max(1e-3);
        assert!(
            (fd - g[i]).abs() <= tol,
            "input {i}: fd {fd} gradient {}",
            g[i]
        );
    }
}

#[test]
fn gradients_match_central_differences_flat_and_open() {
    let cases: [(Plain, i32); 2] = [
        (comoving_distance_between, 0),
        (angular_diameter_distance_between, 1),
    ];
    for (plain, f) in cases {
        let flat = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        let opn = open(&V);
        for base in [flat, opn] {
            let s = [0.0; 9];
            let p = if f == 0 {
                comoving_distance_between_propagate(&base, V, s, None).unwrap()
            } else {
                angular_diameter_distance_between_propagate(&base, V, s, None).unwrap()
            };
            check_gradient(plain, &base, V, p.gradient);
        }
    }
}

#[test]
fn value_bits_zero_std_dev_and_warning() {
    let base = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let c = MeasuredCosmology::exact(base);
    let z1 = Measured::new(0.5, 0.01).unwrap();
    let z2 = Measured::new(1.2, 0.01).unwrap();
    let u = comoving_distance_between_u(&c, z1, z2).unwrap();
    let plain = comoving_distance_between(&base, 0.5, 1.2).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0 && u.warning.is_none());
    let a = angular_diameter_distance_between_u(&c, z1, z2).unwrap();
    let plain = angular_diameter_distance_between(&base, 0.5, 1.2).unwrap();
    assert_eq!(a.value.to_bits(), plain.to_bits());
    let exact = angular_diameter_distance_between_u(&c, Measured::exact(0.5), Measured::exact(1.2))
        .unwrap();
    assert_eq!(exact.std_dev, 0.0);
    // z1 within two standard deviations of its lower limit 0
    let near = comoving_distance_between_u(&c, Measured::new(0.01, 0.01).unwrap(), z2).unwrap();
    assert_eq!(near.warning.unwrap().input, "z1");
}

#[test]
fn bad_std_dev_and_correlation_are_refused() {
    let base = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let mut s = [0.0; 9];
    s[8] = -1.0;
    assert!(comoving_distance_between_propagate(&base, V, s, None).is_err());
    let mut r = [[0.0; 9]; 9];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][1] = 0.5;
    assert!(comoving_distance_between_propagate(&base, V, [0.0; 9], Some(r)).is_err());
}

#[test]
fn linked_redshifts_reduce_the_difference() {
    // Fully correlated z1 and z2 with equal std_dev: a common shift changes the distance less.
    let base = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let mut s = [0.0; 9];
    s[7] = 0.05;
    s[8] = 0.05;
    let free = comoving_distance_between_propagate(&base, V, s, None).unwrap();
    let mut r = [[0.0; 9]; 9];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[7][8] = 1.0;
    r[8][7] = 1.0;
    let linked = comoving_distance_between_propagate(&base, V, s, Some(r)).unwrap();
    assert!(linked.output.std_dev < free.output.std_dev);
}
