using System.Runtime.InteropServices;

namespace RiceMath.Cosmo;

/// <summary>The functions of the library.</summary>
public static partial class Cosmology
{
    /// <summary>Gets the version text of the C library.</summary>
    public static string Version => Marshal.PtrToStringUTF8(Native.rm_cosmo_version()) ?? string.Empty;
}
