import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sampling.js";
import { integerResult, setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { bitsToNumber, FIXTURE_FILES, readFixture, readResults } from "./lib/fixtures.ts";
import type { ResultLine } from "./lib/fixtures.ts";

type Cells = unknown[];
interface Plan {
  readonly run: () => unknown;
  readonly want: (out: readonly bigint[]) => Cells;
  readonly slots: readonly bigint[];
}

const resultsPath = process.env.RICEMATH_SAMPLING_RESULTS;
const wasmPath = process.env.RICEMATH_SAMPLING_WASM;
const f = bitsToNumber;
const num = (n: bigint): number => Number(n);
const col = (v: readonly (number | bigint)[]): number[][] => v.map((x): number[] => [Number(x)]);
const floats = (out: readonly bigint[]): Cells => out.map(f);
/** First `k` slots as integers (digit text above 2^53), the rest as numbers. */
const mixed =
  (k: (n: number) => number) =>
  (out: readonly bigint[]): Cells =>
    out.map((b, i): unknown => (i < k(out.length) ? integerResult(b) : f(b)));
const simple = (count: number, run: (a: number[], rng: number[][]) => unknown) =>
  (a: readonly bigint[]): Plan => ({
    run: (): unknown => run(a.slice(0, count).map(f), col(a.slice(count))),
    want: floats,
    slots: a.slice(count),
  });

const sampler = (name: string, k: number): [string, (a: readonly bigint[]) => Plan | undefined] => {
  const g = (fn as unknown as Record<string, (...x: unknown[]) => unknown>)[name];
  assert.ok(g, `no custom function ${name}`);
  return [name, simple(k, (a, rng): unknown => g(...a, rng))];
};

const planners = new Map<string, (a: readonly bigint[]) => Plan | undefined>([
  ...(
    [
      ["standard_normal", 0],
      ["normal", 2],
      ["normal_tail", 1],
      ["normal_truncated", 2],
      ["normal_between", 4],
      ["exponential", 1],
      ["weibull", 2],
      ["gumbel", 2],
      ["logistic", 2],
      ["cauchy", 2],
      ["pareto", 2],
      ["gamma", 2],
      ["beta", 2],
    ] as const
  ).map(([name, k]) => sampler(name, k)),
  [
    "alias_build",
    (a): Plan => ({
      run: (): unknown => fn.alias_build(col(a)),
      want: mixed((n) => 1 + (n - 1) / 3),
      slots: a,
    }),
  ],
  [
    "alias_sample",
    (a): Plan => {
      const nt = num(a[0] ?? 0n);
      const na = num(a[1 + nt] ?? 0n);
      const rest = a.slice(3 + nt + na);
      return {
        run: (): unknown =>
          fn.alias_sample(
            col(a.slice(1, 1 + nt)),
            col(a.slice(2 + nt, 2 + nt + na).map(f)),
            num(a[2 + nt + na] ?? 0n),
            col(rest),
          ),
        want: floats,
        slots: [...a.slice(1, 1 + nt), a[2 + nt + na] ?? 0n, ...rest],
      };
    },
  ],
  [
    "alias_weights_from_float",
    (a): Plan => ({
      run: (): unknown => fn.alias_weights_from_float(col(a.map(f))),
      want: (out): Cells => out.map((b, i): unknown => (i === 0 ? f(b) : integerResult(b))),
      slots: [],
    }),
  ],
  [
    "alias_build_float",
    (a): Plan => ({
      run: (): unknown => fn.alias_build_float(col(a.map(f))),
      want: mixed((n) => 1 + (2 * (n - 1)) / 4),
      slots: [],
    }),
  ],
  [
    "cholesky_lower",
    (a): Plan | undefined => {
      const n = num(a[0] ?? 0n);
      if (a.length !== n + 2) return undefined;
      return {
        run: (): unknown => fn.cholesky_lower(col(a.slice(1, 1 + n).map(f)), f(a[1 + n] ?? 0n)),
        want: floats,
        slots: [],
      };
    },
  ],
  [
    "multivariate_normal",
    (a): Plan => {
      const nm = num(a[0] ?? 0n);
      const nl = num(a[1 + nm] ?? 0n);
      const rest = a.slice(3 + nm + nl);
      return {
        run: (): unknown =>
          fn.multivariate_normal(
            col(a.slice(1, 1 + nm).map(f)),
            col(a.slice(2 + nm, 2 + nm + nl).map(f)),
            f(a[2 + nm + nl] ?? 0n),
            col(rest),
          ),
        want: floats,
        slots: rest,
      };
    },
  ],
  ["unit_sphere", simple(1, (a, rng): unknown => fn.unit_sphere(a[0] ?? 0, rng))],
  ["unit_ball", simple(1, (a, rng): unknown => fn.unit_ball(a[0] ?? 0, rng))],
]);

/** True when every slot is a whole number that a double holds exactly. */
const exact = (slots: readonly bigint[]): boolean =>
  slots.every((s): boolean => BigInt(Number(s)) === s);

function mapped(status: number): string {
  const kind = status & 0xff;
  return kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
}

/** Replay one line: "ok", or a text that names the difference. */
function replayLine(line: ResultLine, plan: Plan): string {
  if (line.status !== 0) {
    try {
      plan.run();
    } catch (e: unknown) {
      const code = (e as { code?: string }).code;
      return code === mapped(line.status) ? "ok" : `error ${String(code)}`;
    }
    return "no error";
  }
  const got: unknown = plan.run();
  const flat: unknown[] = Array.isArray(got) ? (got as unknown[][]).flat() : [got];
  const want = plan.want(line.out);
  const same = flat.length === want.length && flat.every((v, i): boolean => Object.is(v, want[i]));
  return same ? "ok" : `value ${flat.join()} / ${want.join()}`;
}

await test("results file is named", (): void => {
  assert.ok(resultsPath, "RICEMATH_SAMPLING_RESULTS must name the results file");
  assert.ok(wasmPath, "RICEMATH_SAMPLING_WASM must name the wasm module");
});

await test("every R line of a bound function gives equal bits or the mapped error", async (): Promise<void> => {
  assert.ok(resultsPath && wasmPath, "RICEMATH_SAMPLING_RESULTS and RICEMATH_SAMPLING_WASM are required");
  setEngine(await load(await readFile(wasmPath)));
  const { lines, end } = readResults(resultsPath);
  assert.equal(lines.length, end, "R line count differs from END");
  const f64 = lines.filter((l): boolean => l.type === "f64");
  const unbound = new Map<string, number>();
  const differences: string[] = [];
  let replayed = 0;
  let inexact = 0;
  for (const line of f64) {
    const planner = planners.get(line.name);
    if (!planner) {
      unbound.set(line.name, (unbound.get(line.name) ?? 0) + 1);
      continue;
    }
    const plan = planner(line.args);
    if (!plan) continue;
    if (!exact(plan.slots)) {
      inexact += 1;
      continue;
    }
    const verdict = replayLine(line, plan);
    if (verdict === "ok") replayed += 1;
    else differences.push(`${line.name} ${line.variant}: ${verdict}`);
  }
  console.log(`excel replay: ${replayed} lines with equal bits`);
  console.log(`excel replay: ${inexact} lines hold a word that a double cannot hold`);
  console.log(`excel replay: not bound yet ${JSON.stringify(Object.fromEntries(unbound))}`);
  assert.deepEqual(differences.slice(0, 20), []);
  assert.ok(replayed > 0, "no line was replayed");
});

await test("every fixture row of a bound function has an R line", (): void => {
  assert.ok(resultsPath, "RICEMATH_SAMPLING_RESULTS is required");
  const counts = new Map<string, number>();
  for (const [path, f32file] of FIXTURE_FILES) {
    for (const row of readFixture(path)) {
      const [name = "", variant = ""] = row;
      if (f32file || variant.startsWith("f32") || !planners.has(name)) continue;
      counts.set(name, (counts.get(name) ?? 0) + 1);
    }
  }
  const have = new Map<string, number>();
  for (const l of readResults(resultsPath).lines) {
    if (l.type === "f64" && planners.has(l.name)) have.set(l.name, (have.get(l.name) ?? 0) + 1);
  }
  assert.deepEqual([...have].sort(), [...counts].sort());
});
