//! Part 3 uncertainty functions: transfer, transverse distance, horizon and volume.
//! Central differences of the plain function check the exact derivatives (test only).
use ricemath_cosmo::uncertain::{Measured as M, MeasuredCosmology, Propagated, UncertainError};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};

type P = fn(&Cosmology<f64>, f64) -> Result<f64, Error>;
type Plain5 = fn(f64, f64, f64, f64, f64) -> Result<f64, Error>;
type Prop5 =
    fn([f64; 5], [f64; 5], Option<[[f64; 5]; 5]>) -> Result<Propagated<f64, 5>, UncertainError>;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (1.0 + a.abs().max(b.abs()))
}

#[test]
fn transfer_gradients_match_central_differences() {
    use ricemath_cosmo::transfer_eh98::*;
    let cases: [(Plain5, Prop5); 2] = [
        (transfer_eh98, transfer_eh98_propagate),
        (transfer_eh98_nowiggle, transfer_eh98_nowiggle_propagate),
    ];
    let x = [0.1, 0.3, 0.05, 0.7, 2.725];
    for (plain, prop) in cases {
        let p = prop(x, [0.0; 5], None).unwrap();
        assert_eq!(p.output.std_dev, 0.0);
        assert_eq!(
            p.output.value.to_bits(),
            plain(x[0], x[1], x[2], x[3], x[4]).unwrap().to_bits()
        );
        for i in 0..5 {
            let h = 1e-6 * x[i];
            let (mut a, mut b) = (x, x);
            a[i] += h;
            b[i] -= h;
            let fd = (plain(a[0], a[1], a[2], a[3], a[4]).unwrap()
                - plain(b[0], b[1], b[2], b[3], b[4]).unwrap())
                / (2.0 * h);
            assert!(
                close(p.gradient[i], fd, 1e-6),
                "input {i}: {} vs {fd}",
                p.gradient[i]
            );
        }
    }
}

#[test]
fn transfer_u_value_bits_warning_and_bad_std_dev() {
    let u = ricemath_cosmo::transfer_eh98::transfer_eh98_u(
        M::new(0.1_f64, 0.01).unwrap(),
        M::exact(0.3),
        M::new(0.05, 0.03).unwrap(),
        M::exact(0.7),
        M::exact(2.725),
    )
    .unwrap();
    let plain =
        ricemath_cosmo::transfer_eh98::transfer_eh98(0.1_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0);
    assert_eq!(u.warning.unwrap().input, "omega_b");
    let bad = ricemath_cosmo::transfer_eh98::transfer_eh98_propagate(
        [0.1, 0.3, 0.05, 0.7, 2.725],
        [f64::NAN, 0.0, 0.0, 0.0, 0.0],
        None,
    );
    assert!(bad.is_err());
}

#[test]
fn cosmology_functions_match_central_differences_in_z() {
    use ricemath_cosmo::{transverse::*, volume::*};
    let curved = Cosmology::new(70.0_f64, 0.3, 0.6, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let fns: [(P, usize); 4] = [
        (transverse_comoving_distance, 0),
        (particle_horizon, 1),
        (comoving_volume, 2),
        (differential_comoving_volume, 3),
    ];
    for (plain, which) in fns {
        let m = MeasuredCosmology::exact(curved);
        let z = 0.7;
        let zm = M::new(z, 0.01).unwrap();
        let u = match which {
            0 => transverse_comoving_distance_u(&m, zm),
            1 => particle_horizon_u(&m, zm),
            2 => comoving_volume_u(&m, zm),
            _ => differential_comoving_volume_u(&m, zm),
        }
        .unwrap();
        assert_eq!(u.value.to_bits(), plain(&curved, z).unwrap().to_bits());
        let h = 1e-5;
        let fd = (plain(&curved, z + h).unwrap() - plain(&curved, z - h).unwrap()) / (2.0 * h);
        assert!(
            close(u.std_dev, fd.abs() * 0.01, 1e-5),
            "function {which}: {} vs {}",
            u.std_dev,
            fd * 0.01
        );
    }
}

#[test]
fn volume_between_u_bits_gradient_and_errors() {
    use ricemath_cosmo::uncertain::{Measured as M, MeasuredCosmology};
    use ricemath_cosmo::volume::{
        comoving_volume_between, comoving_volume_between_propagate, comoving_volume_between_u,
    };
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let plain = comoving_volume_between(&c, 0.5, 1.0).unwrap();
    let mc = MeasuredCosmology::exact(c);
    let u = comoving_volume_between_u(&mc, M::new(0.5, 0.01).unwrap(), M::new(1.0, 0.01).unwrap())
        .unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0);
    let exact = comoving_volume_between_u(&mc, M::exact(0.5), M::exact(1.0)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
    let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5, 1.0];
    let p = comoving_volume_between_propagate(&c, v, [0.0; 9], None).unwrap();
    for (i, step) in [(7, 1e-5), (8, 1e-5), (1, 1e-6)] {
        let at = |d: f64| {
            let mut w = v;
            w[i] += d;
            let m = if i == 1 { w[1] } else { 0.3 };
            let cc = Cosmology::flat(70.0_f64, m, DarkEnergy::Lambda, Radiation::NONE).unwrap();
            comoving_volume_between(&cc, w[7], w[8]).unwrap()
        };
        let fd = (at(step) - at(-step)) / (2.0 * step);
        assert!(
            (fd - p.gradient[i]).abs() <= 1e-5 * fd.abs(),
            "input {i}: {fd} vs {}",
            p.gradient[i]
        );
    }
    let bad =
        comoving_volume_between_u(&mc, M::new(1.0, 0.01).unwrap(), M::new(0.5, 0.01).unwrap());
    assert!(bad.is_err());
}
