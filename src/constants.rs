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

/// The speed of light in vacuum, in m/s. Exact. Standard: the SI (the definition of the
/// metre; 2019 revision of the SI). `read: none`.
pub const SPEED_OF_LIGHT_M_S: f64 = 299_792_458.0;

/// The speed of light in vacuum, in km/s. Exact (from [`SPEED_OF_LIGHT_M_S`]).
pub const SPEED_OF_LIGHT_KM_S: f64 = 299_792.458;

/// The Newtonian constant of gravitation G, in m^3 kg^-1 s^-2. Standard: the CODATA 2018
/// recommended value (relative uncertainty about 2.2e-5; it is the least exact constant of
/// this file). `read: none`.
pub const GRAVITATIONAL_CONSTANT: f64 = 6.674_30e-11;

/// The astronomical unit, in m. Exact. Standard: IAU 2012 Resolution B2. `read: none`.
pub const ASTRONOMICAL_UNIT_M: f64 = 149_597_870_700.0;

/// The parsec, in m: `648000 / pi` astronomical units. Standard: IAU 2015 Resolution B2.
/// `read: none`. Derived (the nearest `f64`).
pub const PARSEC_M: f64 = 3.085_677_581_491_367e16;

/// The megaparsec, in m: `10^6` parsec. Derived (the nearest `f64`).
pub const MEGAPARSEC_M: f64 = 3.085_677_581_491_367e22;

/// The Julian year, in s: 365.25 days of 86400 s. Exact. Standard: the IAU definition of the
/// Julian year. `read: none`.
pub const JULIAN_YEAR_S: f64 = 31_557_600.0;

/// The gigayear, in s: `10^9` Julian years. Exact.
pub const GIGAYEAR_S: f64 = 3.155_76e16;

/// The Boltzmann constant, in J/K. Exact. Standard: the SI (2019 revision). `read: none`.
pub const BOLTZMANN_CONSTANT: f64 = 1.380_649e-23;

/// The Planck constant, in J s. Exact. Standard: the SI (2019 revision). `read: none`.
pub const PLANCK_CONSTANT: f64 = 6.626_070_15e-34;

/// The Stefan-Boltzmann constant, in W m^-2 K^-4: `2 pi^5 k^4 / (15 h^3 c^2)` from the exact SI
/// values of `k`, `h` and `c`. Derived (the nearest `f64`). The radiation constant is
/// `4 sigma / c`.
pub const STEFAN_BOLTZMANN_CONSTANT: f64 = 5.670_374_419_184_429_4e-8;

/// The Hubble time `1 / H0` in Gyr, times `H0` in km/s/Mpc:
/// `(MEGAPARSEC_M / 1000) / GIGAYEAR_S`. Derived (the nearest `f64`).
pub const HUBBLE_TIME_GYR_KM_S_MPC: f64 = 977.792_221_680_789_2;

/// The critical density `3 H^2 / (8 pi G)` in kg/m^3, divided by `H^2` in (km/s/Mpc)^2:
/// `3 (1000 / MEGAPARSEC_M)^2 / (8 pi G)`. Derived (the nearest `f64`).
pub const CRITICAL_DENSITY_KG_M3_PER_H2: f64 = 1.878_341_616_933_167_7e-30;

/// The photon density parameter times `H0^2 / T^4` (`H0` in km/s/Mpc, `T` in K):
/// `(4 sigma / c^3) / CRITICAL_DENSITY_KG_M3_PER_H2`. The photon mass density is
/// `4 sigma T^4 / c^3`. Derived (the nearest `f64`).
pub const PHOTON_DENSITY_H2_PER_K4: f64 = 0.004_481_620_089_297_255;

/// The density of one massless neutrino species divided by the photon density:
/// `(7/8) (4/11)^(4/3)`. Standard: the common textbook value for instantaneous neutrino
/// decoupling. `read: none`. Derived (the nearest `f64`).
pub const NEUTRINO_DENSITY_PER_PHOTON_DENSITY: f64 = 0.227_107_317_660_238_95;

/// One minute of arc, in radians: `pi / 10800`. Derived (the nearest `f64`).
pub const ARCMINUTE_RAD: f64 = 2.908_882_086_657_216e-4;
