//! Seeded laws relating the public cosmology functions, without external test dependencies.
use ricemath_cosmo::*;

const CASES: usize = 200000;
// Attempt cap: CASES passes plus the 10% of skips the run tolerates (2222 for 2000 cases).
// It scales with CASES; a fixed cap made any larger CASES fail with passed < CASES.
const ATTEMPTS: usize = CASES * 10 / 9;
// Largest fixture k is 256; each law combines up to four independently rounded results.
const K: f64 = 1024.0;
const DUALITY: u64 = 0x71d4_41b2_a632_509f;
const FLAT: u64 = 0x239a_6714_802c_5dbe;
const DENSITIES: u64 = 0x93e1_2a6f_4b07_58cd;
const INVERSES: u64 = 0x682f_a3c9_10d5_7be4;
const ADDITIVITY: u64 = 0x41ac_872e_6b95_03df;
const MONOTONICITY: u64 = 0x8452_19bc_af63_07de;
const SCALING: u64 = 0xa387_6d29_51bc_04ef;
const VOLUME: u64 = 0x573b_9a16_2ef4_80cd;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        // The top 53 bits, converted exactly through two 32-bit halves, divided by 2^53.
        let bits = self.next() >> 11;
        let high = u32::try_from(bits >> 32).unwrap();
        let low = u32::try_from(bits & u64::from(u32::MAX)).unwrap();
        let unit = (f64::from(high) * 4_294_967_296.0 + f64::from(low)) / 9_007_199_254_740_992.0;
        lo + (hi - lo) * unit
    }

    fn model<T: Float>(&mut self, flat: bool, no_radiation: bool) -> Cosmology<T> {
        let h0 = T::from_f64(self.uniform(50.0, 100.0));
        let om0 = T::from_f64(self.uniform(0.05, 0.6));
        let de = match self.next() % 3 {
            0 => DarkEnergy::Lambda,
            1 => DarkEnergy::ConstantW {
                w: T::from_f64(self.uniform(-1.5, -0.5)),
            },
            _ => DarkEnergy::W0Wa {
                w0: T::from_f64(self.uniform(-1.3, -0.7)),
                wa: T::from_f64(self.uniform(-0.5, 0.5)),
            },
        };
        let rad = if no_radiation || self.next() % 2 == 0 {
            Radiation::new(T::ZERO, T::ZERO)
        } else {
            Radiation::new(T::from_f64(2.7255), T::from_f64(3.046))
        };
        if flat || self.next() % 2 == 0 {
            Cosmology::flat(h0, om0, de, rad).unwrap()
        } else {
            Cosmology::new(h0, om0, T::from_f64(self.uniform(0.0, 1.0)), de, rad).unwrap()
        }
    }
}

#[derive(Debug)]
struct Case<T> {
    seed: u64,
    index: usize,
    c: Cosmology<T>,
    z: T,
    z1: T,
}

impl<T: Float> Case<T> {
    fn close(&self, law: &str, lhs: T, rhs: T) {
        self.bound(law, lhs, rhs, K * T::EPSILON.to_f64());
    }

    fn bound(&self, law: &str, lhs: T, rhs: T, relative: f64) {
        let (a, b) = (lhs.to_f64(), rhs.to_f64());
        let tolerance = relative * a.abs().max(b.abs());
        assert!(
            a.is_finite() && b.is_finite() && (a - b).abs() <= tolerance,
            "{law}: seed={:#x}, case={}, {self:?}, lhs={a:e}, rhs={b:e}, tolerance={tolerance:e}",
            self.seed,
            self.index
        );
    }
}

fn run<T: Float>(
    seed: u64,
    flat: bool,
    no_radiation: bool,
    property: impl Fn(&Case<T>) -> Result<(), Error>,
) {
    let mut rng = Rng(seed);
    let (mut passed, mut skipped) = (0, 0);
    // The fixed attempt cap prevents rejection sampling from hiding excessive skips.
    for index in 0..ATTEMPTS {
        let c = rng.model(flat, no_radiation);
        // Include zero, the upper endpoint, and a small positive redshift explicitly.
        let z = T::from_f64(match index {
            0 => 0.0,
            1 => 10.0,
            2 => 1e-4,
            _ => rng.uniform(0.0, 10.0),
        });
        let z1 = T::from_f64(rng.uniform(0.0, z.to_f64()));
        let case = Case {
            seed,
            index,
            c,
            z,
            z1,
        };
        match property(&case) {
            Ok(()) => passed += 1,
            Err(Error::NoValue { .. }) => skipped += 1,
            Err(error) => panic!("seed={seed:#x}, {case:?}: {error}"),
        }
        if passed >= CASES {
            break;
        }
    }
    assert!(
        passed >= CASES,
        "seed={seed:#x}, passed={passed}, skipped={skipped}"
    );
    assert!(
        skipped * 10 < passed + skipped,
        "seed={seed:#x}, skipped={skipped}"
    );
}

// distance_duality: Etherington reciprocity follows from D_L=(1+z)D_M, D_A=D_M/(1+z).
fn distance_duality<T: Float>(s: &Case<T>) -> Result<(), Error> {
    let (c, z, y) = (&s.c, s.z, T::ONE + s.z);
    let dl = luminosity_distance(c, z)?;
    s.close(
        "D_L=(1+z)^2 D_A",
        dl,
        y * y * angular_diameter_distance(c, z)?,
    );
    s.close("D_L=(1+z) D_M", dl, y * transverse_comoving_distance(c, z)?);
    Ok(())
}

// flat_transverse_equals_comoving: zero curvature makes the transverse factor exactly one.
fn flat_transverse_equals_comoving<T: Float>(s: &Case<T>) -> Result<(), Error> {
    s.close(
        "flat D_M=D_C",
        transverse_comoving_distance(&s.c, s.z)?,
        comoving_distance(&s.c, s.z)?,
    );
    Ok(())
}

// densities_sum_to_one: all density terms share E^2; H=H0 E and critical density is H^2.
fn densities_sum_to_one<T: Float>(s: &Case<T>) -> Result<(), Error> {
    let (c, z) = (&s.c, s.z);
    s.close(
        "sum omega=1",
        omega_matter(c, z)?
            + omega_dark_energy(c, z)?
            + omega_photon(c, z)?
            + omega_neutrino(c, z)?
            + omega_curvature(c, z)?,
        T::ONE,
    );
    let e = e_function(c, z)?;
    s.close("E(0)=1", e_function(c, T::ZERO)?, T::ONE);
    s.close("inv_E E=1", inv_e_function(c, z)? * e, T::ONE);
    s.close("H=H0 E", hubble_parameter(c, z)?, c.h0() * e);
    s.close(
        "rho/rho0=E^2",
        critical_density(c, z)? / critical_density(c, T::ZERO)?,
        e * e,
    );
    Ok(())
}

type Function<T> = fn(&Cosmology<T>, T) -> Result<T, Error>;

// inverse_round_trips: inverse(forward(z))=z; relative input errors are amplified by
// |f(z)|/(|z| |f'(z)|). A central difference with eps^(1/3)*(1+z), capped at z/2,
// estimates f'. max(1, condition) also covers rounding of the solver's redshift itself.
fn inverse_round_trips<T: Float>(s: &Case<T>) -> Result<(), Error> {
    let pairs: [(&str, Function<T>, Function<T>); 5] = [
        ("comoving", comoving_distance, redshift_at_comoving_distance),
        (
            "luminosity",
            luminosity_distance,
            redshift_at_luminosity_distance,
        ),
        ("modulus", distance_modulus, redshift_at_distance_modulus),
        ("lookback", lookback_time, redshift_at_lookback_time),
        ("age", age, redshift_at_age),
    ];
    for (name, forward, inverse) in pairs {
        if s.z == T::ZERO {
            if name != "modulus" {
                s.close(name, inverse(&s.c, forward(&s.c, s.z)?)?, T::ZERO);
            }
            continue;
        }
        let value = forward(&s.c, s.z)?;
        let h = (T::EPSILON.cbrt() * (T::ONE + s.z)).min(s.z * T::HALF);
        let slope = (forward(&s.c, s.z + h)? - forward(&s.c, s.z - h)?) / (T::TWO * h);
        let condition = (value / (s.z * slope)).abs().to_f64();
        assert!(condition.is_finite(), "{name}: {s:?}, slope={slope}");
        s.bound(
            name,
            inverse(&s.c, value)?,
            s.z,
            K * T::EPSILON.to_f64() * condition.max(1.0),
        );
    }
    Ok(())
}

// additivity: integrals split at a point; an observer at zero has the usual D_A.
fn additivity<T: Float>(s: &Case<T>) -> Result<(), Error> {
    let (c, z) = (&s.c, s.z);
    // Tolerance of the two split-integral laws: PLAN.md C6 accepts an interval when
    // err <= tol*|halves|, with tol=2^-39 (f64) or 2^-17 (f32), so each integral is within
    // (tol+eps)*value. The integrals cover different intervals and do not share rounding.
    // Their three positive values sum to at most 2*max, hence the relative bound
    // 2*(tol+eps), never below K*eps (K*eps still applies in f32).
    let tol = if T::MANTISSA_DIGITS == 53 {
        2.0_f64.powi(-39)
    } else {
        2.0_f64.powi(-17)
    };
    let eps = T::EPSILON.to_f64();
    let split = (K * eps).max(2.0 * (tol + eps));
    // Use the endpoint scale for subtraction: nearby distances lose relative digits.
    let d = comoving_distance(c, z)?;
    let d1 = comoving_distance(c, s.z1)?;
    let between = comoving_distance_between(c, s.z1, z)?;
    s.bound("D_C12+D_C1=D_C2", between + d1, d, split);
    s.bound(
        "lookback+age=age0",
        lookback_time(c, z)? + age(c, z)?,
        age(c, T::ZERO)?,
        split,
    );
    // D_A(0,z) has no split integral, so it keeps K*eps.
    s.close(
        "D_A(0,z)=D_A(z)",
        angular_diameter_distance_between(c, T::ZERO, z)?,
        angular_diameter_distance(c, z)?,
    );
    Ok(())
}

// monotonicity: positive distance/time/volume integrands rise; age loses its positive tail.
// D_L (hence its logarithm, the modulus) rises in this model range before any antipode.
fn monotonicity<T: Float>(s: &Case<T>) -> Result<(), Error> {
    // Zero is already checked by the other laws; use a strict positive pair for modulus.
    let hi = s.z.max(T::from_f64(1e-4));
    let lo = s.z1.max(T::from_f64(1e-6)).min(hi * T::from_f64(0.999));
    let functions: [(&str, Function<T>, bool); 5] = [
        ("comoving", comoving_distance, true),
        ("lookback", lookback_time, true),
        ("volume", comoving_volume, true),
        ("age", age, false),
        ("modulus", distance_modulus, true),
    ];
    for (name, f, rising) in functions {
        let (a, b) = (f(&s.c, lo)?.to_f64(), f(&s.c, hi)?.to_f64());
        let tolerance = K * T::EPSILON.to_f64() * a.abs().max(b.abs());
        let step = if rising { b - a } else { a - b };
        assert!(
            a.is_finite() && b.is_finite() && step >= -tolerance,
            "{name}: seed={:#x}, {s:?}, lo={lo}, hi={hi}, values=({a}, {b})",
            s.seed
        );
    }
    Ok(())
}

// h0_scaling: without radiation E and omegas are independent of H0; distances/times
// scale as H0^-1, volumes as H0^-3, and critical density as H0^2.
fn h0_scaling<T: Float>(s: &Case<T>) -> Result<(), Error> {
    let (c, z) = (&s.c, s.z);
    let doubled = if c.is_flat() {
        Cosmology::flat(T::TWO * c.h0(), c.om0(), c.dark_energy(), Radiation::NONE)?
    } else {
        Cosmology::new(
            T::TWO * c.h0(),
            c.om0(),
            c.ode0(),
            c.dark_energy(),
            Radiation::NONE,
        )?
    };
    let distances_times: [Function<T>; 6] = [
        comoving_distance,
        luminosity_distance,
        transverse_comoving_distance,
        angular_diameter_distance,
        lookback_time,
        age,
    ];
    for f in distances_times {
        s.close("distance/time halves", T::TWO * f(&doubled, z)?, f(c, z)?);
    }
    s.close(
        "Hubble distance halves",
        T::TWO * hubble_distance(&doubled),
        hubble_distance(c),
    );
    s.close(
        "Hubble time halves",
        T::TWO * hubble_time(&doubled),
        hubble_time(c),
    );
    for f in [comoving_volume::<T>, differential_comoving_volume::<T>] {
        s.close("volume /8", T::from_f64(8.0) * f(&doubled, z)?, f(c, z)?);
    }
    s.close(
        "critical density x4",
        critical_density(&doubled, z)?,
        T::from_f64(4.0) * critical_density(c, z)?,
    );
    for f in [
        omega_matter::<T>,
        omega_dark_energy::<T>,
        omega_photon::<T>,
        omega_neutrino::<T>,
        omega_curvature::<T>,
    ] {
        s.close("omega unchanged", f(&doubled, z)?, f(c, z)?);
    }
    Ok(())
}

macro_rules! precision_tests {
    ($module:ident, $t:ty) => {
        mod $module {
            use super::*;
            #[test]
            fn distance_duality() {
                run::<$t>(DUALITY, false, false, super::distance_duality);
            }
            #[test]
            fn flat_transverse_equals_comoving() {
                run::<$t>(FLAT, true, false, super::flat_transverse_equals_comoving);
            }
            #[test]
            fn densities_sum_to_one() {
                run::<$t>(DENSITIES, false, false, super::densities_sum_to_one);
            }
            #[test]
            fn inverse_round_trips() {
                run::<$t>(INVERSES, false, false, super::inverse_round_trips);
            }
            #[test]
            fn additivity() {
                run::<$t>(ADDITIVITY, false, false, super::additivity);
            }
            #[test]
            fn monotonicity() {
                run::<$t>(MONOTONICITY, false, false, super::monotonicity);
            }
            #[test]
            fn h0_scaling() {
                run::<$t>(SCALING, false, true, super::h0_scaling);
            }
        }
    };
}

// Regression: with CASES=200000 every law failed "seed=..., passed=2222" because the attempt
// cap was the literal 2222. The cap must allow CASES passes and stay within the skip limit.
#[test]
fn attempt_cap_scales_with_cases() {
    for cases in [2000_usize, 200_000] {
        let attempts = cases * 10 / 9;
        let skips = attempts - cases;
        assert!(skips * 10 < attempts, "{cases}");
    }
    assert_eq!(ATTEMPTS, CASES * 10 / 9);
}

precision_tests!(double, f64);
precision_tests!(single, f32);

// volume_derivative: whole-sky volume integrates 4*pi times the per-steradian differential.
// The centered stencil has O(h^2) truncation error; 1e-6 relative covers it for z>=0.1.
// Near zero V~z^3, so the specified h=1e-4*(1+z) would not meet that relative bound.
#[test]
fn volume_derivative() {
    run::<f64>(VOLUME, false, false, |s| {
        let z = s.z.max(0.1);
        let h = 1e-4 * (1.0 + z);
        let derivative =
            (comoving_volume(&s.c, z + h)? - comoving_volume(&s.c, z - h)?) / (2.0 * h);
        s.bound(
            "dV/dz=4 pi differential",
            derivative,
            4.0 * core::f64::consts::PI * differential_comoving_volume(&s.c, z)?,
            1e-6,
        );
        Ok(())
    });
}
