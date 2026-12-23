using System.Runtime.InteropServices;

namespace RiceMath.Cosmo;

/// <summary>The calls of the C library.</summary>
internal static partial class Native
{
    internal const string Library = "ricemath_cosmo_capi";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, NativeLoader.Resolve);
    }

    [LibraryImport(Library)]
    internal static partial nint rm_cosmo_version();

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_model(in CosmoParams p, out NativeModel result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_model_f32(in CosmoParamsF32 p, out NativeModelF32 result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_e_function(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_e_function_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_inv_e_function(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_inv_e_function_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_hubble_parameter(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_hubble_parameter_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_distance(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_distance_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_luminosity_distance(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_luminosity_distance_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_angular_diameter_distance(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_angular_diameter_distance_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_matter(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_matter_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_dark_energy(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_dark_energy_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_photon(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_photon_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_neutrino(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_neutrino_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_curvature(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_omega_curvature_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_dark_energy_density_scale(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_dark_energy_density_scale_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_dark_energy_w(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_dark_energy_w_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_critical_density(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_critical_density_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_lookback_time(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_lookback_time_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_age(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_age_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_transverse_comoving_distance(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_transverse_comoving_distance_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_volume(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_volume_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_differential_comoving_volume(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_differential_comoving_volume_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_distance_modulus(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_distance_modulus_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_proper_kpc_per_arcmin(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_proper_kpc_per_arcmin_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_kpc_per_arcmin(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_kpc_per_arcmin_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_hubble_time(in CosmoParams p, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_hubble_time_f32(in CosmoParamsF32 p, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_hubble_distance(in CosmoParams p, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_hubble_distance_f32(in CosmoParamsF32 p, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_distance_between(in CosmoParams p, double z1, double z2, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_distance_between_f32(in CosmoParamsF32 p, float z1, float z2, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_angular_diameter_distance_between(in CosmoParams p, double z1, double z2, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_angular_diameter_distance_between_f32(in CosmoParamsF32 p, float z1, float z2, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_comoving_distance(in CosmoParams p, double value, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_comoving_distance_f32(in CosmoParamsF32 p, float value, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_luminosity_distance(in CosmoParams p, double value, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_luminosity_distance_f32(in CosmoParamsF32 p, float value, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_distance_modulus(in CosmoParams p, double value, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_distance_modulus_f32(in CosmoParamsF32 p, float value, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_lookback_time(in CosmoParams p, double value, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_lookback_time_f32(in CosmoParamsF32 p, float value, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_age(in CosmoParams p, double value, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_redshift_at_age_f32(in CosmoParamsF32 p, float value, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_growth_factor(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_growth_factor_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_growth_rate(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_growth_rate_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_particle_horizon(in CosmoParams p, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_particle_horizon_f32(in CosmoParamsF32 p, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_sound_horizon(in CosmoParams p, double ob0, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_sound_horizon_f32(in CosmoParamsF32 p, float ob0, float z, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_volume_between(in CosmoParams p, double z1, double z2, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_comoving_volume_between_f32(in CosmoParamsF32 p, float z1, float z2, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_power_spectrum_eh98(in CosmoParams p, double k, double z, double nS, double amplitude, double omegaB, double tCmb, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_power_spectrum_eh98_f32(in CosmoParamsF32 p, float k, float z, float nS, float amplitude, float omegaB, float tCmb, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_sigma8_from_amplitude(in CosmoParams p, double nS, double amplitude, double omegaB, double tCmb, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_sigma8_from_amplitude_f32(in CosmoParamsF32 p, float nS, float amplitude, float omegaB, float tCmb, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_amplitude_from_sigma8(in CosmoParams p, double nS, double sigma8, double omegaB, double tCmb, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_amplitude_from_sigma8_f32(in CosmoParamsF32 p, float nS, float sigma8, float omegaB, float tCmb, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_transfer_eh98(double k, double omegaM, double omegaB, double h, double tCmb, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_transfer_eh98_f32(float k, float omegaM, float omegaB, float h, float tCmb, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_transfer_eh98_nowiggle(double k, double omegaM, double omegaB, double h, double tCmb, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_transfer_eh98_nowiggle_f32(float k, float omegaM, float omegaB, float h, float tCmb, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_recombination_redshift_hs96(double baryonH2, double matterH2, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_recombination_redshift_hs96_f32(float baryonH2, float matterH2, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_drag_redshift_eh98(double baryonH2, double matterH2, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_drag_redshift_eh98_f32(float baryonH2, float matterH2, out float result, out NativeDetail detail);
}
