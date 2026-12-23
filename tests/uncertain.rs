//! Checked uncertainty inputs and exact-value preservation.
use ricemath_cosmo::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn checked_inputs_and_display() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(1.0, bad),
            Err(UncertainError::BadStdDev { input: "" })
        ));
    }
    let m = Measured::new(f64::NAN, 0.0).unwrap();
    assert!(m.value().is_nan());
    assert_eq!(m.std_dev(), 0.0);
    let output = Uncertain {
        value: 1.0,
        std_dev: 0.1,
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "z",
        }),
    };
    assert_eq!(output.to_string(), "1 +/- 0.1 (warning: near_limit: z)");
}

#[test]
fn model_uncertainty_and_full_gradient() {
    use ricemath_cosmo::uncertain::MeasuredCosmology;
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let measured = MeasuredCosmology::exact(c);
    let u =
        ricemath_cosmo::hubble::e_function_u(&measured, Measured::new(1.0, 0.01).unwrap()).unwrap();
    assert_eq!(
        u.value.to_bits(),
        ricemath_cosmo::e_function(&c, 1.0).unwrap().to_bits()
    );
    assert!(u.std_dev > 0.0);
    let values = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0];
    let p = ricemath_cosmo::hubble::e_function_propagate(&c, values, [0.0; 8], None).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    assert!(p.gradient[1] > 0.0);
    assert!(p.gradient[7] > 0.0);
}

type Plain = fn(&ricemath_cosmo::Cosmology<f64>, f64) -> Result<f64, ricemath_cosmo::Error>;
type Propagate = fn(
    &ricemath_cosmo::Cosmology<f64>,
    [f64; 8],
    [f64; 8],
    Option<[[f64; 8]; 8]>,
) -> Result<ricemath_cosmo::uncertain::Propagated<f64, 8>, UncertainError>;
fn functions() -> Vec<(&'static str, Plain, Propagate)> {
    use ricemath_cosmo::{density::*, distance::*, hubble::*};
    vec![
        ("omega_matter", omega_matter, omega_matter_propagate),
        (
            "omega_dark_energy",
            omega_dark_energy,
            omega_dark_energy_propagate,
        ),
        ("omega_photon", omega_photon, omega_photon_propagate),
        ("omega_neutrino", omega_neutrino, omega_neutrino_propagate),
        (
            "omega_curvature",
            omega_curvature,
            omega_curvature_propagate,
        ),
        (
            "critical_density",
            critical_density,
            critical_density_propagate,
        ),
        (
            "dark_energy_density_scale",
            dark_energy_density_scale,
            dark_energy_density_scale_propagate,
        ),
        ("dark_energy_w", dark_energy_w, dark_energy_w_propagate),
        ("growth_factor", growth_factor, growth_factor_propagate),
        ("growth_rate", growth_rate, growth_rate_propagate),
        (
            "comoving_distance",
            comoving_distance,
            comoving_distance_propagate,
        ),
        (
            "luminosity_distance",
            luminosity_distance,
            luminosity_distance_propagate,
        ),
        (
            "angular_diameter_distance",
            angular_diameter_distance,
            angular_diameter_distance_propagate,
        ),
        ("e_function", e_function, e_function_propagate),
    ]
}

#[test]
fn replay_independent_mpmath_derivatives() {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let cells: Vec<_> = row.split('\t').collect();
        let flat = cells.first().copied() == Some("1");
        let kind = cells.get(1).copied().unwrap();
        let name = cells.get(2).copied().unwrap();
        let nums: Vec<f64> = cells.iter().skip(3).map(|s| s.parse().unwrap()).collect();
        let v: [f64; 8] = nums.get(..8).unwrap().try_into().unwrap();
        let s: [f64; 8] = nums.get(8..16).unwrap().try_into().unwrap();
        let dark = match kind {
            "lambda" => DarkEnergy::Lambda,
            "constant" => DarkEnergy::ConstantW { w: v[5] },
            _ => DarkEnergy::W0Wa { w0: v[5], wa: v[6] },
        };
        let r = Radiation::new(v[3], v[4]);
        let c = if flat {
            Cosmology::flat(v[0], v[1], dark, r)
        } else {
            Cosmology::new(v[0], v[1], v[2], dark, r)
        }
        .unwrap();
        let (_, plain, propagate) = functions()
            .into_iter()
            .find(|&(n, _, _)| n == name)
            .unwrap();
        let result = propagate(&c, v, s, None).unwrap();
        assert_eq!(
            result.output.value.to_bits(),
            plain(&c, v[7]).unwrap().to_bits(),
            "{name}"
        );
        for (i, (&got, &want)) in result.gradient.iter().zip(nums.iter().skip(16)).enumerate() {
            assert!(
                (got - want).abs() <= 1e-9 * want.abs() + 1e-25,
                "{name}[{i}] got {got:e} want {want:e}"
            );
        }
        let want = nums.last().copied().unwrap();
        assert!(
            (result.output.std_dev - want).abs() <= 1e-9 * want.abs() + 1e-25,
            "{name} std_dev"
        );
        let exact = propagate(&c, v, [0.0; 8], None).unwrap();
        assert_eq!(exact.output.std_dev, 0.0);
    }
}

#[test]
fn correlations_are_validated_and_singular_matrices_work() {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, hubble::e_function_propagate};
    let c = Cosmology::new(70.0, 0.3, 0.6, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let v = [70.0, 0.3, 0.6, 0.0, 0.0, -1.0, 0.0, 1.0];
    let s = [0.0, 0.001, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0];
    let identity: [[f64; 8]; 8] =
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
    for bad in [0.5, f64::NAN, f64::INFINITY] {
        let mut r = identity;
        r[0][0] = bad;
        assert!(matches!(
            e_function_propagate(&c, v, s, Some(r)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let mut r = identity;
    r[1][2] = 0.5;
    assert!(e_function_propagate(&c, v, s, Some(r)).is_err());
    r[2][1] = 0.5;
    r[1][3] = 0.9;
    r[3][1] = 0.9;
    r[2][3] = -0.9;
    r[3][2] = -0.9;
    assert!(matches!(
        e_function_propagate(&c, v, s, Some(r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    for sign in [-1.0, 1.0] {
        let mut r = identity;
        r[1][2] = sign;
        r[2][1] = sign;
        let p = e_function_propagate(&c, v, s, Some(r)).unwrap();
        let want = (p.gradient[1] * s[1] + sign * p.gradient[2] * s[2]).abs();
        assert!((p.output.std_dev - want).abs() < 1e-15);
    }
    let mut s = s;
    s[1] = -0.001;
    assert!(matches!(
        e_function_propagate(&c, v, s, None),
        Err(UncertainError::BadStdDev { input: "om0" })
    ));
}

#[test]
fn each_input_limit_warns_and_nominal_errors_stay_errors() {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, hubble::e_function_propagate};
    let c = Cosmology::new(70.0, 0.3, 0.6, DarkEnergy::Lambda, Radiation::new(2.7, 3.0)).unwrap();
    let v = [70.0, 0.3, 0.6, 2.7, 3.0, -1.0, 0.0, 1.0];
    for (i, name) in [
        (0, "h0"),
        (1, "om0"),
        (2, "ode0"),
        (3, "t_cmb0"),
        (4, "n_eff"),
        (7, "z"),
    ] {
        let mut s = [0.0; 8];
        s[i] = v[i];
        let p = e_function_propagate(&c, v, s, None).unwrap();
        assert_eq!(p.output.warning.unwrap().input, name);
        let mut bad = v;
        bad[i] = -1.0;
        assert!(matches!(
            e_function_propagate(&c, bad, s, None),
            Err(UncertainError::Plain(_))
        ));
    }
}
