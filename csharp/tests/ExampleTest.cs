namespace RiceMath.Sampling.Tests;

/// <summary>Runs the example of csharp/README.md and checks its printed output.</summary>
internal static class ExampleTest
{
    internal static void Run()
    {
        var rng = new Support.SplitMix64(42);
        double x = Sampling.Normal(10.0, 2.0, rng.Next);
        string line = x.ToString("F6", System.Globalization.CultureInfo.InvariantCulture);
        string page = System.IO.File.ReadAllText(Support.RepoFile("csharp/README.md"));
        Support.Check(page.Contains("Output: " + line, System.StringComparison.Ordinal), "the example output of the page is not " + line);
    }
}
