import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sampling.js";
import { integerResult, setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { bitsToNumber as f, readResults } from "./lib/fixtures.ts";

type Slots = readonly bigint[];
/** `run` calls the custom function; `isInt` marks result cells that are integers (digit text). */
interface Plan {
  run: () => unknown;
  slots: Slots;
  isInt: (i: number, len: number) => boolean;
}
type Planner = (a: Slots) => Plan | undefined;

const n = Number;
const col = (v: readonly (number | bigint)[]): number[][] => v.map((x): number[] => [n(x)]);
const plan = (run: () => unknown, slots: Slots = [], isInt = (): boolean => false): Plan => ({
  run,
  slots,
  isInt,
});
const funcs = fn as unknown as Record<string, (...x: unknown[]) => unknown>;
/** A sampler: `k` double arguments, then the random words. */
const sampler = (name: string, k: number): [string, Planner] => [
  name,
  (a) => plan(() => funcs[name]?.(...a.slice(0, k).map(f), col(a.slice(k))), a.slice(k)),
];
const doubles = (a: Slots): number[][] => col(a.map(f));

const planners = new Map<string, Planner>([
  sampler("standard_normal", 0),
  ...["normal", "normal_truncated", "weibull", "gumbel", "logistic"].map((s) => sampler(s, 2)),
  ...["cauchy", "pareto", "gamma", "beta"].map((s) => sampler(s, 2)),
  ...["normal_tail", "exponential", "unit_sphere", "unit_ball"].map((s) => sampler(s, 1)),
  sampler("normal_between", 4),
  ["alias_build", (a) => plan(() => fn.alias_build(col(a)), a, (i, len) => i <= (len - 1) / 3)],
  [
    "alias_sample",
    (a) => {
      const [nt, na] = [n(a[0]), n(a[1 + n(a[0])])];
      const total = a[2 + nt + na] ?? 0n;
      const [thr, rest] = [a.slice(1, 1 + nt), a.slice(3 + nt + na)];
      const alias = doubles(a.slice(2 + nt, 2 + nt + na));
      return plan(() => fn.alias_sample(col(thr), alias, n(total), col(rest)), [...thr, total, ...rest]);
    },
  ],
  ["alias_weights_from_float", (a) => plan(() => fn.alias_weights_from_float(doubles(a)), [], (i) => i > 0)],
  [
    "alias_build_float",
    (a) => plan(() => fn.alias_build_float(doubles(a)), [], (i, len) => i <= (len - 1) / 2),
  ],
  [
    "cholesky_lower",
    (a) => {
      const k = n(a[0]);
      const cov = doubles(a.slice(1, 1 + k));
      return a.length === k + 2 ? plan(() => fn.cholesky_lower(cov, f(a[1 + k] ?? 0n))) : undefined;
    },
  ],
  [
    "multivariate_normal",
    (a) => {
      const [nm, nl] = [n(a[0]), n(a[1 + n(a[0])])];
      const rest = a.slice(3 + nm + nl);
      const [mean, lower] = [doubles(a.slice(1, 1 + nm)), doubles(a.slice(2 + nm, 2 + nm + nl))];
      return plan(() => fn.multivariate_normal(mean, lower, f(a[2 + nm + nl] ?? 0n), col(rest)), rest);
    },
  ],
]);

/** Replay one line: "ok", or a text that names the difference. */
function replayLine(status: number, out: Slots, p: Plan): string {
  let got: unknown;
  try {
    got = p.run();
  } catch (e: unknown) {
    const code = (e as { code?: string }).code;
    const want = (status & 0xff) === 1 || (status & 0xff) === 2 ? "#NUM!" : "#VALUE!";
    return status !== 0 && code === want ? "ok" : `error ${String(code)}`;
  }
  const flat: unknown[] = Array.isArray(got) ? (got as unknown[][]).flat() : [got];
  const want = out.map((b, i): unknown => (p.isInt(i, out.length) ? integerResult(b) : f(b)));
  const same = status === 0 && flat.length === want.length && flat.every((v, i) => Object.is(v, want[i]));
  return same ? "ok" : `value ${flat.join()} / ${want.join()}`;
}

await test("every R line of a bound function gives equal bits or the mapped error", async () => {
  const [resultsPath, wasmPath] = [process.env.RICEMATH_SAMPLING_RESULTS, process.env.RICEMATH_SAMPLING_WASM];
  assert.ok(resultsPath && wasmPath, "RICEMATH_SAMPLING_RESULTS and RICEMATH_SAMPLING_WASM are required");
  setEngine(await load(await readFile(wasmPath)));
  const { lines, end } = readResults(resultsPath);
  assert.equal(lines.length, end, "R line count differs from END");
  const unbound = new Map<string, number>();
  const differences: string[] = [];
  let replayed = 0;
  for (const line of lines.filter((l) => l.type === "f64")) {
    const planner = planners.get(line.name);
    if (!planner) unbound.set(line.name, (unbound.get(line.name) ?? 0) + 1);
    const p = planner?.(line.args);
    // A word above 2^53 cannot pass through a double cell: such a line is not replayed.
    if (!p || !p.slots.every((s) => BigInt(n(s)) === s)) continue;
    const verdict = replayLine(line.status, line.out, p);
    if (verdict === "ok") replayed += 1;
    else differences.push(`${line.name} ${line.variant}: ${verdict}`);
  }
  console.log(`excel replay: ${replayed} lines with equal bits`);
  console.log(`excel replay: not bound yet ${JSON.stringify(Object.fromEntries(unbound))}`);
  assert.deepEqual(differences.slice(0, 20), []);
  assert.ok(replayed > 0, "no line was replayed");
});
