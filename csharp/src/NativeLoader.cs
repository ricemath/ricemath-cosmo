using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Cosmo;

/// <summary>Finds the C library: the file named by RICEMATH_COSMO_LIB, then the package, then the system search.</summary>
public static class NativeLoader
{
    /// <summary>The name of the environment variable that holds the path of the library file.</summary>
    public const string EnvironmentVariable = "RICEMATH_COSMO_LIB";

    /// <summary>Gets the file name of the library on this system.</summary>
    public static string ExpectedFileName =>
        OperatingSystem.IsWindows() ? "ricemath_cosmo_capi.dll" :
        OperatingSystem.IsMacOS() ? "libricemath_cosmo_capi.dylib" :
        "libricemath_cosmo_capi.so";

    /// <summary>Gets the text of the error when no library can be loaded.</summary>
    public static string MissingMessage =>
        $"The C library cannot be loaded. Set {EnvironmentVariable} to the full path of {ExpectedFileName}, " +
        "or install the package that holds it, or put the file where the system looks for libraries.";

    internal static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Native.Library)
        {
            return 0;
        }

        string? env = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out nint fromEnv))
            {
                return fromEnv;
            }

            throw new DllNotFoundException(
                $"{EnvironmentVariable} is set to '{env}', but that file cannot be loaded. The expected file name is {ExpectedFileName}.");
        }

        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        string[] folders =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", $"{os}-{arch}", "native"),
            AppContext.BaseDirectory,
        ];
        foreach (string folder in folders)
        {
            if (NativeLibrary.TryLoad(Path.Combine(folder, ExpectedFileName), out nint fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(name, assembly, searchPath, out nint fromSystem) ||
            NativeLibrary.TryLoad(ExpectedFileName, assembly, searchPath, out fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(MissingMessage);
    }
}
