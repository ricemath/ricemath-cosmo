#ifndef RICEMATH_COSMO_H
#define RICEMATH_COSMO_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Status table:
 *   0 RM_COSMO_OK              the call succeeded
 *   1 RM_COSMO_INVALID_INPUT   an input is not valid
 *   2 RM_COSMO_NO_VALUE        the quantity has no value there
 *   3 RM_COSMO_NO_CONVERGENCE  an iteration did not converge
 *   4 RM_COSMO_NULL_POINTER    a pointer argument is null
 *   5 RM_COSMO_PANIC           the library panicked
 *   6 RM_COSMO_UNKNOWN_ERROR   an error this version does not know
 *
 * Kind codes: 0 flat (RM_COSMO_KIND_FLAT), 1 curved (RM_COSMO_KIND_CURVED).
 * Dark energy codes: 0 lambda (RM_COSMO_DE_LAMBDA), 1 constant w
 * (RM_COSMO_DE_CONSTANT_W, the value is w0), 2 w0 and wa (RM_COSMO_DE_W0WA).
 *
 * Units: the Hubble constant in km/s/Mpc, distances in Mpc, times in Gyr,
 * densities in kg/m^3, temperature in K, volume in Mpc^3.
 *
 * Code rule: success is 0; an error is kind + 256 * (position + 1).
 * Position is zero-based among ALL C arguments, including output pointers.
 * With no applicable argument the position part is 0 (the code is kind).
 * Model, hubble_time, hubble_distance: params 0, out 1.
 * One redshift: params 0, z 1, out 2; inverse: params 0, value 1, out 2.
 * Between redshifts: params 0, z1 1, z2 2, out 3. Same for f32.
 * Aliases: kind, dark_energy, h0, om0, ode0, t_cmb0, n_eff, w, w0 and wa
 * refer to params. Other names absent from the argument list have no position.
 * Output rule: code 0 writes *out; another code does not.
 * Null rule: kind 4 with the pointer position; params is checked before out.
 * Panic: code 5. Unknown core error: code 6.
 * The code does not carry a params field name or reason text.
 * Thread rule: no state; a code can be decoded on any thread.
 * Returned strings are static and must not be freed.
 */

#define RM_COSMO_OK 0
#define RM_COSMO_INVALID_INPUT 1
#define RM_COSMO_NO_VALUE 2
#define RM_COSMO_NO_CONVERGENCE 3
#define RM_COSMO_NULL_POINTER 4
#define RM_COSMO_PANIC 5
#define RM_COSMO_UNKNOWN_ERROR 6

#define RM_COSMO_KIND_FLAT 0
#define RM_COSMO_KIND_CURVED 1

#define RM_COSMO_DE_LAMBDA 0
#define RM_COSMO_DE_CONSTANT_W 1
#define RM_COSMO_DE_W0WA 2

#define RM_COSMO_DETAIL_EXPECTED 1
#define RM_COSMO_DETAIL_FOUND 2
#define RM_COSMO_DETAIL_INDEX 4
#define RM_COSMO_DETAIL_EXPECTED_VALUE 8
#define RM_COSMO_DETAIL_FOUND_VALUE 16

typedef struct rm_cosmo_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_cosmo_error_detail;

/* Exact inputs for the generated number forms. A zero denominator is invalid. */
typedef struct rm_ratio {
    int64_t num;
    int64_t den;
} rm_ratio;

typedef struct rm_cosmo_params {
    double h0;
    double om0;
    double ode0;
    double t_cmb0;
    double n_eff;
    double w0;
    double wa;
    int32_t kind;
    int32_t dark_energy;
} rm_cosmo_params;

typedef struct rm_cosmo_params_f32 {
    float h0;
    float om0;
    float ode0;
    float t_cmb0;
    float n_eff;
    float w0;
    float wa;
    int32_t kind;
    int32_t dark_energy;
} rm_cosmo_params_f32;

typedef struct rm_cosmo_model_values {
    double h0;
    double om0;
    double ode0;
    double ogamma0;
    double onu0;
    double or0;
    double ok0;
    int32_t flat;
} rm_cosmo_model_values;

typedef struct rm_cosmo_model_values_f32 {
    float h0;
    float om0;
    float ode0;
    float ogamma0;
    float onu0;
    float or0;
    float ok0;
    int32_t flat;
} rm_cosmo_model_values_f32;

/* Model values. h0 is in km/s/Mpc. Density parameters are dimensionless. */
int32_t rm_cosmo_model(const rm_cosmo_params *params, rm_cosmo_model_values *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_model_f32(const rm_cosmo_params_f32 *params, rm_cosmo_model_values_f32 *out, rm_cosmo_error_detail *detail);

/* Hubble function. E(z) and 1/E(z) are dimensionless. H(z) is in km/s/Mpc. */
int32_t rm_cosmo_e_function(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Distances in Mpc. */
int32_t rm_cosmo_comoving_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Density parameters are dimensionless. The critical density is in kg/m^3. */
int32_t rm_cosmo_omega_matter(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_matter_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Times in Gyr. */
int32_t rm_cosmo_lookback_time(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Transverse distances in Mpc. */
int32_t rm_cosmo_transverse_comoving_distance(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Volumes in Mpc^3. The differential volume is per unit redshift per steradian. */
int32_t rm_cosmo_comoving_volume(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Angular scales: the distance modulus in magnitudes, lengths in kpc per arcminute. */
int32_t rm_cosmo_distance_modulus(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Times in Gyr. */
int32_t rm_cosmo_hubble_time(const rm_cosmo_params *params, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_time_f32(const rm_cosmo_params_f32 *params, float *out, rm_cosmo_error_detail *detail);

/* The Hubble distance in Mpc. */
int32_t rm_cosmo_hubble_distance(const rm_cosmo_params *params, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_distance_f32(const rm_cosmo_params_f32 *params, float *out, rm_cosmo_error_detail *detail);

/* Transverse distances in Mpc. */
int32_t rm_cosmo_comoving_distance_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);

/* Inverse functions. The result is a dimensionless redshift. */
int32_t rm_cosmo_redshift_at_comoving_distance(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age(const rm_cosmo_params *params, double value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_f32(const rm_cosmo_params_f32 *params, float value, float *out, rm_cosmo_error_detail *detail);

/* Decode a code on any thread. Static strings must not be freed. */
int32_t rm_cosmo_error_kind(int32_t code);
const char *rm_cosmo_error_kind_name(int32_t code);
const char *rm_cosmo_status_name(int32_t status);
const char *rm_cosmo_version(void);

/* Dimensionless growth; Lambda, no radiation and positive matter. */
int32_t rm_cosmo_growth_factor(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);

/* Horizons in Mpc, and the comoving volume between two redshifts in Mpc^3. */
int32_t rm_cosmo_particle_horizon(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon(const rm_cosmo_params *params, double ob0, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_f32(const rm_cosmo_params_f32 *params, float ob0, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);

/* Structure: power in (Mpc/h)^3 with k in h/Mpc, amplitude in (Mpc/h)^(3+n_s), sigma8 and transfer
   dimensionless, t_cmb in K. Recombination and drag redshift take physical densities Omega h^2. */
int32_t rm_cosmo_power_spectrum_eh98(const rm_cosmo_params *params, double k, double z, double n_s, double amplitude, double omega_b, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_f32(const rm_cosmo_params_f32 *params, float k, float z, float n_s, float amplitude, float omega_b, float t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude(const rm_cosmo_params *params, double n_s, double amplitude, double omega_b, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_f32(const rm_cosmo_params_f32 *params, float n_s, float amplitude, float omega_b, float t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8(const rm_cosmo_params *params, double n_s, double sigma8, double omega_b, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_f32(const rm_cosmo_params_f32 *params, float n_s, float sigma8, float omega_b, float t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98(double k, double omega_m, double omega_b, double h, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_f32(float k, float omega_m, float omega_b, float h, float t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle(double k, double omega_m, double omega_b, double h, double t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_f32(float k, float omega_m, float omega_b, float h, float t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96(double baryon_h2, double matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_f32(float baryon_h2, float matter_h2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98(double baryon_h2, double matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_f32(float baryon_h2, float matter_h2, float *out, rm_cosmo_error_detail *detail);

/* Sets and halos. Model functions: scale in kpc per arcsecond, time in Gyr, survey volume in Mpc^3
   (area in square degrees), overdensity relative to critical, radius in kpc, mass in solar masses.
   Luminosity and flux functions have no _f32 form. */
int32_t rm_cosmo_proper_kpc_per_arcsec(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcsec_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_between(const rm_cosmo_params *params, double z1, double z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_survey_comoving_volume(const rm_cosmo_params *params, double z1, double z2, double area_deg2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_survey_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float area_deg2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_virial_overdensity_bn98(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_virial_overdensity_bn98_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_radius_kpc(const rm_cosmo_params *params, double z, double mass_msun, double overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_radius_kpc_f32(const rm_cosmo_params_f32 *params, float z, float mass_msun, float overdensity, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_mass_msun(const rm_cosmo_params *params, double z, double radius_kpc, double overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_mass_msun_f32(const rm_cosmo_params_f32 *params, float z, float radius_kpc, float overdensity, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_erg_s(const rm_cosmo_params *params, double z, double flux_erg_s_cm2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_flux_erg_s_cm2(const rm_cosmo_params *params, double z, double luminosity_erg_s, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_band_luminosity_erg_s(const rm_cosmo_params *params, double z, double flux_erg_s_cm2, double photon_index, double *out, rm_cosmo_error_detail *detail);

/* NFW profile: mass in solar masses, radii in kpc, density in solar masses per kpc^3, speed in km/s,
   potential in km^2/s^2. Concentration is dimensionless. */
int32_t rm_cosmo_nfw_density_msun_kpc3(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_density_msun_kpc3_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_enclosed_mass_msun(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_enclosed_mass_msun_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_circular_velocity_km_s(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_circular_velocity_km_s_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_potential_km2_s2(double mass_msun, double radius_kpc, double concentration, double r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_potential_km2_s2_f32(float mass_msun, float radius_kpc, float concentration, float r_kpc, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_convert_concentration(double concentration, double overdensity_from, double overdensity_to, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_convert_concentration_f32(float concentration, float overdensity_from, float overdensity_to, float *out, rm_cosmo_error_detail *detail);

/* Halo relations by key (zero-terminated UTF-8). An unknown key gives RM_COSMO_INVALID_INPUT. */
int32_t rm_cosmo_halo_concentration(const char *key, double mass_msun_per_h, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_concentration_f32(const char *key, float mass_msun_per_h, float z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_multiplicity(const char *key, double sigma, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_multiplicity_f32(const char *key, float sigma, float z, float *out, rm_cosmo_error_detail *detail);

/* Named parameter sets. A missing optional value is NaN. */
typedef struct { double value, err_plus, err_minus; } rm_cosmo_set_number;
typedef struct {
    rm_cosmo_set_number h0, om0, ode0, ob_h2, oc_h2, n_s, sigma8;
    double t_cmb0, n_eff, sum_m_nu_ev, ob0;
} rm_cosmo_set_values;
size_t rm_cosmo_set_count(void);
int32_t rm_cosmo_set_key(size_t index, char *buffer, size_t capacity);
int32_t rm_cosmo_set_values_of(const char *key, rm_cosmo_set_values *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_set_params(const char *key, int32_t use_radiation, rm_cosmo_params *out, rm_cosmo_error_detail *detail);


/*
 * Settings: an opaque block of the caller. Ask for the size and the alignment, give memory,
 * and call rm_cosmo_settings_default before any other call. A key is a name of the settings
 * (for example "h0", "parameters.om0", "w0"); a key with the suffix _sd is the standard deviation.
 * On a config error the status is RM_COSMO_INVALID_INPUT and the detail has the line (index),
 * the first byte (expected) and the byte after the last byte (found) of the text; nothing changes.
 * C reads no file and no variable: read them in the caller and give the text.
 */
typedef struct rm_cosmo_key_info {
    int32_t has_default;
    double default_value, min, max;
    int32_t min_open;
    char key[48], unit[32], default_name[64], citation[160], locator[64], text[192];
} rm_cosmo_key_info;
size_t rm_cosmo_settings_size(void);
size_t rm_cosmo_settings_align(void);
int32_t rm_cosmo_settings_default(void *settings);
int32_t rm_cosmo_settings_get(void *settings, const char *key, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_set(void *settings, const char *key, double value, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_set_with_sd(void *settings, const char *key, double value, double std_dev, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_set_named(void *settings, const char *key, const char *name, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_apply_yaml(void *settings, const char *text, size_t *applied, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_apply_env_text(void *settings, const char *text, size_t *applied, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_apply_env_var(void *settings, const char *name, const char *value, int32_t *applied, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_yaml(void *settings, char *buffer, size_t capacity, size_t *needed, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_fingerprint(void *settings, uint64_t *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_validate(void *settings, rm_cosmo_error_detail *detail);
size_t rm_cosmo_settings_info_count(void);
int32_t rm_cosmo_settings_info(size_t index, rm_cosmo_key_info *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_cosmology(void *settings, rm_cosmo_params *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_comoving_distance(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_luminosity_distance(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_angular_diameter_distance(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_distance_modulus(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_lookback_time(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_age(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_proper_kpc_per_arcsec(void *settings, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_luminosity_erg_s(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_radius_kpc(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_mass_msun(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_concentration(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_multiplicity(void *settings, double x, double y, double *out, rm_cosmo_error_detail *detail);

/* number-forms:begin */
/* @generated by tools/gen_c_number_forms.py */
int32_t rm_cosmo_omega_matter_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_matter_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_erg_s_f32(const rm_cosmo_params * params, float z, float flux_erg_s_cm2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_erg_s_ratio(const rm_cosmo_params * params, rm_ratio z, rm_ratio flux_erg_s_cm2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_erg_s_i64(const rm_cosmo_params * params, int64_t z, int64_t flux_erg_s_cm2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_flux_erg_s_cm2_f32(const rm_cosmo_params * params, float z, float luminosity_erg_s, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_flux_erg_s_cm2_ratio(const rm_cosmo_params * params, rm_ratio z, rm_ratio luminosity_erg_s, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_flux_erg_s_cm2_i64(const rm_cosmo_params * params, int64_t z, int64_t luminosity_erg_s, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_band_luminosity_erg_s_f32(const rm_cosmo_params * params, float z, float flux_erg_s_cm2, float photon_index, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_band_luminosity_erg_s_ratio(const rm_cosmo_params * params, rm_ratio z, rm_ratio flux_erg_s_cm2, rm_ratio photon_index, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_band_luminosity_erg_s_i64(const rm_cosmo_params * params, int64_t z, int64_t flux_erg_s_cm2, int64_t photon_index, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_virial_overdensity_bn98_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_virial_overdensity_bn98_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_radius_kpc_ratio(const rm_cosmo_params * params, rm_ratio z, rm_ratio mass_msun, rm_ratio overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_radius_kpc_i64(const rm_cosmo_params * params, int64_t z, int64_t mass_msun, int64_t overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_mass_msun_ratio(const rm_cosmo_params * params, rm_ratio z, rm_ratio radius_kpc, rm_ratio overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_mass_msun_i64(const rm_cosmo_params * params, int64_t z, int64_t radius_kpc, int64_t overdensity, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_density_msun_kpc3_ratio(rm_ratio mass_msun, rm_ratio radius_kpc, rm_ratio concentration, rm_ratio r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_density_msun_kpc3_i64(int64_t mass_msun, int64_t radius_kpc, int64_t concentration, int64_t r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_enclosed_mass_msun_ratio(rm_ratio mass_msun, rm_ratio radius_kpc, rm_ratio concentration, rm_ratio r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_enclosed_mass_msun_i64(int64_t mass_msun, int64_t radius_kpc, int64_t concentration, int64_t r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_circular_velocity_km_s_ratio(rm_ratio mass_msun, rm_ratio radius_kpc, rm_ratio concentration, rm_ratio r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_circular_velocity_km_s_i64(int64_t mass_msun, int64_t radius_kpc, int64_t concentration, int64_t r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_potential_km2_s2_ratio(rm_ratio mass_msun, rm_ratio radius_kpc, rm_ratio concentration, rm_ratio r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_potential_km2_s2_i64(int64_t mass_msun, int64_t radius_kpc, int64_t concentration, int64_t r_kpc, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_convert_concentration_ratio(rm_ratio concentration, rm_ratio overdensity_from, rm_ratio overdensity_to, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_nfw_convert_concentration_i64(int64_t concentration, int64_t overdensity_from, int64_t overdensity_to, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_concentration_ratio(const char * key, rm_ratio mass_msun_per_h, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_concentration_i64(const char * key, int64_t mass_msun_per_h, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_multiplicity_ratio(const char * key, rm_ratio sigma, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_halo_multiplicity_i64(const char * key, int64_t sigma, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_ratio(const rm_cosmo_params * params, rm_ratio value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_i64(const rm_cosmo_params * params, int64_t value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_ratio(const rm_cosmo_params * params, rm_ratio value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_i64(const rm_cosmo_params * params, int64_t value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_ratio(const rm_cosmo_params * params, rm_ratio value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_i64(const rm_cosmo_params * params, int64_t value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_ratio(const rm_cosmo_params * params, rm_ratio value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_i64(const rm_cosmo_params * params, int64_t value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_ratio(const rm_cosmo_params * params, rm_ratio value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_i64(const rm_cosmo_params * params, int64_t value, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_ratio(const rm_cosmo_params * params, rm_ratio k, rm_ratio z, rm_ratio n_s, rm_ratio amplitude, rm_ratio omega_b, rm_ratio t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_i64(const rm_cosmo_params * params, int64_t k, int64_t z, int64_t n_s, int64_t amplitude, int64_t omega_b, int64_t t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_ratio(const rm_cosmo_params * params, rm_ratio n_s, rm_ratio amplitude, rm_ratio omega_b, rm_ratio t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_i64(const rm_cosmo_params * params, int64_t n_s, int64_t amplitude, int64_t omega_b, int64_t t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_ratio(const rm_cosmo_params * params, rm_ratio n_s, rm_ratio sigma8, rm_ratio omega_b, rm_ratio t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_i64(const rm_cosmo_params * params, int64_t n_s, int64_t sigma8, int64_t omega_b, int64_t t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_ratio(rm_ratio baryon_h2, rm_ratio matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_i64(int64_t baryon_h2, int64_t matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_ratio(rm_ratio baryon_h2, rm_ratio matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_i64(int64_t baryon_h2, int64_t matter_h2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcsec_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcsec_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_luminosity_erg_s_f32(void * settings, float x, float y, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_luminosity_erg_s_ratio(void * settings, rm_ratio x, rm_ratio y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_luminosity_erg_s_i64(void * settings, int64_t x, int64_t y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_radius_kpc_f32(void * settings, float x, float y, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_radius_kpc_ratio(void * settings, rm_ratio x, rm_ratio y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_radius_kpc_i64(void * settings, int64_t x, int64_t y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_mass_msun_f32(void * settings, float x, float y, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_mass_msun_ratio(void * settings, rm_ratio x, rm_ratio y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_mass_msun_i64(void * settings, int64_t x, int64_t y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_concentration_f32(void * settings, float x, float y, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_concentration_ratio(void * settings, rm_ratio x, rm_ratio y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_concentration_i64(void * settings, int64_t x, int64_t y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_multiplicity_f32(void * settings, float x, float y, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_multiplicity_ratio(void * settings, rm_ratio x, rm_ratio y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_settings_halo_multiplicity_i64(void * settings, int64_t x, int64_t y, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_between_ratio(const rm_cosmo_params * params, rm_ratio z1, rm_ratio z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_between_i64(const rm_cosmo_params * params, int64_t z1, int64_t z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_ratio(rm_ratio k, rm_ratio omega_m, rm_ratio omega_b, rm_ratio h, rm_ratio t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_i64(int64_t k, int64_t omega_m, int64_t omega_b, int64_t h, int64_t t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_ratio(rm_ratio k, rm_ratio omega_m, rm_ratio omega_b, rm_ratio h, rm_ratio t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_i64(int64_t k, int64_t omega_m, int64_t omega_b, int64_t h, int64_t t_cmb, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_ratio(const rm_cosmo_params * params, rm_ratio z1, rm_ratio z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_i64(const rm_cosmo_params * params, int64_t z1, int64_t z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_ratio(const rm_cosmo_params * params, rm_ratio z1, rm_ratio z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_i64(const rm_cosmo_params * params, int64_t z1, int64_t z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_ratio(const rm_cosmo_params * params, rm_ratio ob0, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_i64(const rm_cosmo_params * params, int64_t ob0, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_survey_comoving_volume_ratio(const rm_cosmo_params * params, rm_ratio z1, rm_ratio z2, rm_ratio area_deg2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_survey_comoving_volume_i64(const rm_cosmo_params * params, int64_t z1, int64_t z2, int64_t area_deg2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_ratio(const rm_cosmo_params * params, rm_ratio z1, rm_ratio z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_i64(const rm_cosmo_params * params, int64_t z1, int64_t z2, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_ratio(const rm_cosmo_params * params, rm_ratio z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_i64(const rm_cosmo_params * params, int64_t z, double *out, rm_cosmo_error_detail *detail);
/* number-forms:end */

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_COSMO_H */
