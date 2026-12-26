using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Cosmo;

/// <summary>The geometry of the universe model.</summary>
public enum CosmologyKind
{
    /// <summary>A flat universe.</summary>
    Flat = 0,

    /// <summary>A curved universe.</summary>
    Curved = 1,
}

/// <summary>The form of the dark energy.</summary>
public enum DarkEnergyModel
{
    /// <summary>A cosmological constant.</summary>
    Lambda = 0,

    /// <summary>A constant equation of state; the value is W0.</summary>
    ConstantW = 1,

    /// <summary>The form w0 plus wa.</summary>
    W0Wa = 2,
}

/// <summary>The kind of an error of the C library.</summary>
public enum CosmoErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The quantity has no value there.</summary>
    NoValue = 2,

    /// <summary>An iteration did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A pointer argument is null.</summary>
    NullPointer = 4,

    /// <summary>The library panicked.</summary>
    Panic = 5,

    /// <summary>An error that this version does not know.</summary>
    Unknown = 6,

    /// <summary>A std_dev is negative, infinite or NaN, or the std_dev array has the wrong size.</summary>
    BadStdDev = 7,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 8,

    /// <summary>An output is unavailable, for example at a jump of the formula.</summary>
    Unavailable = 9,
}

/// <summary>The inputs of a universe model, in double precision. The Hubble constant is in km/s/Mpc, the temperature in K.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct CosmoParams(
    double H0,
    double Om0,
    double Ode0,
    double TCmb0,
    double NEff,
    double W0,
    double Wa,
    CosmologyKind Kind,
    DarkEnergyModel DarkEnergy)
{
    /// <summary>A flat universe with a cosmological constant and no radiation.</summary>
    public static CosmoParams FlatLambda(double h0, double om0) =>
        new(h0, om0, 0.0, 0.0, 0.0, 0.0, 0.0, CosmologyKind.Flat, DarkEnergyModel.Lambda);
}

/// <summary>The inputs of a universe model, in single precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct CosmoParamsF32(
    float H0,
    float Om0,
    float Ode0,
    float TCmb0,
    float NEff,
    float W0,
    float Wa,
    CosmologyKind Kind,
    DarkEnergyModel DarkEnergy)
{
    /// <summary>A flat universe with a cosmological constant and no radiation.</summary>
    public static CosmoParamsF32 FlatLambda(float h0, float om0) =>
        new(h0, om0, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, CosmologyKind.Flat, DarkEnergyModel.Lambda);
}

/// <summary>The density parameters of a model, in double precision.</summary>
public readonly record struct ModelValues(
    double H0,
    double Om0,
    double Ode0,
    double Ogamma0,
    double Onu0,
    double Or0,
    double Ok0,
    bool Flat)
{
    internal ModelValues(NativeModel n)
        : this(n.H0, n.Om0, n.Ode0, n.Ogamma0, n.Onu0, n.Or0, n.Ok0, n.Flat != 0)
    {
    }
}

/// <summary>The density parameters of a model, in single precision.</summary>
public readonly record struct ModelValuesF32(
    float H0,
    float Om0,
    float Ode0,
    float Ogamma0,
    float Onu0,
    float Or0,
    float Ok0,
    bool Flat)
{
    internal ModelValuesF32(NativeModelF32 n)
        : this(n.H0, n.Om0, n.Ode0, n.Ogamma0, n.Onu0, n.Or0, n.Ok0, n.Flat != 0)
    {
    }
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeModel
{
    public double H0;
    public double Om0;
    public double Ode0;
    public double Ogamma0;
    public double Onu0;
    public double Or0;
    public double Ok0;
    public int Flat;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeModelF32
{
    public float H0;
    public float Om0;
    public float Ode0;
    public float Ogamma0;
    public float Onu0;
    public float Or0;
    public float Ok0;
    public int Flat;
}

[InlineArray(32)]
internal struct Chars32
{
    private byte element;
}

[InlineArray(128)]
internal struct Chars128
{
    private byte element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Chars32 Field;
    public Chars128 Reason;
}

/// <summary>The error of a call of the library. The numeric status of the C library is never given back.</summary>
public sealed class CosmoException : Exception
{
    /// <summary>Gets the kind of the error.</summary>
    public CosmoErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the argument at fault among all C arguments, or null.</summary>
    public int? Position { get; }

    /// <summary>Gets the name of the field at fault, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text of the library, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count or size, when the library gives it.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the found count or size, when the library gives it.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the element at fault, when the library gives it.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, when the library gives it.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the found value, when the library gives it.</summary>
    public double? FoundValue { get; }

    /// <summary>Gets the line of the config text at fault, counted from 1, or null.</summary>
    public int? Line => Index is null ? null : (int)Index.Value;

    /// <summary>Gets the key or the word of the config text at fault, or an empty text.</summary>
    public string Key => Field;

    private CosmoException(string message, CosmoErrorKind kind, int? position, string field, string reason, NativeDetail d)
        : base(message)
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = (d.Set & 1) != 0 ? d.Expected : null;
        Found = (d.Set & 2) != 0 ? d.Found : null;
        Index = (d.Set & 4) != 0 ? d.Index : null;
        ExpectedValue = (d.Set & 8) != 0 ? d.ExpectedValue : null;
        FoundValue = (d.Set & 16) != 0 ? d.FoundValue : null;
    }

    internal static CosmoException Local(CosmoErrorKind kind, string field, string reason) =>
        new($"{kind} (field {field}): {reason}", kind, null, field, reason, default);

    internal static CosmoException FromText(int code, in NativeDetail detail, string text)
    {
        CosmoException basic = From(code, in detail);
        if ((detail.Set & 4) == 0)
        {
            return basic;
        }

        byte[] bytes = Encoding.UTF8.GetBytes(text);
        string key = basic.Field;
        if (detail.Expected < detail.Found && detail.Found <= (ulong)bytes.Length)
        {
            key = Encoding.UTF8.GetString(bytes, (int)detail.Expected, (int)(detail.Found - detail.Expected));
        }

        CosmoErrorKind kind = basic.Kind;
        return new CosmoException($"{basic.Message} (key {key}, line {detail.Index})", kind, basic.Position, key, basic.Reason, detail);
    }

    internal static CosmoException From(int code, in NativeDetail detail)
    {
        int raw = code & 255;
        CosmoErrorKind kind = raw is (>= 1 and <= 5) or (>= 7 and <= 9) ? (CosmoErrorKind)raw : CosmoErrorKind.Unknown;
        int? position = (code >> 8) > 0 ? (code >> 8) - 1 : null;
        string field = Text(detail.Field);
        string reason = Text(detail.Reason);
        string where = position is null ? string.Empty : $" at argument {position}";
        string why = reason.Length == 0 ? string.Empty : $": {reason}";
        string named = field.Length == 0 ? string.Empty : $" (field {field})";
        return new CosmoException($"{kind}{where}{named}{why}", kind, position, field, reason, detail);
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int n = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(n < 0 ? bytes : bytes[..n]);
    }
}

[InlineArray(48)]
internal struct Chars48
{
    private byte element;
}

[InlineArray(64)]
internal struct Chars64
{
    private byte element;
}

[InlineArray(160)]
internal struct Chars160
{
    private byte element;
}

[InlineArray(192)]
internal struct Chars192
{
    private byte element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeKeyInfo
{
    public int HasDefault;
    public double DefaultValue;
    public double Min;
    public double Max;
    public int MinOpen;
    public Chars48 Key;
    public Chars32 Unit;
    public Chars64 DefaultName;
    public Chars160 Citation;
    public Chars64 Locator;
    public Chars192 Text;
}
