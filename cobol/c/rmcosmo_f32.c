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
