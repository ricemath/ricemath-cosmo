using System.Text;

namespace RiceMath.Cosmo;

/// <summary>A number of a parameter set with its two 68 percent errors.</summary>
[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
public readonly record struct SetNumber(double Value, double ErrPlus, double ErrMinus);

/// <summary>The values of a named parameter set. A value that the table does not give is NaN.</summary>
[System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
public readonly record struct SetValues(
    SetNumber H0,
    SetNumber Om0,
    SetNumber Ode0,
    SetNumber ObH2,
    SetNumber OcH2,
    SetNumber NS,
    SetNumber Sigma8,
    double TCmb0,
    double NEff,
    double SumMNuEv,
    double Ob0);

/// <summary>The named cosmological parameter sets of the C library.</summary>
public static class CosmologySets
{
    /// <summary>The number of sets.</summary>
    public static int Count => (int)Native.rm_cosmo_set_count();

    /// <summary>The key of the set at <paramref name="index"/>.</summary>
    public static string Key(int index)
    {
        byte[] buffer = new byte[128];
        int code = Native.rm_cosmo_set_key((nuint)index, buffer, (nuint)buffer.Length);
        if (code != 0)
        {
            throw CosmoException.From(code, default);
        }

        return Encoding.UTF8.GetString(buffer, 0, Array.IndexOf(buffer, (byte)0));
    }

    /// <summary>The values of the set named <paramref name="key"/>.</summary>
    public static SetValues Values(string key)
    {
        int code = Native.rm_cosmo_set_values_of(key, out SetValues result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }

    /// <summary>The flat model of the set named <paramref name="key"/>, with the radiation of the set when <paramref name="useRadiation"/> is true.</summary>
    public static CosmoParams Params(string key, bool useRadiation)
    {
        int code = Native.rm_cosmo_set_params(key, useRadiation ? 1 : 0, out CosmoParams result, out NativeDetail detail);
        return code == 0 ? result : throw CosmoException.From(code, in detail);
    }
}
