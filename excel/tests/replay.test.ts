import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sampling.js";
import { integerResult, setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { bitsToNumber as f, readResults } from "./lib/fixtures.ts";
import type { ResultLine } from "./lib/fixtures.ts";

type Cells = unknown[];
type Slots = readonly bigint[];
interface Plan {
  readonly run: () => unknown;
  readonly want: (out: Slots) => Cells;
  readonly slots: Slots;
}
type Planner = (a: Slots) => Plan | undefined;

const n = Number;
const col = (v: readonly (number | bigint)[]): number[][] => v.map((x): number[] => [n(x)]);
const floats = (out: Slots): Cells => out.map(f);
/** First `k(length)` slots as integers (digit text above 2^53), the rest as numbers. */
const mixed =
  (k: (len: number) => number) =>
  (out: Slots): Cells =>
    out.map((b, i): unknown => (i < k(out.length) ? integerResult(b) : f(b)));
const plan = (run: () => unknown, slots: Slots, want = floats): Plan => ({ run, want, slots });
const funcs = fn as unknown as Record<string, (...x: unknown[]) => unknown>;

/** A sampler: `k` double arguments, then the random words. */
const sampler = (name: string, k: number): [string, Planner] => [
  name,
  (a) => plan(() => funcs[name]?.(...a.slice(0, k).map(f), col(a.slice(k))), a.slice(k)),
];

const planners = new Map<string, Planner>([
  sampler("standard_normal", 0),
  ...["normal", "normal_truncated", "weibull", "gumbel", "logistic"].map((s) => sampler(s, 2)),
  ...["cauchy", "pareto", "gamma", "beta"].map((s) => sampler(s, 2)),
  ...["normal_tail", "exponential", "unit_sphere", "unit_ball"].map((s) => sampler(s, 1)),
  sampler("normal_between", 4),
  ["alias_build", (a) => plan(() => fn.alias_build(col(a)), a, mixed((len) => 1 + (len - 1) / 3))],
  [
    "alias_sample",
    (a) => {
      const nt = n(a[0]);
      const na = n(a[1 + nt]);
      const total = a[2 + nt + na] ?? 0n;
      const rest = a.slice(3 + nt + na);
      const alias = col(a.slice(2 + nt, 2 + nt + na).map(f));
      const thr = a.slice(1, 1 + nt);
      return plan(() => fn.alias_sample(col(thr), alias, n(total), col(rest)), [...thr, total, ...rest]);
    },
  ],
  [
    "alias_weights_from_float",
    (a) =>
      plan(
        () => fn.alias_weights_from_float(col(a.map(f))),
        [],
        (o) => o.map((b, i): unknown => (i === 0 ? f(b) : integerResult(b))),
      ),
  ],
  [
    "alias_build_float",
    (a) => plan(() => fn.alias_build_float(col(a.map(f))), [], mixed((len) => 1 + (len - 1) / 2)),
  ],
  [
    "cholesky_lower",
    (a) => {
      const k = n(a[0]);
      if (a.length !== k + 2) return undefined;
      return plan(() => fn.cholesky_lower(col(a.slice(1, 1 + k).map(f)), f(a[1 + k] ?? 0n)), []);
    },
  ],
  [
    "multivariate_normal",
    (a) => {
      const nm = n(a[0]);
      const nl = n(a[1 + nm]);
      const rest = a.slice(3 + nm + nl);
      const mean = col(a.slice(1, 1 + nm).map(f));
      const lower = col(a.slice(2 + nm, 2 + nm + nl).map(f));
      const out = f(a[2 + nm + nl] ?? 0n);
      return plan(() => fn.multivariate_normal(mean, lower, out, col(rest)), rest);
    },
  ],
]);

/** Replay one line: "ok", or a text that names the difference. */
function replayLine(line: ResultLine, p: Plan): string {
  if (line.status !== 0) {
    const kind = line.status & 0xff;
    try {
      p.run();
    } catch (e: unknown) {
      const code = (e as { code?: string }).code;
      return code === (kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!") ? "ok" : `error ${String(code)}`;
    }
    return "no error";
  }
  const got = p.run();
  const flat: unknown[] = Array.isArray(got) ? (got as unknown[][]).flat() : [got];
  const want = p.want(line.out);
  const same = flat.length === want.length && flat.every((v, i) => Object.is(v, want[i]));
  return same ? "ok" : `value ${flat.join()} / ${want.join()}`;
}

await test("every R line of a bound function gives equal bits or the mapped error", async () => {
  const resultsPath = process.env.RICEMATH_SAMPLING_RESULTS;
  const wasmPath = process.env.RICEMATH_SAMPLING_WASM;
  assert.ok(resultsPath && wasmPath, "RICEMATH_SAMPLING_RESULTS and RICEMATH_SAMPLING_WASM are required");
  setEngine(await load(await readFile(wasmPath)));
  const { lines, end } = readResults(resultsPath);
  assert.equal(lines.length, end, "R line count differs from END");
  const unbound = new Map<string, number>();
  const differences: string[] = [];
  let replayed = 0;
  let inexact = 0;
  for (const line of lines.filter((l) => l.type === "f64")) {
    const planner = planners.get(line.name);
    if (!planner) unbound.set(line.name, (unbound.get(line.name) ?? 0) + 1);
    const p = planner?.(line.args);
    if (!p) continue;
    const verdict = p.slots.every((s) => BigInt(n(s)) === s) ? replayLine(line, p) : "inexact";
    if (verdict === "ok") replayed += 1;
    else if (verdict === "inexact") inexact += 1;
    else differences.push(`${line.name} ${line.variant}: ${verdict}`);
  }
  console.log(`excel replay: ${replayed} lines with equal bits`);
  console.log(`excel replay: ${inexact} lines hold a word that a double cannot hold`);
  console.log(`excel replay: not bound yet ${JSON.stringify(Object.fromEntries(unbound))}`);
  assert.deepEqual(differences.slice(0, 20), []);
  assert.ok(replayed > 0, "no line was replayed");
});
