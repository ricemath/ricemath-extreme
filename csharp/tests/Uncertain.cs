using System.Globalization;
using System.Reflection;
using RiceMath.Extreme;

namespace RiceMath.Extreme.Tests;

internal static partial class Program
{
    private static readonly double[] StdDevs = [0.01, 0.02, 0.03, 0.005, 0.01];

    // Given plain calls with double, float and int arguments, when they compile and run, then no cast is needed and the bits are those of the plain path.
    private static void PlainOverloads()
    {
        double d = Extreme.GevPdf(1.2, 0.5, 1.5, -0.7);
        double mixed = Extreme.GevPdf(1, 0.5, 2, -0.7f);
        float f = Extreme.GevPdf(1.2f, 0.5f, 1.5f, -0.7f);
        double viaExact = Extreme.GevPdf(Measured.Exact(1.2), Measured.Exact(0.5), Measured.Exact(1.5), Measured.Exact(-0.7)).Value;
        Check(BitConverter.DoubleToInt64Bits(d) == BitConverter.DoubleToInt64Bits(viaExact), "uncertain value differs from plain bits");
        Check(float.IsFinite(f) && double.IsFinite(mixed), "plain call gave no number");
        Check(Extreme.GevReturnLevel(100, 10, 2, 0.1) == Extreme.GevReturnLevel(100.0, 10.0, 2.0, 0.1), "int call differs");
    }

    private static string Snake(string name) =>
        string.Concat(name.Select((c, i) => char.IsUpper(c) && i > 0 ? "_" + char.ToLowerInvariant(c) : char.ToLowerInvariant(c).ToString()));

    // Given the reference table, when the overloads run, then Value equals the plain bits and StdDev and the gradient agree.
    private static void UncertainReplay()
    {
        int rows = 0;
        var methods = typeof(Extreme).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] f = line.Split('\t');
            string name = f[0];
            int output = 0;
            string method = name;
            if (name.EndsWith("_l1", StringComparison.Ordinal) || name.EndsWith("_l2", StringComparison.Ordinal) || name.EndsWith("_l3", StringComparison.Ordinal))
            {
                output = name[^1] - '1';
                method = name[..^1] + "_moments";
            }
            else if (name.Contains("_gradient_", StringComparison.Ordinal))
            {
                output = name[^1] - '0';
                method = name[..^2];
            }

            int n = (f.Length - 1) / 2;
            double[] all = f.Skip(1).Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            double[] input = all[..n];
            double[] want = all[n..];
            string pascal = string.Concat(method.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
            var plain = methods.Single(m => m.Name == pascal && m.GetParameters().Length == n && m.GetParameters().All(p => p.ParameterType == typeof(double)));
            var overload = methods.Single(m => m.Name == pascal && m.GetParameters().Length == n && m.GetParameters().All(p => p.ParameterType == typeof(Measured)));
            object? plainResult = plain.Invoke(null, input.Cast<object>().ToArray());
            double plainValue = plainResult switch
            {
                double x => x,
                double[] a => a[output],
                LMoments l => output == 0 ? l.L1 : output == 1 ? l.L2 : l.L3,
                _ => throw new InvalidOperationException("unknown plain result"),
            };
            var measured = input.Select((x, i) => (object)new Measured(x, StdDevs[i % StdDevs.Length])).ToArray();
            object? raw = overload.Invoke(null, measured);
            var result = raw is UncertainResult[] many ? many[output] : (UncertainResult)raw!;
            if (!result.IsAvailable)
            {
                continue;
            }

            Check(BitConverter.DoubleToInt64Bits(result.Value) == BitConverter.DoubleToInt64Bits(plainValue), $"{name}: value bits differ");
            if (result.Warnings.Count > 0)
            {
                continue;
            }

            double sum = 0;
            for (int i = 0; i < n; i++)
            {
                double tol = (1e-9 * Math.Max(Math.Abs(want[i]), 1e-6)) + 1e-14;
                Check(Math.Abs(result.Gradient[i] - want[i]) <= tol, $"{name}: gradient {i} is {result.Gradient[i]}, want {want[i]}");
                sum += want[i] * want[i] * StdDevs[i % StdDevs.Length] * StdDevs[i % StdDevs.Length];
            }

            Check(Math.Abs(result.StdDev - Math.Sqrt(sum)) <= (1e-6 * Math.Sqrt(sum)) + 1e-14, $"{name}: std_dev differs");
            rows++;
        }

        Check(rows > 100, $"only {rows} reference rows replayed");
    }

    // Given bad standard deviations, a warning case and a correlation, when the calls run, then errors name std_dev and the warning names the input.
    private static void UncertainBehaviour()
    {
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            var error = Assert<ExtremeException>(() => Extreme.GevPdf(new Measured(1.2, bad), Measured.Exact(0.5), Measured.Exact(1.5), Measured.Exact(-0.7)));
            Check(error.Kind == ErrorKind.InvalidStdDev && error.Message.Contains("std_dev", StringComparison.Ordinal), "std_dev error not named");
        }

        var exact = Extreme.GevReturnLevel(Measured.Exact(100), Measured.Exact(10), Measured.Exact(2), Measured.Exact(0.1));
        Check(exact.StdDev == 0 && exact.Warnings.Count == 0, "exact inputs must give std_dev 0");

        var near = Extreme.GevReturnLevel(Measured.Exact(100), Measured.Exact(10), new Measured(2, 1.2), Measured.Exact(0.1));
        Check(near.Warnings.Count == 1 && near.Warnings[0] == "near_limit: input scale", "near_limit warning missing: " + near);
        Check(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString hides the warning");

        double[] value = [100, 10, 2, 0.1];
        double[] sd = [0, 0.1, 0.1, 0.01];
        double[] eye = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
        var a = Extreme.GevReturnLevelPropagate(value, sd, []);
        var b = Extreme.GevReturnLevelPropagate(value, sd, eye);
        Check(a.StdDev == b.StdDev, "identity correlation differs from none");
        Assert<ExtremeException>(() => Extreme.GevReturnLevelPropagate(value, sd, [1, 0]));
        Assert<ExtremeException>(() => Extreme.GevReturnLevelPropagate(value[..3], sd, []));
        var wrong = Assert<ExtremeException>(() => Extreme.GevPdf(Measured.Exact(1), Measured.Exact(0), Measured.Exact(-1), Measured.Exact(0)));
        Check(wrong.Kind == ErrorKind.InvalidInput, "nominal outside range must be an error");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T error)
        {
            return error;
        }

        throw new InvalidOperationException($"expected {typeof(T).Name}");
    }

    // Given the uncertain example of the page, when it runs, then it prints the output that the page shows.
    private static void UncertainPageExample()
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var level = Extreme.GevReturnLevel(Measured.Exact(100), new Measured(10, 0.5), new Measured(2, 0.2), new Measured(0.1, 0.05));
        string text = "uncertain return level: " + level;
        Check(readme.Contains(text, StringComparison.Ordinal), "page output differs: " + text);
        var warn = Extreme.GevReturnLevel(Measured.Exact(100), new Measured(10, 0.5), new Measured(2, 1.2), new Measured(0.1, 0.05));
        Check(readme.Contains("warning output: " + warn, StringComparison.Ordinal), "page warning output differs: " + warn);
    }
}
