using System;
using System.Globalization;
using System.IO;

namespace RiceMath.Sampling.Tests;

/// <summary>Checks VonMises against tests/fixtures/von_mises.tsv, a bad input and a source that throws.</summary>
internal static class VonMisesTest
{
    private const int Draws = 200_000;

    internal static void Run()
    {
        int rows = 0;
        double bound = 5.0 * 0.71 / Math.Sqrt(Draws);
        foreach (string line in File.ReadAllLines(Support.RepoFile("tests/fixtures/von_mises.tsv")))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] c = line.Split('\t');
            double k = double.Parse(c[1], CultureInfo.InvariantCulture);
            double mean = double.Parse(c[2], CultureInfo.InvariantCulture);
            var rng = new Support.SplitMix64(11);
            double sum = 0.0;
            for (int i = 0; i < Draws; i++)
            {
                double x = Sampling.VonMises(0.0, k, rng.Next);
                Support.Check(x > -Math.PI - 1e-12 && x <= Math.PI, $"k {k}: {x} out of range");
                sum += Math.Cos(x);
            }

            Support.Check(Math.Abs((sum / Draws) - mean) < bound, $"k {k}: mean cos {sum / Draws} expected {mean}");
            rows++;
        }

        Support.Check(rows >= 5, $"only {rows} reference rows");

        var g = new Support.SplitMix64(3);
        float f = Sampling.VonMises(0.5f, 2.0f, g.Next);
        Support.Check(f > -(float)Math.PI - 1e-6f && f <= (float)Math.PI + 1e-6f, "f32 range " + f);

        try
        {
            Sampling.VonMises(0.0, -1.0, g.Next);
            Support.Check(false, "VonMises(0, -1) gave no error");
        }
        catch (SamplingException e)
        {
            Support.Check(e.Kind == ErrorKind.InvalidInput && e.Field == "concentration" && e.ArgumentIndex == 1, "bad k: " + e);
        }

        try
        {
            Sampling.VonMises(double.NaN, 1.0, g.Next);
            Support.Check(false, "VonMises(NaN, 1) gave no error");
        }
        catch (SamplingException e)
        {
            Support.Check(e.Field == "location" && e.ArgumentIndex == 0, "bad location: " + e);
        }

        var boom = new InvalidOperationException("boom");
        try
        {
            Sampling.VonMises(0.0, 1.0, () => throw boom);
            Support.Check(false, "a source that throws gave no error");
        }
        catch (InvalidOperationException e)
        {
            Support.Check(ReferenceEquals(e, boom), "another exception came back");
        }

        Support.Check(Sampling.UniformBelow(10, g.Next) < 10, "the library does not work after an error");
    }
}
