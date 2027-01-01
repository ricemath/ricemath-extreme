using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Extreme;

namespace RiceMath.Extreme.Tests;

internal static partial class Program
{
    private static int failures;

    private static string root = string.Empty;

    private static int Main(string[] args)
    {
        root = FindRoot();
        string stream = args.Length > 0 ? args[0] : Path.Combine(root, "target", "python", "fixture_results.tsv");
        Run("header coverage", Coverage);
        Run("fixture replay", () => Replay(stream));
        Run("error details", ErrorDetails);
#if !PACKAGE_REPLAY
        Run("loader message", LoaderMessage);
#endif
        Run("plain overloads stay unambiguous", PlainOverloads);
        Run("uncertain reference replay", UncertainReplay);
        Run("uncertain behaviour", UncertainBehaviour);
        Run("page example", PageExample);
        Run("uncertain page example", UncertainPageExample);
        Run("four threads", Threads);
        Console.WriteLine(failures == 0 ? "C# tests: all passed" : $"C# tests: {failures} failed");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine($"ok   {name}");
        }
        catch (Exception error)
        {
            failures++;
            Console.WriteLine($"FAIL {name}: {error.Message}");
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string FindRoot()
    {
        var folder = new DirectoryInfo(AppContext.BaseDirectory);
        while (folder is not null && !File.Exists(Path.Combine(folder.FullName, "capi", "include", "ricemath_extreme.h")))
        {
            folder = folder.Parent;
        }

        return folder?.FullName ?? throw new InvalidOperationException("repository root not found");
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(part => char.ToUpperInvariant(part[0]) + part[1..]));

    private static bool DeferredNumberForm(string name, HashSet<string> names) =>
        new[] { "_ratio", "_i64" }.Any(suffix =>
            name.EndsWith(suffix, StringComparison.Ordinal) && names.Contains(name[..^suffix.Length]));

    // Given each function of the header, when this runs, then it has a C# method or a named reason in the README.
    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_extreme.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var methods = typeof(Extreme).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var exceptions = new HashSet<string>();
        string? listed = readme.Split("## Functions not exposed", 2).ElementAtOrDefault(1)?.Split("\n## ", 2)[0];
        Check(listed is not null, "README has no section 'Functions not exposed'");
        foreach (Match m in Regex.Matches(listed!, @"`rm_extreme_(\w+)`"))
        {
            exceptions.Add(m.Groups[1].Value);
        }

        var declarations = Regex.Matches(header, @"int32_t rm_extreme_(\w+)\(|const char \*rm_extreme_(\w+)\(");
        var names = declarations.Select(m => m.Groups[1].Success ? m.Groups[1].Value : m.Groups[2].Value).ToHashSet();
        Check(names.Count == declarations.Count, "duplicate C declaration");
        Check(DeferredNumberForm("gev_pdf_ratio", new HashSet<string> { "gev_pdf" }), "paired ratio form");
        Check(DeferredNumberForm("gev_pdf_i64", new HashSet<string> { "gev_pdf" }), "paired integer form");
        Check(!DeferredNumberForm("unknown_ratio", names), "unpaired ratio must stay in coverage");
        Check(!DeferredNumberForm("unknown_i64", names), "unpaired integer must stay in coverage");
        Check(!DeferredNumberForm("gev_pdf_other", names), "unknown suffix must stay in coverage");
        Check(listed!.Contains("the forms of this language come with its own task", StringComparison.Ordinal)
            && listed.Contains("`_ratio` and `_i64`", StringComparison.Ordinal)
            && listed.Contains("plain C function exists", StringComparison.Ordinal), "undocumented number form exclusions");
        int count = 0;
        int excluded = 0;
        foreach (Match m in declarations)
        {
            string name = m.Groups[1].Success ? m.Groups[1].Value : m.Groups[2].Value;
            if (DeferredNumberForm(name, names))
            {
                excluded++;
                continue;
            }

            bool narrow = name.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = narrow ? name[..^4] : name;
            var found = methods.Where(method => method.Name == Pascal(baseName)).ToArray();
            bool covered = found.Length > 0;
            if (covered && narrow)
            {
                covered = found.Any(method => method.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal)));
            }

            Check(covered || exceptions.Contains(name), $"no method and no reason for {name}");
            if (covered)
            {
                Check(readme.Contains($"### {Pascal(baseName)}", StringComparison.Ordinal), $"README lacks {Pascal(baseName)}");
            }

            count++;
        }

        Check(count > 100, "header parse found too few functions");
        Check(excluded > 0 && count + excluded == names.Count, "incomplete header coverage");
        Console.WriteLine($"     C# header coverage: {count} functions, {excluded} documented number form exclusions");
    }

    private static double[] Decode(string text) =>
        text.Length == 0
            ? []
            : text.Split(',').Select(w => BitConverter.Int64BitsToDouble(long.Parse(w, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();

    // Given the repository fixtures, when replayed, then each result equals the fixture bits.
    private static void Replay(string stream)
    {
        string catalog = File.ReadAllText(Path.Combine(root, "wasm", "src", "lib.rs"))
            .Split("pub const FUNCTION_NAMES:", 2)[1].Split("];", 2)[0];
        var names = Regex.Matches(catalog, "c\"(\\w+)\"").Select(m => m.Groups[1].Value).ToList();
        var seen = new HashSet<string>();
        int count = 0;
        int end = -1;
        foreach (string line in File.ReadLines(stream))
        {
            Check(end == -1, "row after END");
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                end = int.Parse(line[4..], CultureInfo.InvariantCulture);
                continue;
            }

            string[] f = line.Split('\t');
            Check(f.Length == 8 && f[0] == "R", "invalid stream row");
            string key = names[int.Parse(f[2], CultureInfo.InvariantCulture)] + (f[1] == "f32" ? "_f32" : string.Empty);
            seen.Add(key);
            int expectedStatus = int.Parse(f[6], CultureInfo.InvariantCulture);
            try
            {
                double[] actual = Dispatch.Call(key, Decode(f[4]));
                Check(expectedStatus == 0, $"expected an error: {line}");
                double[] expected = Decode(f[5]);
                Check(actual.Length == expected.Length, $"result length {key} {f[3]}");
                for (int i = 0; i < expected.Length; i++)
                {
                    Check(BitConverter.DoubleToInt64Bits(actual[i]) == BitConverter.DoubleToInt64Bits(expected[i]), $"result bits {key} {f[3]} component {i}");
                }
            }
            catch (ExtremeException error)
            {
                int code = (int)error.Kind + (error.Position is int p ? 256 * (p + 1) : 0);
                Check(code == expectedStatus, $"status {key} {f[3]}: expected {expectedStatus}, got {code}");
                Check((error.Field.Length == 0 ? "-" : error.Field) == f[7], $"field {key} {f[3]}");
                Check(error.Reason.Length > 0, "missing reason");
            }

            count++;
        }

        Check(end == count && count > 10000, "missing or wrong END");
        Check(seen.Count == names.Count * 2, "replay must cover both widths of every function");
        Console.WriteLine($"     replayed {count} rows, equal bits");
    }

    // Given input that the library rejects, when a method is called, then the exception names kind and fields.
    private static void ErrorDetails()
    {
        var bad = Assert<ExtremeException>(() => Extreme.GevCdf(1.0, 0.0, -1.0, 0.1));
        Check(bad.Kind == ErrorKind.InvalidInput && bad.Field == "scale" && bad.Position == 2 && bad.Reason.Length > 0, "scale error fields");
        var empty = Assert<ExtremeException>(() => Extreme.GevFitPwm(ReadOnlySpan<double>.Empty));
        Check(empty.Kind != ErrorKind.NullPointer, "empty data must not be a null pointer");
        var nan = Assert<ExtremeException>(() => Extreme.SampleLMoments([1.0, double.NaN, 3.0]));
        Check(nan.Field == "data" && nan.Kind == ErrorKind.InvalidInput && nan.Reason.Length > 0, $"bad element {nan.Message} {nan.Index}");
        Assert<ArgumentException>(() => Extreme.GevReturnLevelVariance(100.0, 0.0, 1.0, 0.1, new double[4]));
        Check(Extreme.Version().Length > 0, "version");
    }

    private static T Assert<T>(Func<object> call)
        where T : Exception
    {
        try
        {
            call();
        }
        catch (T error)
        {
            return error;
        }

        throw new InvalidOperationException("expected " + typeof(T).Name);
    }

#if !PACKAGE_REPLAY
    // Given a missing library, when the loader fails, then the message names the variable and the file.
    private static void LoaderMessage()
    {
        string message = Loader.MissingMessage();
        Check(message.Contains("RICEMATH_EXTREME_LIB", StringComparison.Ordinal) && message.Contains(Loader.FileName, StringComparison.Ordinal), "message");
    }
#endif

    // Given the example of the page, when it runs, then it prints the output that the page shows.
    private static void PageExample()
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        double level = Extreme.GevReturnLevel(100.0, 10.0, 2.0, 0.1);
        double chance = Extreme.GevSf(level, 10.0, 2.0, 0.1);
        string text = "return level: " + level.ToString("F6", CultureInfo.InvariantCulture)
            + "\nexceedance probability: " + chance.ToString("F6", CultureInfo.InvariantCulture);
        Check(readme.Contains(text, StringComparison.Ordinal), "page output differs: " + text);
    }

    // Given 4 threads, when each calls the library, then every result equals the single thread result.
    private static void Threads()
    {
        double[] data = [2.2, 2.9, 3.1, 3.3, 3.6, 3.8, 4.1, 4.4, 4.7, 5.1, 5.9, 6.3];
        Params serial = Extreme.GevFitPwm(data);
        double level = Extreme.GevReturnLevel(100.0, serial.Loc, serial.Scale, serial.Shape);
        int bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                if (Extreme.GevFitPwm(data) != serial || Extreme.GevReturnLevel(100.0, serial.Loc, serial.Scale, serial.Shape) != level)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(bad == 0, $"{bad} thread results differ");
    }
}
