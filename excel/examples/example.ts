import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/sampling.js";
import { setEngine } from "../src/engine.ts";
import * as sampling from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  // These powers of two are exact Excel numbers, used only to replay this example.
  const rng = [[2 ** 63, 2 ** 62, 2 ** 61, 2 ** 60]];
  const rows: [string, () => number | boolean][] = [
    ["=SAMPLING.UNIFORM_OPEN(2^63)", (): number => sampling.uniform_open(2 ** 63)],
    ["=SAMPLING.EXPONENTIAL(2,A1:D1)", (): number => sampling.exponential(2, rng)],
    ["=SAMPLING.STANDARD_NORMAL(A1:D1)", (): number => sampling.standard_normal(rng)],
    ["=SAMPLING.BERNOULLI(0.75,A1:D1)", (): boolean => sampling.bernoulli(0.75, rng)],
    ["=SAMPLING.EXPONENTIAL(-1,A1:D1)", (): number => sampling.exponential(-1, rng)],
    ["=SAMPLING.GAMMA(2,1,A3)", (): number => sampling.gamma(2, 1, [[2 ** 63]])],
  ];
  const lines = ["Formula | Cell value (12 significant digits); hover message"];
  for (const [formula, calculate] of rows) {
    try {
      const value = calculate();
      const display =
        typeof value === "boolean" ? (value ? "TRUE" : "FALSE") : value.toPrecision(12);
      lines.push(`${formula} | ${display}`);
    } catch (error) {
      if (!(error instanceof Error) || !("code" in error) || typeof error.code !== "string") {
        throw error;
      }
      lines.push(`${formula} | ${error.code}; ${error.message}`);
    }
  }
  return lines.join("\n") + "\n";
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path) throw new Error("Pass the path of ricemath_sampling_wasm.wasm as the first argument");
  process.stdout.write(await example(path));
}
