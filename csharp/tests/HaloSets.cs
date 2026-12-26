using System.Globalization;
using System.Reflection;

namespace RiceMath.Cosmo.Tests;

internal static partial class Program
{
    private static void HaloAndSets(string root)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests", "data", "halo.tsv"));
        MethodInfo[] methods = typeof(Cosmology).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int rows = 0;
        foreach (string line in lines.Where(l => l.Length > 0 && l[0] != '#' && !l.StartsWith("function\t", StringComparison.Ordinal)))
        {
            string[] f = line.Split('\t');
            if (f[0] == "tinker_alpha")
            {
                continue;
            }

            bool f32 = f[1] == "f32";
            Type t = f32 ? typeof(float) : typeof(double);
            double[] a = f.Skip(3).Take(5).Select(x => x == "-" ? 0.0 : double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            var args = new List<object>();
            int next = 0;
            MethodInfo m = methods.First(x => x.Name == Pascal(f[0]) && x.GetParameters().Any(p => p.ParameterType == t));
            foreach (ParameterInfo p in m.GetParameters())
            {
                if (p.ParameterType == typeof(string))
                {
                    args.Add(f[2]);
                }
                else if (p.ParameterType == typeof(CosmoParams))
                {
                    args.Add(CosmoParams.FlatLambda(a[0], a[1]));
                    next = 2;
                }
                else if (p.ParameterType == typeof(CosmoParamsF32))
                {
                    args.Add(CosmoParamsF32.FlatLambda((float)a[0], (float)a[1]));
                    next = 2;
                }
                else
                {
                    args.Add(Convert.ChangeType(a[next++], t, CultureInfo.InvariantCulture));
                }
            }

            double got = Convert.ToDouble(m.Invoke(null, args.ToArray()), CultureInfo.InvariantCulture);
            double oracle = double.Parse(f[8], CultureInfo.InvariantCulture);
            double bound = double.Parse(f[9], CultureInfo.InvariantCulture) * (f32 ? Math.Pow(2, -23) : Math.Pow(2, -52)) * Math.Abs(oracle);
            Check(Math.Abs(got - oracle) <= bound, $"{f[0]} {f[1]}: {got} against {oracle}");
            rows++;
        }

        Check(rows > 150, $"halo.tsv replayed only {rows} rows");

        var p0 = CosmoParams.FlatLambda(70.0, 0.3);
        Check(Throws(() => Cosmology.HaloRadiusKpc(p0, 0.0, -1.0, 200.0)), "a negative mass must throw");
        Check(Throws(() => Cosmology.NfwConvertConcentration(-5.0, 200.0, 500.0)), "a negative concentration must throw");
        Check(Throws(() => Cosmology.HaloConcentration("no_such_key", 1e12, 0.0)), "an unknown key must throw");
        Check(Throws(() => CosmologySets.Values("no_such_key")), "an unknown set key must throw");
        Check(Cosmology.LuminosityErgS(p0, 0.1, 1e-12) > 0.0, "luminosity is positive");
        Check(Cosmology.FluxErgSCm2(p0, 0.1, 1e43) > 0.0, "flux is positive");
        Check(Cosmology.BandLuminosityErgS(p0, 0.1, 1e-12, 1.8) > 0.0, "band luminosity is positive");
        Check(Cosmology.ProperKpcPerArcsec(p0, 1.0) > 8.0, "scale per arcsecond");
        Check(Cosmology.LookbackTimeBetween(p0, 0.5, 1.0) > 0.0, "lookback time between");
        Check(Cosmology.SurveyComovingVolume(p0, 0.5, 1.0, 100.0) > 0.0, "survey volume");

        Check(CosmologySets.Count >= 3, "at least three sets");
        for (int i = 0; i < CosmologySets.Count; i++)
        {
            string key = CosmologySets.Key(i);
            SetValues v = CosmologySets.Values(key);
            CosmoParams q = CosmologySets.Params(key, true);
            Check(q.H0 == v.H0.Value && q.Om0 == v.Om0.Value, $"{key}: params agree with values");
            Check(Cosmology.Age(q, 0.0) is > 12.0 and < 15.0, $"{key}: age");
        }
    }

    private static bool Throws(Action a)
    {
        try
        {
            a();
            return false;
        }
        catch (CosmoException)
        {
            return true;
        }
    }
}
