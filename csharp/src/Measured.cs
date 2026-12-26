using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.Extreme;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. It must be finite and not negative. Zero is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input: its standard deviation is zero.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0);

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    /// <param name="name">The name of the input, for the message.</param>
    public void Check(string name)
    {
        if (!double.IsFinite(StdDev) || StdDev < 0)
        {
            throw ExtremeException.InvalidStdDev(name, StdDev);
        }
    }
}

[StructLayout(LayoutKind.Sequential)]
internal struct MeasuredOutNative
{
    internal double Value;
    internal double StdDev;
    internal int Note;
}

/// <summary>One output of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed class UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string function;
    private readonly string reason;

    internal UncertainResult(string function, MeasuredOutNative native, double[] gradient, string[] names, string reason)
    {
        this.function = function;
        value = native.Value;
        stdDev = native.StdDev;
        this.gradient = gradient;
        int kind = native.Note & 255;
        int input = (native.Note >> 8) - 1;
        IsAvailable = kind != 2;
        this.reason = IsAvailable ? string.Empty : (reason.Length > 0 ? reason : "the output is not available");
        var warnings = new List<string>();
        if (kind == 1)
        {
            warnings.Add(input >= 0 && input < names.Length ? $"near_limit: input {names[input]}" : "near_limit");
        }

        Warnings = warnings;
    }

    /// <summary>Gets a value that tells if this output is available.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the warnings, for example <c>near_limit: input shape</c>. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the value. It has the same bits as the plain call. Throws when the output is not available.</summary>
    public double Value => Available(value);

    /// <summary>Gets the standard deviation, in the unit of the value. Throws when the output is not available.</summary>
    public double StdDev => Available(stdDev);

    /// <summary>Gets the partial derivatives of this output for each input, in plain order. Throws when not available.</summary>
    public IReadOnlyList<double> Gradient => Available(gradient);

    /// <summary>Gets the reason why the output is not available, or an empty string.</summary>
    public string Reason => reason;

    /// <inheritdoc />
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return $"unavailable: {reason}";
        }

        string text = string.Create(CultureInfo.InvariantCulture, $"{value:R} +/- {stdDev:R}");
        return Warnings.Count == 0 ? text : $"{text} (warning: {string.Join("; ", Warnings)})";
    }

    internal static string ReasonOf(in NativeDetail detail)
    {
        unsafe
        {
            fixed (byte* r = detail.Reason)
            {
                int length = 0;
                while (length < 128 && r[length] != 0)
                {
                    length++;
                }

                return System.Text.Encoding.UTF8.GetString(r, length);
            }
        }
    }

    internal static void CheckShape(string function, int inputs, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation)
    {
        if (value.Length != inputs)
        {
            throw ExtremeException.Invalid(function, "value", $"expected {inputs} values, found {value.Length}");
        }

        if (stdDev.Length != inputs)
        {
            throw ExtremeException.Invalid(function, "std_dev", $"expected {inputs} standard deviations, found {stdDev.Length}");
        }

        if (correlation.Length != 0 && correlation.Length != inputs * inputs)
        {
            throw ExtremeException.Invalid(function, "correlation", $"expected {inputs * inputs} numbers or none, found {correlation.Length}");
        }

        for (int i = 0; i < inputs; i++)
        {
            new Measured(value[i], stdDev[i]).Check("std_dev");
        }
    }

    private T Available<T>(T item) =>
        IsAvailable ? item : throw ExtremeException.Unavailable(function, reason);
}
