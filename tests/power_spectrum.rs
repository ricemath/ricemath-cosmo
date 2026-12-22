//! Linear power spectrum and sigma8: replay of the mpmath file and edge inputs.
use ricemath_cosmo::power_spectrum::{
    amplitude_from_sigma8, power_spectrum_eh98, sigma8_from_amplitude,
};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};

const DATA: &str = include_str!("data/power_spectrum.tsv");
/// The amplitude of the `power` rows of the file (see `tools/oracle/gen_power_spectrum.py`).
const POWER_AMPLITUDE: f64 = 2.5e4;

fn model<T: Float>(om: &str, h: &str) -> Cosmology<T> {
    let f = |s: &str| T::from_f64(s.parse::<f64>().unwrap());
    Cosmology::flat(
        f(h) * T::from_f64(100.0),
        f(om),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap()
}

fn replay<T: Float>(tol_scale: f64) {
    let mut n = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let v: Vec<&str> = line.split('\t').collect();
        let [f, om, ob, h, tc, ns, a1, a2, o, rel]: [&str; 10] = v.try_into().unwrap();
        let p = |s: &str| T::from_f64(s.parse::<f64>().unwrap());
        let c = model::<T>(om, h);
        let got = match f {
            "power" => power_spectrum_eh98(
                &c,
                p(a1),
                p(a2),
                p(ns),
                p(&POWER_AMPLITUDE.to_string()),
                p(ob),
                p(tc),
            ),
            "sigma8" => sigma8_from_amplitude(&c, p(ns), p(a1), p(ob), p(tc)),
            _ => amplitude_from_sigma8(&c, p(ns), p(a1), p(ob), p(tc)),
        }
        .unwrap()
        .to_f64();
        let o: f64 = o.parse().unwrap();
        let bound = rel.parse::<f64>().unwrap() * tol_scale * o.abs();
        assert!((got - o).abs() <= bound, "{line}: got {got}");
        n += 1;
    }
    assert_eq!(n, 16);
}

#[test]
fn f64_agrees_with_mpmath() {
    replay::<f64>(1.0);
}

#[test]
fn f32_agrees_with_mpmath() {
    replay::<f32>(1e5);
}

#[test]
fn amplitude_and_sigma8_are_inverse() {
    let c = model::<f64>("0.3", "0.7");
    for s8 in [0.5, 0.81, 1.2] {
        let a = amplitude_from_sigma8(&c, 0.96, s8, 0.05, 2.725).unwrap();
        let s = sigma8_from_amplitude(&c, 0.96, a, 0.05, 2.725).unwrap();
        assert!((s - s8).abs() < 1e-12 * s8);
    }
    assert_eq!(
        sigma8_from_amplitude(&c, 0.96, 0.0, 0.05, 2.725).unwrap(),
        0.0
    );
}

#[test]
fn power_scales_with_growth_squared_and_amplitude() {
    let c = model::<f64>("0.3", "0.7");
    let p0 = power_spectrum_eh98(&c, 0.2, 0.0, 1.0, 1.0, 0.05, 2.725).unwrap();
    let p2 = power_spectrum_eh98(&c, 0.2, 2.0, 1.0, 3.0, 0.05, 2.725).unwrap();
    let d = ricemath_cosmo::density::growth_factor(&c, 2.0).unwrap();
    assert!((p2 / (3.0 * p0) - d * d).abs() < 1e-14);
    assert_eq!(
        power_spectrum_eh98(&c, 0.0, 0.0, 1.0, 1.0, 0.05, 2.725).unwrap(),
        0.0
    );
}

#[test]
fn invalid_inputs_name_the_argument() {
    let c = model::<f64>("0.3", "0.7");
    let name = |e: Result<f64, Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        name(power_spectrum_eh98(&c, -1.0, 0.0, 1.0, 1.0, 0.05, 2.725)),
        "k"
    );
    assert_eq!(
        name(power_spectrum_eh98(&c, 0.1, -1.0, 1.0, 1.0, 0.05, 2.725)),
        "z"
    );
    assert_eq!(
        name(power_spectrum_eh98(
            &c,
            0.1,
            0.0,
            f64::NAN,
            1.0,
            0.05,
            2.725
        )),
        "n_s"
    );
    assert_eq!(
        name(power_spectrum_eh98(&c, 0.1, 0.0, 1.0, -1.0, 0.05, 2.725)),
        "amplitude"
    );
    assert_eq!(
        name(power_spectrum_eh98(&c, 0.1, 0.0, 1.0, 1.0, 0.0, 2.725)),
        "omega_b"
    );
    assert_eq!(
        name(power_spectrum_eh98(&c, 0.1, 0.0, 1.0, 1.0, 0.05, 0.0)),
        "t_cmb"
    );
    assert_eq!(
        name(sigma8_from_amplitude(&c, 1.0, -1.0, 0.05, 2.725)),
        "amplitude"
    );
    assert_eq!(
        name(amplitude_from_sigma8(&c, 1.0, 0.0, 0.05, 2.725)),
        "sigma8"
    );
    assert_eq!(
        name(amplitude_from_sigma8(&c, f64::NAN, 0.8, 0.05, 2.725)),
        "n_s"
    );
    assert_eq!(
        name(amplitude_from_sigma8(&c, 1.0, 0.8, 0.9, 2.725)),
        "omega_b"
    );
}

/// Given independent scipy integrals, when evaluated, then spectra and normalizations agree.
#[test]
fn agrees_with_independent_scipy() {
    let data = include_str!("data/eh98_float.tsv");
    let mut count = 0;
    for line in data
        .lines()
        .skip(2)
        .filter(|line| !line.starts_with("transfer"))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let p = |i: usize| fields[i].parse::<f64>().unwrap();
        let c = model::<f64>(fields[1], fields[3]);
        let got = match fields[0] {
            "power" => power_spectrum_eh98(&c, p(6), p(7), p(5), POWER_AMPLITUDE, p(2), p(4)),
            "sigma8" => sigma8_from_amplitude(&c, p(5), p(6), p(2), p(4)),
            "amplitude" => amplitude_from_sigma8(&c, p(5), p(6), p(2), p(4)),
            other => panic!("unknown row {other}"),
        }
        .unwrap();
        assert!((got - p(8)).abs() <= 1e-8 * p(8).abs(), "{line}: {got}");
        count += 1;
    }
    assert_eq!(count, 16);
}
