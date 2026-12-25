using System.Globalization;
using System.Reflection;

namespace RiceMath.Cosmo.Tests;

internal static partial class Program
{
    private static string Pascal(string s) => string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    /// <summary>Plain calls with double and float arguments compile with no cast: no overload is ambiguous.</summary>
    private static void PlainCalls()
    {
        var p = CosmoParams.FlatLambda(70.0, 0.3);
        var pf = CosmoParamsF32.FlatLambda(70.0f, 0.3f);
        double d = Cosmology.ComovingDistance(p, 0.5);
        float f = Cosmology.ComovingDistance(pf, 0.5f);
        double sh = Cosmology.SoundHorizon(p, 0.04, 1000.0);
        double t = Cosmology.TransferEh98(0.1, 0.3, 0.05, 0.7, 2.725);
        float tf = Cosmology.TransferEh98(0.1f, 0.3f, 0.05f, 0.7f, 2.725f);
        double r = Cosmology.RecombinationRedshiftHs96(0.02, 0.14);
        Check(double.IsFinite(d) && float.IsFinite(f) && double.IsFinite(sh) && double.IsFinite(t) && float.IsFinite(tf) && double.IsFinite(r), "plain results are finite");
        var m = MeasuredParams.Exact(p);
        Check(Cosmology.ComovingDistance(m, Measured.Exact(0.5)).Value == d, "exact input keeps the bits of the plain call");
        Check(Cosmology.ComovingDistance(m, Measured.Exact(0.5)).StdDev == 0.0, "all inputs exact give std_dev 0");
    }

    private static void ReplayUncertain(string root)
    {
        MethodInfo[] all = typeof(Cosmology).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            string[] c = line.Split('\t');
            if (line.StartsWith('#') || c.Length < 28)
            {
                continue;
            }

            rows++;
            string name = Pascal(c[2]);
            double[] v = c.Skip(3).Take(8).Select(Num).ToArray();
            double[] s = c.Skip(11).Take(8).Select(Num).ToArray();
            double[] g = c.Skip(19).Take(8).Select(Num).ToArray();
            double expectedStd = Num(c[27]);
            bool plainFn = name is "RecombinationRedshiftHs96" or "DragRedshiftEh98";
            MeasuredResult result;
            double plain;
            if (plainFn)
            {
                result = (MeasuredResult)all.Single(x => x.Name == name && x.GetParameters().Length == 2 && x.GetParameters()[0].ParameterType == typeof(Measured))
                    .Invoke(null, [new Measured(v[0], s[0]), new Measured(v[1], s[1])])!;
                plain = (double)all.Single(x => x.Name == name && x.GetParameters()[0].ParameterType == typeof(double)).Invoke(null, [v[0], v[1]])!;
            }
            else
            {
                var kind = c[0] == "1" ? CosmologyKind.Flat : CosmologyKind.Curved;
                var de = c[1] switch { "lambda" => DarkEnergyModel.Lambda, "cpl" => DarkEnergyModel.W0Wa, _ => DarkEnergyModel.ConstantW };
                var mp = new MeasuredParams(new(v[0], s[0]), new(v[1], s[1]), new(v[2], s[2]), new(v[3], s[3]), new(v[4], s[4]), new(v[5], s[5]), new(v[6], s[6]), kind, de);
                var np = new CosmoParams(v[0], v[1], v[2], v[3], v[4], v[5], v[6], kind, de);
                result = (MeasuredResult)all.Single(x => x.Name == name && x.GetParameters()[0].ParameterType == typeof(MeasuredParams))
                    .Invoke(null, [mp, new Measured(v[7], s[7])])!;
                plain = (double)all.Single(x => x.Name == name && x.GetParameters()[0].ParameterType == typeof(CosmoParams))
                    .Invoke(null, [np, v[7]])!;
            }

            Check(BitConverter.DoubleToInt64Bits(result.Value) == BitConverter.DoubleToInt64Bits(plain), $"{name} row {rows}: value has the bits of the plain call");
            Check(Close(result.StdDev, expectedStd), $"{name} row {rows}: std_dev {result.StdDev} vs {expectedStd}");
            for (int i = 0; i < result.Gradient.Count; i++)
            {
                Check(Close(result.Gradient[i], g[i]), $"{name} row {rows}: gradient[{i}] {result.Gradient[i]} vs {g[i]}");
            }
        }

        Check(rows >= 70, $"replayed {rows} rows");
    }

    private static bool Close(double a, double b) => Math.Abs(a - b) <= 1e-9 * Math.Max(Math.Abs(b), 1e-300) + 1e-300;

    private static void UncertainEdges()
    {
        var m = MeasuredParams.Exact(CosmoParams.FlatLambda(70.0, 0.3));
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            var e = Assert.Throws(() => new Measured(1.0, bad));
            Check(e.Kind == CosmoErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "bad std_dev names std_dev");
        }

        var near = Cosmology.ComovingDistance(m, new Measured(0.01, 0.01));
        Check(near.Warnings.Count == 1 && near.ToString().Contains("(warning: near_limit: z)", StringComparison.Ordinal), $"near_limit warning: {near}");
        var far = Cosmology.ComovingDistance(m, new Measured(0.5, 0.01));
        Check(far.Warnings.Count == 0 && far.IsAvailable, "no warning away from the limit");
        var outside = Assert.Throws(() => Cosmology.ComovingDistance(m, new Measured(-1.0, 0.01)));
        Check(outside.Kind == CosmoErrorKind.InvalidInput, "a nominal value outside the range is an error");
        var size = Assert.Throws(() => CosmologyUncertain.ComovingDistancePropagate(CosmoParams.FlatLambda(70.0, 0.3), new double[3], new double[8], default));
        Check(size.Kind == CosmoErrorKind.InvalidInput, "a wrong array size is an error");
        var linked = new double[64];
        for (int i = 0; i < 8; i++)
        {
            linked[(i * 8) + i] = 1.0;
        }

        double[] v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5];
        double[] sd = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.01];
        var a = CosmologyUncertain.ComovingDistancePropagate(CosmoParams.FlatLambda(70.0, 0.3), v, sd, default);
        var b = CosmologyUncertain.ComovingDistancePropagate(CosmoParams.FlatLambda(70.0, 0.3), v, sd, linked);
        Check(a.StdDev == b.StdDev, "an identity correlation matrix equals none");
    }

    private static class Assert
    {
        internal static CosmoException Throws(Action a)
        {
            try
            {
                a();
            }
            catch (CosmoException e)
            {
                return e;
            }

            throw new InvalidOperationException("no CosmoException was thrown");
        }
    }
}
