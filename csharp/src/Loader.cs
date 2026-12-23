using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Sampling;

/// <summary>Finds the C library: the file named by RICEMATH_SAMPLING_LIB, else the file of the package, else the system search.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_SAMPLING_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_sampling_capi.dll" :
        OperatingSystem.IsMacOS() ? "libricemath_sampling_capi.dylib" : "libricemath_sampling_capi.so";

    internal static void Init() => NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out nint h))
            {
                return h;
            }

            throw new DllNotFoundException($"The file named by the environment variable {Variable} ({file}) cannot be loaded; the expected file name is {FileName}.");
        }

        string rid = (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux") + "-" +
            RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint p))
        {
            return p;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out nint s))
        {
            return s;
        }

        throw new DllNotFoundException($"The C library {FileName} was not found. Set the environment variable {Variable} to the full path of {FileName}, or put the file where the system finds libraries.");
    }
}
