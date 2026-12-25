import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sampling.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const path = process.env.RICEMATH_SAMPLING_WASM;
assert.ok(path);
setEngine(await load(await readFile(path)));

const MASK = (1n << 64n) - 1n;
/** The SplitMix64 words of a seed, as Excel numbers. */
function splitmix(seed: bigint, count: number): number[][] {
  let state = seed;
  return Array.from({ length: count }, (): number[] => {
    state = (state + 0x9e3779b97f4a7c15n) & MASK;
    let z = state;
    z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK;
    z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK;
    return [Number(z ^ (z >> 31n))];
  });
}

const reference = new Map<number, number>(
  (await readFile(new URL("../../tests/fixtures/von_mises.tsv", import.meta.url), "utf8"))
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line): [number, number] => {
      const cols = line.split("\t");
      return [Number(cols[1]), Number(cols[2])];
    }),
);

await test("Given the reference file, when VON_MISES draws, then the mean of cos is within 5 standard errors", () => {
  const n = 20000;
  for (const k of [0, 0.3, 1, 5, 20]) {
    const cs: number[] = [];
    for (let i = 0; i < n; i++) {
      // Words are rounded to f64 by Excel; a fresh window for each call keeps the draws independent.
      const x = fn.von_mises(0.7, k, splitmix(BigInt(i + 1) * 7919n, 40));
      assert.ok(x > -Math.PI - 1e-12 && x <= Math.PI);
      cs.push(Math.cos(x - 0.7));
    }
    const mean = cs.reduce((a, b) => a + b, 0) / n;
    const variance = cs.reduce((a, b) => a + (b - mean) ** 2, 0) / (n - 1);
    const want = reference.get(k);
    assert.ok(want !== undefined);
    assert.ok(
      Math.abs(mean - want) <= 5 * Math.sqrt(variance / n) + 1e-3,
      `k ${String(k)}: ${String(mean)} vs ${String(want)}`,
    );
  }
});

await test("Given a bad input, when VON_MISES runs, then Excel gets #NUM!", () => {
  const rng = splitmix(1n, 16);
  for (const [location, k] of [
    [Number.NaN, 1],
    [0, -1],
    [0, 2e15],
  ] as const) {
    assert.throws(
      () => fn.von_mises(location, k, rng),
      (error: unknown) => (error as { code?: string }).code === "#NUM!",
      `${String(location)} ${String(k)}`,
    );
  }
});
