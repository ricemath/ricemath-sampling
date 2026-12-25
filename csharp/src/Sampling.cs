using System;

namespace RiceMath.Sampling;

/// <summary>The samplers of the ricemath sampling library. Each method calls the C library and throws <see cref="SamplingException"/> for input that the library rejects.</summary>
public static unsafe partial class Sampling
{
    /// <summary>The version of the C library.</summary>
    public static string Version => System.Runtime.InteropServices.Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

    /// <summary>Calls <c>rm_sampling_standard_normal</c> of the C library.</summary>
    public static unsafe double StandardNormal(NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.StandardNormal(callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_standard_normal_f32</c> of the C library.</summary>
    public static unsafe float StandardNormalF32(NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.StandardNormalF32(callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_normal</c> of the C library.</summary>
    public static unsafe double Normal(double mean, double standardDeviation, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Normal(mean, standardDeviation, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_normal_f32</c> of the C library.</summary>
    public static unsafe float Normal(float mean, float standardDeviation, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.NormalF32(mean, standardDeviation, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_normal_tail</c> of the C library.</summary>
    public static unsafe double NormalTail(double a, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.NormalTail(a, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_normal_tail_f32</c> of the C library.</summary>
    public static unsafe float NormalTail(float a, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.NormalTailF32(a, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_exponential</c> of the C library.</summary>
    public static unsafe double Exponential(double rate, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Exponential(rate, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_exponential_f32</c> of the C library.</summary>
    public static unsafe float Exponential(float rate, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.ExponentialF32(rate, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_weibull</c> of the C library.</summary>
    public static unsafe double Weibull(double shape, double scale, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Weibull(shape, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_weibull_f32</c> of the C library.</summary>
    public static unsafe float Weibull(float shape, float scale, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.WeibullF32(shape, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_gumbel</c> of the C library.</summary>
    public static unsafe double Gumbel(double location, double scale, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Gumbel(location, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_gumbel_f32</c> of the C library.</summary>
    public static unsafe float Gumbel(float location, float scale, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.GumbelF32(location, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_logistic</c> of the C library.</summary>
    public static unsafe double Logistic(double location, double scale, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Logistic(location, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_logistic_f32</c> of the C library.</summary>
    public static unsafe float Logistic(float location, float scale, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.LogisticF32(location, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_cauchy</c> of the C library.</summary>
    public static unsafe double Cauchy(double location, double scale, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Cauchy(location, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_cauchy_f32</c> of the C library.</summary>
    public static unsafe float Cauchy(float location, float scale, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.CauchyF32(location, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_von_mises</c> of the C library: a direction in radians in (-pi, pi].</summary>
    public static unsafe double VonMises(double location, double concentration, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.VonMises(location, concentration, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_von_mises_f32</c> of the C library: a direction in radians in (-pi, pi].</summary>
    public static unsafe float VonMises(float location, float concentration, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.VonMisesF32(location, concentration, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_pareto</c> of the C library.</summary>
    public static unsafe double Pareto(double shape, double scale, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Pareto(shape, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_pareto_f32</c> of the C library.</summary>
    public static unsafe float Pareto(float shape, float scale, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.ParetoF32(shape, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_gamma</c> of the C library.</summary>
    public static unsafe double Gamma(double shape, double scale, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Gamma(shape, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_gamma_f32</c> of the C library.</summary>
    public static unsafe float Gamma(float shape, float scale, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.GammaF32(shape, scale, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_beta</c> of the C library.</summary>
    public static unsafe double Beta(double a, double b, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Beta(a, b, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_beta_f32</c> of the C library.</summary>
    public static unsafe float Beta(float a, float b, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.BetaF32(a, b, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_chi_squared</c> of the C library.</summary>
    public static unsafe double ChiSquared(double degreesOfFreedom, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.ChiSquared(degreesOfFreedom, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_chi_squared_f32</c> of the C library.</summary>
    public static unsafe float ChiSquared(float degreesOfFreedom, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.ChiSquaredF32(degreesOfFreedom, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_student_t</c> of the C library.</summary>
    public static unsafe double StudentT(double degreesOfFreedom, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.StudentT(degreesOfFreedom, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_student_t_f32</c> of the C library.</summary>
    public static unsafe float StudentT(float degreesOfFreedom, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.StudentTF32(degreesOfFreedom, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_uniform_fine</c> of the C library.</summary>
    public static unsafe double UniformFine(NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.UniformFine(callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_uniform_fine_f32</c> of the C library.</summary>
    public static unsafe float UniformFineF32(NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.UniformFineF32(callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_uniform_open</c> of the C library.</summary>
    public static unsafe double UniformOpen(ulong bits)
    {
        double result = default;
        NativeDetail detail = default;
        int code = Native.UniformOpen(bits, &result, &detail);
        Callback.Finish(null, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_uniform_open_f32</c> of the C library.</summary>
    public static unsafe float UniformOpenF32(ulong bits)
    {
        float result = default;
        NativeDetail detail = default;
        int code = Native.UniformOpenF32(bits, &result, &detail);
        Callback.Finish(null, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_bernoulli</c> of the C library.</summary>
    public static unsafe bool Bernoulli(double p, NextU64 source)
    {
        int result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Bernoulli(p, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result != 0;
    }

    /// <summary>Calls <c>rm_sampling_geometric</c> of the C library.</summary>
    public static unsafe ulong Geometric(double p, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Geometric(p, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_bernoulli_f32</c> of the C library.</summary>
    public static unsafe bool Bernoulli(float p, NextU64 source)
    {
        int result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.BernoulliF32(p, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result != 0;
    }

    /// <summary>Calls <c>rm_sampling_geometric_f32</c> of the C library.</summary>
    public static unsafe ulong Geometric(float p, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.GeometricF32(p, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_bernoulli_ratio</c> of the C library.</summary>
    public static unsafe bool BernoulliRatio(ulong numerator, ulong denominator, NextU64 source)
    {
        int result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.BernoulliRatio(numerator, denominator, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result != 0;
    }

    /// <summary>Calls <c>rm_sampling_uniform_below</c> of the C library.</summary>
    public static unsafe ulong UniformBelow(ulong n, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.UniformBelow(n, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_shuffle_u64</c> of the C library.</summary>
    public static unsafe void ShuffleU64(Span<ulong> items, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (ulong* p_items = &System.Runtime.InteropServices.MemoryMarshal.GetReference(items))
        {
            int code = Native.ShuffleU64(p_items, (nuint)items.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_choose_sorted</c> of the C library.</summary>
    public static unsafe void ChooseSorted(ulong n, Span<ulong> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (ulong* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.ChooseSorted(n, p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_reservoir_offer</c> of the C library.</summary>
    public static unsafe void ReservoirOffer(Span<ulong> items, ref ulong seen, ulong item, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (ulong* p_items = &System.Runtime.InteropServices.MemoryMarshal.GetReference(items))
        {
            fixed (ulong* p_seen = &seen)
            {
                int code = Native.ReservoirOffer(p_items, (nuint)items.Length, p_seen, item, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_weighted_reservoir_offer</c> of the C library.</summary>
    public static unsafe void WeightedReservoirOffer(Span<ulong> items, Span<double> keys, ref nuint len, ulong item, double weight, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (ulong* p_items = &System.Runtime.InteropServices.MemoryMarshal.GetReference(items))
        {
            fixed (double* p_keys = &System.Runtime.InteropServices.MemoryMarshal.GetReference(keys))
            {
                fixed (nuint* p_len = &len)
                {
                    int code = Native.WeightedReservoirOffer(p_items, (nuint)items.Length, p_keys, (nuint)keys.Length, p_len, item, weight, callback.Function, callback.Context, &detail);
                    Callback.Finish(callback, code, in detail);
                }
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_weighted_reservoir_offer_f32</c> of the C library.</summary>
    public static unsafe void WeightedReservoirOffer(Span<ulong> items, Span<float> keys, ref nuint len, ulong item, float weight, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (ulong* p_items = &System.Runtime.InteropServices.MemoryMarshal.GetReference(items))
        {
            fixed (float* p_keys = &System.Runtime.InteropServices.MemoryMarshal.GetReference(keys))
            {
                fixed (nuint* p_len = &len)
                {
                    int code = Native.WeightedReservoirOfferF32(p_items, (nuint)items.Length, p_keys, (nuint)keys.Length, p_len, item, weight, callback.Function, callback.Context, &detail);
                    Callback.Finish(callback, code, in detail);
                }
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_alias_build</c> of the C library.</summary>
    public static unsafe ulong AliasBuild(ReadOnlySpan<ulong> weights, Span<ulong> threshold, Span<uint> alias, Span<uint> work)
    {
        ulong result = default;
        NativeDetail detail = default;
        fixed (ulong* p_weights = &System.Runtime.InteropServices.MemoryMarshal.GetReference(weights))
        {
            fixed (ulong* p_threshold = &System.Runtime.InteropServices.MemoryMarshal.GetReference(threshold))
            {
                fixed (uint* p_alias = &System.Runtime.InteropServices.MemoryMarshal.GetReference(alias))
                {
                    fixed (uint* p_work = &System.Runtime.InteropServices.MemoryMarshal.GetReference(work))
                    {
                        int code = Native.AliasBuild(p_weights, (nuint)weights.Length, p_threshold, (nuint)threshold.Length, p_alias, (nuint)alias.Length, p_work, (nuint)work.Length, &result, &detail);
                        Callback.Finish(null, code, in detail);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Calls <c>rm_sampling_alias_sample</c> of the C library.</summary>
    public static unsafe ulong AliasSample(ReadOnlySpan<ulong> threshold, ReadOnlySpan<uint> alias, ulong total, NextU64 source)
    {
        nuint result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (ulong* p_threshold = &System.Runtime.InteropServices.MemoryMarshal.GetReference(threshold))
        {
            fixed (uint* p_alias = &System.Runtime.InteropServices.MemoryMarshal.GetReference(alias))
            {
                int code = Native.AliasSample(p_threshold, (nuint)threshold.Length, p_alias, (nuint)alias.Length, total, callback.Function, callback.Context, &result, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
        return (ulong)result;
    }

    /// <summary>Calls <c>rm_sampling_stratified</c> of the C library.</summary>
    public static unsafe void Stratified(Span<double> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.Stratified(p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_latin_hypercube</c> of the C library.</summary>
    public static unsafe void LatinHypercube(ulong n, Span<double> result, Span<uint> perm, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            fixed (uint* p_perm = &System.Runtime.InteropServices.MemoryMarshal.GetReference(perm))
            {
                int code = Native.LatinHypercube(checked((nuint)n), p_result, (nuint)result.Length, p_perm, (nuint)perm.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_stratified_f32</c> of the C library.</summary>
    public static unsafe void Stratified(Span<float> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.StratifiedF32(p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_latin_hypercube_f32</c> of the C library.</summary>
    public static unsafe void LatinHypercube(ulong n, Span<float> result, Span<uint> perm, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            fixed (uint* p_perm = &System.Runtime.InteropServices.MemoryMarshal.GetReference(perm))
            {
                int code = Native.LatinHypercubeF32(checked((nuint)n), p_result, (nuint)result.Length, p_perm, (nuint)perm.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_normal_truncated</c> of the C library.</summary>
    public static unsafe double NormalTruncated(double lower, double upper, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.NormalTruncated(lower, upper, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_normal_truncated_f32</c> of the C library.</summary>
    public static unsafe float NormalTruncated(float lower, float upper, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.NormalTruncatedF32(lower, upper, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_normal_between</c> of the C library.</summary>
    public static unsafe double NormalBetween(double mean, double stdDev, double lower, double upper, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.NormalBetween(mean, stdDev, lower, upper, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_normal_between_f32</c> of the C library.</summary>
    public static unsafe float NormalBetween(float mean, float stdDev, float lower, float upper, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.NormalBetweenF32(mean, stdDev, lower, upper, callback.Function, callback.Context, &result, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_alias_weights_from_float</c> of the C library.</summary>
    public static unsafe uint AliasWeightsFromFloat(ReadOnlySpan<double> weights, Span<ulong> scaled)
    {
        uint result = default;
        NativeDetail detail = default;
        fixed (double* p_weights = &System.Runtime.InteropServices.MemoryMarshal.GetReference(weights))
        {
            fixed (ulong* p_scaled = &System.Runtime.InteropServices.MemoryMarshal.GetReference(scaled))
            {
                int code = Native.AliasWeightsFromFloat(p_weights, (nuint)weights.Length, p_scaled, (nuint)scaled.Length, &result, &detail);
                Callback.Finish(null, code, in detail);
            }
        }
        return result;
    }

    /// <summary>Calls <c>rm_sampling_alias_build_float</c> of the C library.</summary>
    public static unsafe ulong AliasBuildFloat(ReadOnlySpan<double> weights, Span<ulong> scaled, Span<ulong> threshold, Span<uint> alias, Span<uint> work)
    {
        ulong result = default;
        NativeDetail detail = default;
        fixed (double* p_weights = &System.Runtime.InteropServices.MemoryMarshal.GetReference(weights))
        {
            fixed (ulong* p_scaled = &System.Runtime.InteropServices.MemoryMarshal.GetReference(scaled))
            {
                fixed (ulong* p_threshold = &System.Runtime.InteropServices.MemoryMarshal.GetReference(threshold))
                {
                    fixed (uint* p_alias = &System.Runtime.InteropServices.MemoryMarshal.GetReference(alias))
                    {
                        fixed (uint* p_work = &System.Runtime.InteropServices.MemoryMarshal.GetReference(work))
                        {
                            int code = Native.AliasBuildFloat(p_weights, (nuint)weights.Length, p_scaled, (nuint)scaled.Length, p_threshold, (nuint)threshold.Length, p_alias, (nuint)alias.Length, p_work, (nuint)work.Length, &result, &detail);
                            Callback.Finish(null, code, in detail);
                        }
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Calls <c>rm_sampling_cholesky_lower</c> of the C library.</summary>
    public static unsafe void CholeskyLower(ReadOnlySpan<double> covariance, ulong n, Span<double> lower)
    {
        NativeDetail detail = default;
        fixed (double* p_covariance = &System.Runtime.InteropServices.MemoryMarshal.GetReference(covariance))
        {
            fixed (double* p_lower = &System.Runtime.InteropServices.MemoryMarshal.GetReference(lower))
            {
                int code = Native.CholeskyLower(p_covariance, (nuint)covariance.Length, checked((nuint)n), p_lower, (nuint)lower.Length, &detail);
                Callback.Finish(null, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_multivariate_normal</c> of the C library.</summary>
    public static unsafe void MultivariateNormal(ReadOnlySpan<double> mean, ReadOnlySpan<double> lower, Span<double> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_mean = &System.Runtime.InteropServices.MemoryMarshal.GetReference(mean))
        {
            fixed (double* p_lower = &System.Runtime.InteropServices.MemoryMarshal.GetReference(lower))
            {
                fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
                {
                    int code = Native.MultivariateNormal(p_mean, (nuint)mean.Length, p_lower, (nuint)lower.Length, p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
                    Callback.Finish(callback, code, in detail);
                }
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_unit_sphere</c> of the C library.</summary>
    public static unsafe void UnitSphere(Span<double> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.UnitSphere(p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_unit_ball</c> of the C library.</summary>
    public static unsafe void UnitBall(Span<double> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.UnitBall(p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_alias_weights_from_float_f32</c> of the C library.</summary>
    public static unsafe uint AliasWeightsFromFloat(ReadOnlySpan<float> weights, Span<ulong> scaled)
    {
        uint result = default;
        NativeDetail detail = default;
        fixed (float* p_weights = &System.Runtime.InteropServices.MemoryMarshal.GetReference(weights))
        {
            fixed (ulong* p_scaled = &System.Runtime.InteropServices.MemoryMarshal.GetReference(scaled))
            {
                int code = Native.AliasWeightsFromFloatF32(p_weights, (nuint)weights.Length, p_scaled, (nuint)scaled.Length, &result, &detail);
                Callback.Finish(null, code, in detail);
            }
        }
        return result;
    }

    /// <summary>Calls <c>rm_sampling_alias_build_float_f32</c> of the C library.</summary>
    public static unsafe ulong AliasBuildFloat(ReadOnlySpan<float> weights, Span<ulong> scaled, Span<ulong> threshold, Span<uint> alias, Span<uint> work)
    {
        ulong result = default;
        NativeDetail detail = default;
        fixed (float* p_weights = &System.Runtime.InteropServices.MemoryMarshal.GetReference(weights))
        {
            fixed (ulong* p_scaled = &System.Runtime.InteropServices.MemoryMarshal.GetReference(scaled))
            {
                fixed (ulong* p_threshold = &System.Runtime.InteropServices.MemoryMarshal.GetReference(threshold))
                {
                    fixed (uint* p_alias = &System.Runtime.InteropServices.MemoryMarshal.GetReference(alias))
                    {
                        fixed (uint* p_work = &System.Runtime.InteropServices.MemoryMarshal.GetReference(work))
                        {
                            int code = Native.AliasBuildFloatF32(p_weights, (nuint)weights.Length, p_scaled, (nuint)scaled.Length, p_threshold, (nuint)threshold.Length, p_alias, (nuint)alias.Length, p_work, (nuint)work.Length, &result, &detail);
                            Callback.Finish(null, code, in detail);
                        }
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Calls <c>rm_sampling_cholesky_lower_f32</c> of the C library.</summary>
    public static unsafe void CholeskyLower(ReadOnlySpan<float> covariance, ulong n, Span<float> lower)
    {
        NativeDetail detail = default;
        fixed (float* p_covariance = &System.Runtime.InteropServices.MemoryMarshal.GetReference(covariance))
        {
            fixed (float* p_lower = &System.Runtime.InteropServices.MemoryMarshal.GetReference(lower))
            {
                int code = Native.CholeskyLowerF32(p_covariance, (nuint)covariance.Length, checked((nuint)n), p_lower, (nuint)lower.Length, &detail);
                Callback.Finish(null, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_multivariate_normal_f32</c> of the C library.</summary>
    public static unsafe void MultivariateNormal(ReadOnlySpan<float> mean, ReadOnlySpan<float> lower, Span<float> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_mean = &System.Runtime.InteropServices.MemoryMarshal.GetReference(mean))
        {
            fixed (float* p_lower = &System.Runtime.InteropServices.MemoryMarshal.GetReference(lower))
            {
                fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
                {
                    int code = Native.MultivariateNormalF32(p_mean, (nuint)mean.Length, p_lower, (nuint)lower.Length, p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
                    Callback.Finish(callback, code, in detail);
                }
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_unit_sphere_f32</c> of the C library.</summary>
    public static unsafe void UnitSphere(Span<float> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.UnitSphereF32(p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_unit_ball_f32</c> of the C library.</summary>
    public static unsafe void UnitBall(Span<float> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.UnitBallF32(p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_fisher_f</c> of the C library.</summary>
    public static unsafe double FisherF(double d1, double d2, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.FisherF(d1, d2, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_dirichlet</c> of the C library.</summary>
    public static unsafe void Dirichlet(ReadOnlySpan<double> alpha, Span<double> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_alpha = &System.Runtime.InteropServices.MemoryMarshal.GetReference(alpha))
        {
            fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
            {
                int code = Native.Dirichlet(p_alpha, (nuint)alpha.Length, p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_poisson</c> of the C library.</summary>
    public static unsafe ulong Poisson(double mean, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Poisson(mean, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_binomial</c> of the C library.</summary>
    public static unsafe ulong Binomial(ulong n, double p, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Binomial(n, p, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_multinomial</c> of the C library.</summary>
    public static unsafe void Multinomial(ulong n, ReadOnlySpan<double> weights, Span<ulong> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_weights = &System.Runtime.InteropServices.MemoryMarshal.GetReference(weights))
        {
            fixed (ulong* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
            {
                int code = Native.Multinomial(n, p_weights, (nuint)weights.Length, p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_latin_hypercube_centered</c> of the C library.</summary>
    public static unsafe void LatinHypercubeCentered(ulong n, Span<double> result, Span<uint> perm, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            fixed (uint* p_perm = &System.Runtime.InteropServices.MemoryMarshal.GetReference(perm))
            {
                int code = Native.LatinHypercubeCentered(checked((nuint)n), p_result, (nuint)result.Length, p_perm, (nuint)perm.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_latin_hypercube_centred</c> of the C library.</summary>
    [Obsolete("Use LatinHypercubeCentered.")]
    public static unsafe void LatinHypercubeCentred(ulong n, Span<double> result, Span<uint> perm, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            fixed (uint* p_perm = &System.Runtime.InteropServices.MemoryMarshal.GetReference(perm))
            {
                int code = Native.LatinHypercubeCentred(checked((nuint)n), p_result, (nuint)result.Length, p_perm, (nuint)perm.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_jittered_grid</c> of the C library.</summary>
    public static unsafe void JitteredGrid(uint k, ulong d, Span<double> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.JitteredGrid(k, checked((nuint)d), p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_reservoir_skip_start</c> of the C library.</summary>
    public static unsafe double ReservoirSkipStart(ulong k, NextU64 source)
    {
        double result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.ReservoirSkipStart(k, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_reservoir_skip_next</c> of the C library.</summary>
    public static unsafe ReservoirSkip ReservoirSkipNext(ulong k, ref double w, NextU64 source)
    {
        ulong skip = default;
        ulong slot = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (double* p_w = &w)
        {
            int code = Native.ReservoirSkipNext(k, p_w, &skip, &slot, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
        return new ReservoirSkip(skip, slot);
    }

    /// <summary>Calls <c>rm_sampling_fisher_f_f32</c> of the C library.</summary>
    public static unsafe float FisherF(float d1, float d2, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.FisherFF32(d1, d2, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_dirichlet_f32</c> of the C library.</summary>
    public static unsafe void Dirichlet(ReadOnlySpan<float> alpha, Span<float> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_alpha = &System.Runtime.InteropServices.MemoryMarshal.GetReference(alpha))
        {
            fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
            {
                int code = Native.DirichletF32(p_alpha, (nuint)alpha.Length, p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_poisson_f32</c> of the C library.</summary>
    public static unsafe ulong Poisson(float mean, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.PoissonF32(mean, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_binomial_f32</c> of the C library.</summary>
    public static unsafe ulong Binomial(ulong n, float p, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.BinomialF32(n, p, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_multinomial_f32</c> of the C library.</summary>
    public static unsafe void Multinomial(ulong n, ReadOnlySpan<float> weights, Span<ulong> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_weights = &System.Runtime.InteropServices.MemoryMarshal.GetReference(weights))
        {
            fixed (ulong* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
            {
                int code = Native.MultinomialF32(n, p_weights, (nuint)weights.Length, p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_latin_hypercube_centered_f32</c> of the C library.</summary>
    public static unsafe void LatinHypercubeCentered(ulong n, Span<float> result, Span<uint> perm, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            fixed (uint* p_perm = &System.Runtime.InteropServices.MemoryMarshal.GetReference(perm))
            {
                int code = Native.LatinHypercubeCenteredF32(checked((nuint)n), p_result, (nuint)result.Length, p_perm, (nuint)perm.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_latin_hypercube_centred_f32</c> of the C library.</summary>
    [Obsolete("Use LatinHypercubeCentered.")]
    public static unsafe void LatinHypercubeCentred(ulong n, Span<float> result, Span<uint> perm, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            fixed (uint* p_perm = &System.Runtime.InteropServices.MemoryMarshal.GetReference(perm))
            {
                int code = Native.LatinHypercubeCentredF32(checked((nuint)n), p_result, (nuint)result.Length, p_perm, (nuint)perm.Length, callback.Function, callback.Context, &detail);
                Callback.Finish(callback, code, in detail);
            }
        }
    }

    /// <summary>Calls <c>rm_sampling_jittered_grid_f32</c> of the C library.</summary>
    public static unsafe void JitteredGrid(uint k, ulong d, Span<float> result, NextU64 source)
    {
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_result = &System.Runtime.InteropServices.MemoryMarshal.GetReference(result))
        {
            int code = Native.JitteredGridF32(k, checked((nuint)d), p_result, (nuint)result.Length, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
    }

    /// <summary>Calls <c>rm_sampling_reservoir_skip_start_f32</c> of the C library.</summary>
    public static unsafe float ReservoirSkipStartF32(ulong k, NextU64 source)
    {
        float result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.ReservoirSkipStartF32(k, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_sampling_reservoir_skip_next_f32</c> of the C library.</summary>
    public static unsafe ReservoirSkip ReservoirSkipNext(ulong k, ref float w, NextU64 source)
    {
        ulong skip = default;
        ulong slot = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        fixed (float* p_w = &w)
        {
            int code = Native.ReservoirSkipNextF32(k, p_w, &skip, &slot, callback.Function, callback.Context, &detail);
            Callback.Finish(callback, code, in detail);
        }
        return new ReservoirSkip(skip, slot);
    }

    /// <summary>Calls <c>rm_sampling_hypergeometric</c> of the C library.</summary>
    public static unsafe ulong Hypergeometric(ulong population, ulong successes, ulong draws, NextU64 source)
    {
        ulong result = default;
        NativeDetail detail = default;
        using var callback = new Callback(source);
        int code = Native.Hypergeometric(population, successes, draws, &result, callback.Function, callback.Context, &detail);
        Callback.Finish(callback, code, in detail);
        return result;
    }
}
