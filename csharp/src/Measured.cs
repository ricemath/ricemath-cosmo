using System.Globalization;

namespace RiceMath.Cosmo;

/// <summary>A number with a standard deviation. A standard deviation of 0 marks an exact input.</summary>
public readonly record struct Measured
{
    /// <summary>Makes a measured number. The standard deviation must be finite and not negative.</summary>
    public Measured(double value, double stdDev)
    {
        if (!double.IsFinite(stdDev) || stdDev < 0.0)
        {
            throw CosmoException.Local(CosmoErrorKind.BadStdDev, "std_dev", "the std_dev must be finite and not negative");
        }

        Value = value;
        StdDev = stdDev;
    }

    /// <summary>Gets the nominal value.</summary>
    public double Value { get; init; }

    /// <summary>Gets the standard deviation, in the unit of the value.</summary>
    public double StdDev { get; init; }

    /// <summary>Makes an exact input: its standard deviation is 0.</summary>
    public static Measured Exact(double value) => new(value, 0.0);
}

/// <summary>The inputs of a universe model, each real field a measured number.</summary>
public readonly record struct MeasuredParams(
    Measured H0,
    Measured Om0,
    Measured Ode0,
    Measured TCmb0,
    Measured NEff,
    Measured W0,
    Measured Wa,
    CosmologyKind Kind,
    DarkEnergyModel DarkEnergy)
{
    /// <summary>Makes a model whose fields are all exact.</summary>
    public static MeasuredParams Exact(CosmoParams p) => new(
        Measured.Exact(p.H0), Measured.Exact(p.Om0), Measured.Exact(p.Ode0), Measured.Exact(p.TCmb0),
        Measured.Exact(p.NEff), Measured.Exact(p.W0), Measured.Exact(p.Wa), p.Kind, p.DarkEnergy);

    internal CosmoParams Nominal() => new(H0.Value, Om0.Value, Ode0.Value, TCmb0.Value, NEff.Value, W0.Value, Wa.Value, Kind, DarkEnergy);
}

/// <summary>The result of an uncertain call: value, std_dev, gradient and warnings.</summary>
public sealed class MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly string reason;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        this.reason = reason;
    }

    /// <summary>Gets a value that tells if the output is available.</summary>
    public bool IsAvailable => reason.Length == 0;

    /// <summary>Gets the nominal value. Throws <see cref="CosmoException"/> when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw CosmoException.Local(CosmoErrorKind.Unavailable, "value", reason);

    /// <summary>Gets the standard deviation. Throws <see cref="CosmoException"/> when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw CosmoException.Local(CosmoErrorKind.Unavailable, "std_dev", reason);

    /// <summary>Gets the partial derivatives of the value for each input, in the order of the plain call.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings, for example near_limit with the name of the input.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason when the output is unavailable, else an empty text.</summary>
    public string Reason => reason;

    /// <summary>Shows the value, the std_dev and each warning.</summary>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return "unavailable: " + reason;
        }

        string text = string.Create(CultureInfo.InvariantCulture, $"{value:R} +/- {stdDev:R}");
        foreach (string w in Warnings)
        {
            text += " (warning: " + w + ")";
        }

        return text;
    }
}
