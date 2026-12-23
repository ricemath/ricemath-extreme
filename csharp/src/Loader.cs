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

    internal static string PortableRid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return $"{os}-{arch}";
    }

    private static string[] CandidateFolders() =>
    [
        Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native"),
        Path.Combine(AppContext.BaseDirectory, "runtimes", PortableRid(), "native"),
        AppContext.BaseDirectory,
    ];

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

        foreach (string folder in CandidateFolders())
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
