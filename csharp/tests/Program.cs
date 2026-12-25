using System;
using System.IO;

namespace RiceMath.Sampling.Tests;

/// <summary>Runs every test and returns a non-zero exit code when one fails.</summary>
internal static class Program
{
    private static int Main()
    {
#if PACKAGE_REPLAY
        if (!string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_SAMPLING_LIB")))
        {
            Console.WriteLine("The package replay needs RICEMATH_SAMPLING_LIB to be unset.");
            return 1;
        }
#else
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_SAMPLING_LIB")))
        {
            string so = Support.RepoFile("target/release/libricemath_sampling_capi.so");
            if (File.Exists(so))
            {
                Environment.SetEnvironmentVariable("RICEMATH_SAMPLING_LIB", so);
            }
        }
#endif

        (string Name, Action Run)[] tests =
        {
            ("CoverageTest", CoverageTest.Run),
            ("ErrorTest", ErrorTest.Run),
            ("ReplayTest", ReplayTest.Run),
            ("VonMisesTest", VonMisesTest.Run),
            ("ThreadTest", ThreadTest.RunAll),
            ("ExampleTest", ExampleTest.Run),
        };
        foreach ((string name, Action run) in tests)
        {
            int before = Support.Failures.Count;
            try
            {
                run();
            }
            catch (Exception e)
            {
                Support.Failures.Add($"{name}: {e}");
            }

            Console.WriteLine($"{name}: {(Support.Failures.Count == before ? "ok" : "FAILED")}");
        }

        foreach (string f in Support.Failures.GetRange(0, Math.Min(20, Support.Failures.Count)))
        {
            Console.WriteLine(f);
        }

        return Support.Failures.Count == 0 ? 0 : 1;
    }
}
