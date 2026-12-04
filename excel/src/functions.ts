import { call, engine, integerResult, uint64, words } from "./engine.ts";

type Cell = number | string;
const column = (values: readonly number[]): number[][] => values.map((v: number): number[] => [v]);
const nums = (range: number[][]): number[] => range.flat();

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
export function normal_between(mean: number, std_dev: number, lower: number, upper: number, rng: number[][]): number {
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
export function alias_sample(
  threshold: number[][],
  alias: number[][],
  total: number,
  rng: number[][],
): number {
  return call(() =>
    engine().f64.aliasSample(
      words(threshold, "threshold"),
      nums(alias),
      uint64(total, "total"),
      words(rng, "rng"),
    ),
  );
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
export function multivariate_normal(
  mean: number[][],
  lower: number[][],
  out: number,
  rng: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.multivariateNormal(nums(mean), nums(lower), out, words(rng, "rng"))),
  );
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
