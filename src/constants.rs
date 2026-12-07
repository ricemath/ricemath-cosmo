//! The physical constants and the unit factors of the crate. This file holds all of them.
//!
//! Units of the crate (design point C2 of `PLAN.md`): the Hubble constant in km/s/Mpc,
//! distances in Mpc, times in Gyr (10^9 Julian years), densities in kg/m^3, temperatures in K.
//!
//! Each item gives its value, the standard that defines it and how the value was made. No
//! text of a standard was read for this file (`read: none` for each one): the values are the
//! numbers as they are commonly given. The derived items are computed from the base items with
//! mpmath at 60 digits by `tools/oracle/gen_fixtures.py`; the fixture
//! `tests/fixtures/constants.tsv` holds each value and `tests/constants.rs` compares the bits.
//! All items are `f64`; a function converts them to its type with `Float::from_f64`.
//! Exact physical definitions can still round when represented as binary floating point.
//! An `f32` calculation converts constants once and computes in `f32`, without hidden
//! widening to `f64`; prefer `f64` when that precision is insufficient.

//!
//! # Examples
//! Convert constants before arithmetic in the caller's type; the examples below use
//! H0 = 70 km/s/Mpc. Each tuple pairs a calculation with its units.
//! ```
//! use ricemath_cosmo::{constants::*, Float};
//! fn check<T: Float>() {
//!     let speed_of_light_m_s = T::from_f64(SPEED_OF_LIGHT_M_S);
//!     let speed_of_light_km_s = T::from_f64(SPEED_OF_LIGHT_KM_S);
//!     let gravitational_constant = T::from_f64(GRAVITATIONAL_CONSTANT);
//!     let astronomical_unit_m = T::from_f64(ASTRONOMICAL_UNIT_M);
//!     let parsec_m = T::from_f64(PARSEC_M);
//!     let megaparsec_m = T::from_f64(MEGAPARSEC_M);
//!     let julian_year_s = T::from_f64(JULIAN_YEAR_S);
//!     let gigayear_s = T::from_f64(GIGAYEAR_S);
//!     let boltzmann_constant = T::from_f64(BOLTZMANN_CONSTANT);
//!     let planck_constant = T::from_f64(PLANCK_CONSTANT);
//!     let stefan_boltzmann_constant = T::from_f64(STEFAN_BOLTZMANN_CONSTANT);
//!     let hubble_time_gyr_km_s_mpc = T::from_f64(HUBBLE_TIME_GYR_KM_S_MPC);
//!     let critical_density_kg_m3_per_h2 = T::from_f64(CRITICAL_DENSITY_KG_M3_PER_H2);
//!     let photon_density_h2_per_k4 = T::from_f64(PHOTON_DENSITY_H2_PER_K4);
//!     let neutrino_density_per_photon_density = T::from_f64(NEUTRINO_DENSITY_PER_PHOTON_DENSITY);
//!     let arcminute_rad = T::from_f64(ARCMINUTE_RAD);
//!     let n = T::from_f64;
//!     for (value, _units) in [
//!         (speed_of_light_m_s / speed_of_light_km_s, "m per km"),
//!         (speed_of_light_km_s / n(70.0), "Hubble distance in Mpc"),
//!         (gravitational_constant / n(4.0), "acceleration at 2 m from 1 kg, m/s^2"),
//!         (n(2.0) * astronomical_unit_m, "two au, m"),
//!         (megaparsec_m / parsec_m, "parsecs per Mpc"),
//!         (megaparsec_m / speed_of_light_m_s, "light crossing time, s"),
//!         (gigayear_s / julian_year_s, "years per Gyr"),
//!         (gigayear_s / speed_of_light_m_s, "light crossing time of a light-Gyr, s"),
//!         (boltzmann_constant * n(300.0), "thermal energy, J"),
//!         (planck_constant * n(1e14), "photon energy at 1e14 Hz, J"),
//!         (stefan_boltzmann_constant * n(16.0), "exitance at 2 K, W/m^2"),
//!         (hubble_time_gyr_km_s_mpc / n(70.0), "Hubble time, Gyr"),
//!         (critical_density_kg_m3_per_h2 * n(70.0) * n(70.0), "critical density, kg/m^3"),
//!         (photon_density_h2_per_k4 * n(16.0) / (n(70.0) * n(70.0)), "photon density fraction at 2 K"),
//!         (neutrino_density_per_photon_density * n(3.0), "neutrino-to-photon ratio"),
//!         (arcminute_rad * n(2.0), "two arcminutes, rad"),
//!     ] { assert!(value > T::ZERO && value.is_finite()); }
//! }
//! check::<f32>();
//! check::<f64>();
//! ```

/// The speed of light in vacuum, in m/s. Exact. Standard: the SI (the definition of the
/// metre; 2019 revision of the SI). `read: none`.
/// See the [module example](self) for use with both numeric types.
pub const SPEED_OF_LIGHT_M_S: f64 = 299_792_458.0;

/// The speed of light in vacuum, in km/s. Exact (from [`SPEED_OF_LIGHT_M_S`]).
/// See the [module example](self) for use with both numeric types.
pub const SPEED_OF_LIGHT_KM_S: f64 = 299_792.458;

/// The Newtonian constant of gravitation G, in m^3 kg^-1 s^-2. Standard: the CODATA 2018
/// recommended value (relative uncertainty about 2.2e-5; it is the least exact constant of
/// this file). `read: none`.
/// See the [module example](self) for use with both numeric types.
pub const GRAVITATIONAL_CONSTANT: f64 = 6.674_30e-11;

/// The astronomical unit, in m. Exact. Standard: IAU 2012 Resolution B2. `read: none`.
/// See the [module example](self) for use with both numeric types.
pub const ASTRONOMICAL_UNIT_M: f64 = 149_597_870_700.0;

/// The parsec, in m: `648000 / pi` astronomical units. Standard: IAU 2015 Resolution B2.
/// `read: none`. Derived (the nearest `f64`).
/// See the [module example](self) for use with both numeric types.
pub const PARSEC_M: f64 = 3.085_677_581_491_367e16;

/// The megaparsec, in m: `10^6` parsec. Derived (the nearest `f64`).
/// See the [module example](self) for use with both numeric types.
pub const MEGAPARSEC_M: f64 = 3.085_677_581_491_367e22;

/// The Julian year, in s: 365.25 days of 86400 s. Exact. Standard: the IAU definition of the
/// Julian year. `read: none`.
/// See the [module example](self) for use with both numeric types.
pub const JULIAN_YEAR_S: f64 = 31_557_600.0;

/// The gigayear, in s: `10^9` Julian years. Exact.
/// See the [module example](self) for use with both numeric types.
pub const GIGAYEAR_S: f64 = 3.155_76e16;

/// The Boltzmann constant, in J/K. Exact. Standard: the SI (2019 revision). `read: none`.
/// See the [module example](self) for use with both numeric types.
pub const BOLTZMANN_CONSTANT: f64 = 1.380_649e-23;

/// The Planck constant, in J s. Exact. Standard: the SI (2019 revision). `read: none`.
/// See the [module example](self) for use with both numeric types.
pub const PLANCK_CONSTANT: f64 = 6.626_070_15e-34;

/// The Stefan-Boltzmann constant, in W m^-2 K^-4: `2 pi^5 k^4 / (15 h^3 c^2)` from the exact SI
/// values of `k`, `h` and `c`. Derived (the nearest `f64`). The radiation constant is
/// `4 sigma / c`.
/// See the [module example](self) for use with both numeric types.
pub const STEFAN_BOLTZMANN_CONSTANT: f64 = 5.670_374_419_184_429_4e-8;

/// The Hubble time `1 / H0` in Gyr, times `H0` in km/s/Mpc:
/// `(MEGAPARSEC_M / 1000) / GIGAYEAR_S`. Derived (the nearest `f64`).
/// See the [module example](self) for use with both numeric types.
pub const HUBBLE_TIME_GYR_KM_S_MPC: f64 = 977.792_221_680_789_2;

/// The critical density `3 H^2 / (8 pi G)` in kg/m^3, divided by `H^2` in (km/s/Mpc)^2:
/// `3 (1000 / MEGAPARSEC_M)^2 / (8 pi G)`. Derived (the nearest `f64`).
/// See the [module example](self) for use with both numeric types.
pub const CRITICAL_DENSITY_KG_M3_PER_H2: f64 = 1.878_341_616_933_167_7e-30;

/// The photon density parameter times `H0^2 / T^4` (`H0` in km/s/Mpc, `T` in K):
/// `(4 sigma / c^3) / CRITICAL_DENSITY_KG_M3_PER_H2`. The photon mass density is
/// `4 sigma T^4 / c^3`. Derived (the nearest `f64`).
/// See the [module example](self) for use with both numeric types.
pub const PHOTON_DENSITY_H2_PER_K4: f64 = 0.004_481_620_089_297_255;

/// The density of one massless neutrino species divided by the photon density:
/// `(7/8) (4/11)^(4/3)`. Standard: the common textbook value for instantaneous neutrino
/// decoupling. `read: none`. Derived (the nearest `f64`).
/// See the [module example](self) for use with both numeric types.
pub const NEUTRINO_DENSITY_PER_PHOTON_DENSITY: f64 = 0.227_107_317_660_238_95;

/// One minute of arc, in radians: `pi / 10800`. Derived (the nearest `f64`).
/// See the [module example](self) for use with both numeric types.
pub const ARCMINUTE_RAD: f64 = 2.908_882_086_657_216e-4;
