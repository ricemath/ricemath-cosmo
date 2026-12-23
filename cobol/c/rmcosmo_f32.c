/* GnuCOBOL calls a C function without its prototype, so C receives a float
 * passed BY VALUE as a double. Each function here takes the float values BY
 * REFERENCE and passes them to the library function by value.
 * An omitted value gives the null pointer code of the header. */
#include "ricemath_cosmo.h"

int32_t rm_cosmo_e_function_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_e_function_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_e_function_f32(params, *z, out, detail);
}

int32_t rm_cosmo_inv_e_function_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_inv_e_function_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_inv_e_function_f32(params, *z, out, detail);
}

int32_t rm_cosmo_hubble_parameter_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_hubble_parameter_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_hubble_parameter_f32(params, *z, out, detail);
}

int32_t rm_cosmo_comoving_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_comoving_distance_f32(params, *z, out, detail);
}

int32_t rm_cosmo_luminosity_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_luminosity_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_luminosity_distance_f32(params, *z, out, detail);
}

int32_t rm_cosmo_angular_diameter_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_angular_diameter_distance_f32(params, *z, out, detail);
}

int32_t rm_cosmo_omega_matter_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_matter_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_omega_matter_f32(params, *z, out, detail);
}

int32_t rm_cosmo_omega_dark_energy_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_dark_energy_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_omega_dark_energy_f32(params, *z, out, detail);
}

int32_t rm_cosmo_omega_photon_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_photon_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_omega_photon_f32(params, *z, out, detail);
}

int32_t rm_cosmo_omega_neutrino_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_neutrino_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_omega_neutrino_f32(params, *z, out, detail);
}

int32_t rm_cosmo_omega_curvature_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_omega_curvature_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_omega_curvature_f32(params, *z, out, detail);
}

int32_t rm_cosmo_dark_energy_density_scale_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_density_scale_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_dark_energy_density_scale_f32(params, *z, out, detail);
}

int32_t rm_cosmo_dark_energy_w_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_dark_energy_w_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_dark_energy_w_f32(params, *z, out, detail);
}

int32_t rm_cosmo_critical_density_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_critical_density_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_critical_density_f32(params, *z, out, detail);
}

int32_t rm_cosmo_lookback_time_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_lookback_time_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_lookback_time_f32(params, *z, out, detail);
}

int32_t rm_cosmo_age_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_age_f32(params, *z, out, detail);
}

int32_t rm_cosmo_transverse_comoving_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transverse_comoving_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_transverse_comoving_distance_f32(params, *z, out, detail);
}

int32_t rm_cosmo_comoving_volume_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_comoving_volume_f32(params, *z, out, detail);
}

int32_t rm_cosmo_differential_comoving_volume_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_differential_comoving_volume_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_differential_comoving_volume_f32(params, *z, out, detail);
}

int32_t rm_cosmo_distance_modulus_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_distance_modulus_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_distance_modulus_f32(params, *z, out, detail);
}

int32_t rm_cosmo_proper_kpc_per_arcmin_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_proper_kpc_per_arcmin_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_proper_kpc_per_arcmin_f32(params, *z, out, detail);
}

int32_t rm_cosmo_comoving_kpc_per_arcmin_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_kpc_per_arcmin_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_comoving_kpc_per_arcmin_f32(params, *z, out, detail);
}

int32_t rm_cosmo_comoving_distance_between_f32_ref(const rm_cosmo_params_f32 *params, const float *z1, const float *z2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_distance_between_f32_ref(const rm_cosmo_params_f32 *params, const float *z1, const float *z2, float *out, rm_cosmo_error_detail *detail) {
    if (z1 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (z2 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    return rm_cosmo_comoving_distance_between_f32(params, *z1, *z2, out, detail);
}

int32_t rm_cosmo_angular_diameter_distance_between_f32_ref(const rm_cosmo_params_f32 *params, const float *z1, const float *z2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_angular_diameter_distance_between_f32_ref(const rm_cosmo_params_f32 *params, const float *z1, const float *z2, float *out, rm_cosmo_error_detail *detail) {
    if (z1 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (z2 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    return rm_cosmo_angular_diameter_distance_between_f32(params, *z1, *z2, out, detail);
}

int32_t rm_cosmo_redshift_at_comoving_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_comoving_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail) {
    if (value == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_redshift_at_comoving_distance_f32(params, *value, out, detail);
}

int32_t rm_cosmo_redshift_at_luminosity_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_luminosity_distance_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail) {
    if (value == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_redshift_at_luminosity_distance_f32(params, *value, out, detail);
}

int32_t rm_cosmo_redshift_at_distance_modulus_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_distance_modulus_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail) {
    if (value == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_redshift_at_distance_modulus_f32(params, *value, out, detail);
}

int32_t rm_cosmo_redshift_at_lookback_time_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_lookback_time_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail) {
    if (value == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_redshift_at_lookback_time_f32(params, *value, out, detail);
}

int32_t rm_cosmo_redshift_at_age_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_redshift_at_age_f32_ref(const rm_cosmo_params_f32 *params, const float *value, float *out, rm_cosmo_error_detail *detail) {
    if (value == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_redshift_at_age_f32(params, *value, out, detail);
}

int32_t rm_cosmo_growth_factor_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_factor_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_growth_factor_f32(params, *z, out, detail);
}

int32_t rm_cosmo_growth_rate_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_growth_rate_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_growth_rate_f32(params, *z, out, detail);
}

int32_t rm_cosmo_particle_horizon_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_particle_horizon_f32_ref(const rm_cosmo_params_f32 *params, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_particle_horizon_f32(params, *z, out, detail);
}

int32_t rm_cosmo_sound_horizon_f32_ref(const rm_cosmo_params_f32 *params, const float *ob0, const float *z, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sound_horizon_f32_ref(const rm_cosmo_params_f32 *params, const float *ob0, const float *z, float *out, rm_cosmo_error_detail *detail) {
    if (ob0 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    return rm_cosmo_sound_horizon_f32(params, *ob0, *z, out, detail);
}

int32_t rm_cosmo_comoving_volume_between_f32_ref(const rm_cosmo_params_f32 *params, const float *z1, const float *z2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_comoving_volume_between_f32_ref(const rm_cosmo_params_f32 *params, const float *z1, const float *z2, float *out, rm_cosmo_error_detail *detail) {
    if (z1 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (z2 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    return rm_cosmo_comoving_volume_between_f32(params, *z1, *z2, out, detail);
}

int32_t rm_cosmo_power_spectrum_eh98_f32_ref(const rm_cosmo_params_f32 *params, const float *k, const float *z, const float *n_s, const float *amplitude, const float *omega_b, const float *t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_power_spectrum_eh98_f32_ref(const rm_cosmo_params_f32 *params, const float *k, const float *z, const float *n_s, const float *amplitude, const float *omega_b, const float *t_cmb, float *out, rm_cosmo_error_detail *detail) {
    if (k == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (z == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    if (n_s == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 4;
    }
    if (amplitude == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 5;
    }
    if (omega_b == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 6;
    }
    if (t_cmb == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 7;
    }
    return rm_cosmo_power_spectrum_eh98_f32(params, *k, *z, *n_s, *amplitude, *omega_b, *t_cmb, out, detail);
}

int32_t rm_cosmo_sigma8_from_amplitude_f32_ref(const rm_cosmo_params_f32 *params, const float *n_s, const float *amplitude, const float *omega_b, const float *t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_sigma8_from_amplitude_f32_ref(const rm_cosmo_params_f32 *params, const float *n_s, const float *amplitude, const float *omega_b, const float *t_cmb, float *out, rm_cosmo_error_detail *detail) {
    if (n_s == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (amplitude == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    if (omega_b == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 4;
    }
    if (t_cmb == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 5;
    }
    return rm_cosmo_sigma8_from_amplitude_f32(params, *n_s, *amplitude, *omega_b, *t_cmb, out, detail);
}

int32_t rm_cosmo_amplitude_from_sigma8_f32_ref(const rm_cosmo_params_f32 *params, const float *n_s, const float *sigma8, const float *omega_b, const float *t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_amplitude_from_sigma8_f32_ref(const rm_cosmo_params_f32 *params, const float *n_s, const float *sigma8, const float *omega_b, const float *t_cmb, float *out, rm_cosmo_error_detail *detail) {
    if (n_s == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (sigma8 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    if (omega_b == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 4;
    }
    if (t_cmb == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 5;
    }
    return rm_cosmo_amplitude_from_sigma8_f32(params, *n_s, *sigma8, *omega_b, *t_cmb, out, detail);
}

int32_t rm_cosmo_transfer_eh98_f32_ref(const float *k, const float *omega_m, const float *omega_b, const float *h, const float *t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_f32_ref(const float *k, const float *omega_m, const float *omega_b, const float *h, const float *t_cmb, float *out, rm_cosmo_error_detail *detail) {
    if (k == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 1;
    }
    if (omega_m == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (omega_b == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    if (h == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 4;
    }
    if (t_cmb == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 5;
    }
    return rm_cosmo_transfer_eh98_f32(*k, *omega_m, *omega_b, *h, *t_cmb, out, detail);
}

int32_t rm_cosmo_transfer_eh98_nowiggle_f32_ref(const float *k, const float *omega_m, const float *omega_b, const float *h, const float *t_cmb, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_transfer_eh98_nowiggle_f32_ref(const float *k, const float *omega_m, const float *omega_b, const float *h, const float *t_cmb, float *out, rm_cosmo_error_detail *detail) {
    if (k == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 1;
    }
    if (omega_m == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    if (omega_b == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 3;
    }
    if (h == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 4;
    }
    if (t_cmb == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 5;
    }
    return rm_cosmo_transfer_eh98_nowiggle_f32(*k, *omega_m, *omega_b, *h, *t_cmb, out, detail);
}

int32_t rm_cosmo_recombination_redshift_hs96_f32_ref(const float *baryon_h2, const float *matter_h2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_recombination_redshift_hs96_f32_ref(const float *baryon_h2, const float *matter_h2, float *out, rm_cosmo_error_detail *detail) {
    if (baryon_h2 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 1;
    }
    if (matter_h2 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_recombination_redshift_hs96_f32(*baryon_h2, *matter_h2, out, detail);
}

int32_t rm_cosmo_drag_redshift_eh98_f32_ref(const float *baryon_h2, const float *matter_h2, float *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_drag_redshift_eh98_f32_ref(const float *baryon_h2, const float *matter_h2, float *out, rm_cosmo_error_detail *detail) {
    if (baryon_h2 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 1;
    }
    if (matter_h2 == NULL) {
        return RM_COSMO_NULL_POINTER + 256 * 2;
    }
    return rm_cosmo_drag_redshift_eh98_f32(*baryon_h2, *matter_h2, out, detail);
}
