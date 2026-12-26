namespace RiceMath.Cosmo;

public static partial class Cosmology
{
    /// <summary>Calls <c>rm_cosmo_settings_comoving_distance</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double ComovingDistance(double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_comoving_distance(settings.Pointer, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_luminosity_distance</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double LuminosityDistance(double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_luminosity_distance(settings.Pointer, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_angular_diameter_distance</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double AngularDiameterDistance(double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_angular_diameter_distance(settings.Pointer, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_distance_modulus</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double DistanceModulus(double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_distance_modulus(settings.Pointer, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_lookback_time</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double LookbackTime(double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_lookback_time(settings.Pointer, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_age</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double Age(double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_age(settings.Pointer, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_proper_kpc_per_arcsec</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double ProperKpcPerArcsec(double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_proper_kpc_per_arcsec(settings.Pointer, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_luminosity_erg_s</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="fluxErgSCm2">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double LuminosityErgS(double z, double fluxErgSCm2, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_luminosity_erg_s(settings.Pointer, z, fluxErgSCm2, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_halo_radius_kpc</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="massMsun">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double HaloRadiusKpc(double z, double massMsun, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_halo_radius_kpc(settings.Pointer, z, massMsun, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_halo_mass_msun</c>: the model and the constants come from the settings.</summary>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="radiusKpc">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double HaloMassMsun(double z, double radiusKpc, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_halo_mass_msun(settings.Pointer, z, radiusKpc, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_halo_concentration</c>: the model and the constants come from the settings.</summary>
    /// <param name="massMsun">The number in the unit of the user page.</param>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double HaloConcentration(double massMsun, double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_halo_concentration(settings.Pointer, massMsun, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>Calls <c>rm_cosmo_settings_halo_multiplicity</c>: the model and the constants come from the settings.</summary>
    /// <param name="sigma">The number in the unit of the user page.</param>
    /// <param name="z">The number in the unit of the user page.</param>
    /// <param name="settings">The settings.</param>
    /// <returns>The value in the units of the user page.</returns>
    public static double HaloMultiplicity(double sigma, double z, Settings settings)
    {
        ArgumentNullException.ThrowIfNull(settings);
        int code = Native.rm_cosmo_settings_halo_multiplicity(settings.Pointer, sigma, z, out double result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }
}
