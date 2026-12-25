using System;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.Marshalling;

namespace RiceMath.Sampling;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_sampling_capi";

    static Native() => Loader.Init();

    [LibraryImport(Lib, EntryPoint = "rm_sampling_error_kind")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial nint Version();

    [LibraryImport(Lib, EntryPoint = "rm_sampling_standard_normal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int StandardNormal(delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_standard_normal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int StandardNormalF32(delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Normal(double mean, double standardDeviation, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int NormalF32(float mean, float standardDeviation, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal_tail")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int NormalTail(double a, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal_tail_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int NormalTailF32(float a, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_exponential")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Exponential(double rate, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_exponential_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ExponentialF32(float rate, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_weibull")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Weibull(double shape, double scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_weibull_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int WeibullF32(float shape, float scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_gumbel")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Gumbel(double location, double scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_gumbel_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int GumbelF32(float location, float scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_logistic")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Logistic(double location, double scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_logistic_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int LogisticF32(float location, float scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_cauchy")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Cauchy(double location, double scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_cauchy_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int CauchyF32(float location, float scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_von_mises")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int VonMises(double location, double concentration, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_von_mises_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int VonMisesF32(float location, float concentration, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_pareto")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Pareto(double shape, double scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_pareto_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ParetoF32(float shape, float scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_gamma")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Gamma(double shape, double scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_gamma_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int GammaF32(float shape, float scale, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_beta")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Beta(double a, double b, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_beta_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int BetaF32(float a, float b, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_chi_squared")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ChiSquared(double degreesOfFreedom, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_chi_squared_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ChiSquaredF32(float degreesOfFreedom, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_student_t")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int StudentT(double degreesOfFreedom, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_student_t_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int StudentTF32(float degreesOfFreedom, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_uniform_fine")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UniformFine(delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_uniform_fine_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UniformFineF32(delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_uniform_open")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UniformOpen(ulong bits, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_uniform_open_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UniformOpenF32(ulong bits, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_bernoulli")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Bernoulli(double p, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_geometric")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Geometric(double p, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_bernoulli_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int BernoulliF32(float p, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_geometric_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int GeometricF32(float p, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_bernoulli_ratio")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int BernoulliRatio(ulong numerator, ulong denominator, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, int* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_uniform_below")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UniformBelow(ulong n, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_shuffle_u64")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ShuffleU64(ulong* items, nuint itemsLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_choose_sorted")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ChooseSorted(ulong n, ulong* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_reservoir_offer")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ReservoirOffer(ulong* items, nuint itemsLen, ulong* seen, ulong item, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_weighted_reservoir_offer")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int WeightedReservoirOffer(ulong* items, nuint itemsLen, double* keys, nuint keysLen, nuint* len, ulong item, double weight, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_weighted_reservoir_offer_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int WeightedReservoirOfferF32(ulong* items, nuint itemsLen, float* keys, nuint keysLen, nuint* len, ulong item, float weight, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_alias_build")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int AliasBuild(ulong* weights, nuint weightsLen, ulong* threshold, nuint thresholdLen, uint* alias, nuint aliasLen, uint* work, nuint workLen, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_alias_sample")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int AliasSample(ulong* threshold, nuint thresholdLen, uint* alias, nuint aliasLen, ulong total, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, nuint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_stratified")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Stratified(double* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_latin_hypercube")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int LatinHypercube(nuint n, double* result, nuint outLen, uint* perm, nuint permLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_stratified_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int StratifiedF32(float* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_latin_hypercube_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int LatinHypercubeF32(nuint n, float* result, nuint outLen, uint* perm, nuint permLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal_truncated")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int NormalTruncated(double lower, double upper, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal_truncated_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int NormalTruncatedF32(float lower, float upper, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal_between")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int NormalBetween(double mean, double stdDev, double lower, double upper, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_normal_between_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int NormalBetweenF32(float mean, float stdDev, float lower, float upper, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_alias_weights_from_float")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int AliasWeightsFromFloat(double* weights, nuint weightsLen, ulong* scaled, nuint scaledLen, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_alias_build_float")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int AliasBuildFloat(double* weights, nuint weightsLen, ulong* scaled, nuint scaledLen, ulong* threshold, nuint thresholdLen, uint* alias, nuint aliasLen, uint* work, nuint workLen, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_cholesky_lower")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int CholeskyLower(double* covariance, nuint covarianceLen, nuint n, double* lower, nuint lowerLen, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_multivariate_normal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int MultivariateNormal(double* mean, nuint meanLen, double* lower, nuint lowerLen, double* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_unit_sphere")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UnitSphere(double* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_unit_ball")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UnitBall(double* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_alias_weights_from_float_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int AliasWeightsFromFloatF32(float* weights, nuint weightsLen, ulong* scaled, nuint scaledLen, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_alias_build_float_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int AliasBuildFloatF32(float* weights, nuint weightsLen, ulong* scaled, nuint scaledLen, ulong* threshold, nuint thresholdLen, uint* alias, nuint aliasLen, uint* work, nuint workLen, ulong* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_cholesky_lower_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int CholeskyLowerF32(float* covariance, nuint covarianceLen, nuint n, float* lower, nuint lowerLen, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_multivariate_normal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int MultivariateNormalF32(float* mean, nuint meanLen, float* lower, nuint lowerLen, float* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_unit_sphere_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UnitSphereF32(float* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_unit_ball_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int UnitBallF32(float* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_fisher_f")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int FisherF(double d1, double d2, double* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_dirichlet")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Dirichlet(double* alpha, nuint alphaLen, double* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_poisson")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Poisson(double mean, ulong* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_binomial")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Binomial(ulong n, double p, ulong* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_multinomial")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Multinomial(ulong n, double* weights, nuint weightsLen, ulong* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_latin_hypercube_centered")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int LatinHypercubeCentered(nuint n, double* result, nuint outLen, uint* perm, nuint permLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_latin_hypercube_centred")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int LatinHypercubeCentred(nuint n, double* result, nuint outLen, uint* perm, nuint permLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_jittered_grid")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int JitteredGrid(uint k, nuint d, double* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_reservoir_skip_start")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ReservoirSkipStart(ulong k, double* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_reservoir_skip_next")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ReservoirSkipNext(ulong k, double* w, ulong* result, ulong* slot, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_fisher_f_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int FisherFF32(float d1, float d2, float* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_dirichlet_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int DirichletF32(float* alpha, nuint alphaLen, float* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_poisson_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int PoissonF32(float mean, ulong* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_binomial_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int BinomialF32(ulong n, float p, ulong* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_multinomial_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int MultinomialF32(ulong n, float* weights, nuint weightsLen, ulong* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_latin_hypercube_centered_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int LatinHypercubeCenteredF32(nuint n, float* result, nuint outLen, uint* perm, nuint permLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_latin_hypercube_centred_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int LatinHypercubeCentredF32(nuint n, float* result, nuint outLen, uint* perm, nuint permLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_jittered_grid_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int JitteredGridF32(uint k, nuint d, float* result, nuint outLen, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_reservoir_skip_start_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ReservoirSkipStartF32(ulong k, float* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_reservoir_skip_next_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int ReservoirSkipNextF32(ulong k, float* w, ulong* result, ulong* slot, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_sampling_hypergeometric")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static unsafe partial int Hypergeometric(ulong population, ulong successes, ulong draws, ulong* result, delegate* unmanaged[Cdecl]<nint, ulong> nextU64, nint ctx, NativeDetail* detail);
}
