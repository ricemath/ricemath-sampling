using System.Globalization;
using System.IO;

namespace RiceMath.Sampling.Tests;

/// <summary>Runs the example of csharp/README.md and checks that its output is on the page.</summary>
internal static class ExampleTest
{
    internal static void Run()
    {
        var rng = new Support.SplitMix64(42);
        double x = Sampling.Normal(10.0, 2.0, rng.Next);
        ulong die = Sampling.UniformBelow(6, rng.Next) + 1;
        string error;
        try
        {
            Sampling.Exponential(-1.0, rng.Next);
            error = "no error";
        }
        catch (SamplingException e)
        {
            error = $"{e.Kind} in {e.Field}: {e.Reason}";
        }

        var vm = new Support.SplitMix64(42);
        double angle = Sampling.VonMises(0.0, 2.0, vm.Next);
        string page = File.ReadAllText(Support.RepoFile("csharp/README.md"));
        string[] lines =
        {
            "Normal: " + x.ToString("F6", CultureInfo.InvariantCulture),
            "VonMises: " + angle.ToString("F6", CultureInfo.InvariantCulture),
            "Die: " + die.ToString(CultureInfo.InvariantCulture),
            "Error: " + error,
        };
        foreach (string line in lines)
        {
            Support.Check(page.Contains(line, System.StringComparison.Ordinal), "the output of the example is not on the page: " + line);
        }
    }
}
