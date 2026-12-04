import { call, engine, integerResult, uint64, words } from "./engine.ts";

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
