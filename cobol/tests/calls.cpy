    EVALUATE c-name
        WHEN "rm_cosmo_model"
            CALL "rm_cosmo_model"
                USING RM-COSMO-PARAMS RM-COSMO-MODEL-VALUES
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_model_f32"
            CALL "rm_cosmo_model_f32"
                USING RM-COSMO-PARAMS-F32 RM-COSMO-MODEL-VALUES-F32
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_e_function"
            CALL "rm_cosmo_e_function"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_e_function_f32"
            CALL "rm_cosmo_e_function_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_inv_e_function"
            CALL "rm_cosmo_inv_e_function"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_inv_e_function_f32"
            CALL "rm_cosmo_inv_e_function_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_hubble_parameter"
            CALL "rm_cosmo_hubble_parameter"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_hubble_parameter_f32"
            CALL "rm_cosmo_hubble_parameter_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_distance"
            CALL "rm_cosmo_comoving_distance"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_distance_f32"
            CALL "rm_cosmo_comoving_distance_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_luminosity_distance"
            CALL "rm_cosmo_luminosity_distance"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_luminosity_distance_f32"
            CALL "rm_cosmo_luminosity_distance_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_angular_diameter_distance"
            CALL "rm_cosmo_angular_diameter_distance"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_angular_diameter_distance_f32"
            CALL "rm_cosmo_angular_diameter_distance_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_matter"
            CALL "rm_cosmo_omega_matter"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_matter_f32"
            CALL "rm_cosmo_omega_matter_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_dark_energy"
            CALL "rm_cosmo_omega_dark_energy"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_dark_energy_f32"
            CALL "rm_cosmo_omega_dark_energy_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_photon"
            CALL "rm_cosmo_omega_photon"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_photon_f32"
            CALL "rm_cosmo_omega_photon_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_neutrino"
            CALL "rm_cosmo_omega_neutrino"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_neutrino_f32"
            CALL "rm_cosmo_omega_neutrino_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_curvature"
            CALL "rm_cosmo_omega_curvature"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_omega_curvature_f32"
            CALL "rm_cosmo_omega_curvature_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_dark_energy_density_scale"
            CALL "rm_cosmo_dark_energy_density_scale"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_dark_energy_density_scale_f32"
            CALL "rm_cosmo_dark_energy_density_scale_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_dark_energy_w"
            CALL "rm_cosmo_dark_energy_w"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_dark_energy_w_f32"
            CALL "rm_cosmo_dark_energy_w_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_critical_density"
            CALL "rm_cosmo_critical_density"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_critical_density_f32"
            CALL "rm_cosmo_critical_density_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_lookback_time"
            CALL "rm_cosmo_lookback_time"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_lookback_time_f32"
            CALL "rm_cosmo_lookback_time_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_age"
            CALL "rm_cosmo_age"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_age_f32"
            CALL "rm_cosmo_age_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_transverse_comoving_distance"
            CALL "rm_cosmo_transverse_comoving_distance"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_transverse_comoving_distance_f32"
            CALL "rm_cosmo_transverse_comoving_distance_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_volume"
            CALL "rm_cosmo_comoving_volume"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_volume_f32"
            CALL "rm_cosmo_comoving_volume_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_differential_comoving_volume"
            CALL "rm_cosmo_differential_comoving_volume"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_differential_comoving_volume_f32"
            CALL "rm_cosmo_differential_comoving_volume_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_distance_modulus"
            CALL "rm_cosmo_distance_modulus"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_distance_modulus_f32"
            CALL "rm_cosmo_distance_modulus_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_proper_kpc_per_arcmin"
            CALL "rm_cosmo_proper_kpc_per_arcmin"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_proper_kpc_per_arcmin_f32"
            CALL "rm_cosmo_proper_kpc_per_arcmin_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_kpc_per_arcmin"
            CALL "rm_cosmo_comoving_kpc_per_arcmin"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_kpc_per_arcmin_f32"
            CALL "rm_cosmo_comoving_kpc_per_arcmin_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_hubble_time"
            CALL "rm_cosmo_hubble_time"
                USING RM-COSMO-PARAMS y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_hubble_time_f32"
            CALL "rm_cosmo_hubble_time_f32"
                USING RM-COSMO-PARAMS-F32 fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_hubble_distance"
            CALL "rm_cosmo_hubble_distance"
                USING RM-COSMO-PARAMS y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_hubble_distance_f32"
            CALL "rm_cosmo_hubble_distance_f32"
                USING RM-COSMO-PARAMS-F32 fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_distance_between"
            CALL "rm_cosmo_comoving_distance_between"
                USING RM-COSMO-PARAMS BY VALUE x1 x2 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_distance_between_f32"
            CALL "rm_cosmo_comoving_distance_between_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 f2 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_angular_diameter_distance_between"
            CALL "rm_cosmo_angular_diameter_distance_between"
                USING RM-COSMO-PARAMS BY VALUE x1 x2 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_angular_diameter_distance_between_f32"
            CALL "rm_cosmo_angular_diameter_distance_between_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 f2 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_comoving_distance"
            CALL "rm_cosmo_redshift_at_comoving_distance"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_comoving_distance_f32"
            CALL "rm_cosmo_redshift_at_comoving_distance_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_luminosity_distance"
            CALL "rm_cosmo_redshift_at_luminosity_distance"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_luminosity_distance_f32"
            CALL "rm_cosmo_redshift_at_luminosity_distance_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_distance_modulus"
            CALL "rm_cosmo_redshift_at_distance_modulus"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_distance_modulus_f32"
            CALL "rm_cosmo_redshift_at_distance_modulus_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_lookback_time"
            CALL "rm_cosmo_redshift_at_lookback_time"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_lookback_time_f32"
            CALL "rm_cosmo_redshift_at_lookback_time_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_age"
            CALL "rm_cosmo_redshift_at_age"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_redshift_at_age_f32"
            CALL "rm_cosmo_redshift_at_age_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_growth_factor"
            CALL "rm_cosmo_growth_factor"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_growth_factor_f32"
            CALL "rm_cosmo_growth_factor_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_growth_rate"
            CALL "rm_cosmo_growth_rate"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_growth_rate_f32"
            CALL "rm_cosmo_growth_rate_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_particle_horizon"
            CALL "rm_cosmo_particle_horizon"
                USING RM-COSMO-PARAMS BY VALUE x1 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_particle_horizon_f32"
            CALL "rm_cosmo_particle_horizon_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_sound_horizon"
            CALL "rm_cosmo_sound_horizon"
                USING RM-COSMO-PARAMS BY VALUE x1 x2 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_sound_horizon_f32"
            CALL "rm_cosmo_sound_horizon_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 f2 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_volume_between"
            CALL "rm_cosmo_comoving_volume_between"
                USING RM-COSMO-PARAMS BY VALUE x1 x2 BY REFERENCE y
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN "rm_cosmo_comoving_volume_between_f32"
            CALL "rm_cosmo_comoving_volume_between_f32"
                USING RM-COSMO-PARAMS-F32 BY VALUE f1 f2 BY REFERENCE fy
                RM-COSMO-ERROR-DETAIL RETURNING code-value
        WHEN OTHER
            ADD 1 TO bad-checks
    END-EVALUATE
