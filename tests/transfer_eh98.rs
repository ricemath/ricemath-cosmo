//! Transfer function of Eisenstein and Hu (1998): replay of the mpmath file and edge inputs.
use ricemath_cosmo::transfer_eh98::{transfer_eh98, transfer_eh98_nowiggle};
use ricemath_cosmo::{Error, Float};

const DATA: &str = include_str!("data/transfer_eh98.tsv");

fn replay<T: Float>(tol_scale: f64) {
    let mut n = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let v: Vec<&str> = line.split('\t').collect();
        let [f, om, ob, h, tc, k, o, rel]: [&str; 8] = v.try_into().unwrap();
        let p = |s: &str| T::from_f64(s.parse::<f64>().unwrap());
        let got = match f {
            "transfer_eh98" => transfer_eh98(p(k), p(om), p(ob), p(h), p(tc)),
            _ => transfer_eh98_nowiggle(p(k), p(om), p(ob), p(h), p(tc)),
        }
        .unwrap()
        .to_f64();
        let o: f64 = o.parse().unwrap();
        let bound = rel.parse::<f64>().unwrap() * tol_scale * (o.abs() + 1e-3);
        assert!((got - o).abs() <= bound, "{line}: got {got}");
        n += 1;
    }
    assert_eq!(n, 80);
}

#[test]
fn f64_agrees_with_mpmath() {
    replay::<f64>(1.0);
}

#[test]
fn f32_agrees_with_mpmath() {
    replay::<f32>(1e9);
}

#[test]
fn large_scales_go_to_one() {
    for k in [1e-8, 1e-6] {
        let a = transfer_eh98(k, 0.3, 0.05, 0.7, 2.725).unwrap();
        let b = transfer_eh98_nowiggle(k, 0.3, 0.05, 0.7, 2.725).unwrap();
        assert!((a - 1.0).abs() < 1e-3 && (b - 1.0).abs() < 1e-3, "{a} {b}");
    }
    assert_eq!(
        transfer_eh98_nowiggle(0.0, 0.3, 0.05, 0.7, 2.725).unwrap(),
        1.0
    );
    assert!((transfer_eh98(0.0, 0.3, 0.05, 0.7, 2.725).unwrap() - 1.0).abs() < 1e-12);
}

#[test]
fn zero_baryon_nowiggle_is_allowed() {
    let t = transfer_eh98_nowiggle(0.1, 0.3, 0.0, 0.7, 2.725).unwrap();
    assert!(t > 0.0 && t < 1.0);
    assert!(matches!(
        transfer_eh98(0.1, 0.3, 0.0, 0.7, 2.725),
        Err(Error::InvalidInput {
            name: "omega_b",
            ..
        })
    ));
}

#[test]
fn each_limited_argument_has_an_invalid_input() {
    type F = fn(f64, f64, f64, f64, f64) -> Result<f64, Error>;
    let fs: [F; 2] = [transfer_eh98::<f64>, transfer_eh98_nowiggle::<f64>];
    for f in fs {
        let bad: [(&str, [f64; 5]); 6] = [
            ("k", [-1.0, 0.3, 0.05, 0.7, 2.725]),
            ("omega_m", [0.1, 0.0, 0.05, 0.7, 2.725]),
            ("omega_b", [0.1, 0.3, 0.4, 0.7, 2.725]),
            ("h", [0.1, 0.3, 0.05, -0.7, 2.725]),
            ("t_cmb", [0.1, 0.3, 0.05, 0.7, 0.0]),
            ("k", [f64::NAN, 0.3, 0.05, 0.7, 2.725]),
        ];
        for (name, a) in bad {
            let r = f(a[0], a[1], a[2], a[3], a[4]);
            assert!(
                matches!(r, Err(Error::InvalidInput { name: n, .. }) if n == name),
                "{name}"
            );
        }
    }
}

/// Given independent float64 values, when evaluated, then both transfer fits agree.
#[test]
fn agrees_with_independent_float64() {
    let data = include_str!("data/eh98_float.tsv");
    let mut count = 0;
    for line in data
        .lines()
        .skip(2)
        .filter(|line| line.starts_with("transfer"))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let p = |i: usize| fields[i].parse::<f64>().unwrap();
        let f = if fields[0] == "transfer_eh98" {
            transfer_eh98
        } else {
            transfer_eh98_nowiggle
        };
        let got = f(p(6), p(1), p(2), p(3), p(4)).unwrap();
        assert!(
            (got - p(8)).abs() <= 1e-10 * (p(8).abs() + 1e-3),
            "{line}: {got}"
        );
        count += 1;
    }
    assert_eq!(count, 80);
}
