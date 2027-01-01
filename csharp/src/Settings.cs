using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;

namespace RiceMath.Cosmo;

/// <summary>The documentation and the value of one key.</summary>
/// <param name="Key">The name of the key.</param>
/// <param name="Value">A number, or the name of a set for a choice.</param>
/// <param name="StdDev">The standard deviation, or NaN when the key has none.</param>
/// <param name="Unit">The unit text.</param>
/// <param name="Citation">The source of the default.</param>
/// <param name="Locator">The place in the source.</param>
/// <param name="Origin">Where the value came from: default, program, env, or file:path.</param>
public sealed record SettingDescription(string Key, object? Value, double StdDev, string Unit, string Citation, string Locator, string Origin);

/// <summary>The settings record of the C library: values, <c>ricemath.yml</c> and <c>.env</c> text and the environment.</summary>
/// <remarks>
/// C# reads the file and the environment; the C parser reads the text. The order of the sources, last wins:
/// defaults, the file named by <c>RICEMATH_CONFIG</c>, the variables <c>RICEMATH_COSMO_*</c>, the program
/// (<see cref="Set(string, double)"/>), the settings argument of a function. No folder is searched.
/// A config error is a <see cref="CosmoException"/> with <see cref="CosmoException.Line"/> and <see cref="CosmoException.Key"/>.
/// An object of this class is not safe for concurrent changes.
/// </remarks>
public sealed class Settings
{
    private static readonly string[] Selects = ["parameters", "halo_reference", "concentration_relation", "multiplicity_function"];
    private static string[]? keyCache;

    private readonly byte[] block;
    private readonly nint pointer;
    private readonly nuint size;
    private readonly SortedDictionary<string, string> source = new(StringComparer.Ordinal);

    private Settings()
    {
        size = Native.rm_cosmo_settings_size();
        nuint align = Native.rm_cosmo_settings_align();
        block = GC.AllocateArray<byte>((int)(size + align), pinned: true);
        nint start = Marshal.UnsafeAddrOfPinnedArrayElement(block, 0);
        pointer = (start + (nint)align - 1) & ~((nint)align - 1);
        Check(Native.rm_cosmo_settings_default(pointer), default, string.Empty);
    }

    /// <summary>Gets the pointer of the block, for the calls of the C library.</summary>
    internal nint Pointer => pointer;

    /// <summary>Makes the default settings, each value with its cited source.</summary>
    /// <returns>New settings.</returns>
    public static Settings Default() => new();

    /// <summary>Builds the checked flat model from these settings.</summary>
    /// <returns>Double precision model parameters for the cosmology functions.</returns>
    /// <exception cref="CosmoException">The model is invalid or required radiation parameters are absent.</exception>
    public CosmoParams Cosmology()
    {
        Check(Native.rm_cosmo_settings_cosmology(pointer, out CosmoParams result, out NativeDetail detail), detail, string.Empty);
        return result;
    }

    /// <summary>Copies the settings.</summary>
    /// <returns>An independent copy with the same values and sources.</returns>
    public Settings Copy()
    {
        var copy = new Settings();
        byte[] bytes = new byte[(int)size];
        Marshal.Copy(pointer, bytes, 0, bytes.Length);
        Marshal.Copy(bytes, 0, copy.pointer, bytes.Length);
        foreach (KeyValuePair<string, string> item in source)
        {
            copy.source[item.Key] = item.Value;
        }

        return copy;
    }

    /// <summary>Reads one <c>.yml</c> file, or a <c>.env</c> file when the name ends with <c>.env</c>.</summary>
    /// <param name="path">The file.</param>
    /// <returns>New settings: defaults, then the file.</returns>
    public static Settings FromFile(string path)
    {
        var settings = new Settings();
        settings.Read(path);
        return settings;
    }

    /// <summary>Reads the defaults, the file named by <c>RICEMATH_CONFIG</c>, then the variables <c>RICEMATH_COSMO_*</c> of the process.</summary>
    /// <returns>New settings.</returns>
    public static Settings FromEnvironment()
    {
        var variables = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (System.Collections.DictionaryEntry item in Environment.GetEnvironmentVariables())
        {
            variables[(string)item.Key] = (string?)item.Value ?? string.Empty;
        }

        return FromEnvironment(variables);
    }

    /// <summary>Reads the defaults, the file named by <c>RICEMATH_CONFIG</c>, then the variables <c>RICEMATH_COSMO_*</c> of a map.</summary>
    /// <param name="environment">The variables.</param>
    /// <returns>New settings.</returns>
    public static Settings FromEnvironment(IReadOnlyDictionary<string, string> environment)
    {
        ArgumentNullException.ThrowIfNull(environment);
        var settings = new Settings();
        if (environment.TryGetValue("RICEMATH_CONFIG", out string? path) && path.Length > 0)
        {
            settings.Read(path);
        }

        foreach (string name in environment.Keys.Order(StringComparer.Ordinal))
        {
            if (name.StartsWith("RICEMATH_COSMO_", StringComparison.Ordinal) && name != "RICEMATH_COSMO_LIB")
            {
                settings.ApplyEnvVar(name, environment[name], "env");
            }
        }

        return settings;
    }

    /// <summary>Reads the value of one key.</summary>
    /// <param name="key">A key such as <c>parameters.h0</c> or <c>w0</c>; add <c>_sd</c> for the standard deviation.</param>
    /// <returns>The value.</returns>
    public double Get(string key)
    {
        Check(Native.rm_cosmo_settings_get(pointer, key, out double value, out NativeDetail detail), detail, string.Empty);
        return value;
    }

    /// <summary>Reads the name of the set or the choice of one key.</summary>
    /// <param name="key">One of <c>parameters</c>, <c>halo_reference</c>, <c>concentration_relation</c>, <c>multiplicity_function</c>.</param>
    /// <returns>The name.</returns>
    public string GetNamed(string key) =>
        (string?)ChoiceMap().GetValueOrDefault(key) ?? throw new ArgumentException("not a choice: " + key, nameof(key));

    /// <summary>Sets the value of a key.</summary>
    /// <param name="key">The key.</param>
    /// <param name="value">The new value.</param>
    public void Set(string key, double value)
    {
        Dictionary<string, object> before = Snapshot();
        Check(Native.rm_cosmo_settings_set(pointer, key, value, out NativeDetail detail), detail, string.Empty);
        Mark(before, "program");
    }

    /// <summary>Sets the value of a key and its standard deviation.</summary>
    /// <param name="key">The key.</param>
    /// <param name="value">The new value.</param>
    /// <param name="stdDev">The standard deviation.</param>
    public void Set(string key, double value, double stdDev)
    {
        Dictionary<string, object> before = Snapshot();
        Check(Native.rm_cosmo_settings_set_with_sd(pointer, key, value, stdDev, out NativeDetail detail), detail, string.Empty);
        Mark(before, "program");
    }

    /// <summary>Sets a set or a choice by its name.</summary>
    /// <param name="key">The key, for example <c>parameters</c>.</param>
    /// <param name="name">The name of the set.</param>
    public void SetNamed(string key, string name)
    {
        Dictionary<string, object> before = Snapshot();
        Check(Native.rm_cosmo_settings_set_named(pointer, key, name, out NativeDetail detail), detail, string.Empty);
        Mark(before, "program");
    }

    /// <summary>Applies the text of a <c>.yml</c> file. A text with an error changes nothing.</summary>
    /// <param name="text">The text.</param>
    /// <param name="origin">The source shown by <see cref="Describe"/>.</param>
    /// <returns>The number of lines applied.</returns>
    public int ApplyYaml(string text, string origin = "program")
    {
        Dictionary<string, object> before = Snapshot();
        Check(Native.rm_cosmo_settings_apply_yaml(pointer, text, out nuint applied, out NativeDetail detail), detail, text);
        Mark(before, origin);
        return (int)applied;
    }

    /// <summary>Applies the text of a <c>.env</c> file. Lines without the prefix <c>RICEMATH_COSMO_</c> are not used.</summary>
    /// <param name="text">The text.</param>
    /// <param name="origin">The source shown by <see cref="Describe"/>.</param>
    /// <returns>The number of lines applied.</returns>
    public int ApplyEnvText(string text, string origin = "program")
    {
        Dictionary<string, object> before = Snapshot();
        Check(Native.rm_cosmo_settings_apply_env_text(pointer, text, out nuint applied, out NativeDetail detail), detail, text);
        Mark(before, origin);
        return (int)applied;
    }

    /// <summary>Applies one variable.</summary>
    /// <param name="name">The variable name.</param>
    /// <param name="value">The text of the value.</param>
    /// <param name="origin">The source shown by <see cref="Describe"/>.</param>
    /// <returns>False when the name has not the prefix <c>RICEMATH_COSMO_</c>.</returns>
    public bool ApplyEnvVar(string name, string value, string origin = "env")
    {
        Dictionary<string, object> before = Snapshot();
        Check(Native.rm_cosmo_settings_apply_env_var(pointer, name, value, out int applied, out NativeDetail detail), detail, string.Empty);
        Mark(before, origin);
        return applied != 0;
    }

    /// <summary>Writes the settings as <c>.yml</c> text that <see cref="ApplyYaml"/> reads back.</summary>
    /// <returns>The text.</returns>
    public string Yaml()
    {
        byte[] buffer = new byte[16384];
        Check(Native.rm_cosmo_settings_yaml(pointer, buffer, (nuint)buffer.Length, out _, out NativeDetail detail), detail, string.Empty);
        int n = Array.IndexOf(buffer, (byte)0);
        return Encoding.UTF8.GetString(buffer, 0, n < 0 ? buffer.Length : n);
    }

    /// <summary>Gives the 64-bit fingerprint of the settings.</summary>
    /// <returns>The fingerprint.</returns>
    public ulong Fingerprint()
    {
        Check(Native.rm_cosmo_settings_fingerprint(pointer, out ulong value, out NativeDetail detail), detail, string.Empty);
        return value;
    }

    /// <summary>Checks that each number is inside the range of its key.</summary>
    public void Validate() => Check(Native.rm_cosmo_settings_validate(pointer, out NativeDetail detail), detail, string.Empty);

    /// <summary>Gives, for each key, the value, the standard deviation, the unit, the citation, the locator and the source.</summary>
    /// <returns>The descriptions by key.</returns>
    public IReadOnlyDictionary<string, SettingDescription> Describe()
    {
        var result = new Dictionary<string, SettingDescription>(StringComparer.Ordinal);
        Dictionary<string, object> choices = ChoiceMap();
        string[] all = Keys();
        for (int i = 0; i < all.Length; i++)
        {
            string key = all[i];
            if (key.EndsWith("_sd", StringComparison.Ordinal))
            {
                continue;
            }

            Info(i, out _, out string unit, out string citation, out string locator);
            bool choice = Array.IndexOf(Selects, key) >= 0;
            object? value = choice ? choices.GetValueOrDefault(key) : TryGet(key);
            double sd = choice ? double.NaN : TryGet(key + "_sd");
            string origin = source.GetValueOrDefault(key) ?? source.GetValueOrDefault(key + "_sd") ?? "default";
            result[key] = new SettingDescription(key, value, sd, unit, citation, locator, origin);
        }

        return result;
    }

    /// <inheritdoc />
    public override string ToString() => $"Settings(fingerprint={Fingerprint():x16})";

    private static void Check(int code, in NativeDetail detail, string text)
    {
        if (code != 0)
        {
            throw text.Length > 0 ? CosmoException.FromText(code, in detail, text) : CosmoException.From(code, in detail);
        }
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int n = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(n < 0 ? bytes : bytes[..n]);
    }

    private static void Info(int index, out string key, out string unit, out string citation, out string locator)
    {
        Check(Native.rm_cosmo_settings_info((nuint)index, out NativeKeyInfo info, out NativeDetail detail), detail, string.Empty);
        key = Text(info.Key);
        unit = Text(info.Unit);
        citation = Text(info.Citation);
        locator = Text(info.Locator);
    }

    private static string[] Keys()
    {
        if (keyCache is null)
        {
            int count = (int)Native.rm_cosmo_settings_info_count();
            string[] found = new string[count];
            for (int i = 0; i < count; i++)
            {
                Info(i, out found[i], out _, out _, out _);
            }

            keyCache = found;
        }

        return keyCache;
    }

    private void Read(string path)
    {
        string text = File.ReadAllText(path, Encoding.UTF8);
        string name = Path.GetFileName(path);
        string label = "file:" + path;
        if (name.EndsWith(".env", StringComparison.Ordinal) || name.StartsWith(".env", StringComparison.Ordinal))
        {
            ApplyEnvText(text, label);
        }
        else
        {
            ApplyYaml(text, label);
        }
    }

    private double TryGet(string key) =>
        Native.rm_cosmo_settings_get(pointer, key, out double value, out _) == 0 ? value : double.NaN;

    private Dictionary<string, object> ChoiceMap()
    {
        string text = Yaml();
        var found = new Dictionary<string, object>(StringComparer.Ordinal);
        Match m = Regex.Match(text, @"^ {2}halo_reference: (\S+)", RegexOptions.Multiline);
        if (m.Success)
        {
            found["halo_reference"] = m.Groups[1].Value;
        }

        foreach (string name in new[] { "parameters", "concentration_relation", "multiplicity_function" })
        {
            m = Regex.Match(text, "^ {2}" + name + @":[^\n]*\n {4}set: (\S+)", RegexOptions.Multiline);
            if (m.Success)
            {
                found[name] = m.Groups[1].Value;
            }
        }

        return found;
    }

    private Dictionary<string, object> Snapshot()
    {
        Dictionary<string, object> snap = ChoiceMap();
        foreach (string key in Keys())
        {
            if (Array.IndexOf(Selects, key) >= 0)
            {
                continue;
            }

            foreach (string suffix in new[] { string.Empty, "_sd" })
            {
                double value = TryGet(key + suffix);
                if (!double.IsNaN(value))
                {
                    snap[key + suffix] = value;
                }
            }
        }

        return snap;
    }

    private void Mark(Dictionary<string, object> before, string label)
    {
        foreach (KeyValuePair<string, object> item in Snapshot())
        {
            if (!before.TryGetValue(item.Key, out object? old) || !old.Equals(item.Value))
            {
                source[item.Key] = label;
            }
        }
    }
}
