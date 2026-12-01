// Package cosmo holds distances and times of Friedmann-Lemaitre-Robertson-Walker
// cosmology, for float32 and float64. It is a pure Go port of the Rust crate
// ricemath-cosmo of this repository; it needs the standard library only.
//
// Units: the Hubble constant in km/s/Mpc, distances in Mpc, times in Gyr (10^9 Julian
// years), densities in kg/m^3, temperatures in K.
package cosmo

// Version is the version of the package, the same as the version of the Rust crate.
const Version = "0.1.0"

// Float is the set of number types of the package.
type Float interface{ ~float32 | ~float64 }

// The physical constants and unit factors, the same literals as src/constants.rs. No text of
// a standard was read for them. A function converts one to its type from a float64 variable.
const (
	// SpeedOfLightMS is the speed of light in vacuum, in m/s.
	SpeedOfLightMS float64 = 299_792_458.0
	// SpeedOfLightKMS is the speed of light in vacuum, in km/s.
	SpeedOfLightKMS float64 = 299_792.458
	// GravitationalConstant is G in m^3 kg^-1 s^-2 (CODATA 2018).
	GravitationalConstant float64 = 6.674_30e-11
	// AstronomicalUnitM is the astronomical unit in m.
	AstronomicalUnitM float64 = 149_597_870_700.0
	// ParsecM is the parsec in m.
	ParsecM float64 = 3.085_677_581_491_367e16
	// MegaparsecM is the megaparsec in m.
	MegaparsecM float64 = 3.085_677_581_491_367e22
	// JulianYearS is the Julian year in s.
	JulianYearS float64 = 31_557_600.0
	// GigayearS is the gigayear (10^9 Julian years) in s.
	GigayearS float64 = 3.155_76e16
	// BoltzmannConstant is the Boltzmann constant in J/K.
	BoltzmannConstant float64 = 1.380_649e-23
	// PlanckConstant is the Planck constant in J s.
	PlanckConstant float64 = 6.626_070_15e-34
	// StefanBoltzmannConstant is the Stefan-Boltzmann constant in W m^-2 K^-4.
	StefanBoltzmannConstant float64 = 5.670_374_419_184_429_4e-8
	// HubbleTimeGyrKMSMpc is the Hubble time in Gyr times H0 in km/s/Mpc.
	HubbleTimeGyrKMSMpc float64 = 977.792_221_680_789_2
	// CriticalDensityKGM3PerH2 is the critical density in kg/m^3 divided by H^2.
	CriticalDensityKGM3PerH2 float64 = 1.878_341_616_933_167_7e-30
	// PhotonDensityH2PerK4 is the photon density parameter times H0^2 / T^4.
	PhotonDensityH2PerK4 float64 = 0.004_481_620_089_297_255
	// NeutrinoDensityPerPhotonDensity is one massless neutrino species per photon density.
	NeutrinoDensityPerPhotonDensity float64 = 0.227_107_317_660_238_95
	// ArcminuteRad is one minute of arc in radians.
	ArcminuteRad float64 = 2.908_882_086_657_216e-4
)
