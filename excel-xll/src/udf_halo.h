/* Sets and halos worksheet functions. Each row is a function of docs/excel.md with the same name and
   arguments. They have no _U form yet (the C library has no _u form for them). */
#ifndef RICEMATH_XLL_HALO_SHAPES
#define RICEMATH_XLL_HALO_SHAPES
#define ARGS_C3 XLOPER12 *c, double a, double b, double d
#define ARGS_N3 double a, double b, double d
#define ARGS_N4 double a, double b, double d, double e
#define ARGS_K2 const XLOPER12 *key, double a, double b
#define ARGS_K1 const XLOPER12 *key
#define PASS_C3 c, a, b, d
#define PASS_N3 a, b, d
#define PASS_N4 a, b, d, e
#define PASS_K2 key, a, b
#define PASS_K1 key
#undef HUDF
#define HUDF(fn, id, shape, labels, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape);
#endif
/* Function, Excel identifier, argument shape, argument names, function help with result units. */
HUDF(virial_overdensity_bn98, VIRIAL_OVERDENSITY_BN98, CZ, "c,z", "Virial overdensity relative to the critical density (dimensionless).")
HUDF(halo_radius_kpc, HALO_RADIUS_KPC, C3, "c,z,mass_msun,overdensity", "Halo radius (kpc) for a mass in solar masses and an overdensity.")
HUDF(halo_mass_msun, HALO_MASS_MSUN, C3, "c,z,radius_kpc,overdensity", "Halo mass (solar masses) for a radius in kpc and an overdensity.")
HUDF(nfw_density_msun_kpc3, NFW_DENSITY_MSUN_KPC3, N4, "mass_msun,radius_kpc,concentration,r_kpc", "NFW density (solar masses/kpc^3).")
HUDF(nfw_enclosed_mass_msun, NFW_ENCLOSED_MASS_MSUN, N4, "mass_msun,radius_kpc,concentration,r_kpc", "NFW mass inside a radius (solar masses).")
HUDF(nfw_circular_velocity_km_s, NFW_CIRCULAR_VELOCITY_KM_S, N4, "mass_msun,radius_kpc,concentration,r_kpc", "NFW circular velocity (km/s).")
HUDF(nfw_potential_km2_s2, NFW_POTENTIAL_KM2_S2, N4, "mass_msun,radius_kpc,concentration,r_kpc", "NFW potential (km^2/s^2).")
HUDF(nfw_convert_concentration, NFW_CONVERT_CONCENTRATION, N3, "concentration,overdensity_from,overdensity_to", "NFW concentration for another overdensity (dimensionless).")
HUDF(halo_concentration, HALO_CONCENTRATION, K2, "key,mass_msun_per_h,z", "Halo concentration from a named relation (dimensionless).")
HUDF(halo_multiplicity, HALO_MULTIPLICITY, K2, "key,sigma,z", "Halo multiplicity function from a named set (dimensionless).")
HUDF(cosmology_set, COSMOLOGY_SET, K1, "key", "Named parameter set: one row of h0 (km/s/Mpc), om0, ode0, obH2, ocH2, nS, sigma8, Tcmb0 (K), Neff, sum of neutrino masses (eV), ob0.")
HUDF(proper_kpc_per_arcsec, PROPER_KPC_PER_ARCSEC, CZ, "c,z", "Proper angular scale (kpc/arcsecond).")
HUDF(lookback_time_between, LOOKBACK_TIME_BETWEEN, CZZ, "c,z1,z2", "Time between two redshifts (Gyr).")
HUDF(survey_comoving_volume, SURVEY_COMOVING_VOLUME, C3, "c,z_low,z_high,area_deg2", "Comoving volume of a survey (Mpc^3).")
HUDF(luminosity_erg_s, LUMINOSITY_ERG_S, CZZ, "c,z,flux_erg_s_cm2", "Luminosity from a flux (erg/s).")
HUDF(flux_erg_s_cm2, FLUX_ERG_S_CM2, CZZ, "c,z,luminosity_erg_s", "Flux from a luminosity (erg/s/cm^2).")
HUDF(band_luminosity_erg_s, BAND_LUMINOSITY_ERG_S, C3, "c,z,flux_erg_s_cm2,photon_index", "Rest-frame band luminosity with a K correction for a power law (erg/s).")
