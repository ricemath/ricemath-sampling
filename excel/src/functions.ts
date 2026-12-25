import { SamplingError, STATUS } from "../../wasm/js/sampling.js";
import { call, engine, integerResult, uint64, words } from "./engine.ts";

type Cell = number | string;
type Rows = number[][];
const column = (values: readonly number[]): Rows => values.map((v: number): number[] => [v]);
const nums = (range: Rows): number[] => range.flat();

/**
 * Return a uniform value on the open unit grid.
 * @customfunction UNIFORM_OPEN
 * @param bits Dimensionless u64 word, whole number in [0, 2^64).
 * @returns Dimensionless value from 2^-53 to 1 - 2^-53.
 */
export function uniform_open(bits: number): number {
  return call(() => engine().f64.uniformOpen(uint64(bits, "bits")));
}

/**
 * Return a uniform value with full precision near zero.
 * @customfunction UNIFORM_FINE
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless value in (0, 1), reaching the smallest normal f64.
 */
export function uniform_fine(rng: number[][]): number {
  return call(() => engine().f64.uniformFine(words(rng, "rng")));
}

/**
 * Return an unbiased integer below the exclusive bound.
 * @customfunction UNIFORM_BELOW
 * @param n Dimensionless whole-number bound in [1, 2^64).
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless index in [0, n); large integers are digit text.
 */
export function uniform_below(n: number, rng: number[][]): number | string {
  return call(() => integerResult(engine().f64.uniformBelow(uint64(n, "n"), words(rng, "rng"))));
}

/**
 * Return a uniform permutation as a column.
 * @customfunction SHUFFLE
 * @param items Values with caller units, whole numbers in [0, 2^64), read row by row; may be empty.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column with the input units; large integers are digit text.
 */
export function shuffle(items: number[][], rng: number[][]): (number | string)[][] {
  return call(() =>
    engine()
      .f64.shuffle(words(items, "items"), words(rng, "rng"))
      .map((value: bigint): (number | string)[] => [integerResult(value)]),
  );
}
/**
 * Return an exponential sample.
 * @customfunction EXPONENTIAL
 * @param rate Events per unit of time. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Time in the unit of 1/rate, >= 0.
 */
export function exponential(rate: number, rng: number[][]): number {
  return call(() => engine().f64.exponential(rate, words(rng, "rng")));
}
/**
 * Return a Weibull sample.
 * @customfunction WEIBULL
 * @param shape Dimensionless. Finite, > 0.
 * @param scale Unit of the result. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of scale, >= 0.
 */
export function weibull(shape: number, scale: number, rng: number[][]): number {
  return call(() => engine().f64.weibull(shape, scale, words(rng, "rng")));
}
/**
 * Return a Gumbel sample.
 * @customfunction GUMBEL
 * @param location Unit of the result, finite.
 * @param scale Unit of the result. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of location.
 */
export function gumbel(location: number, scale: number, rng: number[][]): number {
  return call(() => engine().f64.gumbel(location, scale, words(rng, "rng")));
}
/**
 * Return a logistic sample.
 * @customfunction LOGISTIC
 * @param location Unit of the result, finite.
 * @param scale Unit of the result. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of location.
 */
export function logistic(location: number, scale: number, rng: number[][]): number {
  return call(() => engine().f64.logistic(location, scale, words(rng, "rng")));
}
/**
 * Return a Cauchy sample.
 * @customfunction CAUCHY
 * @param location Unit of the result, finite.
 * @param scale Unit of the result. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of location.
 */
export function cauchy(location: number, scale: number, rng: number[][]): number {
  return call(() => engine().f64.cauchy(location, scale, words(rng, "rng")));
}
/**
 * Return a Pareto sample.
 * @customfunction PARETO
 * @param shape Dimensionless. Finite, > 0.
 * @param scale Unit of the result. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of scale, >= scale.
 */
export function pareto(shape: number, scale: number, rng: number[][]): number {
  return call(() => engine().f64.pareto(shape, scale, words(rng, "rng")));
}
/**
 * Return a standard normal sample.
 * @customfunction STANDARD_NORMAL
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless value.
 */
export function standard_normal(rng: number[][]): number {
  return call(() => engine().f64.standardNormal(words(rng, "rng")));
}
/**
 * Return a normal sample.
 * @customfunction NORMAL
 * @param mean Unit of the result, finite.
 * @param standard_deviation Unit of the result, finite and > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of mean.
 */
export function normal(mean: number, standard_deviation: number, rng: number[][]): number {
  return call(() => engine().f64.normal(mean, standard_deviation, words(rng, "rng")));
}
/**
 * Return a standard normal sample above a cut.
 * @customfunction NORMAL_TAIL
 * @param a Dimensionless cut, finite and > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless value >= a.
 */
export function normal_tail(a: number, rng: number[][]): number {
  return call(() => engine().f64.normalTail(a, words(rng, "rng")));
}
/**
 * Return a standard normal sample between two bounds.
 * @customfunction NORMAL_TRUNCATED
 * @param lower Dimensionless lower bound.
 * @param upper Dimensionless upper bound, above lower.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless value in [lower, upper].
 */
export function normal_truncated(lower: number, upper: number, rng: number[][]): number {
  return call(() => engine().f64.normalTruncated(lower, upper, words(rng, "rng")));
}
/**
 * Return a normal sample between two bounds.
 * @customfunction NORMAL_BETWEEN
 * @param mean Unit of the result, finite.
 * @param std_dev Unit of the result, finite and > 0.
 * @param lower Unit of the result.
 * @param upper Unit of the result, above lower.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of mean, in [lower, upper].
 */
export function normal_between(
  mean: number,
  std_dev: number,
  lower: number,
  upper: number,
  rng: number[][],
): number {
  return call(() => engine().f64.normalBetween(mean, std_dev, lower, upper, words(rng, "rng")));
}
/**
 * Return a gamma sample.
 * @customfunction GAMMA
 * @param shape Dimensionless. Finite, > 0.
 * @param scale Unit of the result. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Value in the unit of scale, > 0.
 */
export function gamma(shape: number, scale: number, rng: number[][]): number {
  return call(() => engine().f64.gamma(shape, scale, words(rng, "rng")));
}
/**
 * Return a beta sample.
 * @customfunction BETA
 * @param a Dimensionless. Finite, > 0.
 * @param b Dimensionless. Finite, > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless value in [0, 1].
 */
export function beta(a: number, b: number, rng: number[][]): number {
  return call(() => engine().f64.beta(a, b, words(rng, "rng")));
}
/**
 * Build an alias table from integer weights.
 * @customfunction ALIAS_BUILD
 * @param weights Dimensionless whole numbers in [0, 2^64), read row by row; sum below 2^64.
 * @returns One row: total, then n thresholds, n aliases and n work entries (n = weight count).
 */
export function alias_build(weights: number[][]): Cell[][] {
  return call(() => {
    const t = engine().f64.aliasBuild(words(weights, "weights"));
    const big: Cell[] = [t.total, ...t.threshold].map(integerResult);
    return [[...big, ...t.alias, ...t.work]];
  });
}
/**
 * Draw an index from an alias table.
 * @customfunction ALIAS_SAMPLE
 * @param threshold Dimensionless whole numbers in [0, 2^64), one per weight, read row by row.
 * @param alias Dimensionless indices in [0, n), one per weight, read row by row.
 * @param total Dimensionless whole number in [1, 2^64), the weight total.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless index in [0, n).
 */
export function alias_sample(threshold: Rows, alias: Rows, total: number, rng: Rows): number {
  return call(() => {
    const [t, r] = [words(threshold, "threshold"), words(rng, "rng")];
    return engine().f64.aliasSample(t, nums(alias), uint64(total, "total"), r);
  });
}
/**
 * Scale float weights to integer weights.
 * @customfunction ALIAS_WEIGHTS_FROM_FLOAT
 * @param weights Dimensionless finite weights >= 0, read row by row.
 * @returns One row: lost count, then the scaled whole-number weights (large ones as digit text).
 */
export function alias_weights_from_float(weights: number[][]): Cell[][] {
  return call(() => {
    const r = engine().f64.aliasWeightsFromFloat(nums(weights));
    return [[r.lost, ...r.scaled.map(integerResult)]];
  });
}
/**
 * Build an alias table from float weights.
 * @customfunction ALIAS_BUILD_FLOAT
 * @param weights Dimensionless finite weights >= 0, read row by row.
 * @returns One row: total, n scaled weights, n thresholds, n aliases and n work entries.
 */
export function alias_build_float(weights: number[][]): Cell[][] {
  return call(() => {
    const t = engine().f64.aliasBuildFloat(nums(weights));
    const big: Cell[] = [t.total, ...t.scaled, ...t.threshold].map(integerResult);
    return [[...big, ...t.alias, ...t.work]];
  });
}
/**
 * Return the lower Cholesky factor of a covariance matrix.
 * @customfunction CHOLESKY_LOWER
 * @param covariance Caller units squared, symmetric positive definite n by n, read row by row.
 * @param n Dimensionless whole number in [1, 2^32), the matrix order.
 * @returns Column of n times n factor entries, row by row, in the unit of the input roots.
 */
export function cholesky_lower(covariance: number[][], n: number): number[][] {
  return call(() => column(engine().f64.choleskyLower(nums(covariance), n)));
}
/**
 * Return a multivariate normal sample.
 * @customfunction MULTIVARIATE_NORMAL
 * @param mean Caller units, finite means, read row by row.
 * @param lower Lower Cholesky factor, n by n, read row by row.
 * @param out Dimensionless whole number, the output length, normally n.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of sample values in the units of mean.
 */
export function multivariate_normal(mean: Rows, lower: Rows, out: number, rng: Rows): Rows {
  return call(() => {
    const w = words(rng, "rng");
    return column(engine().f64.multivariateNormal(nums(mean), nums(lower), out, w));
  });
}
/**
 * Return a point on the unit sphere.
 * @customfunction UNIT_SPHERE
 * @param out Dimensionless whole number, the dimension.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of coordinates with squares that sum to 1.
 */
export function unit_sphere(out: number, rng: number[][]): number[][] {
  return call(() => column(engine().f64.unitSphere(out, words(rng, "rng"))));
}
/**
 * Return a point in the unit ball.
 * @customfunction UNIT_BALL
 * @param out Dimensionless whole number, the dimension.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of coordinates with squares that sum to at most 1.
 */
export function unit_ball(out: number, rng: number[][]): number[][] {
  return call(() => column(engine().f64.unitBall(out, words(rng, "rng"))));
}

const random = (rng: Rows): bigint[] => words(rng, "rng");
const integers = (a: readonly bigint[]): Cell[][] => a.map((v): Cell[] => [integerResult(v)]);
/** Validate a dimension or output count before the wrapper call. */
function count(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value >= 2 ** 32) {
    throw new SamplingError(STATUS.INVALID_INPUT, name, "must be a whole number in [0, 2^32)");
  }
  return value;
}
/** Return a chi-squared sample.
 * @customfunction CHI_SQUARED
 * @param degrees_of_freedom Dimensionless, finite and > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless sample >= 0. */
export function chi_squared(degrees_of_freedom: number, rng: Rows): number {
  return call(() => engine().f64.chiSquared(degrees_of_freedom, random(rng)));
}
/** Return a Student t sample.
 * @customfunction STUDENT_T
 * @param degrees_of_freedom Dimensionless, finite and > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless sample. */
export function student_t(degrees_of_freedom: number, rng: Rows): number {
  return call(() => engine().f64.studentT(degrees_of_freedom, random(rng)));
}
/** Return a Dirichlet split into proportions.
 * @customfunction DIRICHLET
 * @param alpha Dimensionless finite positive shapes, nonempty, read row by row.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of dimensionless proportions in [0, 1], summing to 1 up to rounding. */
export function dirichlet(alpha: Rows, rng: Rows): Rows {
  return call(() => column(engine().f64.dirichlet(nums(alpha), random(rng))));
}
/** Return a Fisher F sample.
 * @customfunction FISHER_F
 * @param d1 Dimensionless numerator degrees of freedom, finite and > 0.
 * @param d2 Dimensionless denominator degrees of freedom, finite and > 0.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless sample >= 0. */
export function fisher_f(d1: number, d2: number, rng: Rows): number {
  return call(() => engine().f64.fisherF(d1, d2, random(rng)));
}
/** Return a Poisson event count.
 * @customfunction POISSON
 * @param mean Dimensionless expected count, finite in [0, 2^53).
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless whole-number count; large integers are digit text. */
export function poisson(mean: number, rng: Rows): Cell {
  return call(() => integerResult(engine().f64.poisson(mean, random(rng))));
}
/** Return a binomial success count.
 * @customfunction BINOMIAL
 * @param n Dimensionless whole-number trial count in [0, 2^53).
 * @param p Dimensionless finite probability in [0, 1].
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless count in [0, n]. */
export function binomial(n: number, p: number, rng: Rows): Cell {
  return call(() => integerResult(engine().f64.binomial(uint64(n, "n"), p, random(rng))));
}
/** Return an exact Bernoulli trial.
 * @customfunction BERNOULLI
 * @param p Dimensionless finite probability in [0, 1].
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless TRUE with probability p, otherwise FALSE. */
export function bernoulli(p: number, rng: Rows): boolean {
  return call(() => Boolean(engine().f64.bernoulli(p, random(rng))));
}
/** Return an exact trial of an integer ratio.
 * @customfunction BERNOULLI_RATIO
 * @param numerator Dimensionless whole number in [0, denominator].
 * @param denominator Dimensionless whole number in [1, 2^64).
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless TRUE with probability numerator/denominator, otherwise FALSE. */
export function bernoulli_ratio(numerator: number, denominator: number, rng: Rows): boolean {
  return call(() => {
    const a = uint64(numerator, "numerator"),
      b = uint64(denominator, "denominator");
    return Boolean(engine().f64.bernoulliRatio(a, b, random(rng)));
  });
}
/** Return failures before the first success.
 * @customfunction GEOMETRIC
 * @param p Dimensionless finite probability in (0, 1].
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless whole-number count >= 0; large integers are digit text. */
export function geometric(p: number, rng: Rows): Cell {
  return call(() => integerResult(engine().f64.geometric(p, random(rng))));
}
/** Return a marked count sampled without replacement.
 * @customfunction HYPERGEOMETRIC
 * @param population Dimensionless whole number in [0, 2^32).
 * @param successes Dimensionless whole number in [0, population].
 * @param draws Dimensionless whole number in [0, population].
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless whole-number marked count. */
export function hypergeometric(
  population: number,
  successes: number,
  draws: number,
  rng: Rows,
): Cell {
  return call(() => {
    const a = uint64(population, "population"),
      b = uint64(successes, "successes");
    return integerResult(engine().f64.hypergeometric(a, b, uint64(draws, "draws"), random(rng)));
  });
}
/** Return multinomial category counts.
 * @customfunction MULTINOMIAL
 * @param n Dimensionless whole-number trial count in [0, 2^53).
 * @param weights Dimensionless finite nonnegative weights, nonempty with finite positive sum, read row by row.
 * @param out Dimensionless whole-number output length, equal to the weight count.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of dimensionless whole-number counts summing to n. */
export function multinomial(n: number, weights: Rows, out: number, rng: Rows): Cell[][] {
  return call(() =>
    integers(
      engine().f64.multinomial(uint64(n, "n"), nums(weights), count(out, "out"), random(rng)),
    ),
  );
}
/** Return ordered stratified samples of the unit interval.
 * @customfunction STRATIFIED
 * @param out Dimensionless whole-number output length in [1, 2^32).
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of dimensionless samples in their respective strata of [0, 1). */
export function stratified(out: number, rng: Rows): Rows {
  return call(() => column(engine().f64.stratified(count(out, "out"), random(rng))));
}
/** Return a jittered Latin hypercube.
 * @customfunction LATIN_HYPERCUBE
 * @param n Dimensionless whole-number point count in [1, 2^32).
 * @param out Dimensionless whole-number output length, at least n and divisible by n.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of dimensionless coordinates in [0, 1), in point-major order. */
export function latin_hypercube(n: number, out: number, rng: Rows): Rows {
  return call(() =>
    column(engine().f64.latinHypercube(count(n, "n"), count(out, "out"), random(rng))),
  );
}
/** Return a centered Latin hypercube.
 * @customfunction LATIN_HYPERCUBE_CENTERED
 * @param n Dimensionless whole-number point count in [1, 2^32).
 * @param out Dimensionless whole-number output length, at least n and divisible by n.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of dimensionless stratum midpoints in [0, 1), in point-major order. */
export function latin_hypercube_centered(n: number, out: number, rng: Rows): Rows {
  return call(() =>
    column(engine().f64.latinHypercubeCentered(count(n, "n"), count(out, "out"), random(rng))),
  );
}
/** Deprecated: use SAMPLING.LATIN_HYPERCUBE_CENTERED.
 * @deprecated Use latin_hypercube_centered.
 * @customfunction LATIN_HYPERCUBE_CENTRED
 * @param n Dimensionless whole-number point count in [1, 2^32).
 * @param out Dimensionless whole-number output length, at least n and divisible by n.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of dimensionless stratum midpoints in [0, 1), in point-major order. */
export function latin_hypercube_centred(n: number, out: number, rng: Rows): Rows {
  return latin_hypercube_centered(n, out, rng);
}
/** Return a jittered grid of the unit cube.
 * @customfunction JITTERED_GRID
 * @param k Dimensionless whole-number cells per axis in [1, 2^32).
 * @param d Dimensionless whole-number dimension in [1, 2^32); k^d times d must fit the wrapper.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of k^d times d dimensionless coordinates in lexicographic cell order. */
export function jittered_grid(k: number, d: number, rng: Rows): Rows {
  return call(() => column(engine().f64.jitteredGrid(count(k, "k"), count(d, "d"), random(rng))));
}
/** Return a sorted uniform subset.
 * @customfunction CHOOSE_SORTED
 * @param n Dimensionless whole-number population size in [0, 2^64).
 * @param out Dimensionless whole-number subset size in [0, n].
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Column of distinct dimensionless indices in [0, n); large integers are digit text. */
export function choose_sorted(n: number, out: number, rng: Rows): Cell[][] {
  return call(() =>
    integers(engine().f64.chooseSorted(uint64(n, "n"), count(out, "out"), random(rng))),
  );
}
/** Offer an item to a uniform reservoir.
 * @customfunction RESERVOIR_OFFER
 * @param items Caller-unit whole numbers in [0, 2^64), nonempty, read row by row.
 * @param seen Dimensionless whole-number prior offer count in [0, 2^64 - 1).
 * @param item Caller-unit whole-number identifier in [0, 2^64).
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns One row: updated items (caller units), then seen (dimensionless); large integers are digit text. */
export function reservoir_offer(items: Rows, seen: number, item: number, rng: Rows): Cell[][] {
  return call(() => {
    const r = engine().f64.reservoirOffer(
      words(items, "items"),
      uint64(seen, "seen"),
      uint64(item, "item"),
      random(rng),
    );
    return [[...r.items.map(integerResult), integerResult(r.seen)]];
  });
}
/** Initialize the reservoir skip weight.
 * @customfunction RESERVOIR_SKIP_START
 * @param k Dimensionless whole-number reservoir size in [1, 2^64).
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Dimensionless starting weight exp(ln(U)/k). */
export function reservoir_skip_start(k: number, rng: Rows): number {
  return call(() => engine().f64.reservoirSkipStart(uint64(k, "k"), random(rng)));
}
/** Advance a reservoir skip state.
 * @customfunction RESERVOIR_SKIP_NEXT
 * @param k Dimensionless whole-number reservoir size in [1, 2^64).
 * @param w Dimensionless finite weight in (0, 1), preserved between calls.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns One row: w, skip, slot, all dimensionless; large integers are digit text. */
export function reservoir_skip_next(k: number, w: number, rng: Rows): Cell[][] {
  return call(() => {
    const r = engine().f64.reservoirSkipNext(uint64(k, "k"), w, random(rng));
    return [[r.w, integerResult(r.skip), integerResult(r.slot)]];
  });
}
/** Offer an item to a weighted reservoir.
 * @customfunction WEIGHTED_RESERVOIR_OFFER
 * @param items Caller-unit whole numbers in [0, 2^64), nonempty, read row by row.
 * @param keys Dimensionless keys, same length as items, read row by row.
 * @param len Dimensionless whole-number filled length in [0, items.length].
 * @param item Caller-unit whole-number identifier in [0, 2^64).
 * @param weight Finite nonnegative relative weight, common units across offers.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns One row: items (caller units), keys, len (dimensionless); large integers are digit text. */
export function weighted_reservoir_offer(
  items: Rows,
  keys: Rows,
  len: number,
  item: number,
  weight: number,
  rng: Rows,
): Cell[][] {
  return call(() => {
    const r = engine().f64.weightedReservoirOffer(
      words(items, "items"),
      nums(keys),
      count(len, "len"),
      uint64(item, "item"),
      weight,
      random(rng),
    );
    return [[...r.items.map(integerResult), ...r.keys, r.len]];
  });
}
/** Return a random direction on a circle from the von Mises distribution.
 * @customfunction VON_MISES
 * @param location Angle in radians. Finite.
 * @param concentration Dimensionless spread. Finite, in [0, 1e15]; 0 gives a uniform direction.
 * @param rng Dimensionless independent u64 words in [0, 2^64), read row by row.
 * @returns Angle in radians in (-pi, pi]. */
export function von_mises(location: number, concentration: number, rng: Rows): number {
  return call(() => engine().f64.vonMises(location, concentration, random(rng)));
}
