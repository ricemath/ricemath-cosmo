using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Cosmo;

namespace RiceMath.Cosmo.Tests;

/// <summary>A console test run: the exit code is not zero when a check fails.</summary>
internal static partial class Program
{
    private static int failures;

    private static int Main()
    {
        string root = FindRoot();
        Run("coverage of the header", () => Coverage(root));
        Run("replay of the f64 values", () => Replay(root, "values", "models", false));
        Run("replay of the f32 values", () => Replay(root, "values_f32", "models_f32", true));
        Run("replay of the f64 inverse functions", () => Replay(root, "inverse", "models", false));
        Run("replay of the f32 inverse functions", () => Replay(root, "inverse_f32", "models_f32", true));
        Run("errors and recovery", Errors);
        Run("four threads", Threads);
        Run("loader text", Loader);
        Run("plain calls compile and keep their bits", PlainCalls);
        Run("replay of uncertain_reference.tsv", () => ReplayUncertain(root));
        Run("uncertain edge cases", UncertainEdges);
        Run("replay of halo.tsv and the named sets", () => HaloAndSets(root));
        Run("settings", () => SettingsCases(root));
        Run("page", () => Page(root));
        Console.WriteLine(failures == 0 ? "C# tests passed" : $"C# tests failed: {failures}");
        return failures == 0 ? 0 : 1;
    }

    private static void Fail(string message)
    {
        Interlocked.Increment(ref failures);
        Console.Error.WriteLine("FAIL " + message);
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            Fail(message);
        }
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("done " + name);
        }
        catch (Exception e)
        {
            Fail($"{name}: {e}");
        }
    }

    private static string FindRoot()
    {
        for (DirectoryInfo? d = new(AppContext.BaseDirectory); d is not null; d = d.Parent)
        {
            if (File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_cosmo.h")))
            {
                return d.FullName;
            }
        }

        throw new InvalidOperationException("repository root not found");
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_cosmo.h"));
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var exceptions = new HashSet<string>();
        foreach (string line in page.Split('\n').Where(l => l.StartsWith("Not available in C#:", StringComparison.Ordinal)))
        {
            foreach (Match m in Regex.Matches(line, @"rm_cosmo_\w+"))
            {
                exceptions.Add(m.Value);
            }
        }

        foreach (string line in File.ReadLines(Path.Combine(root, "csharp", "not-in-this-package.tsv")))
        {
            if (!string.IsNullOrWhiteSpace(line)) exceptions.Add(line.Split('\t')[0]);
        }

        MethodInfo[] methods = typeof(Cosmology).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"^(?:int32_t|const char \*) ?(rm_cosmo_\w+)\(", RegexOptions.Multiline))
        {
            string name = m.Groups[1].Value;
            count++;
            if (name.StartsWith("rm_cosmo_settings_", StringComparison.Ordinal))
            {
                // The settings calls are covered by the class Settings and the settings forms of Cosmology.
                Check(page.Contains("`" + name + "`", StringComparison.Ordinal), $"{name} is not on the page");
                continue;
            }

            if (exceptions.Contains(name))
            {
                continue;
            }

            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = name["rm_cosmo_".Length..];
            string method = name == "rm_cosmo_version" ? "get_Version" : Pascal(f32 ? baseName[..^4] : baseName);
            Type wanted = f32 ? typeof(float) : typeof(double);
            Check(
                methods.Any(x => x.Name == method && (x.GetParameters().Any(p => p.ParameterType == wanted) ||
                    x.GetParameters().Any(p => p.ParameterType == (f32 ? typeof(CosmoParamsF32) : typeof(CosmoParams))) ||
                    name == "rm_cosmo_version")),
                $"{name} has neither a method nor an entry in the exception list");
        }

        Check(count >= 90, $"header lists only {count} functions");
        foreach (string e in exceptions)
        {
            Check(Regex.IsMatch(header, Regex.Escape(e) + @"\("), $"exception list names {e}, which is not in the header");
        }
    }

    private static double Num(string s) => s switch
    {
        "-" => 0.0,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        "nan" => double.NaN,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static List<Dictionary<string, string>> Table(string root, string name)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", name + ".tsv"))
            .Where(l => l.Length > 0 && l[0] != '#').ToArray();
        string[] head = lines[0].Split('\t');
        return lines.Skip(1).Select(l => head.Zip(l.Split('\t')).ToDictionary(p => p.First, p => p.Second)).ToList();
    }

    private static object Params(Dictionary<string, string> r, bool f32)
    {
        var kind = r["kind"] == "flat" ? CosmologyKind.Flat : CosmologyKind.Curved;
        var de = r["de"] switch { "lambda" => DarkEnergyModel.Lambda, "w" => DarkEnergyModel.ConstantW, _ => DarkEnergyModel.W0Wa };
        double[] v = new[] { "h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa" }.Select(k => Num(r[k])).ToArray();
        return f32
            ? new CosmoParamsF32((float)v[0], (float)v[1], (float)v[2], (float)v[3], (float)v[4], (float)v[5], (float)v[6], kind, de)
            : new CosmoParams(v[0], v[1], v[2], v[3], v[4], v[5], v[6], kind, de);
    }

    private static void Replay(string root, string file, string modelFile, bool f32)
    {
        var models = Table(root, modelFile).Where(r => r["error"] == "-").ToDictionary(r => r["id"], r => Params(r, f32));
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        Type pt = f32 ? typeof(CosmoParamsF32) : typeof(CosmoParams);
        Type ft = f32 ? typeof(float) : typeof(double);
        foreach (string line in File.ReadLines(Path.Combine(root, "csharp", "not-in-this-package.tsv")))
        {
            if (!string.IsNullOrWhiteSpace(line)) exceptions.Add(line.Split('\t')[0]);
        }

        MethodInfo[] methods = typeof(Cosmology).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int rows = 0;
        foreach (var r in Table(root, file))
        {
            if (!models.TryGetValue(r["model"], out object? p))
            {
                continue;
            }

            string fn = r["function"];
            MethodInfo? m = methods.FirstOrDefault(x => x.Name == Pascal(fn) && x.GetParameters()[0].ParameterType == pt);
            if (m is null)
            {
                Fail($"{file}: no method for {fn}");
                continue;
            }

            string[] inputs = file.StartsWith("inverse", StringComparison.Ordinal) ? [r["value"]] : [r["z"], r["z2"]];
            object[] args = [p, .. inputs.Take(m.GetParameters().Length - 1).Select(s => Convert.ChangeType(Num(s), ft, CultureInfo.InvariantCulture))];
            bool inv = file.StartsWith("inverse", StringComparison.Ordinal);
            string o = inv ? r["z"] : r["o"];
            string at = $"{file} {fn} {r["model"]} {string.Join(",", inputs)}";
            rows++;
            try
            {
                double y = Convert.ToDouble(m.Invoke(null, args), CultureInfo.InvariantCulture);
                if (o == "-")
                {
                    Fail($"{at}: expected an error, got {y}");
                    continue;
                }

                double want = Num(o);
                double bound = Num(r["k"]) * eps * Num(r["scale"]);
                Check(Math.Abs(y - want) <= bound, $"{at}: got {y:R}, want {want:R}, bound {bound:R}");
            }
            catch (TargetInvocationException e) when (e.InnerException is CosmoException ce)
            {
                Check(o == "-" && ce.Kind == CosmoErrorKind.NoValue, $"{at}: unexpected {ce.Message}");
            }
        }

        Check(rows > 100, $"{file}: only {rows} rows replayed");
    }

    private static void Errors()
    {
        var bad = new CosmoParams(70.0, -0.1, 0.0, 0.0, 0.0, 0.0, 0.0, CosmologyKind.Flat, DarkEnergyModel.Lambda);
        CosmoException e = Assert<CosmoException>(() => Cosmology.Model(bad));
        Check(e.Kind == CosmoErrorKind.InvalidInput && e.Position == 0, $"bad model: {e.Message}");
        Console.WriteLine("error: " + e.Message);
        var good = CosmoParams.FlatLambda(70.0, 0.3);
        CosmoException z = Assert<CosmoException>(() => Cosmology.EFunction(good, -1.0));
        Check(z.Kind == CosmoErrorKind.InvalidInput && z.Position == 1, $"bad z: {z.Message}");
        CosmoException f = Assert<CosmoException>(() => Cosmology.EFunction(CosmoParamsF32.FlatLambda(70f, 0.3f), float.NaN));
        Check(f.Kind == CosmoErrorKind.InvalidInput, $"nan z: {f.Message}");
        Check(Cosmology.EFunction(good, 0.0) == 1.0, "E(0) is 1 after errors");
        Check(Cosmology.Model(good).Flat, "model of a flat universe is flat");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void Threads()
    {
        var p = CosmoParams.FlatLambda(70.0, 0.3);
        double[] want = Enumerable.Range(0, 50).Select(i => Cosmology.ComovingDistance(p, i / 10.0)).ToArray();
        Task[] tasks = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
        {
            for (int round = 0; round < 100; round++)
            {
                for (int i = 0; i < 50; i++)
                {
                    if (Cosmology.ComovingDistance(p, i / 10.0) != want[i])
                    {
                        Fail($"thread result differs at {i}");
                        return;
                    }
                }
            }
        })).ToArray();
        Task.WaitAll(tasks);
    }

    private static void Loader()
    {
        string message = NativeLoader.MissingMessage;
        Check(message.Contains("RICEMATH_COSMO_LIB", StringComparison.Ordinal), "message names the variable");
        Check(message.Contains(NativeLoader.ExpectedFileName, StringComparison.Ordinal), "message names the file");
        Check(Cosmology.Version.Length > 0, "version text");
    }

    private static void Page(string root)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        Check(page.Contains("<!-- user-page -->", StringComparison.Ordinal), "user-page mark");
        foreach (string name in typeof(Cosmology).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).Distinct())
        {
            if (!name.StartsWith("get_", StringComparison.Ordinal))
            {
                Check(page.Contains("### " + name, StringComparison.Ordinal), $"page lacks ### {name}");
            }
        }

        Match output = Regex.Match(page, @"<!-- expected output of csharp/tests/Example.cs -->\s*```text\n(.*?)```", RegexOptions.Singleline);
        Check(output.Success && output.Groups[1].Value == Example.Run(), "example output on the page is not the output of Example.cs");
        Match halo = Regex.Match(page, @"<!-- expected output of csharp/tests/HaloExample.cs -->\s*```text\n(.*?)```", RegexOptions.Singleline);
        Check(halo.Success && halo.Groups[1].Value == HaloExample.Run(), "halo example output on the page is not the output of HaloExample.cs");
        Match uncertain = Regex.Match(page, @"<!-- expected output of csharp/tests/UncertainExample.cs -->\s*```text\n(.*?)```", RegexOptions.Singleline);
        Check(uncertain.Success && uncertain.Groups[1].Value == UncertainExample.Run(), "uncertain example output on the page is not the output of UncertainExample.cs");
    }
}
