/* The ABI header includes this list first; supply shape-aware declarations there. */
#ifndef RICEMATH_XLL_SHAPES
#define RICEMATH_XLL_SHAPES
#define ARGS_C XLOPER12 *c
#define ARGS_CZ XLOPER12 *c, double z
#define ARGS_CZZ XLOPER12 *c, double z, double z2
#define ARGS_C4 XLOPER12 *c, double a, double b, double d, double e
#define ARGS_C6 XLOPER12 *c, double a, double b, double d, double e, double f, double g
#define ARGS_B2 double a, double b
#define ARGS_B5 double a, double b, double d, double e, double f
#define PASS_B2 a, b
#define PASS_B5 a, b, d, e, f
#define PASS_C4 c, a, b, d, e
#define PASS_C6 c, a, b, d, e, f, g
#define PASS_C c
#define PASS_CZ c, z
#define PASS_CZZ c, z, z2
#undef UDF
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape);
#endif
/* Function, Excel identifier, argument shape, function help with result units. */
UDF(omega_matter, OMEGA_MATTER, CZ, "Matter density fraction (dimensionless).")
UDF(omega_dark_energy, OMEGA_DARK_ENERGY, CZ, "Dark energy density fraction (dimensionless).")
UDF(omega_photon, OMEGA_PHOTON, CZ, "Photon density fraction (dimensionless).")
UDF(omega_neutrino, OMEGA_NEUTRINO, CZ, "Neutrino density fraction (dimensionless).")
UDF(omega_curvature, OMEGA_CURVATURE, CZ, "Curvature density fraction (dimensionless).")
UDF(critical_density, CRITICAL_DENSITY, CZ, "Critical density (kg/m^3).")
UDF(dark_energy_density_scale, DARK_ENERGY_DENSITY_SCALE, CZ, "Dark energy density scale (dimensionless).")
UDF(dark_energy_w, DARK_ENERGY_W, CZ, "Dark energy equation of state (dimensionless).")
UDF(growth_factor, GROWTH_FACTOR, CZ, "Growth factor normalized at zero redshift (dimensionless).")
UDF(growth_rate, GROWTH_RATE, CZ, "Logarithmic growth rate (dimensionless).")
UDF(comoving_distance, COMOVING_DISTANCE, CZ, "Comoving distance (Mpc).")
UDF(luminosity_distance, LUMINOSITY_DISTANCE, CZ, "Luminosity distance (Mpc).")
UDF(angular_diameter_distance, ANGULAR_DIAMETER_DISTANCE, CZ, "Angular diameter distance (Mpc).")
UDF(e_function, E_FUNCTION, CZ, "Hubble expansion factor (dimensionless).")
UDF(inv_e_function, INV_E_FUNCTION, CZ, "Inverse Hubble expansion factor (dimensionless).")
UDF(hubble_parameter, HUBBLE_PARAMETER, CZ, "Hubble parameter (km/s/Mpc).")
UDF(redshift_at_comoving_distance, REDSHIFT_AT_COMOVING_DISTANCE, CZ, "Redshift at comoving distance in Mpc (dimensionless).")
UDF(redshift_at_luminosity_distance, REDSHIFT_AT_LUMINOSITY_DISTANCE, CZ, "Redshift at luminosity distance in Mpc (dimensionless).")
UDF(redshift_at_distance_modulus, REDSHIFT_AT_DISTANCE_MODULUS, CZ, "Redshift at distance modulus in magnitudes (dimensionless).")
UDF(distance_modulus, DISTANCE_MODULUS, CZ, "Distance modulus (magnitudes).")
UDF(proper_kpc_per_arcmin, PROPER_KPC_PER_ARCMIN, CZ, "Proper angular scale (kpc/arcminute).")
UDF(comoving_kpc_per_arcmin, COMOVING_KPC_PER_ARCMIN, CZ, "Comoving angular scale (kpc/arcminute).")
UDF(hubble_time, HUBBLE_TIME, C, "Hubble time (Gyr).")
UDF(lookback_time, LOOKBACK_TIME, CZ, "Lookback time (Gyr).")
UDF(age, AGE, CZ, "Age (Gyr).")
UDF(redshift_at_lookback_time, REDSHIFT_AT_LOOKBACK_TIME, CZ, "Redshift at lookback time in Gyr (dimensionless).")
UDF(redshift_at_age, REDSHIFT_AT_AGE, CZ, "Redshift at age in Gyr (dimensionless).")
UDF(hubble_distance, HUBBLE_DISTANCE, C, "Hubble distance (Mpc).")
UDF(transverse_comoving_distance, TRANSVERSE_COMOVING_DISTANCE, CZ, "Transverse comoving distance (Mpc).")
UDF(comoving_distance_between, COMOVING_DISTANCE_BETWEEN, CZZ, "Comoving distance between redshifts (Mpc).")
UDF(angular_diameter_distance_between, ANGULAR_DIAMETER_DISTANCE_BETWEEN, CZZ, "Angular diameter distance between redshifts (Mpc).")
UDF(particle_horizon, PARTICLE_HORIZON, CZ, "Particle horizon (Mpc).")
UDF(sound_horizon, SOUND_HORIZON, CZZ, "Sound horizon with baryon fraction ob0 and redshift z (Mpc).")
UDF(comoving_volume, COMOVING_VOLUME, CZ, "Comoving volume (Mpc^3).")
UDF(comoving_volume_between, COMOVING_VOLUME_BETWEEN, CZZ, "Comoving volume between redshifts (Mpc^3).")
UDF(differential_comoving_volume, DIFFERENTIAL_COMOVING_VOLUME, CZ, "Differential comoving volume (Mpc^3/redshift/steradian).")
UDF(power_spectrum_eh98, POWER_SPECTRUM_EH98, C6, "Linear matter power spectrum ((Mpc/h)^3).")
UDF(sigma8_from_amplitude, SIGMA8_FROM_AMPLITUDE, C4, "Rms mass variance in 8 Mpc/h spheres at z=0 (dimensionless).")
UDF(amplitude_from_sigma8, AMPLITUDE_FROM_SIGMA8, C4, "Power spectrum amplitude ((Mpc/h)^(3+n_s)).")
UDF(transfer_eh98, TRANSFER_EH98, B5, "Matter transfer function with baryon wiggles (dimensionless).")
UDF(transfer_eh98_nowiggle, TRANSFER_EH98_NOWIGGLE, B5, "Matter transfer function without baryon wiggles (dimensionless).")
UDF(recombination_redshift_hs96, RECOMBINATION_REDSHIFT_HS96, B2, "Recombination redshift (dimensionless).")
UDF(drag_redshift_eh98, DRAG_REDSHIFT_EH98, B2, "Baryon drag redshift (dimensionless).")
