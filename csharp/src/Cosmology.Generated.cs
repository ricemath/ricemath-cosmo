namespace RiceMath.Cosmo;

/// <summary>The functions of the library. Each call throws <see cref="CosmoException"/> on an error.</summary>
public static partial class Cosmology
{
    /// <summary>Calls rm_cosmo_model.</summary>
    public static ModelValues Model(CosmoParams p)
    {
        int code = Native.rm_cosmo_model(in p, out NativeModel result, out NativeDetail detail);
        return code == 0 ? new ModelValues(result) : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_model_f32.</summary>
    public static ModelValuesF32 Model(CosmoParamsF32 p)
    {
        int code = Native.rm_cosmo_model_f32(in p, out NativeModelF32 result, out NativeDetail detail);
        return code == 0 ? new ModelValuesF32(result) : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_e_function.</summary>
    public static double EFunction(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_e_function(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_e_function_f32.</summary>
    public static float EFunction(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_e_function_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_inv_e_function.</summary>
    public static double InvEFunction(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_inv_e_function(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_inv_e_function_f32.</summary>
    public static float InvEFunction(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_inv_e_function_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_hubble_parameter.</summary>
    public static double HubbleParameter(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_hubble_parameter(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_hubble_parameter_f32.</summary>
    public static float HubbleParameter(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_hubble_parameter_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_distance.</summary>
    public static double ComovingDistance(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_comoving_distance(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_distance_f32.</summary>
    public static float ComovingDistance(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_comoving_distance_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_luminosity_distance.</summary>
    public static double LuminosityDistance(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_luminosity_distance(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_luminosity_distance_f32.</summary>
    public static float LuminosityDistance(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_luminosity_distance_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_angular_diameter_distance.</summary>
    public static double AngularDiameterDistance(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_angular_diameter_distance(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_angular_diameter_distance_f32.</summary>
    public static float AngularDiameterDistance(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_angular_diameter_distance_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_matter.</summary>
    public static double OmegaMatter(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_omega_matter(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_matter_f32.</summary>
    public static float OmegaMatter(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_omega_matter_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_dark_energy.</summary>
    public static double OmegaDarkEnergy(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_omega_dark_energy(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_dark_energy_f32.</summary>
    public static float OmegaDarkEnergy(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_omega_dark_energy_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_photon.</summary>
    public static double OmegaPhoton(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_omega_photon(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_photon_f32.</summary>
    public static float OmegaPhoton(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_omega_photon_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_neutrino.</summary>
    public static double OmegaNeutrino(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_omega_neutrino(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_neutrino_f32.</summary>
    public static float OmegaNeutrino(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_omega_neutrino_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_curvature.</summary>
    public static double OmegaCurvature(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_omega_curvature(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_omega_curvature_f32.</summary>
    public static float OmegaCurvature(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_omega_curvature_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_dark_energy_density_scale.</summary>
    public static double DarkEnergyDensityScale(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_dark_energy_density_scale(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_dark_energy_density_scale_f32.</summary>
    public static float DarkEnergyDensityScale(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_dark_energy_density_scale_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_dark_energy_w.</summary>
    public static double DarkEnergyW(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_dark_energy_w(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_dark_energy_w_f32.</summary>
    public static float DarkEnergyW(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_dark_energy_w_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_critical_density.</summary>
    public static double CriticalDensity(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_critical_density(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_critical_density_f32.</summary>
    public static float CriticalDensity(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_critical_density_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_lookback_time.</summary>
    public static double LookbackTime(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_lookback_time(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_lookback_time_f32.</summary>
    public static float LookbackTime(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_lookback_time_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_age.</summary>
    public static double Age(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_age(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_age_f32.</summary>
    public static float Age(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_age_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_transverse_comoving_distance.</summary>
    public static double TransverseComovingDistance(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_transverse_comoving_distance(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_transverse_comoving_distance_f32.</summary>
    public static float TransverseComovingDistance(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_transverse_comoving_distance_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_volume.</summary>
    public static double ComovingVolume(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_comoving_volume(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_volume_f32.</summary>
    public static float ComovingVolume(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_comoving_volume_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_differential_comoving_volume.</summary>
    public static double DifferentialComovingVolume(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_differential_comoving_volume(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_differential_comoving_volume_f32.</summary>
    public static float DifferentialComovingVolume(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_differential_comoving_volume_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_distance_modulus.</summary>
    public static double DistanceModulus(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_distance_modulus(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_distance_modulus_f32.</summary>
    public static float DistanceModulus(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_distance_modulus_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_proper_kpc_per_arcmin.</summary>
    public static double ProperKpcPerArcmin(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_proper_kpc_per_arcmin(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_proper_kpc_per_arcmin_f32.</summary>
    public static float ProperKpcPerArcmin(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_proper_kpc_per_arcmin_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_kpc_per_arcmin.</summary>
    public static double ComovingKpcPerArcmin(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_comoving_kpc_per_arcmin(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_kpc_per_arcmin_f32.</summary>
    public static float ComovingKpcPerArcmin(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_comoving_kpc_per_arcmin_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_hubble_time.</summary>
    public static double HubbleTime(CosmoParams p)
    {
        int code = Native.rm_cosmo_hubble_time(in p, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_hubble_time_f32.</summary>
    public static float HubbleTime(CosmoParamsF32 p)
    {
        int code = Native.rm_cosmo_hubble_time_f32(in p, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_hubble_distance.</summary>
    public static double HubbleDistance(CosmoParams p)
    {
        int code = Native.rm_cosmo_hubble_distance(in p, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_hubble_distance_f32.</summary>
    public static float HubbleDistance(CosmoParamsF32 p)
    {
        int code = Native.rm_cosmo_hubble_distance_f32(in p, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_distance_between.</summary>
    public static double ComovingDistanceBetween(CosmoParams p, double z1, double z2)
    {
        int code = Native.rm_cosmo_comoving_distance_between(in p, z1, z2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_distance_between_f32.</summary>
    public static float ComovingDistanceBetween(CosmoParamsF32 p, float z1, float z2)
    {
        int code = Native.rm_cosmo_comoving_distance_between_f32(in p, z1, z2, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_angular_diameter_distance_between.</summary>
    public static double AngularDiameterDistanceBetween(CosmoParams p, double z1, double z2)
    {
        int code = Native.rm_cosmo_angular_diameter_distance_between(in p, z1, z2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_angular_diameter_distance_between_f32.</summary>
    public static float AngularDiameterDistanceBetween(CosmoParamsF32 p, float z1, float z2)
    {
        int code = Native.rm_cosmo_angular_diameter_distance_between_f32(in p, z1, z2, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_comoving_distance.</summary>
    public static double RedshiftAtComovingDistance(CosmoParams p, double value)
    {
        int code = Native.rm_cosmo_redshift_at_comoving_distance(in p, value, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_comoving_distance_f32.</summary>
    public static float RedshiftAtComovingDistance(CosmoParamsF32 p, float value)
    {
        int code = Native.rm_cosmo_redshift_at_comoving_distance_f32(in p, value, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_luminosity_distance.</summary>
    public static double RedshiftAtLuminosityDistance(CosmoParams p, double value)
    {
        int code = Native.rm_cosmo_redshift_at_luminosity_distance(in p, value, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_luminosity_distance_f32.</summary>
    public static float RedshiftAtLuminosityDistance(CosmoParamsF32 p, float value)
    {
        int code = Native.rm_cosmo_redshift_at_luminosity_distance_f32(in p, value, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_distance_modulus.</summary>
    public static double RedshiftAtDistanceModulus(CosmoParams p, double value)
    {
        int code = Native.rm_cosmo_redshift_at_distance_modulus(in p, value, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_distance_modulus_f32.</summary>
    public static float RedshiftAtDistanceModulus(CosmoParamsF32 p, float value)
    {
        int code = Native.rm_cosmo_redshift_at_distance_modulus_f32(in p, value, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_lookback_time.</summary>
    public static double RedshiftAtLookbackTime(CosmoParams p, double value)
    {
        int code = Native.rm_cosmo_redshift_at_lookback_time(in p, value, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_lookback_time_f32.</summary>
    public static float RedshiftAtLookbackTime(CosmoParamsF32 p, float value)
    {
        int code = Native.rm_cosmo_redshift_at_lookback_time_f32(in p, value, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_age.</summary>
    public static double RedshiftAtAge(CosmoParams p, double value)
    {
        int code = Native.rm_cosmo_redshift_at_age(in p, value, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_redshift_at_age_f32.</summary>
    public static float RedshiftAtAge(CosmoParamsF32 p, float value)
    {
        int code = Native.rm_cosmo_redshift_at_age_f32(in p, value, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_growth_factor.</summary>
    public static double GrowthFactor(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_growth_factor(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_growth_factor_f32.</summary>
    public static float GrowthFactor(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_growth_factor_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_growth_rate.</summary>
    public static double GrowthRate(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_growth_rate(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_growth_rate_f32.</summary>
    public static float GrowthRate(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_growth_rate_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_particle_horizon.</summary>
    public static double ParticleHorizon(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_particle_horizon(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_particle_horizon_f32.</summary>
    public static float ParticleHorizon(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_particle_horizon_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_sound_horizon.</summary>
    public static double SoundHorizon(CosmoParams p, double ob0, double z)
    {
        int code = Native.rm_cosmo_sound_horizon(in p, ob0, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_sound_horizon_f32.</summary>
    public static float SoundHorizon(CosmoParamsF32 p, float ob0, float z)
    {
        int code = Native.rm_cosmo_sound_horizon_f32(in p, ob0, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_volume_between.</summary>
    public static double ComovingVolumeBetween(CosmoParams p, double z1, double z2)
    {
        int code = Native.rm_cosmo_comoving_volume_between(in p, z1, z2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_comoving_volume_between_f32.</summary>
    public static float ComovingVolumeBetween(CosmoParamsF32 p, float z1, float z2)
    {
        int code = Native.rm_cosmo_comoving_volume_between_f32(in p, z1, z2, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_power_spectrum_eh98.</summary>
    public static double PowerSpectrumEh98(CosmoParams p, double k, double z, double nS, double amplitude, double omegaB, double tCmb)
    {
        int code = Native.rm_cosmo_power_spectrum_eh98(in p, k, z, nS, amplitude, omegaB, tCmb, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_power_spectrum_eh98_f32.</summary>
    public static float PowerSpectrumEh98(CosmoParamsF32 p, float k, float z, float nS, float amplitude, float omegaB, float tCmb)
    {
        int code = Native.rm_cosmo_power_spectrum_eh98_f32(in p, k, z, nS, amplitude, omegaB, tCmb, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_sigma8_from_amplitude.</summary>
    public static double Sigma8FromAmplitude(CosmoParams p, double nS, double amplitude, double omegaB, double tCmb)
    {
        int code = Native.rm_cosmo_sigma8_from_amplitude(in p, nS, amplitude, omegaB, tCmb, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_sigma8_from_amplitude_f32.</summary>
    public static float Sigma8FromAmplitude(CosmoParamsF32 p, float nS, float amplitude, float omegaB, float tCmb)
    {
        int code = Native.rm_cosmo_sigma8_from_amplitude_f32(in p, nS, amplitude, omegaB, tCmb, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_amplitude_from_sigma8.</summary>
    public static double AmplitudeFromSigma8(CosmoParams p, double nS, double sigma8, double omegaB, double tCmb)
    {
        int code = Native.rm_cosmo_amplitude_from_sigma8(in p, nS, sigma8, omegaB, tCmb, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_amplitude_from_sigma8_f32.</summary>
    public static float AmplitudeFromSigma8(CosmoParamsF32 p, float nS, float sigma8, float omegaB, float tCmb)
    {
        int code = Native.rm_cosmo_amplitude_from_sigma8_f32(in p, nS, sigma8, omegaB, tCmb, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_transfer_eh98.</summary>
    public static double TransferEh98(double k, double omegaM, double omegaB, double h, double tCmb)
    {
        int code = Native.rm_cosmo_transfer_eh98(k, omegaM, omegaB, h, tCmb, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_transfer_eh98_f32.</summary>
    public static float TransferEh98(float k, float omegaM, float omegaB, float h, float tCmb)
    {
        int code = Native.rm_cosmo_transfer_eh98_f32(k, omegaM, omegaB, h, tCmb, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_transfer_eh98_nowiggle.</summary>
    public static double TransferEh98Nowiggle(double k, double omegaM, double omegaB, double h, double tCmb)
    {
        int code = Native.rm_cosmo_transfer_eh98_nowiggle(k, omegaM, omegaB, h, tCmb, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_transfer_eh98_nowiggle_f32.</summary>
    public static float TransferEh98Nowiggle(float k, float omegaM, float omegaB, float h, float tCmb)
    {
        int code = Native.rm_cosmo_transfer_eh98_nowiggle_f32(k, omegaM, omegaB, h, tCmb, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_recombination_redshift_hs96.</summary>
    public static double RecombinationRedshiftHs96(double baryonH2, double matterH2)
    {
        int code = Native.rm_cosmo_recombination_redshift_hs96(baryonH2, matterH2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_recombination_redshift_hs96_f32.</summary>
    public static float RecombinationRedshiftHs96(float baryonH2, float matterH2)
    {
        int code = Native.rm_cosmo_recombination_redshift_hs96_f32(baryonH2, matterH2, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_drag_redshift_eh98.</summary>
    public static double DragRedshiftEh98(double baryonH2, double matterH2)
    {
        int code = Native.rm_cosmo_drag_redshift_eh98(baryonH2, matterH2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_drag_redshift_eh98_f32.</summary>
    public static float DragRedshiftEh98(float baryonH2, float matterH2)
    {
        int code = Native.rm_cosmo_drag_redshift_eh98_f32(baryonH2, matterH2, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_proper_kpc_per_arcsec.</summary>
    public static double ProperKpcPerArcsec(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_proper_kpc_per_arcsec(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_proper_kpc_per_arcsec_f32.</summary>
    public static float ProperKpcPerArcsec(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_proper_kpc_per_arcsec_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_lookback_time_between.</summary>
    public static double LookbackTimeBetween(CosmoParams p, double z1, double z2)
    {
        int code = Native.rm_cosmo_lookback_time_between(in p, z1, z2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_lookback_time_between_f32.</summary>
    public static float LookbackTimeBetween(CosmoParamsF32 p, float z1, float z2)
    {
        int code = Native.rm_cosmo_lookback_time_between_f32(in p, z1, z2, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_survey_comoving_volume.</summary>
    public static double SurveyComovingVolume(CosmoParams p, double z1, double z2, double areaDeg2)
    {
        int code = Native.rm_cosmo_survey_comoving_volume(in p, z1, z2, areaDeg2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_survey_comoving_volume_f32.</summary>
    public static float SurveyComovingVolume(CosmoParamsF32 p, float z1, float z2, float areaDeg2)
    {
        int code = Native.rm_cosmo_survey_comoving_volume_f32(in p, z1, z2, areaDeg2, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_virial_overdensity_bn98.</summary>
    public static double VirialOverdensityBn98(CosmoParams p, double z)
    {
        int code = Native.rm_cosmo_virial_overdensity_bn98(in p, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_virial_overdensity_bn98_f32.</summary>
    public static float VirialOverdensityBn98(CosmoParamsF32 p, float z)
    {
        int code = Native.rm_cosmo_virial_overdensity_bn98_f32(in p, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_radius_kpc.</summary>
    public static double HaloRadiusKpc(CosmoParams p, double z, double massMsun, double overdensity)
    {
        int code = Native.rm_cosmo_halo_radius_kpc(in p, z, massMsun, overdensity, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_radius_kpc_f32.</summary>
    public static float HaloRadiusKpc(CosmoParamsF32 p, float z, float massMsun, float overdensity)
    {
        int code = Native.rm_cosmo_halo_radius_kpc_f32(in p, z, massMsun, overdensity, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_mass_msun.</summary>
    public static double HaloMassMsun(CosmoParams p, double z, double radiusKpc, double overdensity)
    {
        int code = Native.rm_cosmo_halo_mass_msun(in p, z, radiusKpc, overdensity, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_mass_msun_f32.</summary>
    public static float HaloMassMsun(CosmoParamsF32 p, float z, float radiusKpc, float overdensity)
    {
        int code = Native.rm_cosmo_halo_mass_msun_f32(in p, z, radiusKpc, overdensity, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_luminosity_erg_s.</summary>
    public static double LuminosityErgS(CosmoParams p, double z, double fluxErgSCm2)
    {
        int code = Native.rm_cosmo_luminosity_erg_s(in p, z, fluxErgSCm2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_flux_erg_s_cm2.</summary>
    public static double FluxErgSCm2(CosmoParams p, double z, double luminosityErgS)
    {
        int code = Native.rm_cosmo_flux_erg_s_cm2(in p, z, luminosityErgS, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_band_luminosity_erg_s.</summary>
    public static double BandLuminosityErgS(CosmoParams p, double z, double fluxErgSCm2, double photonIndex)
    {
        int code = Native.rm_cosmo_band_luminosity_erg_s(in p, z, fluxErgSCm2, photonIndex, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_density_msun_kpc3.</summary>
    public static double NfwDensityMsunKpc3(double massMsun, double radiusKpc, double concentration, double rKpc)
    {
        int code = Native.rm_cosmo_nfw_density_msun_kpc3(massMsun, radiusKpc, concentration, rKpc, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_density_msun_kpc3_f32.</summary>
    public static float NfwDensityMsunKpc3(float massMsun, float radiusKpc, float concentration, float rKpc)
    {
        int code = Native.rm_cosmo_nfw_density_msun_kpc3_f32(massMsun, radiusKpc, concentration, rKpc, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_enclosed_mass_msun.</summary>
    public static double NfwEnclosedMassMsun(double massMsun, double radiusKpc, double concentration, double rKpc)
    {
        int code = Native.rm_cosmo_nfw_enclosed_mass_msun(massMsun, radiusKpc, concentration, rKpc, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_enclosed_mass_msun_f32.</summary>
    public static float NfwEnclosedMassMsun(float massMsun, float radiusKpc, float concentration, float rKpc)
    {
        int code = Native.rm_cosmo_nfw_enclosed_mass_msun_f32(massMsun, radiusKpc, concentration, rKpc, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_circular_velocity_km_s.</summary>
    public static double NfwCircularVelocityKmS(double massMsun, double radiusKpc, double concentration, double rKpc)
    {
        int code = Native.rm_cosmo_nfw_circular_velocity_km_s(massMsun, radiusKpc, concentration, rKpc, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_circular_velocity_km_s_f32.</summary>
    public static float NfwCircularVelocityKmS(float massMsun, float radiusKpc, float concentration, float rKpc)
    {
        int code = Native.rm_cosmo_nfw_circular_velocity_km_s_f32(massMsun, radiusKpc, concentration, rKpc, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_potential_km2_s2.</summary>
    public static double NfwPotentialKm2S2(double massMsun, double radiusKpc, double concentration, double rKpc)
    {
        int code = Native.rm_cosmo_nfw_potential_km2_s2(massMsun, radiusKpc, concentration, rKpc, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_potential_km2_s2_f32.</summary>
    public static float NfwPotentialKm2S2(float massMsun, float radiusKpc, float concentration, float rKpc)
    {
        int code = Native.rm_cosmo_nfw_potential_km2_s2_f32(massMsun, radiusKpc, concentration, rKpc, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_convert_concentration.</summary>
    public static double NfwConvertConcentration(double concentration, double overdensityFrom, double overdensityTo)
    {
        int code = Native.rm_cosmo_nfw_convert_concentration(concentration, overdensityFrom, overdensityTo, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_nfw_convert_concentration_f32.</summary>
    public static float NfwConvertConcentration(float concentration, float overdensityFrom, float overdensityTo)
    {
        int code = Native.rm_cosmo_nfw_convert_concentration_f32(concentration, overdensityFrom, overdensityTo, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_concentration.</summary>
    public static double HaloConcentration(string key, double massMsunPerH, double z)
    {
        int code = Native.rm_cosmo_halo_concentration(key, massMsunPerH, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_concentration_f32.</summary>
    public static float HaloConcentration(string key, float massMsunPerH, float z)
    {
        int code = Native.rm_cosmo_halo_concentration_f32(key, massMsunPerH, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_multiplicity.</summary>
    public static double HaloMultiplicity(string key, double sigma, double z)
    {
        int code = Native.rm_cosmo_halo_multiplicity(key, sigma, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls rm_cosmo_halo_multiplicity_f32.</summary>
    public static float HaloMultiplicity(string key, float sigma, float z)
    {
        int code = Native.rm_cosmo_halo_multiplicity_f32(key, sigma, z, out float result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }
}
