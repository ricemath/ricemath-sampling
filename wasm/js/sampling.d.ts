// Declarations of sampling.js (see docs/wasm.md). Random words are u64 values as BigInt.
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3; NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100;
}>;
export class SamplingError extends Error {
  constructor(status: number, input: string, reason: string);
  /** Full status code of the call. */
  status: number;
  /** Name of the status kind, for example `invalid_input` or `bad_call`. */
  code: string;
  /** Name of the core argument in error, or an empty string. */
  input: string;
  reason: string;
}
export type Words = readonly bigint[];
export interface AliasTable { readonly total: bigint; readonly threshold: readonly bigint[]; readonly alias: readonly number[]; readonly work: readonly number[] }
export interface AliasTableFloat extends AliasTable { readonly scaled: readonly bigint[] }
export interface AliasWeights { readonly lost: number; readonly scaled: readonly bigint[] }
export interface ReservoirState { readonly items: readonly bigint[]; readonly seen: bigint }
export interface WeightedReservoirState { readonly items: readonly bigint[]; readonly keys: readonly number[]; readonly len: number }
export interface ReservoirSkip { readonly w: number; readonly skip: bigint; readonly slot: bigint }
export interface Functions {
  call(name: string, args: readonly (number | bigint)[]): unknown;
  standardNormal(words: Words): number;
  normal(mean: number, standardDeviation: number, words: Words): number;
  normalTail(a: number, words: Words): number;
  exponential(rate: number, words: Words): number;
  weibull(shape: number, scale: number, words: Words): number;
  gumbel(location: number, scale: number, words: Words): number;
  logistic(location: number, scale: number, words: Words): number;
  cauchy(location: number, scale: number, words: Words): number;
  pareto(shape: number, scale: number, words: Words): number;
  gamma(shape: number, scale: number, words: Words): number;
  beta(a: number, b: number, words: Words): number;
  chiSquared(degreesOfFreedom: number, words: Words): number;
  studentT(degreesOfFreedom: number, words: Words): number;
  uniformFine(words: Words): number;
  uniformOpen(bits: bigint): number;
  bernoulli(p: number, words: Words): number;
  geometric(p: number, words: Words): bigint;
  bernoulliRatio(numerator: bigint, denominator: bigint, words: Words): number;
  uniformBelow(n: bigint, words: Words): bigint;
  shuffle(items: Words, words: Words): readonly bigint[];
  chooseSorted(n: bigint, count: number, words: Words): readonly bigint[];
  reservoirOffer(items: Words, seen: bigint, item: bigint, words: Words): ReservoirState;
  weightedReservoirOffer(items: Words, keys: readonly number[], len: number, item: bigint, weight: number, words: Words): WeightedReservoirState;
  aliasBuild(weights: Words): AliasTable;
  aliasSample(threshold: Words, alias: readonly number[], total: bigint, words: Words): number;
  stratified(count: number, words: Words): readonly number[];
  latinHypercube(n: number, count: number, words: Words): readonly number[];
  aliasWeightsFromFloat(weights: readonly number[]): AliasWeights;
  aliasBuildFloat(weights: readonly number[]): AliasTableFloat;
  poisson(mean: number, words: Words): bigint;
  binomial(n: bigint, p: number, words: Words): bigint;
  hypergeometric(population: bigint, successes: bigint, draws: bigint, words: Words): bigint;
  multinomial(n: bigint, weights: readonly number[], count: number, words: Words): readonly bigint[];
  dirichlet(alpha: readonly number[], words: Words): readonly number[];
  fisherF(d1: number, d2: number, words: Words): number;
  normalTruncated(lower: number, upper: number, words: Words): number;
  normalBetween(mean: number, stdDev: number, lower: number, upper: number, words: Words): number;
  choleskyLower(covariance: readonly number[], n: number): readonly number[];
  multivariateNormal(mean: readonly number[], lower: readonly number[], count: number, words: Words): readonly number[];
  unitSphere(count: number, words: Words): readonly number[];
  unitBall(count: number, words: Words): readonly number[];
  latinHypercubeCentered(n: number, count: number, words: Words): readonly number[];
  /** @deprecated Use latinHypercubeCentered. */
  latinHypercubeCentred(n: number, count: number, words: Words): readonly number[];
  jitteredGrid(k: number, d: number, words: Words): readonly number[];
  reservoirSkipStart(k: bigint, words: Words): number;
  reservoirSkipNext(k: bigint, w: number, words: Words): ReservoirSkip;
  /** Direction in radians in (-pi, pi]; location in radians, concentration in 0..1e15. */
  vonMises(location: number, concentration: number, words: Words): number;
}
export interface Sampling {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** Load the module; with no argument, load the sampling.wasm file packaged next to sampling.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Sampling>;
