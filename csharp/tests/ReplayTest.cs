using System;
using System.Linq;
using RiceMath.Sampling;

namespace RiceMath.Sampling.Tests;

/// <summary>Replays the tables of tests/fixtures/ through the C# binding.</summary>
internal static class ReplayTest
{
    private static double Draw64(string fn, double[] a, NextU64 r) => fn switch
    {
        "standard_normal" => Sampling.StandardNormal(r),
        "normal" => Sampling.Normal(a[0], a[1], r),
        "normal_tail" => Sampling.NormalTail(a[0], r),
        "exponential" => Sampling.Exponential(a[0], r),
        "weibull" => Sampling.Weibull(a[0], a[1], r),
        "gumbel" => Sampling.Gumbel(a[0], a[1], r),
        "logistic" => Sampling.Logistic(a[0], a[1], r),
        "cauchy" => Sampling.Cauchy(a[0], a[1], r),
        "pareto" => Sampling.Pareto(a[0], a[1], r),
        "gamma" => Sampling.Gamma(a[0], a[1], r),
        "beta" => Sampling.Beta(a[0], a[1], r),
        "chi_squared" => Sampling.ChiSquared(a[0], r),
        "student_t" => Sampling.StudentT(a[0], r),
        "uniform_fine" => Sampling.UniformFine(r),
        _ => throw new ArgumentException(fn),
    };

    private static float Draw32(string fn, double[] d, NextU64 r)
    {
        float[] a = Array.ConvertAll(d, x => (float)x);
        return fn switch
        {
            "standard_normal" => Sampling.StandardNormalF32(r),
            "normal" => Sampling.Normal(a[0], a[1], r),
            "normal_tail" => Sampling.NormalTail(a[0], r),
            "exponential" => Sampling.Exponential(a[0], r),
            "weibull" => Sampling.Weibull(a[0], a[1], r),
            "gumbel" => Sampling.Gumbel(a[0], a[1], r),
            "logistic" => Sampling.Logistic(a[0], a[1], r),
            "cauchy" => Sampling.Cauchy(a[0], a[1], r),
            "pareto" => Sampling.Pareto(a[0], a[1], r),
            "gamma" => Sampling.Gamma(a[0], a[1], r),
            "beta" => Sampling.Beta(a[0], a[1], r),
            "chi_squared" => Sampling.ChiSquared(a[0], r),
            "student_t" => Sampling.StudentT(a[0], r),
            "uniform_fine" => Sampling.UniformFineF32(r),
            _ => throw new ArgumentException(fn),
        };
    }

    private static bool ErrorMatches(string want, SamplingException e)
    {
        if (want.StartsWith("InvalidInput:", StringComparison.Ordinal))
        {
            return e.Kind == ErrorKind.InvalidInput && e.Field == want[13..];
        }

        return (want == "NoValue" && e.Kind == ErrorKind.NoValue) || (want == "NoConvergence" && e.Kind == ErrorKind.NoConvergence);
    }

    private static T LastOf<T>(string variant, Func<NextU64, T> draw, NextU64 r)
    {
        T last = default!;
        ulong n = Support.Part(variant, 'i', 0) + 1;
        for (ulong i = 0; i < n; i++)
        {
            last = draw(r);
        }

        return last;
    }

    private static double Stratified<T>(bool latin, bool f32, int n, int d, int idx, ulong seed)
    {
        var g = new Support.SplitMix64(seed);
        if (f32)
        {
            float[] o = new float[n * d];
            if (latin)
            {
                Sampling.LatinHypercube((ulong)n, o, new uint[n], g.Next);
            }
            else
            {
                Sampling.Stratified(o, g.Next);
            }

            return o[idx];
        }

        double[] o64 = new double[n * d];
        if (latin)
        {
            Sampling.LatinHypercube((ulong)n, o64, new uint[n], g.Next);
        }
        else
        {
            Sampling.Stratified(o64, g.Next);
        }

        return o64[idx];
    }

    private static void FloatFile(string file, bool f32)
    {
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        int count = 0;
        foreach (string[] r in Support.Rows("tests/fixtures/" + file))
        {
            string fn = r[0];
            string tag = $"{file} {fn} {r[1]} {r[2]}";
            double[] a = Support.Doubles(r[2]);
            ulong seed = Support.Part(r[1], 's', 0);
            Func<double> run;
            if (fn == "uniform_open")
            {
                ulong bits = ulong.Parse(r[1][1..]);
                run = () => f32 ? Sampling.UniformOpenF32(bits) : Sampling.UniformOpen(bits);
            }
            else if (fn is "stratified" or "latin_hypercube")
            {
                int n = (int)a[0];
                int d = a.Length > 1 ? (int)a[1] : 1;
                int idx = (int)Support.Part(r[1], 'i', 0);
                run = () => Stratified<double>(fn == "latin_hypercube", f32, n, d, idx, seed);
            }
            else
            {
                run = () =>
                {
                    var src = new Support.SplitMix64(seed);
                    return f32 ? LastOf(r[1], s => Draw32(fn, a, s), src.Next) : LastOf(r[1], s => Draw64(fn, a, s), src.Next);
                };
            }

            count++;
            bool wantError = r[3] != "-";
            try
            {
                double y = run();
                if (wantError)
                {
                    Support.Check(false, $"{tag}: no error, wanted {r[3]}");
                    continue;
                }

                double o = Support.Number(r[4]);
                double bound = Support.Number(r[7]) * eps * Support.Number(r[6]);
                bool ok = bound <= 0 ? BitConverter.DoubleToInt64Bits(y) == BitConverter.DoubleToInt64Bits(o) : Math.Abs(y - o) <= bound;
                if (ok && r[8] != "-")
                {
                    double x = Support.Number(r[8]);
                    ok = Math.Abs(y - x) <= bound + Math.Abs(x - o);
                }

                Support.Check(ok, $"{tag}: got {y}, expected {o}");
            }
            catch (SamplingException e)
            {
                Support.Check(wantError && ErrorMatches(r[3], e), $"{tag}: {e.Message} wanted {r[3]}");
            }
        }

        Support.Check(count > 1000, $"{file}: only {count} rows");
    }

    private static void Integers()
    {
        int count = 0;
        foreach (string[] r in Support.Rows("tests/fixtures/integers.tsv"))
        {
            string fn = r[0];
            string tag = $"integers {fn} {r[1]} {r[2]}";
            ulong seed = Support.Part(r[1], 's', 0);
            bool f32 = r[1].StartsWith("f32/", StringComparison.Ordinal);
            var rng = new Support.SplitMix64(seed);
            NextU64 src = rng.Next;
            bool wantError = r[3] != "-";
            ulong[] want = Support.Ulongs(r[4]);
            try
            {
                ulong[] got;
                switch (fn)
                {
                    case "splitmix64":
                        got = new[] { src(), src(), src(), src() };
                        break;
                    case "uniform_below":
                        ulong bound = ulong.Parse(r[2]);
                        got = new[] { LastOf(r[1], s => Sampling.UniformBelow(bound, s), src) };
                        break;
                    case "shuffle":
                        ulong[] items = Enumerable.Range(0, int.Parse(r[2])).Select(i => (ulong)i).ToArray();
                        Sampling.ShuffleU64(items, src);
                        got = items;
                        break;
                    case "bernoulli":
                        double p = Support.Number(r[2]);
                        got = new[] { LastOf(r[1], s => (f32 ? Sampling.Bernoulli((float)p, s) : Sampling.Bernoulli(p, s)) ? 1UL : 0UL, src) };
                        break;
                    case "geometric":
                        double q = Support.Number(r[2]);
                        got = new[] { LastOf(r[1], s => f32 ? Sampling.Geometric((float)q, s) : Sampling.Geometric(q, s), src) };
                        break;
                    case "bernoulli_ratio":
                        ulong[] nd = Support.Ulongs(r[2]);
                        got = new[] { LastOf(r[1], s => Sampling.BernoulliRatio(nd[0], nd[1], s) ? 1UL : 0UL, src) };
                        break;
                    case "choose_sorted":
                        ulong[] nk = Support.Ulongs(r[2]);
                        ulong[] chosen = new ulong[nk[1]];
                        Sampling.ChooseSorted(nk[0], chosen, src);
                        got = chosen;
                        break;
                    case "reservoir_offer":
                        ulong[] rk = Support.Ulongs(r[2]);
                        ulong[] kept = new ulong[rk[1]];
                        ulong seen = 0;
                        for (ulong item = 0; item < rk[0]; item++)
                        {
                            Sampling.ReservoirOffer(kept, ref seen, item, src);
                        }

                        got = kept.Take((int)Math.Min(rk[0], rk[1])).ToArray();
                        break;
                    case "weighted_reservoir_offer":
                        int k = (int)Support.Part(r[1], 'k', 0);
                        double[] w = Support.Doubles(r[2]);
                        ulong[] held = new ulong[k];
                        nuint len = 0;
                        double[] keys = new double[k];
                        float[] keys32 = new float[k];
                        for (int i = 0; i < w.Length; i++)
                        {
                            if (f32)
                            {
                                Sampling.WeightedReservoirOffer(held, keys32, ref len, (ulong)i, (float)w[i], src);
                            }
                            else
                            {
                                Sampling.WeightedReservoirOffer(held, keys, ref len, (ulong)i, w[i], src);
                            }
                        }

                        got = held.Take((int)len).ToArray();
                        break;
                    case "alias_build":
                    case "alias_sample":
                        ulong[] weights = Support.Ulongs(r[2]);
                        ulong[] threshold = new ulong[weights.Length];
                        uint[] alias = new uint[weights.Length];
                        ulong total = Sampling.AliasBuild(weights, threshold, alias, new uint[weights.Length]);
                        if (fn == "alias_build")
                        {
                            got = new[] { total }.Concat(threshold).Concat(alias.Select(x => (ulong)x)).ToArray();
                        }
                        else
                        {
                            got = new[] { LastOf(r[1], s => Sampling.AliasSample(threshold, alias, total, s), src) };
                        }

                        break;
                    default:
                        throw new ArgumentException(fn);
                }

                if (wantError)
                {
                    Support.Check(false, $"{tag}: no error, wanted {r[3]}");
                }
                else
                {
                    Support.Check(got.SequenceEqual(want), $"{tag}: got [{string.Join(",", got)}] expected [{string.Join(",", want)}]");
                }
            }
            catch (SamplingException e)
            {
                Support.Check(wantError && ErrorMatches(r[3], e), $"{tag}: {e.Message}");
            }

            count++;
        }

        Support.Check(count > 450, $"integers: only {count} rows");
    }

    internal static void Run()
    {
        FloatFile("values.tsv", false);
        FloatFile("values_f32.tsv", true);
        Integers();
    }
}
