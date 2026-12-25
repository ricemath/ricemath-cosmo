using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Cosmo;

internal delegate int NativeCall(in double v, in double s, in double c, out double ov, out double os, out int note, ref double g, out NativeDetail detail);

internal delegate MeasuredResult ModelPropagate(CosmoParams p, ReadOnlySpan<double> v, ReadOnlySpan<double> s, ReadOnlySpan<double> c);

internal delegate MeasuredResult PlainPropagate(ReadOnlySpan<double> v, ReadOnlySpan<double> s, ReadOnlySpan<double> c);

/// <summary>The shared code of the uncertain calls.</summary>
internal static class UncertainCore
{
    private const int NearLimit = 1;
    private const int UnavailableNote = 2;

    internal static MeasuredResult Run(int n, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, NativeCall call)
    {
        if (value.Length != n)
        {
            throw CosmoException.Local(CosmoErrorKind.InvalidInput, "value", $"expected {n} numbers, found {value.Length}");
        }

        if (stdDev.Length != n)
        {
            throw CosmoException.Local(CosmoErrorKind.BadStdDev, "std_dev", $"expected {n} numbers, found {stdDev.Length}");
        }

        if (!corr.IsEmpty && corr.Length != n * n)
        {
            throw CosmoException.Local(CosmoErrorKind.BadCorrelation, "corr", $"expected {n * n} numbers or none, found {corr.Length}");
        }

        double[] g = new double[n];
        ref readonly double c = ref (corr.IsEmpty ? ref Unsafe.NullRef<double>() : ref MemoryMarshal.GetReference(corr));
        int code = call(in MemoryMarshal.GetReference(value), in MemoryMarshal.GetReference(stdDev), in c, out double ov, out double os, out int note, ref g[0], out NativeDetail detail);
        if (code != 0)
        {
            throw CosmoException.From(code, in detail);
        }

        var warnings = new List<string>();
        string reason = string.Empty;
        int kind = note & 255;
        int input = (note >> 8) - 1;
        string target = input >= 0 && input < n ? ": " + names[input] : string.Empty;
        if (kind == NearLimit)
        {
            warnings.Add("near_limit" + target);
        }
        else if (kind == UnavailableNote)
        {
            reason = "the output is not available" + target;
        }

        return new MeasuredResult(ov, os, g, warnings, reason);
    }

    internal static MeasuredResult Call(MeasuredParams p, int n, ModelPropagate f, params ReadOnlySpan<Measured> rest)
    {
        double[] v = new double[n];
        double[] s = new double[n];
        Measured[] model = [p.H0, p.Om0, p.Ode0, p.TCmb0, p.NEff, p.W0, p.Wa];
        Fill(v, s, model, rest);
        return f(p.Nominal(), v, s, default);
    }

    internal static MeasuredResult Call(int n, PlainPropagate f, params ReadOnlySpan<Measured> rest)
    {
        double[] v = new double[n];
        double[] s = new double[n];
        Fill(v, s, [], rest);
        return f(v, s, default);
    }

    private static void Fill(double[] v, double[] s, ReadOnlySpan<Measured> head, ReadOnlySpan<Measured> rest)
    {
        for (int i = 0; i < head.Length; i++)
        {
            v[i] = head[i].Value;
            s[i] = head[i].StdDev;
        }

        for (int i = 0; i < rest.Length; i++)
        {
            v[head.Length + i] = rest[i].Value;
            s[head.Length + i] = rest[i].StdDev;
        }
    }
}
