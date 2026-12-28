// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run python3 -I tools/gen_kotlin.py to write it again.

package com.ricemath.sampling.kotlin

import com.ricemath.sampling.Sampling as JavaSampling

/** Random samplers: the Kotlin form of the Java class `Sampling`. */
@Suppress("TooManyFunctions")
object Sampling {
    /**
     * Calls the C function of the library.
     *
     * @return the version text
     * @throws SamplingException when the library rejects the input
     */
    fun version(): String = JavaSampling.version()

    /**
     * Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.
     *
     * The C function is `rm_sampling_standard_normal`.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun standardNormal(source: RandomSource): Double = JavaSampling.standardNormal(source)

    /**
     * Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as a building block.
     *
     * The C function is `rm_sampling_standard_normal_f32`.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun standardNormalF32(source: RandomSource): Float = JavaSampling.standardNormalF32(source)

    /**
     * Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.
     *
     * The C function is `rm_sampling_normal`.
     *
     * @param mean the argument mean
     * @param standardDeviation the argument standard deviation
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normal(mean: Double = 0.0, standardDeviation: Double = 1.0, source: RandomSource): Double = JavaSampling.normal(mean, standardDeviation, source)

    /**
     * Gives you a random number from a bell curve with the centre and spread that you choose. Use it for heights, measurement errors or noise.
     *
     * The C function is `rm_sampling_normal_f32`.
     *
     * @param mean the argument mean
     * @param standardDeviation the argument standard deviation
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normal(mean: Float, standardDeviation: Float, source: RandomSource): Float = JavaSampling.normal(mean, standardDeviation, source)

    /**
     * Gives you a random direction on a circle, as an angle in radians. Most directions fall near a location you choose; a concentration sets how close.
     *
     * The C function is `rm_sampling_von_mises`.
     *
     * @param location the mean direction in radians; it must be finite
     * @param concentration
     * @param source the random source
     * @return an angle in radians in (-pi, pi]
     * @throws SamplingException when the library rejects the input
     */
    fun vonMises(location: Double = 0.0, concentration: Double, source: RandomSource): Double = JavaSampling.vonMises(location, concentration, source)

    /**
     * Gives you a random direction on a circle, as an angle in radians. Most directions fall near a location you choose; a concentration sets how close.
     *
     * The C function is `rm_sampling_von_mises_f32`.
     *
     * @param location the mean direction in radians; it must be finite
     * @param concentration
     * @param source the random source
     * @return an angle in radians in (-pi, pi]
     * @throws SamplingException when the library rejects the input
     */
    fun vonMises(location: Float, concentration: Float, source: RandomSource): Float = JavaSampling.vonMises(location, concentration, source)

    /**
     * Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.
     *
     * The C function is `rm_sampling_normal_tail`.
     *
     * @param a the argument a
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normalTail(a: Double, source: RandomSource): Double = JavaSampling.normalTail(a, source)

    /**
     * Gives you a random number from the bell curve that is known to be above a limit. Use it to study rare, large values.
     *
     * The C function is `rm_sampling_normal_tail_f32`.
     *
     * @param a the argument a
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normalTail(a: Float, source: RandomSource): Float = JavaSampling.normalTail(a, source)

    /**
     * Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.
     *
     * The C function is `rm_sampling_exponential`.
     *
     * @param rate the argument rate
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun exponential(rate: Double, source: RandomSource): Double = JavaSampling.exponential(rate, source)

    /**
     * Gives you a random waiting time between events that arrive at a steady average rate. Use it for the time until the next phone call or the next failure.
     *
     * The C function is `rm_sampling_exponential_f32`.
     *
     * @param rate the argument rate
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun exponential(rate: Float, source: RandomSource): Float = JavaSampling.exponential(rate, source)

    /**
     * Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.
     *
     * The C function is `rm_sampling_weibull`.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun weibull(shape: Double, scale: Double = 1.0, source: RandomSource): Double = JavaSampling.weibull(shape, scale, source)

    /**
     * Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a machine part lasts.
     *
     * The C function is `rm_sampling_weibull_f32`.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun weibull(shape: Float, scale: Float, source: RandomSource): Float = JavaSampling.weibull(shape, scale, source)

    /**
     * Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.
     *
     * The C function is `rm_sampling_gumbel`.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun gumbel(location: Double = 0.0, scale: Double = 1.0, source: RandomSource): Double = JavaSampling.gumbel(location, scale, source)

    /**
     * Gives you a random value for the largest of many things, such as the highest flood in a year. Use it to model extremes.
     *
     * The C function is `rm_sampling_gumbel_f32`.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun gumbel(location: Float, scale: Float, source: RandomSource): Float = JavaSampling.gumbel(location, scale, source)

    /**
     * Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.
     *
     * The C function is `rm_sampling_logistic`.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun logistic(location: Double = 0.0, scale: Double = 1.0, source: RandomSource): Double = JavaSampling.logistic(location, scale, source)

    /**
     * Gives you a random value with a bell shape that has longer tails than the normal bell. Use it for noise with some far values.
     *
     * The C function is `rm_sampling_logistic_f32`.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun logistic(location: Float, scale: Float, source: RandomSource): Float = JavaSampling.logistic(location, scale, source)

    /**
     * Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.
     *
     * The C function is `rm_sampling_cauchy`.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun cauchy(location: Double = 0.0, scale: Double = 1.0, source: RandomSource): Double = JavaSampling.cauchy(location, scale, source)

    /**
     * Gives you random values that are often near the centre but sometimes very far from it. Use it to test code against wild outliers.
     *
     * The C function is `rm_sampling_cauchy_f32`.
     *
     * @param location the argument location
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun cauchy(location: Float, scale: Float, source: RandomSource): Float = JavaSampling.cauchy(location, scale, source)

    /**
     * Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.
     *
     * The C function is `rm_sampling_pareto`.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun pareto(shape: Double, scale: Double = 1.0, source: RandomSource): Double = JavaSampling.pareto(shape, scale, source)

    /**
     * Gives you a random size where small sizes are common and huge sizes are rare. Use it for income, city size or file size.
     *
     * The C function is `rm_sampling_pareto_f32`.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun pareto(shape: Float, scale: Float, source: RandomSource): Float = JavaSampling.pareto(shape, scale, source)

    /**
     * Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.
     *
     * The C function is `rm_sampling_gamma`.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun gamma(shape: Double, scale: Double = 1.0, source: RandomSource): Double = JavaSampling.gamma(shape, scale, source)

    /**
     * Gives you a random waiting time until several events have happened. Use it for the total time of a few steps.
     *
     * The C function is `rm_sampling_gamma_f32`.
     *
     * @param shape the argument shape
     * @param scale the argument scale
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun gamma(shape: Float, scale: Float, source: RandomSource): Float = JavaSampling.gamma(shape, scale, source)

    /**
     * Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.
     *
     * The C function is `rm_sampling_beta`.
     *
     * @param a the argument a
     * @param b the argument b
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun beta(a: Double, b: Double, source: RandomSource): Double = JavaSampling.beta(a, b, source)

    /**
     * Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click rate, with a prior belief.
     *
     * The C function is `rm_sampling_beta_f32`.
     *
     * @param a the argument a
     * @param b the argument b
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun beta(a: Float, b: Float, source: RandomSource): Float = JavaSampling.beta(a, b, source)

    /**
     * Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.
     *
     * The C function is `rm_sampling_chi_squared`.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun chiSquared(degreesOfFreedom: Double, source: RandomSource): Double = JavaSampling.chiSquared(degreesOfFreedom, source)

    /**
     * Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test how large a spread is.
     *
     * The C function is `rm_sampling_chi_squared_f32`.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun chiSquared(degreesOfFreedom: Float, source: RandomSource): Float = JavaSampling.chiSquared(degreesOfFreedom, source)

    /**
     * Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.
     *
     * The C function is `rm_sampling_student_t`.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun studentT(degreesOfFreedom: Double, source: RandomSource): Double = JavaSampling.studentT(degreesOfFreedom, source)

    /**
     * Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small samples or for noise with outliers.
     *
     * The C function is `rm_sampling_student_t_f32`.
     *
     * @param degreesOfFreedom the argument degrees of freedom
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun studentT(degreesOfFreedom: Float, source: RandomSource): Float = JavaSampling.studentT(degreesOfFreedom, source)

    /**
     * Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.
     *
     * The C function is `rm_sampling_uniform_fine`.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun uniformFine(source: RandomSource): Double = JavaSampling.uniformFine(source)

    /**
     * Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small values must also occur.
     *
     * The C function is `rm_sampling_uniform_fine_f32`.
     *
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun uniformFineF32(source: RandomSource): Float = JavaSampling.uniformFineF32(source)

    /**
     * Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.
     *
     * The C function is `rm_sampling_uniform_open`.
     *
     * @param bits the argument bits
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun uniformOpen(bits: Long): Double = JavaSampling.uniformOpen(bits)

    /**
     * Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain random fraction.
     *
     * The C function is `rm_sampling_uniform_open_f32`.
     *
     * @param bits the argument bits
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun uniformOpenF32(bits: Long): Float = JavaSampling.uniformOpenF32(bits)

    /**
     * Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.
     *
     * The C function is `rm_sampling_bernoulli`.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun bernoulli(p: Double, source: RandomSource): Boolean = JavaSampling.bernoulli(p, source)

    /**
     * Gives you the number of failures before the first success. Use it to count how many tries you need.
     *
     * The C function is `rm_sampling_geometric`.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun geometric(p: Double, source: RandomSource): Long = JavaSampling.geometric(p, source)

    /**
     * Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a yes or no event.
     *
     * The C function is `rm_sampling_bernoulli_f32`.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun bernoulli(p: Float, source: RandomSource): Boolean = JavaSampling.bernoulli(p, source)

    /**
     * Gives you the number of failures before the first success. Use it to count how many tries you need.
     *
     * The C function is `rm_sampling_geometric_f32`.
     *
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun geometric(p: Float, source: RandomSource): Long = JavaSampling.geometric(p, source)

    /**
     * Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the chance is exact, such as 3 in 7.
     *
     * The C function is `rm_sampling_bernoulli_ratio`.
     *
     * @param numerator the argument numerator
     * @param denominator the argument denominator
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun bernoulliRatio(numerator: Long, denominator: Long, source: RandomSource): Boolean = JavaSampling.bernoulliRatio(numerator, denominator, source)

    /**
     * Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to pick a random position in a list.
     *
     * The C function is `rm_sampling_uniform_below`.
     *
     * @param n the argument n
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun uniformBelow(n: Long, source: RandomSource): Long = JavaSampling.uniformBelow(n, source)

    /**
     * Puts the items of a list in a random order. Use it to deal cards or to mix test data.
     *
     * The C function is `rm_sampling_shuffle_u64`.
     *
     * @param items the argument items
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun shuffleU64(items: LongArray, source: RandomSource) = JavaSampling.shuffleU64(items, source)

    /**
     * Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random sample without repeats.
     *
     * The C function is `rm_sampling_choose_sorted`.
     *
     * @param n the argument n
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun chooseSorted(n: Long, out: LongArray, source: RandomSource) = JavaSampling.chooseSorted(n, out, source)

    /**
     * Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once for each item.
     *
     * The C function is `rm_sampling_reservoir_offer`.
     *
     * @param items the argument items
     * @param seen the argument seen
     * @param item the argument item
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun reservoirOffer(items: LongArray, seen: LongArray, item: Long, source: RandomSource) = JavaSampling.reservoirOffer(items, seen, item, source)

    /**
     * Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.
     *
     * The C function is `rm_sampling_weighted_reservoir_offer`.
     *
     * @param items the argument items
     * @param keys the argument keys
     * @param len the argument len
     * @param item the argument item
     * @param weight the argument weight
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun weightedReservoirOffer(items: LongArray, keys: DoubleArray, len: LongArray, item: Long, weight: Double, source: RandomSource) = JavaSampling.weightedReservoirOffer(items, keys, len, item, weight, source)

    /**
     * Keeps a random sample of a stream where some items count more than others. Call it once for each item with its weight.
     *
     * The C function is `rm_sampling_weighted_reservoir_offer_f32`.
     *
     * @param items the argument items
     * @param keys the argument keys
     * @param len the argument len
     * @param item the argument item
     * @param weight the argument weight
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun weightedReservoirOffer(items: LongArray, keys: FloatArray, len: LongArray, item: Long, weight: Float, source: RandomSource) = JavaSampling.weightedReservoirOffer(items, keys, len, item, weight, source)

    /**
     * Prepares a table so that you can pick items with unequal chances very fast. Use it once, then pick many times.
     *
     * The C function is `rm_sampling_alias_build`.
     *
     * @param weights the argument weights
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param work the argument work
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun aliasBuild(weights: LongArray, threshold: LongArray, alias: IntArray, work: IntArray): Long = JavaSampling.aliasBuild(weights, threshold, alias, work)

    /**
     * Picks one item from a prepared table. An item with a higher weight comes more often. Use it for a loaded die or a lottery.
     *
     * The C function is `rm_sampling_alias_sample`.
     *
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param total the argument total
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun aliasSample(threshold: LongArray, alias: IntArray, total: Long, source: RandomSource): Long = JavaSampling.aliasSample(threshold, alias, total, source)

    /**
     * Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.
     *
     * The C function is `rm_sampling_stratified`.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun stratified(out: DoubleArray, source: RandomSource) = JavaSampling.stratified(out, source)

    /**
     * Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.
     *
     * The C function is `rm_sampling_latin_hypercube`.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun latinHypercube(n: Long, out: DoubleArray, perm: IntArray, source: RandomSource) = JavaSampling.latinHypercube(n, out, perm, source)

    /**
     * Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover a range evenly.
     *
     * The C function is `rm_sampling_stratified_f32`.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun stratified(out: FloatArray, source: RandomSource) = JavaSampling.stratified(out, source)

    /**
     * Makes random points in several dimensions so that each dimension is covered evenly. Use it to plan computer experiments.
     *
     * The C function is `rm_sampling_latin_hypercube_f32`.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun latinHypercube(n: Long, out: FloatArray, perm: IntArray, source: RandomSource) = JavaSampling.latinHypercube(n, out, perm, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_normal_truncated`.
     *
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normalTruncated(lower: Double, upper: Double, source: RandomSource): Double = JavaSampling.normalTruncated(lower, upper, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_normal_truncated_f32`.
     *
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normalTruncated(lower: Float, upper: Float, source: RandomSource): Float = JavaSampling.normalTruncated(lower, upper, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_normal_between`.
     *
     * @param mean the argument mean
     * @param stdDev the argument std dev
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normalBetween(mean: Double = 0.0, stdDev: Double = 1.0, lower: Double, upper: Double, source: RandomSource): Double = JavaSampling.normalBetween(mean, stdDev, lower, upper, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_normal_between_f32`.
     *
     * @param mean the argument mean
     * @param stdDev the argument std dev
     * @param lower the argument lower
     * @param upper the argument upper
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun normalBetween(mean: Float, stdDev: Float, lower: Float, upper: Float, source: RandomSource): Float = JavaSampling.normalBetween(mean, stdDev, lower, upper, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_alias_weights_from_float`.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun aliasWeightsFromFloat(weights: DoubleArray, scaled: LongArray): Long = JavaSampling.aliasWeightsFromFloat(weights, scaled)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_alias_build_float`.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param work the argument work
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun aliasBuildFloat(weights: DoubleArray, scaled: LongArray, threshold: LongArray, alias: IntArray, work: IntArray): Long = JavaSampling.aliasBuildFloat(weights, scaled, threshold, alias, work)

    /**
     * Takes a covariance matrix (how several numbers vary and move together) and gives you its lower-triangle factor. You pass the factor to multivariate_normal. It draws no random number.
     *
     * The C function is `rm_sampling_cholesky_lower`.
     *
     * @param covariance the argument covariance
     * @param n the argument n
     * @param lower the argument lower
     * @throws SamplingException when the library rejects the input
     */
    fun choleskyLower(covariance: DoubleArray, n: Long, lower: DoubleArray) = JavaSampling.choleskyLower(covariance, n, lower)

    /**
     * Gives you one random point of several numbers that vary together, with the means and the spread that you choose. Use it for linked measurements.
     *
     * The C function is `rm_sampling_multivariate_normal`.
     *
     * @param mean the argument mean
     * @param lower the argument lower
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun multivariateNormal(mean: DoubleArray, lower: DoubleArray, out: DoubleArray, source: RandomSource) = JavaSampling.multivariateNormal(mean, lower, out, source)

    /**
     * Gives you a random direction: a point on the surface of a sphere with radius 1, in as many dimensions as the length of your list.
     *
     * The C function is `rm_sampling_unit_sphere`.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun unitSphere(out: DoubleArray, source: RandomSource) = JavaSampling.unitSphere(out, source)

    /**
     * Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list, spread evenly through the volume.
     *
     * The C function is `rm_sampling_unit_ball`.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun unitBall(out: DoubleArray, source: RandomSource) = JavaSampling.unitBall(out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_alias_weights_from_float_f32`.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun aliasWeightsFromFloat(weights: FloatArray, scaled: LongArray): Long = JavaSampling.aliasWeightsFromFloat(weights, scaled)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_alias_build_float_f32`.
     *
     * @param weights the argument weights
     * @param scaled the argument scaled
     * @param threshold the argument threshold
     * @param alias the argument alias
     * @param work the argument work
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun aliasBuildFloat(weights: FloatArray, scaled: LongArray, threshold: LongArray, alias: IntArray, work: IntArray): Long = JavaSampling.aliasBuildFloat(weights, scaled, threshold, alias, work)

    /**
     * Takes a covariance matrix (how several numbers vary and move together) and gives you its lower-triangle factor. You pass the factor to multivariate_normal. It draws no random number.
     *
     * The C function is `rm_sampling_cholesky_lower_f32`.
     *
     * @param covariance the argument covariance
     * @param n the argument n
     * @param lower the argument lower
     * @throws SamplingException when the library rejects the input
     */
    fun choleskyLower(covariance: FloatArray, n: Long, lower: FloatArray) = JavaSampling.choleskyLower(covariance, n, lower)

    /**
     * Gives you one random point of several numbers that vary together, with the means and the spread that you choose. Use it for linked measurements.
     *
     * The C function is `rm_sampling_multivariate_normal_f32`.
     *
     * @param mean the argument mean
     * @param lower the argument lower
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun multivariateNormal(mean: FloatArray, lower: FloatArray, out: FloatArray, source: RandomSource) = JavaSampling.multivariateNormal(mean, lower, out, source)

    /**
     * Gives you a random direction: a point on the surface of a sphere with radius 1, in as many dimensions as the length of your list.
     *
     * The C function is `rm_sampling_unit_sphere_f32`.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun unitSphere(out: FloatArray, source: RandomSource) = JavaSampling.unitSphere(out, source)

    /**
     * Gives you a random point inside a ball with radius 1, in as many dimensions as the length of your list, spread evenly through the volume.
     *
     * The C function is `rm_sampling_unit_ball_f32`.
     *
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun unitBall(out: FloatArray, source: RandomSource) = JavaSampling.unitBall(out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_fisher_f`.
     *
     * @param d1 the argument d 1
     * @param d2 the argument d 2
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun fisherF(d1: Double, d2: Double, source: RandomSource): Double = JavaSampling.fisherF(d1, d2, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_dirichlet`.
     *
     * @param alpha the argument alpha
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun dirichlet(alpha: DoubleArray, out: DoubleArray, source: RandomSource) = JavaSampling.dirichlet(alpha, out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_poisson`.
     *
     * @param mean the argument mean
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun poisson(mean: Double = 0.0, source: RandomSource): Long = JavaSampling.poisson(mean, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_binomial`.
     *
     * @param n the argument n
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun binomial(n: Long, p: Double, source: RandomSource): Long = JavaSampling.binomial(n, p, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_multinomial`.
     *
     * @param n the argument n
     * @param weights the argument weights
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun multinomial(n: Long, weights: DoubleArray, out: LongArray, source: RandomSource) = JavaSampling.multinomial(n, weights, out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_latin_hypercube_centered`.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun latinHypercubeCentered(n: Long, out: DoubleArray, perm: IntArray, source: RandomSource) = JavaSampling.latinHypercubeCentered(n, out, perm, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_jittered_grid`.
     *
     * @param k the argument k
     * @param d the argument d
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun jitteredGrid(k: Int, d: Long, out: DoubleArray, source: RandomSource) = JavaSampling.jitteredGrid(k, d, out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_reservoir_skip_start`.
     *
     * @param k the argument k
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun reservoirSkipStart(k: Long, source: RandomSource): Double = JavaSampling.reservoirSkipStart(k, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_reservoir_skip_next`.
     *
     * @param k the argument k
     * @param w the argument w
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun reservoirSkipNext(k: Long, w: DoubleArray, source: RandomSource): ReservoirSkip = JavaSampling.reservoirSkipNext(k, w, source).let { ReservoirSkip(it.out(), it.slot()) }

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_fisher_f_f32`.
     *
     * @param d1 the argument d 1
     * @param d2 the argument d 2
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun fisherF(d1: Float, d2: Float, source: RandomSource): Float = JavaSampling.fisherF(d1, d2, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_dirichlet_f32`.
     *
     * @param alpha the argument alpha
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun dirichlet(alpha: FloatArray, out: FloatArray, source: RandomSource) = JavaSampling.dirichlet(alpha, out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_poisson_f32`.
     *
     * @param mean the argument mean
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun poisson(mean: Float, source: RandomSource): Long = JavaSampling.poisson(mean, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_binomial_f32`.
     *
     * @param n the argument n
     * @param p the argument p
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun binomial(n: Long, p: Float, source: RandomSource): Long = JavaSampling.binomial(n, p, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_multinomial_f32`.
     *
     * @param n the argument n
     * @param weights the argument weights
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun multinomial(n: Long, weights: FloatArray, out: LongArray, source: RandomSource) = JavaSampling.multinomial(n, weights, out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_latin_hypercube_centered_f32`.
     *
     * @param n the argument n
     * @param out the argument out
     * @param perm the argument perm
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun latinHypercubeCentered(n: Long, out: FloatArray, perm: IntArray, source: RandomSource) = JavaSampling.latinHypercubeCentered(n, out, perm, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_jittered_grid_f32`.
     *
     * @param k the argument k
     * @param d the argument d
     * @param out the argument out
     * @param source the random source
     * @throws SamplingException when the library rejects the input
     */
    fun jitteredGrid(k: Int, d: Long, out: FloatArray, source: RandomSource) = JavaSampling.jitteredGrid(k, d, out, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_reservoir_skip_start_f32`.
     *
     * @param k the argument k
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun reservoirSkipStartF32(k: Long, source: RandomSource): Float = JavaSampling.reservoirSkipStartF32(k, source)

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_reservoir_skip_next_f32`.
     *
     * @param k the argument k
     * @param w the argument w
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun reservoirSkipNext(k: Long, w: FloatArray, source: RandomSource): ReservoirSkip = JavaSampling.reservoirSkipNext(k, w, source).let { ReservoirSkip(it.out(), it.slot()) }

    /**
     * Calls the C function of the library.
     *
     * The C function is `rm_sampling_hypergeometric`.
     *
     * @param population the argument population
     * @param successes the argument successes
     * @param draws the argument draws
     * @param source the random source
     * @return the result of the call
     * @throws SamplingException when the library rejects the input
     */
    fun hypergeometric(population: Long, successes: Long, draws: Long, source: RandomSource): Long = JavaSampling.hypergeometric(population, successes, draws, source)
}
