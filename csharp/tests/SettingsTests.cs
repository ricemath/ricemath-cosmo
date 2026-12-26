namespace RiceMath.Cosmo.Tests;

/// <summary>Given the settings record, checks the config cases, the order of the sources and the settings argument.</summary>
internal static partial class Program
{
    private const string Yaml = "cosmo:\n  parameters: planck2018_ttteee_lowe_lensing_bao\n  parameters.h0: 70\n  parameters.h0_sd: 1.2\n  include_radiation: 0\n  halo_reference: 'mean'\n";

    private static void SettingsCases(string root)
    {
        _ = root;
        Settings s = Settings.Default();
        Check(s.Get("parameters.h0") == 67.36 && s.Get("parameters.h0_sd") == 0.54 && s.Get("w0") == -1.0 && s.Get("halo_overdensity") == 200.0, "default values");
        Check(s.GetNamed("parameters") == "planck2018_ttteee_lowe_lensing", "default set");
        s.Validate();
        Check(s.Describe()["parameters.h0"].Origin == "default", "source default");

        Check(s.ApplyYaml(Yaml) == 5, "five lines applied");
        Check(s.Get("parameters.h0") == 70.0 && s.Get("parameters.h0_sd") == 1.2 && s.Get("parameters.om0") == 0.3111, "yaml values");
        Check(s.GetNamed("halo_reference") == "mean", "choice");
        Check(s.Describe()["parameters.h0"].Origin == "program", "source program");
        ulong before = s.Fingerprint();
        const string bad = "cosmo:\n  halo_overdensti: 5\n";
        try
        {
            s.ApplyYaml(bad);
            Fail("a bad key was accepted");
        }
        catch (CosmoException e)
        {
            Check(e.Line == 2 && e.Key == "halo_overdensti", $"line and key: {e.Line} {e.Key}");
            Check(e.Message.Contains("line 2", StringComparison.Ordinal), "message has the line");
        }

        Check(s.Fingerprint() == before, "a failed apply changes nothing");
        Settings again = Settings.Default();
        again.ApplyYaml(s.Yaml());
        Check(again.Fingerprint() == s.Fingerprint(), "written text reads back");
        Check(Settings.Default().ApplyYaml("a: 1\n") == 0 && Settings.Default().ApplyYaml(string.Empty) == 0, "no cosmo lines");

        Settings n = Settings.Default();
        Check(n.ApplyEnvText("RICEMATH_COSMO_W0=-0.9\nOTHER=1\n") == 1 && n.Get("w0") == -0.9, "env text");
        Check(!n.ApplyEnvVar("HOME", "x"), "not a key variable");
        Check(n.ApplyEnvVar("RICEMATH_COSMO_HALO_OVERDENSITY", "500") && n.Get("halo_overdensity") == 500.0, "variable");
        n.SetNamed("parameters", "planck2018_ttteee_lowe_lensing_bao");
        Check(n.GetNamed("parameters") == "planck2018_ttteee_lowe_lensing_bao", "set_named");
        Check(n.Copy().Fingerprint() == n.Fingerprint(), "copy");
        try
        {
            n.Set("no_such_key", 1.0);
            Fail("an unknown key was accepted");
        }
        catch (CosmoException)
        {
        }

        string folder = Directory.CreateTempSubdirectory("ricemath-settings").FullName;
        string file = Path.Combine(folder, "ricemath.yml");
        File.WriteAllText(file, "cosmo:\n  w0: -0.9\n  wa: 0.1\n");
        Settings g = Settings.FromFile(file);
        Check(g.Get("w0") == -0.9 && g.Describe()["w0"].Origin == "file:" + file, "from file");
        Check(Settings.FromEnvironment(new Dictionary<string, string>()).Get("w0") == -1.0, "no source");
        var viaFile = new Dictionary<string, string> { ["RICEMATH_CONFIG"] = file };
        Settings f = Settings.FromEnvironment(viaFile);
        Check(f.Get("w0") == -0.9 && f.Get("wa") == 0.1 && f.Get("halo_overdensity") == 200.0, "file");
        viaFile["RICEMATH_COSMO_W0"] = "-0.8";
        Settings both = Settings.FromEnvironment(viaFile);
        Check(both.Get("w0") == -0.8 && both.Get("wa") == 0.1, "variable after file");
        both.Set("w0", -0.7);
        Check(both.Get("w0") == -0.7, "program after variable");
        try
        {
            Settings.FromEnvironment(new Dictionary<string, string> { ["RICEMATH_CONFIG"] = Path.Combine(folder, "missing.yml") });
            Fail("a missing file was accepted");
        }
        catch (FileNotFoundException)
        {
        }

        Settings m = Settings.Default();
        m.Set("parameters.h0", 70.0);
        m.Set("parameters.om0", 0.3);
        m.Set("include_radiation", 0.0);
        double flat = Cosmology.ComovingDistance(CosmoParams.FlatLambda(70.0, 0.3), 1.0);
        double viaSettings = Cosmology.ComovingDistance(1.0, m);
        Check(Math.Abs(viaSettings - flat) <= 1e-9 * flat, $"settings give the model result: {viaSettings} {flat}");
        Settings changed = Settings.Default();
        changed.Set("w0", -0.6);
        Check(Cosmology.ComovingDistance(1.0, changed) != Cosmology.ComovingDistance(1.0, Settings.Default()), "changed setting");
        try
        {
            Cosmology.ComovingDistance(-1.0, m);
            Fail("a bad redshift was accepted");
        }
        catch (CosmoException e)
        {
            Check(e.Kind == CosmoErrorKind.InvalidInput, "invalid input");
        }
    }
}
