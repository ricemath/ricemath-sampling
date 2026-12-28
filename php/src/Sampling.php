<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_sampling.h.

declare(strict_types=1);

namespace RiceMath\Sampling;

use FFI;

/** The samplers of the C library. Each method of a `float` form ends with `F32`. */
final class Sampling
{
    /** Return the version text of the C library. */
    public static function version(): string
    {
        return FFI::string(Library::ffi()->rm_sampling_version());
    }

    /** Return the error kind number of an error code. */
    public static function errorKind(int $code): int
    {
        return Library::ffi()->rm_sampling_error_kind($code);
    }

    /** Return the name of the error kind of an error code. */
    public static function errorKindName(int $code): string
    {
        return FFI::string(Library::ffi()->rm_sampling_error_kind_name($code));
    }

    /**
     * Call rm_sampling_standard_normal.
     */
    public static function standardNormal(callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_standard_normal($state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_standard_normal_f32.
     */
    public static function standardNormalF32(callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_standard_normal_f32($state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_normal.
     */
    public static function normal(float $mean, float $standardDeviation, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal($mean, $standardDeviation, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_normal_f32.
     */
    public static function normalF32(float $mean, float $standardDeviation, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal_f32($mean, $standardDeviation, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_normal_tail.
     */
    public static function normalTail(float $a, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal_tail($a, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_normal_tail_f32.
     */
    public static function normalTailF32(float $a, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal_tail_f32($a, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_von_mises.
     */
    public static function vonMises(float $location, float $concentration, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_von_mises($location, $concentration, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_von_mises_f32.
     */
    public static function vonMisesF32(float $location, float $concentration, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_von_mises_f32($location, $concentration, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_exponential.
     */
    public static function exponential(float $rate, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_exponential($rate, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_exponential_f32.
     */
    public static function exponentialF32(float $rate, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_exponential_f32($rate, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_weibull.
     */
    public static function weibull(float $shape, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_weibull($shape, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_weibull_f32.
     */
    public static function weibullF32(float $shape, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_weibull_f32($shape, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_gumbel.
     */
    public static function gumbel(float $location, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_gumbel($location, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_gumbel_f32.
     */
    public static function gumbelF32(float $location, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_gumbel_f32($location, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_logistic.
     */
    public static function logistic(float $location, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_logistic($location, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_logistic_f32.
     */
    public static function logisticF32(float $location, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_logistic_f32($location, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_cauchy.
     */
    public static function cauchy(float $location, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_cauchy($location, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_cauchy_f32.
     */
    public static function cauchyF32(float $location, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_cauchy_f32($location, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_pareto.
     */
    public static function pareto(float $shape, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_pareto($shape, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_pareto_f32.
     */
    public static function paretoF32(float $shape, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_pareto_f32($shape, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_gamma.
     */
    public static function gamma(float $shape, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_gamma($shape, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_gamma_f32.
     */
    public static function gammaF32(float $shape, float $scale, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_gamma_f32($shape, $scale, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_beta.
     */
    public static function beta(float $a, float $b, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_beta($a, $b, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_beta_f32.
     */
    public static function betaF32(float $a, float $b, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_beta_f32($a, $b, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_chi_squared.
     */
    public static function chiSquared(float $degreesOfFreedom, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_chi_squared($degreesOfFreedom, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_chi_squared_f32.
     */
    public static function chiSquaredF32(float $degreesOfFreedom, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_chi_squared_f32($degreesOfFreedom, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_student_t.
     */
    public static function studentT(float $degreesOfFreedom, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_student_t($degreesOfFreedom, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_student_t_f32.
     */
    public static function studentTF32(float $degreesOfFreedom, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_student_t_f32($degreesOfFreedom, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_uniform_fine.
     */
    public static function uniformFine(callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_uniform_fine($state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_uniform_fine_f32.
     */
    public static function uniformFineF32(callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_uniform_fine_f32($state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_uniform_open.
     */
    public static function uniformOpen(int $bits): float
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_uniform_open($bits, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, null);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_uniform_open_f32.
     */
    public static function uniformOpenF32(int $bits): float
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_uniform_open_f32($bits, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, null);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_bernoulli.
     */
    public static function bernoulli(float $p, callable $source): bool
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('int32_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_bernoulli($p, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata !== 0;
    }

    /**
     * Call rm_sampling_geometric.
     */
    public static function geometric(float $p, callable $source): int
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('uint64_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_geometric($p, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_bernoulli_f32.
     */
    public static function bernoulliF32(float $p, callable $source): bool
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('int32_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_bernoulli_f32($p, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata !== 0;
    }

    /**
     * Call rm_sampling_geometric_f32.
     */
    public static function geometricF32(float $p, callable $source): int
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('uint64_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_geometric_f32($p, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_bernoulli_ratio.
     */
    public static function bernoulliRatio(int $numerator, int $denominator, callable $source): bool
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('int32_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_bernoulli_ratio($numerator, $denominator, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata !== 0;
    }

    /**
     * Call rm_sampling_uniform_below.
     */
    public static function uniformBelow(int $n, callable $source): int
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('uint64_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_uniform_below($n, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_shuffle_u64.
     */
    public static function shuffleU64(array &$items, callable $source): void
    {
        $ffi = Library::ffi();
        $nItems = count($items);
        $cItems = Library::toC($ffi, 'uint64_t', $items);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_shuffle_u64($cItems, $nItems, $state->callback(), null, FFI::addr($detail));
        $items = Library::fromC($cItems, $nItems);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_choose_sorted.
     */
    public static function chooseSorted(int $n, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'uint64_t', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_choose_sorted($n, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_reservoir_offer.
     */
    public static function reservoirOffer(array &$items, int &$seen, int $item, callable $source): void
    {
        $ffi = Library::ffi();
        $nItems = count($items);
        $cItems = Library::toC($ffi, 'uint64_t', $items);
        $cSeen = $ffi->new('uint64_t');
        $cSeen->cdata = $seen;
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_reservoir_offer($cItems, $nItems, FFI::addr($cSeen), $item, $state->callback(), null, FFI::addr($detail));
        $items = Library::fromC($cItems, $nItems);
        $seen = $cSeen->cdata;
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_weighted_reservoir_offer.
     */
    public static function weightedReservoirOffer(array &$items, array &$keys, int &$len, int $item, float $weight, callable $source): void
    {
        $ffi = Library::ffi();
        $nItems = count($items);
        $cItems = Library::toC($ffi, 'uint64_t', $items);
        $nKeys = count($keys);
        $cKeys = Library::toC($ffi, 'double', $keys);
        $cLen = $ffi->new('size_t');
        $cLen->cdata = $len;
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_weighted_reservoir_offer($cItems, $nItems, $cKeys, $nKeys, FFI::addr($cLen), $item, $weight, $state->callback(), null, FFI::addr($detail));
        $items = Library::fromC($cItems, $nItems);
        $keys = Library::fromC($cKeys, $nKeys);
        $len = $cLen->cdata;
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_weighted_reservoir_offer_f32.
     */
    public static function weightedReservoirOfferF32(array &$items, array &$keys, int &$len, int $item, float $weight, callable $source): void
    {
        $ffi = Library::ffi();
        $nItems = count($items);
        $cItems = Library::toC($ffi, 'uint64_t', $items);
        $nKeys = count($keys);
        $cKeys = Library::toC($ffi, 'float', $keys);
        $cLen = $ffi->new('size_t');
        $cLen->cdata = $len;
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_weighted_reservoir_offer_f32($cItems, $nItems, $cKeys, $nKeys, FFI::addr($cLen), $item, $weight, $state->callback(), null, FFI::addr($detail));
        $items = Library::fromC($cItems, $nItems);
        $keys = Library::fromC($cKeys, $nKeys);
        $len = $cLen->cdata;
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_alias_build.
     */
    public static function aliasBuild(array $weights, array &$threshold, array &$alias, array &$work): int
    {
        $ffi = Library::ffi();
        $nWeights = count($weights);
        $cWeights = Library::toC($ffi, 'uint64_t', $weights);
        $nThreshold = count($threshold);
        $cThreshold = Library::toC($ffi, 'uint64_t', $threshold);
        $nAlias = count($alias);
        $cAlias = Library::toC($ffi, 'uint32_t', $alias);
        $nWork = count($work);
        $cWork = Library::toC($ffi, 'uint32_t', $work);
        $cOut = $ffi->new('uint64_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_alias_build($cWeights, $nWeights, $cThreshold, $nThreshold, $cAlias, $nAlias, $cWork, $nWork, FFI::addr($cOut), FFI::addr($detail));
        $threshold = Library::fromC($cThreshold, $nThreshold);
        $alias = Library::fromC($cAlias, $nAlias);
        $work = Library::fromC($cWork, $nWork);
        Library::finish($code, $detail, null);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_alias_sample.
     */
    public static function aliasSample(array $threshold, array $alias, int $total, callable $source): int
    {
        $ffi = Library::ffi();
        $nThreshold = count($threshold);
        $cThreshold = Library::toC($ffi, 'uint64_t', $threshold);
        $nAlias = count($alias);
        $cAlias = Library::toC($ffi, 'uint32_t', $alias);
        $state = new SourceState($source);
        $cOut = $ffi->new('size_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_alias_sample($cThreshold, $nThreshold, $cAlias, $nAlias, $total, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_stratified.
     */
    public static function stratified(array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_stratified($cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_latin_hypercube.
     */
    public static function latinHypercube(int $n, array &$out, array &$perm, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $nPerm = count($perm);
        $cPerm = Library::toC($ffi, 'uint32_t', $perm);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_latin_hypercube($n, $cOut, $nOut, $cPerm, $nPerm, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        $perm = Library::fromC($cPerm, $nPerm);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_stratified_f32.
     */
    public static function stratifiedF32(array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_stratified_f32($cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_latin_hypercube_f32.
     */
    public static function latinHypercubeF32(int $n, array &$out, array &$perm, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $nPerm = count($perm);
        $cPerm = Library::toC($ffi, 'uint32_t', $perm);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_latin_hypercube_f32($n, $cOut, $nOut, $cPerm, $nPerm, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        $perm = Library::fromC($cPerm, $nPerm);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_normal_truncated.
     */
    public static function normalTruncated(float $lower, float $upper, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal_truncated($lower, $upper, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_normal_truncated_f32.
     */
    public static function normalTruncatedF32(float $lower, float $upper, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal_truncated_f32($lower, $upper, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_normal_between.
     */
    public static function normalBetween(float $mean, float $stdDev, float $lower, float $upper, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal_between($mean, $stdDev, $lower, $upper, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_normal_between_f32.
     */
    public static function normalBetweenF32(float $mean, float $stdDev, float $lower, float $upper, callable $source): float
    {
        $ffi = Library::ffi();
        $state = new SourceState($source);
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_normal_between_f32($mean, $stdDev, $lower, $upper, $state->callback(), null, FFI::addr($cOut), FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_alias_weights_from_float.
     */
    public static function aliasWeightsFromFloat(array $weights, array &$scaled): int
    {
        $ffi = Library::ffi();
        $nWeights = count($weights);
        $cWeights = Library::toC($ffi, 'double', $weights);
        $nScaled = count($scaled);
        $cScaled = Library::toC($ffi, 'uint64_t', $scaled);
        $cOut = $ffi->new('uint32_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_alias_weights_from_float($cWeights, $nWeights, $cScaled, $nScaled, FFI::addr($cOut), FFI::addr($detail));
        $scaled = Library::fromC($cScaled, $nScaled);
        Library::finish($code, $detail, null);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_alias_build_float.
     */
    public static function aliasBuildFloat(array $weights, array &$scaled, array &$threshold, array &$alias, array &$work): int
    {
        $ffi = Library::ffi();
        $nWeights = count($weights);
        $cWeights = Library::toC($ffi, 'double', $weights);
        $nScaled = count($scaled);
        $cScaled = Library::toC($ffi, 'uint64_t', $scaled);
        $nThreshold = count($threshold);
        $cThreshold = Library::toC($ffi, 'uint64_t', $threshold);
        $nAlias = count($alias);
        $cAlias = Library::toC($ffi, 'uint32_t', $alias);
        $nWork = count($work);
        $cWork = Library::toC($ffi, 'uint32_t', $work);
        $cOut = $ffi->new('uint64_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_alias_build_float($cWeights, $nWeights, $cScaled, $nScaled, $cThreshold, $nThreshold, $cAlias, $nAlias, $cWork, $nWork, FFI::addr($cOut), FFI::addr($detail));
        $scaled = Library::fromC($cScaled, $nScaled);
        $threshold = Library::fromC($cThreshold, $nThreshold);
        $alias = Library::fromC($cAlias, $nAlias);
        $work = Library::fromC($cWork, $nWork);
        Library::finish($code, $detail, null);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_cholesky_lower.
     */
    public static function choleskyLower(array $covariance, int $n, array &$lower): void
    {
        $ffi = Library::ffi();
        $nCovariance = count($covariance);
        $cCovariance = Library::toC($ffi, 'double', $covariance);
        $nLower = count($lower);
        $cLower = Library::toC($ffi, 'double', $lower);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_cholesky_lower($cCovariance, $nCovariance, $n, $cLower, $nLower, FFI::addr($detail));
        $lower = Library::fromC($cLower, $nLower);
        Library::finish($code, $detail, null);
    }

    /**
     * Call rm_sampling_multivariate_normal.
     */
    public static function multivariateNormal(array $mean, array $lower, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nMean = count($mean);
        $cMean = Library::toC($ffi, 'double', $mean);
        $nLower = count($lower);
        $cLower = Library::toC($ffi, 'double', $lower);
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_multivariate_normal($cMean, $nMean, $cLower, $nLower, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_unit_sphere.
     */
    public static function unitSphere(array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_unit_sphere($cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_unit_ball.
     */
    public static function unitBall(array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_unit_ball($cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_alias_weights_from_float_f32.
     */
    public static function aliasWeightsFromFloatF32(array $weights, array &$scaled): int
    {
        $ffi = Library::ffi();
        $nWeights = count($weights);
        $cWeights = Library::toC($ffi, 'float', $weights);
        $nScaled = count($scaled);
        $cScaled = Library::toC($ffi, 'uint64_t', $scaled);
        $cOut = $ffi->new('uint32_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_alias_weights_from_float_f32($cWeights, $nWeights, $cScaled, $nScaled, FFI::addr($cOut), FFI::addr($detail));
        $scaled = Library::fromC($cScaled, $nScaled);
        Library::finish($code, $detail, null);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_alias_build_float_f32.
     */
    public static function aliasBuildFloatF32(array $weights, array &$scaled, array &$threshold, array &$alias, array &$work): int
    {
        $ffi = Library::ffi();
        $nWeights = count($weights);
        $cWeights = Library::toC($ffi, 'float', $weights);
        $nScaled = count($scaled);
        $cScaled = Library::toC($ffi, 'uint64_t', $scaled);
        $nThreshold = count($threshold);
        $cThreshold = Library::toC($ffi, 'uint64_t', $threshold);
        $nAlias = count($alias);
        $cAlias = Library::toC($ffi, 'uint32_t', $alias);
        $nWork = count($work);
        $cWork = Library::toC($ffi, 'uint32_t', $work);
        $cOut = $ffi->new('uint64_t');
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_alias_build_float_f32($cWeights, $nWeights, $cScaled, $nScaled, $cThreshold, $nThreshold, $cAlias, $nAlias, $cWork, $nWork, FFI::addr($cOut), FFI::addr($detail));
        $scaled = Library::fromC($cScaled, $nScaled);
        $threshold = Library::fromC($cThreshold, $nThreshold);
        $alias = Library::fromC($cAlias, $nAlias);
        $work = Library::fromC($cWork, $nWork);
        Library::finish($code, $detail, null);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_cholesky_lower_f32.
     */
    public static function choleskyLowerF32(array $covariance, int $n, array &$lower): void
    {
        $ffi = Library::ffi();
        $nCovariance = count($covariance);
        $cCovariance = Library::toC($ffi, 'float', $covariance);
        $nLower = count($lower);
        $cLower = Library::toC($ffi, 'float', $lower);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_cholesky_lower_f32($cCovariance, $nCovariance, $n, $cLower, $nLower, FFI::addr($detail));
        $lower = Library::fromC($cLower, $nLower);
        Library::finish($code, $detail, null);
    }

    /**
     * Call rm_sampling_multivariate_normal_f32.
     */
    public static function multivariateNormalF32(array $mean, array $lower, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nMean = count($mean);
        $cMean = Library::toC($ffi, 'float', $mean);
        $nLower = count($lower);
        $cLower = Library::toC($ffi, 'float', $lower);
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_multivariate_normal_f32($cMean, $nMean, $cLower, $nLower, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_unit_sphere_f32.
     */
    public static function unitSphereF32(array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_unit_sphere_f32($cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_unit_ball_f32.
     */
    public static function unitBallF32(array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_unit_ball_f32($cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_fisher_f.
     */
    public static function fisherF(float $d1, float $d2, callable $source): float
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('double');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_fisher_f($d1, $d2, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_dirichlet.
     */
    public static function dirichlet(array $alpha, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nAlpha = count($alpha);
        $cAlpha = Library::toC($ffi, 'double', $alpha);
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_dirichlet($cAlpha, $nAlpha, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_poisson.
     */
    public static function poisson(float $mean, callable $source): int
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('uint64_t');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_poisson($mean, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_binomial.
     */
    public static function binomial(int $n, float $p, callable $source): int
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('uint64_t');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_binomial($n, $p, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_multinomial.
     */
    public static function multinomial(int $n, array $weights, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nWeights = count($weights);
        $cWeights = Library::toC($ffi, 'double', $weights);
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'uint64_t', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_multinomial($n, $cWeights, $nWeights, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_latin_hypercube_centered.
     */
    public static function latinHypercubeCentered(int $n, array &$out, array &$perm, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $nPerm = count($perm);
        $cPerm = Library::toC($ffi, 'uint32_t', $perm);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_latin_hypercube_centered($n, $cOut, $nOut, $cPerm, $nPerm, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        $perm = Library::fromC($cPerm, $nPerm);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_latin_hypercube_centred.
     *
     * @deprecated Use the centered form.
     */
    public static function latinHypercubeCentred(int $n, array &$out, array &$perm, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $nPerm = count($perm);
        $cPerm = Library::toC($ffi, 'uint32_t', $perm);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_latin_hypercube_centred($n, $cOut, $nOut, $cPerm, $nPerm, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        $perm = Library::fromC($cPerm, $nPerm);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_jittered_grid.
     */
    public static function jitteredGrid(int $k, int $d, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'double', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_jittered_grid($k, $d, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_reservoir_skip_start.
     */
    public static function reservoirSkipStart(int $k, callable $source): float
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('double');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_reservoir_skip_start($k, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_reservoir_skip_next.
     */
    public static function reservoirSkipNext(int $k, float &$w, int &$slot, callable $source): int
    {
        $ffi = Library::ffi();
        $cW = $ffi->new('double');
        $cW->cdata = $w;
        $cOut = $ffi->new('uint64_t');
        $cSlot = $ffi->new('uint64_t');
        $cSlot->cdata = $slot;
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_reservoir_skip_next($k, FFI::addr($cW), FFI::addr($cOut), FFI::addr($cSlot), $state->callback(), null, FFI::addr($detail));
        $w = $cW->cdata;
        $slot = $cSlot->cdata;
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_fisher_f_f32.
     */
    public static function fisherFF32(float $d1, float $d2, callable $source): float
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('float');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_fisher_f_f32($d1, $d2, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_dirichlet_f32.
     */
    public static function dirichletF32(array $alpha, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nAlpha = count($alpha);
        $cAlpha = Library::toC($ffi, 'float', $alpha);
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_dirichlet_f32($cAlpha, $nAlpha, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_poisson_f32.
     */
    public static function poissonF32(float $mean, callable $source): int
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('uint64_t');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_poisson_f32($mean, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_binomial_f32.
     */
    public static function binomialF32(int $n, float $p, callable $source): int
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('uint64_t');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_binomial_f32($n, $p, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_multinomial_f32.
     */
    public static function multinomialF32(int $n, array $weights, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nWeights = count($weights);
        $cWeights = Library::toC($ffi, 'float', $weights);
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'uint64_t', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_multinomial_f32($n, $cWeights, $nWeights, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_latin_hypercube_centered_f32.
     */
    public static function latinHypercubeCenteredF32(int $n, array &$out, array &$perm, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $nPerm = count($perm);
        $cPerm = Library::toC($ffi, 'uint32_t', $perm);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_latin_hypercube_centered_f32($n, $cOut, $nOut, $cPerm, $nPerm, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        $perm = Library::fromC($cPerm, $nPerm);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_latin_hypercube_centred_f32.
     *
     * @deprecated Use the centered form.
     */
    public static function latinHypercubeCentredF32(int $n, array &$out, array &$perm, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $nPerm = count($perm);
        $cPerm = Library::toC($ffi, 'uint32_t', $perm);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_latin_hypercube_centred_f32($n, $cOut, $nOut, $cPerm, $nPerm, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        $perm = Library::fromC($cPerm, $nPerm);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_jittered_grid_f32.
     */
    public static function jitteredGridF32(int $k, int $d, array &$out, callable $source): void
    {
        $ffi = Library::ffi();
        $nOut = count($out);
        $cOut = Library::toC($ffi, 'float', $out);
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_jittered_grid_f32($k, $d, $cOut, $nOut, $state->callback(), null, FFI::addr($detail));
        $out = Library::fromC($cOut, $nOut);
        Library::finish($code, $detail, $state);
    }

    /**
     * Call rm_sampling_reservoir_skip_start_f32.
     */
    public static function reservoirSkipStartF32(int $k, callable $source): float
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('float');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_reservoir_skip_start_f32($k, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_reservoir_skip_next_f32.
     */
    public static function reservoirSkipNextF32(int $k, float &$w, int &$slot, callable $source): int
    {
        $ffi = Library::ffi();
        $cW = $ffi->new('float');
        $cW->cdata = $w;
        $cOut = $ffi->new('uint64_t');
        $cSlot = $ffi->new('uint64_t');
        $cSlot->cdata = $slot;
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_reservoir_skip_next_f32($k, FFI::addr($cW), FFI::addr($cOut), FFI::addr($cSlot), $state->callback(), null, FFI::addr($detail));
        $w = $cW->cdata;
        $slot = $cSlot->cdata;
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }

    /**
     * Call rm_sampling_hypergeometric.
     */
    public static function hypergeometric(int $population, int $successes, int $draws, callable $source): int
    {
        $ffi = Library::ffi();
        $cOut = $ffi->new('uint64_t');
        $state = new SourceState($source);
        $detail = $ffi->new('rm_sampling_error_detail');
        $code = $ffi->rm_sampling_hypergeometric($population, $successes, $draws, FFI::addr($cOut), $state->callback(), null, FFI::addr($detail));
        Library::finish($code, $detail, $state);
        return $cOut->cdata;
    }
}
