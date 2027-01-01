using System.Runtime.InteropServices;

namespace RiceMath.Cosmo;

internal static partial class Native
{
    [LibraryImport(Library)]
    internal static partial nuint rm_cosmo_settings_size();

    [LibraryImport(Library)]
    internal static partial nuint rm_cosmo_settings_align();

    [LibraryImport(Library)]
    internal static partial nuint rm_cosmo_settings_info_count();

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_default(nint settings);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_cosmo_settings_get(nint settings, string key, out double value, out NativeDetail detail);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_cosmo_settings_set(nint settings, string key, double value, out NativeDetail detail);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_cosmo_settings_set_with_sd(nint settings, string key, double value, double stdDev, out NativeDetail detail);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_cosmo_settings_set_named(nint settings, string key, string name, out NativeDetail detail);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_cosmo_settings_apply_yaml(nint settings, string text, out nuint applied, out NativeDetail detail);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_cosmo_settings_apply_env_text(nint settings, string text, out nuint applied, out NativeDetail detail);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_cosmo_settings_apply_env_var(nint settings, string name, string value, out int applied, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_yaml(nint settings, byte[] buffer, nuint capacity, out nuint needed, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_fingerprint(nint settings, out ulong value, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_cosmology(nint settings, out CosmoParams result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_validate(nint settings, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_info(nuint index, out NativeKeyInfo info, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_comoving_distance(nint settings, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_luminosity_distance(nint settings, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_angular_diameter_distance(nint settings, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_distance_modulus(nint settings, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_lookback_time(nint settings, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_age(nint settings, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_proper_kpc_per_arcsec(nint settings, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_luminosity_erg_s(nint settings, double z, double fluxErgSCm2, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_halo_radius_kpc(nint settings, double z, double massMsun, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_halo_mass_msun(nint settings, double z, double radiusKpc, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_halo_concentration(nint settings, double massMsun, double z, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_cosmo_settings_halo_multiplicity(nint settings, double sigma, double z, out double result, out NativeDetail detail);
}
