//! Checked uncertainty inputs and exact-value preservation.
use ricemath_cosmo::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn checked_inputs_and_display() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(1.0, bad).map_err(UncertainError::from),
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
    let mut all = part_two_functions();
    let first: Vec<(&str, Plain, Propagate)> = vec![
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
    ];
    all.extend(first);
    all
}
fn part_two_functions() -> Vec<(&'static str, Plain, Propagate)> {
    use ricemath_cosmo::{hubble::*, inverse::*, inverse_time::*, scale::*, time::*};
    vec![
        ("inv_e_function", inv_e_function, inv_e_function_propagate),
        (
            "hubble_parameter",
            hubble_parameter,
            hubble_parameter_propagate,
        ),
        (
            "distance_modulus",
            distance_modulus,
            distance_modulus_propagate,
        ),
        (
            "proper_kpc_per_arcmin",
            proper_kpc_per_arcmin,
            proper_kpc_per_arcmin_propagate,
        ),
        (
            "comoving_kpc_per_arcmin",
            comoving_kpc_per_arcmin,
            comoving_kpc_per_arcmin_propagate,
        ),
        ("lookback_time", lookback_time, lookback_time_propagate),
        ("age", age, age_propagate),
        (
            "redshift_at_comoving_distance",
            redshift_at_comoving_distance,
            redshift_at_comoving_distance_propagate,
        ),
        (
            "redshift_at_luminosity_distance",
            redshift_at_luminosity_distance,
            redshift_at_luminosity_distance_propagate,
        ),
        (
            "redshift_at_distance_modulus",
            redshift_at_distance_modulus,
            redshift_at_distance_modulus_propagate,
        ),
        (
            "redshift_at_lookback_time",
            redshift_at_lookback_time,
            redshift_at_lookback_time_propagate,
        ),
        (
            "redshift_at_age",
            redshift_at_age,
            redshift_at_age_propagate,
        ),
    ]
}

#[test]
fn replay_independent_mpmath_derivatives() {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        if row
            .split('\t')
            .nth(2)
            .is_some_and(|n| n.ends_with("_hs96") || n.ends_with("_eh98"))
        {
            replay_pair(row);
            continue;
        }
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

const SAMPLES: u32 = 12_000;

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

macro_rules! bits_test {
    ($name:ident, $module:ident, $plain:ident, $uncertain:ident, $t:ty) => {
        #[test]
        fn $name() {
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::MeasuredCosmology};
            let c: Cosmology<$t> =
                Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
            let measured = MeasuredCosmology::exact(c);
            for z in [0.0, 1e-8, 1.0, 100.0] {
                let want = ricemath_cosmo::$module::$plain(&c, z).unwrap();
                for s in [0.0, 1e-6] {
                    let got = ricemath_cosmo::$module::$uncertain(
                        &measured,
                        Measured::new(z, s).unwrap(),
                    )
                    .unwrap();
                    assert_eq!(got.value.to_bits(), want.to_bits());
                    if s == 0.0 {
                        assert_eq!(got.std_dev, 0.0);
                    }
                    assert!(got.std_dev.is_finite());
                }
            }
        }
    };
}

bits_test!(
    bits_omega_matter_f32,
    density,
    omega_matter,
    omega_matter_u,
    f32
);
bits_test!(
    bits_omega_matter_f64,
    density,
    omega_matter,
    omega_matter_u,
    f64
);
bits_test!(
    bits_omega_dark_energy_f32,
    density,
    omega_dark_energy,
    omega_dark_energy_u,
    f32
);
bits_test!(
    bits_omega_dark_energy_f64,
    density,
    omega_dark_energy,
    omega_dark_energy_u,
    f64
);
bits_test!(
    bits_omega_photon_f32,
    density,
    omega_photon,
    omega_photon_u,
    f32
);
bits_test!(
    bits_omega_photon_f64,
    density,
    omega_photon,
    omega_photon_u,
    f64
);
bits_test!(
    bits_omega_neutrino_f32,
    density,
    omega_neutrino,
    omega_neutrino_u,
    f32
);
bits_test!(
    bits_omega_neutrino_f64,
    density,
    omega_neutrino,
    omega_neutrino_u,
    f64
);
bits_test!(
    bits_omega_curvature_f32,
    density,
    omega_curvature,
    omega_curvature_u,
    f32
);
bits_test!(
    bits_omega_curvature_f64,
    density,
    omega_curvature,
    omega_curvature_u,
    f64
);
bits_test!(
    bits_critical_density_f32,
    density,
    critical_density,
    critical_density_u,
    f32
);
bits_test!(
    bits_critical_density_f64,
    density,
    critical_density,
    critical_density_u,
    f64
);
bits_test!(
    bits_dark_energy_density_scale_f32,
    density,
    dark_energy_density_scale,
    dark_energy_density_scale_u,
    f32
);
bits_test!(
    bits_dark_energy_density_scale_f64,
    density,
    dark_energy_density_scale,
    dark_energy_density_scale_u,
    f64
);
bits_test!(
    bits_dark_energy_w_f32,
    density,
    dark_energy_w,
    dark_energy_w_u,
    f32
);
bits_test!(
    bits_dark_energy_w_f64,
    density,
    dark_energy_w,
    dark_energy_w_u,
    f64
);
bits_test!(
    bits_growth_factor_f32,
    density,
    growth_factor,
    growth_factor_u,
    f32
);
bits_test!(
    bits_growth_factor_f64,
    density,
    growth_factor,
    growth_factor_u,
    f64
);
bits_test!(
    bits_growth_rate_f32,
    density,
    growth_rate,
    growth_rate_u,
    f32
);
bits_test!(
    bits_growth_rate_f64,
    density,
    growth_rate,
    growth_rate_u,
    f64
);
bits_test!(
    bits_comoving_distance_f32,
    distance,
    comoving_distance,
    comoving_distance_u,
    f32
);
bits_test!(
    bits_comoving_distance_f64,
    distance,
    comoving_distance,
    comoving_distance_u,
    f64
);
bits_test!(
    bits_luminosity_distance_f32,
    distance,
    luminosity_distance,
    luminosity_distance_u,
    f32
);
bits_test!(
    bits_luminosity_distance_f64,
    distance,
    luminosity_distance,
    luminosity_distance_u,
    f64
);
bits_test!(
    bits_angular_diameter_distance_f32,
    distance,
    angular_diameter_distance,
    angular_diameter_distance_u,
    f32
);
bits_test!(
    bits_angular_diameter_distance_f64,
    distance,
    angular_diameter_distance,
    angular_diameter_distance_u,
    f64
);
bits_test!(bits_e_function_f32, hubble, e_function, e_function_u, f32);
bits_test!(bits_e_function_f64, hubble, e_function, e_function_u, f64);

#[derive(Clone, Copy)]
struct Random(u64);
impl Random {
    fn normal(&mut self) -> f64 {
        let mut uniform = || {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
        };
        (-2.0 * uniform().ln()).sqrt() * (2.0 * core::f64::consts::PI * uniform()).cos()
    }
}

#[test]
fn fixed_seed_monte_carlo_five_functions_and_linked_curvature_corners() {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    for (name, plain, propagate) in functions().into_iter().filter(|(n, _, _)| {
        matches!(
            *n,
            "e_function"
                | "omega_matter"
                | "critical_density"
                | "luminosity_distance"
                | "angular_diameter_distance"
        )
    }) {
        for offset in [-0.000_05, 0.0, 0.000_05] {
            for (s, rho) in [
                ([0.0, 0.0, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0),
                ([0.0, 0.0001, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0001], 0.0),
                ([0.0, 0.0001, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0001], 0.8),
            ] {
                let v = [70.0, 0.3, 0.7 + offset, 0.0, 0.0, -1.0, 0.0, 1.0];
                let c =
                    Cosmology::new(v[0], v[1], v[2], DarkEnergy::Lambda, Radiation::NONE).unwrap();
                let mut r: [[f64; 8]; 8] = core::array::from_fn(|i| {
                    core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 })
                });
                r[1][2] = rho;
                r[2][1] = rho;
                let p = propagate(&c, v, s, Some(r)).unwrap();
                if matches!(name, "luminosity_distance" | "angular_diameter_distance") {
                    assert_eq!(p.output.warning.unwrap().input, "ok0");
                }
                let mut rng = Random(0x1bad_cafe_1234_5678);
                let mut mean = 0.0;
                let mut squares = 0.0;
                for i in 1..=SAMPLES {
                    let u = rng.normal();
                    let w = rng.normal();
                    let matter = v[1] + s[1] * u;
                    let dark = v[2] + s[2] * (rho * u + (1.0 - rho * rho).sqrt() * w);
                    let z = v[7] + s[7] * rng.normal();
                    let draw =
                        Cosmology::new(v[0], matter, dark, DarkEnergy::Lambda, Radiation::NONE)
                            .unwrap();
                    let value = plain(&draw, z).unwrap();
                    let delta = value - mean;
                    mean += delta / f64::from(i);
                    squares += delta * (value - mean);
                }
                let mc = (squares / f64::from(SAMPLES - 1)).sqrt();
                assert!(
                    p.output.std_dev >= 0.99 * mc,
                    "{name} offset {offset} rho {rho}: analytic {} mc {mc}",
                    p.output.std_dev
                );
                assert!((p.output.std_dev / mc - 1.0).abs() < 0.04, "{name}");
            }
        }
    }
}

type PairPlain = fn(f64, f64) -> Result<f64, ricemath_cosmo::Error>;
type PairPropagate = fn(
    [f64; 2],
    [f64; 2],
    Option<[[f64; 2]; 2]>,
) -> Result<ricemath_cosmo::uncertain::Propagated<f64, 2>, UncertainError>;
fn replay_pair(row: &str) {
    use ricemath_cosmo::recombination::*;
    let cells: Vec<_> = row.split('\t').collect();
    let name = cells[2];
    let nums: Vec<f64> = cells.iter().skip(3).map(|s| s.parse().unwrap()).collect();
    let (v, s) = ([nums[0], nums[1]], [nums[8], nums[9]]);
    let (plain, propagate): (PairPlain, PairPropagate) = if name.ends_with("hs96") {
        (
            recombination_redshift_hs96,
            recombination_redshift_hs96_propagate,
        )
    } else {
        (drag_redshift_eh98, drag_redshift_eh98_propagate)
    };
    let r = propagate(v, s, None).unwrap();
    assert_eq!(
        r.output.value.to_bits(),
        plain(v[0], v[1]).unwrap().to_bits()
    );
    for (i, want) in [nums[16], nums[17]].into_iter().enumerate() {
        assert!(
            (r.gradient[i] - want).abs() <= 1e-9 * want.abs(),
            "{name}[{i}]"
        );
    }
    let want = *nums.last().unwrap();
    assert!(
        (r.output.std_dev - want).abs() <= 1e-9 * want.abs(),
        "{name} std_dev"
    );
    assert_eq!(propagate(v, [0.0; 2], None).unwrap().output.std_dev, 0.0);
}

#[test]
fn part_two_value_bits_warnings_and_errors() {
    use ricemath_cosmo::uncertain::{Measured as M, MeasuredCosmology as MC};
    use ricemath_cosmo::{recombination::*, *};
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let mc = MC::exact(c);
    let z = M::new(1.0, 0.01).unwrap();
    let r = lookback_time_u(&mc, z).unwrap();
    assert_eq!(r.value.to_bits(), lookback_time(&c, 1.0).unwrap().to_bits());
    assert!(r.std_dev > 0.0 && r.warning.is_none());
    // z within two standard deviations of 0: near_limit naming z.
    let near = age_u(&mc, M::new(0.01, 0.01).unwrap()).unwrap();
    assert_eq!(near.warning.unwrap().input, "z");
    // The inverse reports the target as `value` and matches the forward slope.
    let t = lookback_time(&c, 1.0).unwrap();
    let inv = redshift_at_lookback_time_u(&mc, M::new(t, 0.01).unwrap()).unwrap();
    let slope = (lookback_time(&c, 1.0 + 1e-6).unwrap() - t) / 1e-6;
    assert!((inv.std_dev - 0.01 / slope).abs() < 1e-6 * inv.std_dev);
    assert!(
        redshift_at_comoving_distance_u(&mc, M::new(3000.0, 2000.0).unwrap())
            .unwrap()
            .warning
            .is_some_and(|w| w.input == "value")
    );
    // Densities: warning near the baryon limit, error for a bad std_dev.
    let w = drag_redshift_eh98_u(M::new(0.003, 0.001).unwrap(), M::exact(0.143)).unwrap();
    assert_eq!(w.warning.unwrap().input, "baryon_h2");
    assert!(matches!(
        M::new(0.0224, -1.0).map_err(UncertainError::from),
        Err(UncertainError::BadStdDev { .. })
    ));
    // Fixed-seed Monte Carlo of the plain function, linked inputs.
    let (b, m, sb, sm, rho) = (0.0224_f64, 0.143_f64, 0.0005_f64, 0.003_f64, 0.8_f64);
    let prop =
        recombination_redshift_hs96_propagate([b, m], [sb, sm], Some([[1.0, rho], [rho, 1.0]]))
            .unwrap();
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut uniform = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 32).unwrap()) / 4_294_967_296.0
    };
    let (mut sum, mut sq, n) = (0.0, 0.0, 20_000);
    for _ in 0..n {
        let (u1, u2) = (uniform().max(1e-300), uniform());
        let r = (-2.0 * u1.ln()).sqrt();
        let (g1, g2) = (
            r * (core::f64::consts::TAU * u2).cos(),
            r * (core::f64::consts::TAU * u2).sin(),
        );
        let y = recombination_redshift_hs96(
            b + sb * g1,
            m + sm * (rho * g1 + (1.0 - rho * rho).sqrt() * g2),
        )
        .unwrap();
        sum += y;
        sq += y * y;
    }
    let mean = sum / f64::from(n);
    let mc_sd = (sq / f64::from(n) - mean * mean).sqrt();
    assert!(prop.output.std_dev >= 0.97 * mc_sd && prop.output.std_dev <= 1.03 * mc_sd);
}
