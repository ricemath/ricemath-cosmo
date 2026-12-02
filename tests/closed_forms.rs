//! Distances, times and inverse functions against exact closed forms of three models:
//! Einstein-de Sitter (`E = (1+z)^1.5`), Milne (`E = 1+z`) and de Sitter (`E = 1`).
//!
//! Each model is sampled at 2000 seeded random redshifts (log-uniform in `[1e-6, 1e6]`) with a
//! random `h0` in `[50, 100]`, in `f64` and `f32`. The reference is evaluated in `f64` at the
//! redshift rounded to the working type. A bound of `256 eps` times the scale is used; the
//! inverse checks use `256 eps (|z| + |value / (d value / dz)|)`.

use ricemath_cosmo::distance::{angular_diameter_distance, comoving_distance, luminosity_distance};
use ricemath_cosmo::inverse::redshift_at_comoving_distance;
use ricemath_cosmo::inverse_time::{redshift_at_age, redshift_at_lookback_time};
use ricemath_cosmo::time::{age, hubble_time, lookback_time};
use ricemath_cosmo::transverse::{hubble_distance, transverse_comoving_distance};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};

const CASES: usize = 2000;
// The largest k of the fixtures.
const K: f64 = 256.0;
const SEED_EDS: u64 = 0x5a1c_0e3d_77b2_41f9;
const SEED_MILNE: u64 = 0xc3e8_19a7_0f4d_2b65;
const SEED_DE_SITTER: u64 = 0x2f7b_d46e_93a0_c8e1;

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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Model {
    EdS,
    Milne,
    DeSitter,
}

impl Model {
    fn cosmology<T: Float>(self, h0: f64) -> Cosmology<T> {
        let h0 = T::from_f64(h0);
        let built = match self {
            Model::EdS => Cosmology::flat(h0, T::ONE, DarkEnergy::Lambda, Radiation::NONE),
            Model::Milne => {
                Cosmology::new(h0, T::ZERO, T::ZERO, DarkEnergy::Lambda, Radiation::NONE)
            }
            Model::DeSitter => Cosmology::flat(h0, T::ZERO, DarkEnergy::Lambda, Radiation::NONE),
        };
        built.unwrap()
    }
}

/// Closed forms in `f64`, from the integrals `comoving = D_H int dz/E`, `lookback = t_H int dz/((1+z)E)`
/// and `age = t_H int_{z}^{inf} dz/((1+z)E)`, with the `E` of each model.
struct Closed {
    comoving: f64,
    transverse: f64,
    lookback: f64,
    age: Option<f64>,
}

fn closed(model: Model, z: f64, dh: f64, th: f64) -> Closed {
    let y = 1.0 + z;
    let l = z.ln_1p();
    match model {
        Model::EdS => {
            // 2 D_H (1 - y^-1/2) and (2/3) t_H (1 - y^-3/2), with 1 - y^-a = -expm1(-a ln y).
            let comoving = -2.0 * dh * (-0.5 * l).exp_m1();
            Closed {
                comoving,
                transverse: comoving,
                lookback: -(2.0 / 3.0) * th * (-1.5 * l).exp_m1(),
                age: Some((2.0 / 3.0) * th * (-1.5 * l).exp()),
            }
        }
        Model::Milne => Closed {
            comoving: dh * l,
            // D_H (y - 1/y) / 2 = D_H z (z + 2) / (2 y).
            transverse: dh * z * (z + 2.0) / (2.0 * y),
            lookback: th * z / y,
            age: Some(th / y),
        },
        Model::DeSitter => Closed {
            comoving: dh * z,
            transverse: dh * z,
            lookback: th * l,
            age: None,
        },
    }
}

#[derive(Debug)]
struct Case {
    model: Model,
    z: f64,
    h0: f64,
    eps: f64,
}

impl Case {
    fn describe(&self) -> String {
        format!("model={:?}, z={:e}, h0={:e}", self.model, self.z, self.h0)
    }

    /// Checks `got` against `want`, with the bound `K eps scale`.
    fn check(&self, law: &str, got: f64, want: f64, scale: f64) {
        let bound = K * self.eps * scale;
        let err = (got - want).abs();
        assert!(
            err <= bound,
            "{law}: {}, got={got:e}, want={want:e}, error={:e} eps*scale (bound {K} eps*scale), scale={scale:e}",
            self.describe(),
            err / (self.eps * scale),
        );
    }
}

fn run<T: Float>(model: Model, seed: u64) {
    let mut rng = Rng(seed);
    let eps = T::EPSILON.to_f64();
    let (lo, hi) = (1e-6_f64.ln(), 1e6_f64.ln());
    for _ in 0..CASES {
        let h0 = rng.uniform(50.0, 100.0);
        let zt = T::from_f64(rng.uniform(lo, hi).exp());
        let z = zt.to_f64();
        let y = 1.0 + z;
        let c: Cosmology<T> = model.cosmology(h0);
        let dh = hubble_distance(&c).to_f64();
        let th = hubble_time(&c).to_f64();
        let want = closed(model, z, dh, th);
        let case = Case { model, z, h0, eps };

        // Forward distances.
        let got = comoving_distance(&c, zt).unwrap().to_f64();
        case.check("comoving_distance", got, want.comoving, want.comoving.abs());
        let got = transverse_comoving_distance(&c, zt).unwrap().to_f64();
        case.check(
            "transverse_comoving_distance",
            got,
            want.transverse,
            want.transverse.abs(),
        );
        let d_m = want.transverse;
        let got = luminosity_distance(&c, zt).unwrap().to_f64();
        case.check("luminosity_distance", got, y * d_m, (y * d_m).abs());
        let got = angular_diameter_distance(&c, zt).unwrap().to_f64();
        case.check("angular_diameter_distance", got, d_m / y, (d_m / y).abs());

        // Forward times.
        let got = lookback_time(&c, zt).unwrap().to_f64();
        case.check("lookback_time", got, want.lookback, want.lookback.abs());
        match want.age {
            Some(a) => {
                let got = age(&c, zt).unwrap().to_f64();
                case.check("age", got, a, a.abs());
            }
            None => assert!(
                matches!(age(&c, zt), Err(Error::NoValue { .. })),
                "age: {}, expected Error::NoValue",
                case.describe()
            ),
        }

        // Inverse functions, fed the closed-form value rounded to the working type.
        match model {
            Model::DeSitter => {
                let v = T::from_f64(want.comoving);
                let got = redshift_at_comoving_distance(&c, v).unwrap().to_f64();
                let scale = z + (v.to_f64() / dh).abs();
                case.check("redshift_at_comoving_distance", got, z, scale);
            }
            Model::Milne => {
                let v = T::from_f64(want.lookback);
                // d/dz (t_H z / y) = t_H / y^2.
                let deriv = th / (y * y);
                let scale = z + (v.to_f64() / deriv).abs();
                let got = redshift_at_lookback_time(&c, v).unwrap().to_f64();
                case.check("redshift_at_lookback_time", got, z, scale);
            }
            Model::EdS => {
                let v = T::from_f64(want.age.unwrap());
                // d/dz ((2/3) t_H y^-3/2) = -t_H y^-5/2.
                let deriv = -th * y.powf(-2.5);
                let scale = z + (v.to_f64() / deriv).abs();
                let got = redshift_at_age(&c, v).unwrap().to_f64();
                case.check("redshift_at_age", got, z, scale);
            }
        }
    }
}

#[test]
fn eds_f64() {
    run::<f64>(Model::EdS, SEED_EDS);
}

#[test]
fn eds_f32() {
    run::<f32>(Model::EdS, SEED_EDS);
}

#[test]
fn milne_f64() {
    run::<f64>(Model::Milne, SEED_MILNE);
}

#[test]
fn milne_f32() {
    run::<f32>(Model::Milne, SEED_MILNE);
}

#[test]
fn de_sitter_f64() {
    run::<f64>(Model::DeSitter, SEED_DE_SITTER);
}

#[test]
fn de_sitter_f32() {
    run::<f32>(Model::DeSitter, SEED_DE_SITTER);
}
