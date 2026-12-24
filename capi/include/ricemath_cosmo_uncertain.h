#ifndef RICEMATH_COSMO_UNCERTAIN_H
#define RICEMATH_COSMO_UNCERTAIN_H

/* Optional C interface for callers who want an uncertainty with each value.
 * It includes the plain header, which is unchanged. */
#include "ricemath_cosmo.h"

#ifdef __cplusplus
extern "C" {
#endif

/* Shared measured types. Each type has its own guard, and the guard name is defined inside
 * the guard, so a header of another library can define the same type in either order. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

/*
 * Note encoding (field `note` of rm_measured_out and rm_measured_out_f32):
 *   0                          nothing to report.
 *   kind + 256 * (input + 1)   a note about the input at zero-based position `input`
 *                              (the same position rule as the error code of the plain header).
 *   kind alone                 a note at a seam with no named input.
 * Kind 1 is near_limit: the result is valid but an input is near a limit of the method.
 * Kind 2 is unavailable: the value or its uncertainty is not available; value and std_dev
 * are NaN.
 * A call that gives a note returns status 0. The caller MUST inspect `note` after each
 * call: status 0 alone does not say that the result is free of notes.
 * New error kinds of this interface take fresh numbers, above 6; the numbers of the plain
 * header keep their meaning.
 */
#define RM_COSMO_NOTE_NEAR_LIMIT 1
#define RM_COSMO_NOTE_UNAVAILABLE 2

/* Static text for a note. The pointer is valid for the life of the program, is never null
 * and must not be freed. An unknown note gives "unknown note". Any thread may call it. */
const char *rm_cosmo_note_text(int32_t note);

/*
 * Correlated propagation (the _propagate functions). Each takes the real inputs of the plain
 * function in plain argument order, as one array `value` of n numbers, with a matching array
 * `std_dev` and an optional n x n correlation matrix `corr` in row-major order (NULL means
 * independent inputs). A function with a model gives the seven real fields of the model first
 * (h0, om0, ode0, t_cmb0, n_eff, w0, wa); `params` gives only the codes `kind` and
 * `dark_energy`, and its real fields are not read. The other arguments follow in plain order:
 * z; z1, z2; value; ob0, z; or k, z, n_s, amplitude, omega_b, t_cmb; and so on (see the page of
 * each function). A std_dev of 0 marks an exact input; its partial derivative is still given.
 * Results: `*out_value` is the plain result, bit for bit; `*out_std_dev` is the deviation;
 * `*out_note` is a note (see above); `out_grad`, when not NULL, receives n partial derivatives
 * (one output, so the row-major output-by-input order is the input order).
 * Status 0 writes all results. Any other status leaves every result buffer unchanged:
 *   plain errors of the plain function (codes 1 to 6, with the same detail),
 *   7 RM_COSMO_BAD_STD_DEV      a std_dev is negative, infinite or NaN (field "std_dev"),
 *   8 RM_COSMO_BAD_CORRELATION  corr is not a valid correlation matrix (field "corr"),
 *   9 RM_COSMO_UNAVAILABLE      no valid output (a jump at a seam, or no finite derivative).
 * Positions in codes count the arguments of the _propagate function, including params.
 */
#define RM_COSMO_BAD_STD_DEV 7
#define RM_COSMO_BAD_CORRELATION 8
#define RM_COSMO_UNAVAILABLE 9

int32_t rm_cosmo_omega_matter_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_matter_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_time_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_time_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_distance_propagate(const rm_cosmo_params *params, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_distance_propagate_f32(const rm_cosmo_params_f32 *params, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_cosmo_error_detail *detail);

/*
 * Measured calls (the _u and _f32_u functions). Each is the plain function with every real input
 * replaced by a measured number {value, std_dev}, in the same order. A function with a model takes
 * rm_cosmo_params_u (or rm_cosmo_params_f32_u): the seven real fields are measured, and kind and
 * dark_energy are codes as in the plain header. The result is one rm_measured_out (or
 * rm_measured_out_f32) with the plain result bit for bit as `value`, its deviation and a note.
 * Inputs are independent. A deviation of 0 marks an exact input. The detail pointer comes last, as
 * in the plain header. On any status other than 0, `*out` is unchanged. Errors are those of the
 * plain call (codes 1 to 6, the same detail), and 7 RM_COSMO_BAD_STD_DEV (field "std_dev") or 9
 * RM_COSMO_UNAVAILABLE as for the _propagate functions. A note (see above) comes with status 0:
 * check `out->note` after each call. Deviations have the unit of the value; for a temperature,
 * t_cmb0 and its deviation are in K, a difference of temperatures in K.
 */
typedef struct rm_cosmo_params_u {
    rm_measured h0;
    rm_measured om0;
    rm_measured ode0;
    rm_measured t_cmb0;
    rm_measured n_eff;
    rm_measured w0;
    rm_measured wa;
    int32_t kind;
    int32_t dark_energy;
} rm_cosmo_params_u;

typedef struct rm_cosmo_params_f32_u {
    rm_measured_f32 h0;
    rm_measured_f32 om0;
    rm_measured_f32 ode0;
    rm_measured_f32 t_cmb0;
    rm_measured_f32 n_eff;
    rm_measured_f32 w0;
    rm_measured_f32 wa;
    int32_t kind;
    int32_t dark_energy;
} rm_cosmo_params_f32_u;

int32_t rm_cosmo_omega_matter_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_matter_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_u(const rm_cosmo_params_u *params, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_u(const rm_cosmo_params_u *params, rm_measured value, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 value, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_u(const rm_cosmo_params_u *params, rm_measured value, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 value, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_u(const rm_cosmo_params_u *params, rm_measured value, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 value, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_u(const rm_cosmo_params_u *params, rm_measured value, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 value, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_u(const rm_cosmo_params_u *params, rm_measured value, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 value, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_u(const rm_cosmo_params_u *params, rm_measured z1, rm_measured z2, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z1, rm_measured_f32 z2, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_u(const rm_cosmo_params_u *params, rm_measured z1, rm_measured z2, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z1, rm_measured_f32 z2, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_u(const rm_cosmo_params_u *params, rm_measured z1, rm_measured z2, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 z1, rm_measured_f32 z2, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_u(const rm_cosmo_params_u *params, rm_measured ob0, rm_measured z, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 ob0, rm_measured_f32 z, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_u(const rm_cosmo_params_u *params, rm_measured k, rm_measured z, rm_measured n_s, rm_measured amplitude, rm_measured omega_b, rm_measured t_cmb, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 k, rm_measured_f32 z, rm_measured_f32 n_s, rm_measured_f32 amplitude, rm_measured_f32 omega_b, rm_measured_f32 t_cmb, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_u(const rm_cosmo_params_u *params, rm_measured n_s, rm_measured amplitude, rm_measured omega_b, rm_measured t_cmb, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 n_s, rm_measured_f32 amplitude, rm_measured_f32 omega_b, rm_measured_f32 t_cmb, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_u(const rm_cosmo_params_u *params, rm_measured n_s, rm_measured sigma8, rm_measured omega_b, rm_measured t_cmb, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_f32 n_s, rm_measured_f32 sigma8, rm_measured_f32 omega_b, rm_measured_f32 t_cmb, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_u(rm_measured k, rm_measured omega_m, rm_measured omega_b, rm_measured h, rm_measured t_cmb, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_f32_u(rm_measured_f32 k, rm_measured_f32 omega_m, rm_measured_f32 omega_b, rm_measured_f32 h, rm_measured_f32 t_cmb, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_u(rm_measured k, rm_measured omega_m, rm_measured omega_b, rm_measured h, rm_measured t_cmb, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_f32_u(rm_measured_f32 k, rm_measured_f32 omega_m, rm_measured_f32 omega_b, rm_measured_f32 h, rm_measured_f32 t_cmb, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_u(rm_measured baryon_h2, rm_measured matter_h2, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_f32_u(rm_measured_f32 baryon_h2, rm_measured_f32 matter_h2, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_u(rm_measured baryon_h2, rm_measured matter_h2, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_f32_u(rm_measured_f32 baryon_h2, rm_measured_f32 matter_h2, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_time_u(const rm_cosmo_params_u *params, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_time_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_distance_u(const rm_cosmo_params_u *params, rm_measured_out *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_distance_f32_u(const rm_cosmo_params_f32_u *params, rm_measured_out_f32 *out, rm_cosmo_error_detail *detail);

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_COSMO_UNCERTAIN_H */
