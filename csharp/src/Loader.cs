using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Extreme;

public static unsafe partial class Extreme
{
    static Extreme()
    {
        NativeLibrary.SetDllImportResolver(typeof(Extreme).Assembly, Loader.Resolve);
    }

    /// <summary>Gets the version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8((nint)Native.Version()) ?? string.Empty;
}

internal static class Loader
{
    internal const string Variable = "RICEMATH_EXTREME_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_extreme_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_extreme_capi.dylib"
        : "libricemath_extreme_capi.so";

    internal static string MissingMessage() =>
        $"Cannot load the ricemath-extreme C library. Set the environment variable {Variable} to the full path of {FileName}, "
        + "or put that file in the native folder of the package or on the library search path.";

    internal static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Native.Library)
        {
            return 0;
        }

        string? path = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(path))
        {
            if (NativeLibrary.TryLoad(path, out nint fromVariable))
            {
                return fromVariable;
            }

            throw new DllNotFoundException($"{MissingMessage()} The variable {Variable} names \"{path}\", which cannot be loaded.");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        foreach (string folder in new[] { Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native"), AppContext.BaseDirectory })
        {
            if (NativeLibrary.TryLoad(Path.Combine(folder, FileName), out nint packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(Native.Library, assembly, searchPath, out nint system))
        {
            return system;
        }

        throw new DllNotFoundException(MissingMessage());
    }
}
