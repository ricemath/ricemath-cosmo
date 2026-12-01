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
 * Output rule: status 0 writes *out; another status does not.
 * Null rule: a null pointer argument gives status 4.
 * Model rule: each call builds the model from rm_cosmo_params; an invalid
 * model gives RM_COSMO_INVALID_INPUT with the input name.
 * Error record: rm_cosmo_last_error returns the record of the last call of
 * the calling thread.
 * Thread rule: there is no shared state between threads.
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

typedef struct rm_cosmo_error {
    int32_t status;
    char name[28];
    char reason[96];
} rm_cosmo_error;

/* Model values. h0 is in km/s/Mpc. Density parameters are dimensionless. */
int32_t rm_cosmo_model(const rm_cosmo_params *params, rm_cosmo_model_values *out);
int32_t rm_cosmo_model_f32(const rm_cosmo_params_f32 *params, rm_cosmo_model_values_f32 *out);

/* Hubble function. E(z) and 1/E(z) are dimensionless. H(z) is in km/s/Mpc. */
int32_t rm_cosmo_e_function(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_e_function_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_inv_e_function(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_inv_e_function_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_hubble_parameter(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_hubble_parameter_f32(const rm_cosmo_params_f32 *params, float z, float *out);

/* Distances in Mpc. */
int32_t rm_cosmo_comoving_distance(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_comoving_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_luminosity_distance(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_luminosity_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_angular_diameter_distance(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_angular_diameter_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out);

/* Density parameters are dimensionless. The critical density is in kg/m^3. */
int32_t rm_cosmo_omega_matter(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_omega_matter_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_omega_dark_energy(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_omega_dark_energy_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_omega_photon(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_omega_photon_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_omega_neutrino(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_omega_neutrino_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_omega_curvature(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_omega_curvature_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_dark_energy_density_scale(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_dark_energy_density_scale_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_dark_energy_w(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_dark_energy_w_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_critical_density(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_critical_density_f32(const rm_cosmo_params_f32 *params, float z, float *out);

/* Times in Gyr. */
int32_t rm_cosmo_lookback_time(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_lookback_time_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_age(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_age_f32(const rm_cosmo_params_f32 *params, float z, float *out);

/* Transverse distances in Mpc. */
int32_t rm_cosmo_transverse_comoving_distance(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_transverse_comoving_distance_f32(const rm_cosmo_params_f32 *params, float z, float *out);

/* Volumes in Mpc^3. The differential volume is per unit redshift per steradian. */
int32_t rm_cosmo_comoving_volume(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_differential_comoving_volume(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_differential_comoving_volume_f32(const rm_cosmo_params_f32 *params, float z, float *out);

/* Angular scales: the distance modulus in magnitudes, lengths in kpc per arcminute. */
int32_t rm_cosmo_distance_modulus(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_distance_modulus_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_proper_kpc_per_arcmin(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_proper_kpc_per_arcmin_f32(const rm_cosmo_params_f32 *params, float z, float *out);
int32_t rm_cosmo_comoving_kpc_per_arcmin(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_comoving_kpc_per_arcmin_f32(const rm_cosmo_params_f32 *params, float z, float *out);

/* Times in Gyr. */
int32_t rm_cosmo_hubble_time(const rm_cosmo_params *params, double *out);
int32_t rm_cosmo_hubble_time_f32(const rm_cosmo_params_f32 *params, float *out);

/* The Hubble distance in Mpc. */
int32_t rm_cosmo_hubble_distance(const rm_cosmo_params *params, double *out);
int32_t rm_cosmo_hubble_distance_f32(const rm_cosmo_params_f32 *params, float *out);

/* Transverse distances in Mpc. */
int32_t rm_cosmo_comoving_distance_between(const rm_cosmo_params *params, double z1, double z2, double *out);
int32_t rm_cosmo_comoving_distance_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out);
int32_t rm_cosmo_angular_diameter_distance_between(const rm_cosmo_params *params, double z1, double z2, double *out);
int32_t rm_cosmo_angular_diameter_distance_between_f32(const rm_cosmo_params_f32 *params, float z1, float z2, float *out);

/* Inverse functions. The result is a dimensionless redshift. */
int32_t rm_cosmo_redshift_at_comoving_distance(const rm_cosmo_params *params, double value, double *out);
int32_t rm_cosmo_redshift_at_comoving_distance_f32(const rm_cosmo_params_f32 *params, float value, float *out);
int32_t rm_cosmo_redshift_at_luminosity_distance(const rm_cosmo_params *params, double value, double *out);
int32_t rm_cosmo_redshift_at_luminosity_distance_f32(const rm_cosmo_params_f32 *params, float value, float *out);
int32_t rm_cosmo_redshift_at_distance_modulus(const rm_cosmo_params *params, double value, double *out);
int32_t rm_cosmo_redshift_at_distance_modulus_f32(const rm_cosmo_params_f32 *params, float value, float *out);
int32_t rm_cosmo_redshift_at_lookback_time(const rm_cosmo_params *params, double value, double *out);
int32_t rm_cosmo_redshift_at_lookback_time_f32(const rm_cosmo_params_f32 *params, float value, float *out);
int32_t rm_cosmo_redshift_at_age(const rm_cosmo_params *params, double value, double *out);
int32_t rm_cosmo_redshift_at_age_f32(const rm_cosmo_params_f32 *params, float value, float *out);

/* The error record of the calling thread, and static strings. Do not free them. */
int32_t rm_cosmo_last_error(rm_cosmo_error *out);
const char *rm_cosmo_status_name(int32_t status);
const char *rm_cosmo_version(void);

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_COSMO_H */
