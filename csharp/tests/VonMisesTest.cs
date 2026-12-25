using System;
using System.Globalization;

namespace RiceMath.Sampling.Tests;

/// <summary>Compares the mean of cos of VonMises with tests/fixtures/von_mises.tsv, and checks one invalid input.</summary>
internal static class VonMisesTest
{
    internal static void Run()
    {
        const int N = 20000;
        foreach (string[] row in Support.Rows("tests/fixtures/von_mises.tsv"))
        {
            double k = double.Parse(row[1], CultureInfo.InvariantCulture);
            if (k < 0.3 || k > 20)
            {
                continue;
            }

            double want = double.Parse(row[2], CultureInfo.InvariantCulture);
            foreach (bool narrow in new[] { false, true })
            {
                var rng = new Support.SplitMix64(7);
                var c = new double[N];
                double sum = 0;
                for (int i = 0; i < N; i++)
                {
                    double x = narrow ? Sampling.VonMises(0.7f, (float)k, rng.Next) : Sampling.VonMises(0.7, k, rng.Next);
                    c[i] = Math.Cos(x - 0.7);
                    sum += c[i];
                }

                double mean = sum / N;
                double ss = 0;
                foreach (double v in c)
                {
                    ss += (v - mean) * (v - mean);
                }

                double se = Math.Sqrt(ss / (N - 1) / N);
                double tol = (5 * se) + (narrow ? 1e-4 : 0);
                Support.Check(Math.Abs(mean - want) <= tol, $"VonMises k={k} narrow={narrow}: {mean} want {want}");
            }
        }

        try
        {
            Sampling.VonMises(0.0, -1.0, new Support.SplitMix64(1).Next);
            Support.Check(false, "VonMises(0, -1) gave no error");
        }
        catch (SamplingException e)
        {
            Support.Check(e.Kind == ErrorKind.InvalidInput && e.Field == "concentration", "von mises error " + e);
        }

        try
        {
            Sampling.VonMises(0.0, 1.0, () => throw new InvalidOperationException("source failed"));
            Support.Check(false, "a throwing source gave no error");
        }
        catch (InvalidOperationException)
        {
        }
    }
}
