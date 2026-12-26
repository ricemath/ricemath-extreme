using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Extreme;

/// <summary>Location, scale and shape of a curve, in data units, data units and no unit.</summary>
/// <param name="Loc">The location or threshold, in data units.</param>
/// <param name="Scale">The scale, in data units.</param>
/// <param name="Shape">The shape (xi of Coles), without a unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Params(double Loc, double Scale, double Shape);

/// <summary>The single precision form of <see cref="Params"/>.</summary>
/// <param name="Loc">The location or threshold, in data units.</param>
/// <param name="Scale">The scale, in data units.</param>
/// <param name="Shape">The shape (xi of Coles), without a unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ParamsF32(float Loc, float Scale, float Shape);

/// <summary>The first three L-moments and the L-skewness.</summary>
/// <param name="L1">The first L-moment, in data units.</param>
/// <param name="L2">The second L-moment, in data units.</param>
/// <param name="L3">The third L-moment, in data units.</param>
/// <param name="T3">The L-skewness, without a unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LMoments(double L1, double L2, double L3, double T3);

/// <summary>The single precision form of <see cref="LMoments"/>.</summary>
/// <param name="L1">The first L-moment, in data units.</param>
/// <param name="L2">The second L-moment, in data units.</param>
/// <param name="L3">The third L-moment, in data units.</param>
/// <param name="T3">The L-skewness, without a unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LMomentsF32(float L1, float L2, float L3, float T3);

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    /// <summary>An input is out of its domain or not finite.</summary>
    InvalidInput = 1,

    /// <summary>The value does not exist for these inputs.</summary>
    NoValue = 2,

    /// <summary>A numeric search did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The native library stopped a panic.</summary>
    Panic = 5,

    /// <summary>An error that has no other kind.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    InvalidStdDev = 7,

    /// <summary>An output of an uncertain call is not available.</summary>
    Unavailable = 8,
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    internal int Code;
    internal uint Set;
    internal ulong Expected;
    internal ulong Found;
    internal ulong Index;
    internal double ExpectedValue;
    internal double FoundValue;
    internal fixed byte Field[32];
    internal fixed byte Reason[128];
}

/// <summary>The one exception of the library. It holds the error kind and the fields of the C error detail.</summary>
public sealed class ExtremeException : Exception
{
    private ExtremeException(string message, string function, ErrorKind kind, int? position, string field, string reason)
        : base(message)
    {
        Function = function;
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the name of the C function, without the prefix.</summary>
    public string Function { get; }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the C argument at fault, or null.</summary>
    public int? Position { get; }

    /// <summary>Gets the name of the input at fault, or an empty string.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count or size, when the library gives it.</summary>
    public ulong? Expected { get; private init; }

    /// <summary>Gets the count or size found, when the library gives it.</summary>
    public ulong? Found { get; private init; }

    /// <summary>Gets the index of a bad element, when the library gives it.</summary>
    public ulong? Index { get; private init; }

    /// <summary>Gets the expected number, when the library gives it.</summary>
    public double? ExpectedValue { get; private init; }

    /// <summary>Gets the number found, when the library gives it.</summary>
    public double? FoundValue { get; private init; }

    internal static unsafe ExtremeException FromStatus(string function, int status, in NativeDetail detail)
    {
        int rawKind = status & 255;
        var kind = rawKind is >= 1 and <= 7 ? (ErrorKind)rawKind : ErrorKind.UnknownError;
        int? position = (status >> 8) > 0 ? (status >> 8) - 1 : null;
        string field;
        string reason;
        fixed (byte* f = detail.Field)
        {
            field = Text(f, 32);
        }

        fixed (byte* r = detail.Reason)
        {
            reason = Text(r, 128);
        }

        string message = $"{function}: {kind}"
            + (field.Length > 0 ? $" at {field}" : string.Empty)
            + (reason.Length > 0 ? $": {reason}" : string.Empty);
        return new ExtremeException(message, function, kind, position, field, reason)
        {
            Expected = (detail.Set & 1) != 0 ? detail.Expected : null,
            Found = (detail.Set & 2) != 0 ? detail.Found : null,
            Index = (detail.Set & 4) != 0 ? detail.Index : null,
            ExpectedValue = (detail.Set & 8) != 0 ? detail.ExpectedValue : null,
            FoundValue = (detail.Set & 16) != 0 ? detail.FoundValue : null,
        };
    }

    internal static ExtremeException InvalidStdDev(string name, double found) =>
        new($"std_dev: {ErrorKind.InvalidStdDev} at {name}: std_dev must be finite and not negative", "propagate", ErrorKind.InvalidStdDev, null, "std_dev", $"std_dev of {name} must be finite and not negative")
        {
            FoundValue = found,
        };

    internal static ExtremeException Invalid(string function, string field, string reason) =>
        new($"{function}: {ErrorKind.InvalidInput} at {field}: {reason}", function, ErrorKind.InvalidInput, null, field, reason);

    internal static ExtremeException Unavailable(string function, string reason) =>
        new($"{function}: {ErrorKind.Unavailable}: {reason}", function, ErrorKind.Unavailable, null, string.Empty, reason);

    private static unsafe string Text(byte* start, int size)
    {
        int length = 0;
        while (length < size && start[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(start, length);
    }
}
