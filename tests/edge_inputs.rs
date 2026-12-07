//! Special floating-point inputs must return within one second without unwinding.
use core::{cmp::Ordering, fmt::Debug, panic::UnwindSafe, time::Duration};
use ricemath_cosmo::*;
use std::{sync::mpsc, time::Instant};
fn checked<R: Send + 'static>(
    name: &str,
    input: &dyn Debug,
    call: impl FnOnce() -> R + Send + UnwindSafe + 'static,
) -> R {
    let start = Instant::now();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(std::panic::catch_unwind(call));
    });
    match receiver.recv_timeout(Duration::from_secs(1)) {
        Ok(Ok(result)) => {
            assert!(
                start.elapsed() < Duration::from_secs(1),
                "{name}({input:?}) exceeded 1 s"
            );
            result
        }
        Ok(Err(_)) => panic!("{name}({input:?}) panicked"),
        Err(error) => panic!("{name}({input:?}) did not finish within 1 s: {error}"),
    }
}
fn invalid<R: Debug>(result: &Result<R, Error>, expected: &str) {
    assert!(
        matches!(result, Err(Error::InvalidInput { name, .. }) if *name == expected),
        "expected InvalidInput naming {expected}, got {result:?}"
    );
}
/// Exact IEEE equality (`-0.0` equals `0.0`, NaN equals nothing), as `==` gives.
fn same<T: PartialOrd + Copy>(a: T, b: T) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}
fn typed<T: Float>(result: Result<T, Error>) {
    match result {
        Ok(value) => assert!(value.is_finite(), "nonfinite successful result: {value:?}"),
        Err(Error::InvalidInput { .. } | Error::NoValue { .. } | Error::NoConvergence { .. }) => {}
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn extreme_matter_age_is_bounded() {
    // Given the reported maximum matter density, when age inversion runs,
    // then it returns the forward integration error within the existing deadline.
    let c = Cosmology::new(
        70.0_f64,
        f64::MAX,
        0.7,
        DarkEnergy::Lambda,
        Radiation::new(2.725, 3.046),
    )
    .unwrap();
    let present = checked("age", &(f64::MAX, 0.0), move || age(&c, 0.0));
    assert!(matches!(present, Err(Error::NoConvergence { .. })));
    let result = checked("redshift_at_age", &(f64::MAX, 0.5), move || {
        redshift_at_age(&c, 0.5)
    });
    assert_eq!(result, present);
}

macro_rules! edge_suite {
    ($module:ident, $t:ident) => {
        mod $module {
            use super::*;
            const E: [$t; 8] = [
                $t::NAN,
                $t::INFINITY,
                $t::NEG_INFINITY,
                -0.0,
                0.0,
                $t::from_bits(1),
                $t::MAX,
                -$t::MAX,
            ];
            type Between = fn(&Cosmology<$t>, $t, $t) -> Result<$t, Error>;
            type Unary = fn(&Cosmology<$t>, $t) -> Result<$t, Error>;
            const FORWARD: [(&str, Unary); 22] = [
                ("e_function", e_function),
                ("inv_e_function", inv_e_function),
                ("hubble_parameter", hubble_parameter),
                ("omega_matter", omega_matter),
                ("omega_dark_energy", omega_dark_energy),
                ("omega_photon", omega_photon),
                ("omega_neutrino", omega_neutrino),
                ("omega_curvature", omega_curvature),
                ("critical_density", critical_density),
                ("dark_energy_density_scale", dark_energy_density_scale),
                ("dark_energy_w", dark_energy_w),
                ("comoving_distance", comoving_distance),
                ("luminosity_distance", luminosity_distance),
                ("angular_diameter_distance", angular_diameter_distance),
                ("transverse_comoving_distance", transverse_comoving_distance),
                ("lookback_time", lookback_time),
                ("age", age),
                ("comoving_volume", comoving_volume),
                ("differential_comoving_volume", differential_comoving_volume),
                ("distance_modulus", distance_modulus),
                ("proper_kpc_per_arcmin", proper_kpc_per_arcmin),
                ("comoving_kpc_per_arcmin", comoving_kpc_per_arcmin),
            ];
            const INVERSE: [(&str, Unary); 5] = [
                (
                    "redshift_at_comoving_distance",
                    redshift_at_comoving_distance,
                ),
                (
                    "redshift_at_luminosity_distance",
                    redshift_at_luminosity_distance,
                ),
                ("redshift_at_distance_modulus", redshift_at_distance_modulus),
                ("redshift_at_lookback_time", redshift_at_lookback_time),
                ("redshift_at_age", redshift_at_age),
            ];
            fn base() -> Cosmology<$t> {
                Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))
                    .unwrap()
            }
            fn exercise(c: Cosmology<$t>, context: (&str, $t, bool)) {
                for (name, f) in FORWARD.into_iter().chain(INVERSE) {
                    typed(checked(name, &context, move || f(&c, 0.5)));
                }
                let between: [(&str, Between); 2] = [
                    ("comoving_distance_between", comoving_distance_between::<$t>),
                    (
                        "angular_diameter_distance_between",
                        angular_diameter_distance_between::<$t>,
                    ),
                ];
                for (name, f) in between {
                    typed(checked(name, &context, move || f(&c, 0.0, 0.5)));
                }
                checked("hubble_time", &context, move || hubble_time(&c));
                checked("hubble_distance", &context, move || hubble_distance(&c));
            }
            // Given one replaced parameter, both constructors validate its name before computation.
            #[test]
            fn constructors() {
                for field in ["h0", "om0", "ode0", "t_cmb0", "n_eff", "w", "w0", "wa"] {
                    for x in E {
                        for flat in [true, false] {
                            if flat && field == "ode0" {
                                continue;
                            }
                            let radiation = checked("Radiation::new", &(field, x), move || {
                                Radiation::new(
                                    if field == "t_cmb0" { x } else { 2.725 },
                                    if field == "n_eff" { x } else { 3.046 },
                                )
                            });
                            assert_eq!(
                                radiation.t_cmb0.to_bits(),
                                (if field == "t_cmb0" { x } else { 2.725 }).to_bits()
                            );
                            assert_eq!(
                                radiation.n_eff.to_bits(),
                                (if field == "n_eff" { x } else { 3.046 }).to_bits()
                            );
                            let result =
                                checked("Cosmology constructor", &(field, x, flat), move || {
                                    let h = if field == "h0" { x } else { 70.0 };
                                    let m = if field == "om0" { x } else { 0.3 };
                                    let de = match field {
                                        "w" => DarkEnergy::ConstantW { w: x },
                                        "w0" => DarkEnergy::W0Wa { w0: x, wa: 0.0 },
                                        "wa" => DarkEnergy::W0Wa { w0: -1.0, wa: x },
                                        _ => DarkEnergy::Lambda,
                                    };
                                    if flat {
                                        Cosmology::flat(h, m, de, radiation)
                                    } else {
                                        Cosmology::new(
                                            h,
                                            m,
                                            if field == "ode0" { x } else { 0.7 },
                                            de,
                                            radiation,
                                        )
                                    }
                                });
                            if !x.is_finite()
                                || (field == "h0" && x <= 0.0)
                                || (["om0", "ode0", "t_cmb0", "n_eff"].contains(&field) && x < 0.0)
                                || (flat && field == "om0" && x > 1.0)
                            {
                                invalid(&result, field);
                            } else if (field == "h0" && same(x, $t::from_bits(1)))
                                || (field == "t_cmb0" && same(x, $t::MAX))
                            {
                                invalid(&result, "t_cmb0");
                            } else if flat && field == "n_eff" && same(x, $t::MAX) {
                                invalid(&result, "om0");
                            } else {
                                exercise(result.unwrap(), (field, x, flat));
                            }
                            if same(x, 0.0) && field != "h0" {
                                assert!(result.is_ok(), "signed zero {field}: {result:?}");
                            }
                        }
                    }
                }
                invalid(
                    &checked("flat", &1.0, || {
                        Cosmology::<$t>::flat(
                            70.0,
                            1.0,
                            DarkEnergy::Lambda,
                            Radiation::new(2.725, 3.046),
                        )
                    }),
                    "om0",
                );
            }
            // Given each special redshift, every forward function returns its documented outcome.
            #[test]
            fn redshifts() {
                let c = base();
                for (name, f) in FORWARD {
                    let zero = checked(name, &0.0, move || f(&c, 0.0));
                    for z in E {
                        let result = checked(name, &z, move || f(&c, z));
                        if !z.is_finite() || z < 0.0 {
                            invalid(&result, "z");
                        } else if same(z, 0.0) {
                            assert_eq!(result, zero, "{name}({z:?})");
                        } else if same(z, $t::MAX) {
                            if [
                                "e_function",
                                "hubble_parameter",
                                "critical_density",
                                "luminosity_distance",
                                "distance_modulus",
                            ]
                            .contains(&name)
                            {
                                assert!(
                                    matches!(result, Err(Error::NoValue { .. })),
                                    "{name}: {result:?}"
                                );
                            } else {
                                assert!(result.is_ok(), "{name}: {result:?}");
                            }
                        } else if name == "distance_modulus" {
                            assert!(matches!(result, Err(Error::NoValue { .. })), "{result:?}");
                        } else {
                            assert!(result.is_ok(), "{name}({z:?}): {result:?}");
                        }
                    }
                }
                assert_eq!(
                    checked("comoving_distance", &-0.0, move || comoving_distance(
                        &c, -0.0
                    )),
                    Ok(0.0)
                );
                assert!(matches!(
                    checked("distance_modulus", &0.0, move || distance_modulus(&c, 0.0)),
                    Err(Error::NoValue { .. })
                ));
            }
            // Given ordered or invalid pairs, checks run in z1, z2, ordering order.
            #[test]
            fn between_redshifts() {
                let c = base();
                let between: [(&str, Between); 2] = [
                    ("comoving_distance_between", comoving_distance_between::<$t>),
                    (
                        "angular_diameter_distance_between",
                        angular_diameter_distance_between::<$t>,
                    ),
                ];
                for (name, f) in between {
                    for z1 in E {
                        for z2 in E {
                            let result = checked(name, &(z1, z2), move || f(&c, z1, z2));
                            if !z1.is_finite() || z1 < 0.0 {
                                invalid(&result, "z1");
                            } else if !z2.is_finite() || z2 < z1 {
                                invalid(&result, "z2");
                            } else if same(z1, z2) {
                                assert_eq!(result, Ok(0.0), "{name}({z1:?}, {z2:?})");
                            } else {
                                assert!(result.is_ok(), "{name}({z1:?}, {z2:?}): {result:?}");
                            }
                        }
                    }
                }
            }
            // Given inverse targets, invalid inputs and values outside the search range stay typed.
            #[test]
            fn inverse_targets() {
                let c = base();
                for (name, f) in INVERSE {
                    for x in E {
                        let result = checked(name, &x, move || f(&c, x));
                        if !x.is_finite()
                            || (name != "redshift_at_distance_modulus"
                                && (x < 0.0 || (name == "redshift_at_age" && same(x, 0.0))))
                        {
                            invalid(&result, "value");
                        } else if same(x, $t::MAX)
                            || (name == "redshift_at_age" && same(x, $t::from_bits(1)))
                        {
                            assert!(
                                matches!(result, Err(Error::NoValue { .. })),
                                "{name}({x:?}): {result:?}"
                            );
                        } else if $t::MANTISSA_DIGITS == 53
                            && same(x, $t::from_bits(1))
                            && [
                                "redshift_at_comoving_distance",
                                "redshift_at_luminosity_distance",
                                "redshift_at_lookback_time",
                            ]
                            .contains(&name)
                        {
                            assert!(
                                matches!(result, Err(Error::NoConvergence { .. })),
                                "{name}: {result:?}"
                            );
                        } else if same(x, 0.0) && name != "redshift_at_distance_modulus" {
                            assert_eq!(result, Ok(0.0), "{name}");
                        } else {
                            assert!(result.is_ok(), "{name}({x:?}): {result:?}");
                        }
                    }
                }
                let pairs: [(&str, Unary, Unary); 5] = [
                    (
                        "distance",
                        comoving_distance::<$t>,
                        redshift_at_comoving_distance::<$t>,
                    ),
                    (
                        "luminosity",
                        luminosity_distance::<$t>,
                        redshift_at_luminosity_distance::<$t>,
                    ),
                    (
                        "modulus",
                        distance_modulus::<$t>,
                        redshift_at_distance_modulus::<$t>,
                    ),
                    (
                        "lookback",
                        lookback_time::<$t>,
                        redshift_at_lookback_time::<$t>,
                    ),
                    ("age", age::<$t>, redshift_at_age::<$t>),
                ];
                for (name, forward, inverse) in pairs {
                    let z = if name == "age" { 0.0 } else { 1e12 };
                    let upper = checked(name, &z, move || forward(&c, z)).unwrap();
                    let target = upper + upper.abs().max(1.0);
                    assert!(
                        matches!(
                            checked(name, &target, move || inverse(&c, target)),
                            Err(Error::NoValue { .. })
                        ),
                        "{name} target {target:?}"
                    );
                }
            }
            // Given positive extreme H0 without radiation, the unchecked scales use IEEE division.
            #[test]
            fn hubble_scales() {
                for h in [$t::from_bits(1), $t::MAX] {
                    let c = checked("flat", &h, move || {
                        Cosmology::flat(h, 0.3, DarkEnergy::Lambda, Radiation::NONE)
                    })
                    .unwrap();
                    let t = checked("hubble_time", &h, move || hubble_time(&c));
                    let d = checked("hubble_distance", &h, move || hubble_distance(&c));
                    if same(h, $t::from_bits(1)) {
                        assert_eq!(t, $t::INFINITY);
                        assert_eq!(d, $t::INFINITY);
                    } else {
                        assert_eq!(
                            t,
                            <$t as Float>::from_f64(constants::HUBBLE_TIME_GYR_KM_S_MPC) / h
                        );
                        assert_eq!(
                            d,
                            <$t as Float>::from_f64(constants::SPEED_OF_LIGHT_KM_S) / h
                        );
                        assert!(t > 0.0 && d > 0.0);
                    }
                    exercise(c, ("h0 without radiation", h, true));
                }
            }
        }
    };
}
edge_suite!(binary64, f64);
edge_suite!(binary32, f32);
