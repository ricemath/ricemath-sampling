using System;
using System.Linq;
using System.Threading.Tasks;

namespace RiceMath.Sampling.Tests;

/// <summary>Checks that 4 threads give the same results as one thread.</summary>
internal static class ThreadTest
{
    private static double[] Run(ulong seed)
    {
        var rng = new Support.SplitMix64(seed);
        double[] o = new double[2000];
        for (int i = 0; i < o.Length; i++)
        {
            o[i] = i % 2 == 0 ? Sampling.Gamma(2.5, 1.0, rng.Next) : Sampling.Normal(0.0, 1.0, rng.Next);
        }

        return o;
    }

    internal static void RunAll()
    {
        double[][] single = Enumerable.Range(0, 4).Select(t => Run(100 + (ulong)t)).ToArray();
        Task<double[]>[] jobs = Enumerable.Range(0, 4).Select(t => Task.Run(() =>
        {
            double[] last = Array.Empty<double>();
            for (int round = 0; round < 5; round++)
            {
                last = Run(100 + (ulong)t);
            }

            return last;
        })).ToArray();
        for (int t = 0; t < 4; t++)
        {
            Support.Check(single[t].SequenceEqual(jobs[t].Result), $"thread {t} differs");
        }
    }
}
