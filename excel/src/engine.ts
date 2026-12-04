import { SamplingError, STATUS } from "../../wasm/js/sampling.js";
import type { Sampling } from "../../wasm/js/sampling.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: Sampling | undefined;
let errorFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(message), { code });

export function setEngine(value: Sampling): void {
  current = value;
}
export function engine(): Sampling {
  if (!current) throw new Error("Sampling engine has not been initialized");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof SamplingError)) throw error;
    const code = error.code === "invalid_input" || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}

/** Validate an Excel integer before converting it to a wrapper u64. */
export function uint64(value: number, name: string): bigint {
  if (!Number.isFinite(value) || !Number.isInteger(value) || value < 0 || value >= 2 ** 64) {
    throw new SamplingError(STATUS.INVALID_INPUT, name, "must be a whole number in [0, 2^64)");
  }
  return BigInt(value);
}
export function words(range: number[][], name: string): bigint[] {
  return range.flat().map((value: number): bigint => uint64(value, name));
}
export function integerResult(value: bigint): number | string {
  return value > 2n ** 53n ? value.toString() : Number(value);
}
