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
const doubles = (a: Slots): number[][] => col(a.map(f));
const no = (): boolean => false;
const plan = (run: () => unknown, slots: Slots = [], isInt: Plan["isInt"] = no): Plan => ({
  run,
  slots,
  isInt,
});
const funcs = fn as unknown as Record<string, (...x: unknown[]) => unknown>;
/** A sampler: `k` double arguments, then the random words. */
const sampler = (name: string, k: number): [string, Planner] => [
  name,
  (a: Slots): Plan =>
    plan(() => funcs[name]?.(...a.slice(0, k).map(f), col(a.slice(k))), a.slice(k)),
];
/** Split `parts` count-prefixed segments off the front; the last item holds the rest. */
function split(a: Slots, parts: number): Slots[] {
  const out: Slots[] = [];
  let at = 0;
  for (let p = 0; p < parts; p += 1) {
    // The count slot is an f64 (`f64::from(len)`), not an integer bit pattern.
    const head = a[at];
    const count = head === undefined ? Number.NaN : f(head);
    const width = Number.isInteger(count) && count >= 0 ? count : 0;
    out.push(a.slice(at + 1, at + 1 + width));
    at += 1 + width;
  }
  return [...out, a.slice(at)];
}
const table: Record<string, Planner> = {
  alias_build: (a) =>
    plan(
      () => fn.alias_build(col(a)),
      a,
      (i, len) => i <= (len - 1) / 3,
    ),
  alias_sample: (a) => {
    const [thr, alias, [total = 0n, ...rest]] = split(a, 2) as [Slots, Slots, Slots];
    const run = (): unknown => fn.alias_sample(col(thr), doubles(alias), n(total), col(rest));
    return plan(run, [...thr, total, ...rest]);
  },
  alias_weights_from_float: (a) =>
    plan(
      () => fn.alias_weights_from_float(doubles(a)),
      [],
      (i) => i > 0,
    ),
  alias_build_float: (a) =>
    plan(
      () => fn.alias_build_float(doubles(a)),
      [],
      (i, len) => i <= (len - 1) / 2,
    ),
  cholesky_lower: (a) => {
    const [cov, [k = 0n, ...extra]] = split(a, 1) as [Slots, Slots];
    return extra.length === 0 ? plan(() => fn.cholesky_lower(doubles(cov), f(k))) : undefined;
  },
  multivariate_normal: (a) => {
    const [mean, lower, [out = 0n, ...rest]] = split(a, 2) as [Slots, Slots, Slots];
    const [m, l, o] = [doubles(mean), doubles(lower), f(out)];
    return plan(() => fn.multivariate_normal(m, l, o, col(rest)), rest);
  },
};
/** Mixed arguments: u64 slots, double slots, then random words. */
function mixed(name: string, kinds: string, integer = false): [string, Planner] {
  return [
    name,
    (a): Plan => {
      const args = [...kinds].map((kind, i) => (kind === "u" ? n(a[i] ?? 0n) : f(a[i] ?? 0n)));
      const rest = a.slice(kinds.length);
      const slots = [...a.slice(0, kinds.length).filter((_, i) => kinds[i] === "u"), ...rest];
      return plan(
        () => funcs[name]?.(...args, col(rest)),
        slots,
        () => integer,
      );
    },
  ];
}
Object.assign(table, {
  uniform_open: (a: Slots): Plan => plan(() => fn.uniform_open(n(a[0])), a),
  uniform_fine: (a: Slots): Plan => plan(() => fn.uniform_fine(col(a)), a),
  shuffle: (a: Slots): Plan => {
    const [items, rest] = split(a, 1) as [Slots, Slots];
    return plan(
      () => fn.shuffle(col(items), col(rest)),
      [...items, ...rest],
      () => true,
    );
  },
  dirichlet: (a: Slots): Plan => {
    const [alpha, rest] = split(a, 1) as [Slots, Slots];
    return plan(() => fn.dirichlet(doubles(alpha), col(rest)), rest);
  },
  multinomial: (a: Slots): Plan => {
    const [weights, [out = 0n, ...rest]] = split(a.slice(1), 1) as [Slots, Slots];
    return plan(
      () => fn.multinomial(n(a[0]), doubles(weights), f(out), col(rest)),
      [a[0] ?? 0n, ...rest],
      () => true,
    );
  },
  reservoir_offer: (a: Slots): Plan => {
    const [items, [seen = 0n, item = 0n, ...rest]] = split(a, 1) as [Slots, Slots];
    return plan(
      () => fn.reservoir_offer(col(items), n(seen), n(item), col(rest)),
      [...items, seen, item, ...rest],
      () => true,
    );
  },
  weighted_reservoir_offer: (a: Slots): Plan => {
    const [items, keys, [len = 0n, item = 0n, weight = 0n, ...rest]] = split(a, 2) as [
      Slots,
      Slots,
      Slots,
    ];
    return plan(
      () =>
        fn.weighted_reservoir_offer(
          col(items),
          doubles(keys),
          f(len),
          n(item),
          f(weight),
          col(rest),
        ),
      [...items, item, ...rest],
      (i) => i < items.length,
    );
  },
});
const planners = new Map<string, Planner>([
  sampler("standard_normal", 0),
  ...["normal", "normal_truncated", "weibull", "gumbel", "logistic"].map((s) => sampler(s, 2)),
  ...["cauchy", "pareto", "gamma", "beta"].map((s) => sampler(s, 2)),
  ...["normal_tail", "exponential", "unit_sphere", "unit_ball"].map((s) => sampler(s, 1)),
  sampler("normal_between", 4),
  ...["chi_squared", "student_t", "stratified", "reservoir_skip_start"].map((s) => sampler(s, 1)),
  ...["fisher_f", "latin_hypercube", "latin_hypercube_centred", "jittered_grid"].map((s) =>
    sampler(s, 2),
  ),
  mixed("uniform_below", "u", true),
  mixed("choose_sorted", "ux", true),
  mixed("binomial", "ux", true),
  mixed("hypergeometric", "uuu", true),
  mixed("geometric", "x", true),
  mixed("poisson", "x", true),
  mixed("bernoulli_ratio", "uu"),
  sampler("bernoulli", 1),
  mixed("reservoir_skip_start", "u"),
  [
    "reservoir_skip_next",
    (a): Plan => {
      const [k = 0n, w = 0n, ...rest] = a;
      return plan(
        () => fn.reservoir_skip_next(n(k), f(w), col(rest)),
        [k, ...rest],
        (i) => i > 0,
      );
    },
  ],
  ...Object.entries(table),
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
  if (typeof got === "boolean") got = Number(got);
  const flat: unknown[] = Array.isArray(got) ? (got as unknown[][]).flat() : [got];
  const want = out.map((b, i): unknown => (p.isInt(i, out.length) ? integerResult(b) : f(b)));
  const eq = (v: unknown, i: number): boolean => Object.is(v, want[i]);
  const same = status === 0 && flat.length === want.length && flat.every(eq);
  return same ? "ok" : `value ${flat.join()} / ${want.join()}`;
}
await test("every R line of a bound function gives equal bits or the mapped error", async () => {
  const resultsPath = process.env.RICEMATH_SAMPLING_RESULTS;
  const wasmPath = process.env.RICEMATH_SAMPLING_WASM;
  assert.ok(resultsPath && wasmPath, "RICEMATH_SAMPLING_RESULTS and _WASM are required");
  const sampling = await load(await readFile(wasmPath));
  setEngine(sampling);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(sampling.f64).filter((m) => m !== "call")) {
    const name = member.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
    assert.equal(typeof funcs[name], "function", `missing custom function for ${member}`);
    assert.equal(
      (source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g")) ?? []).length,
      1,
      `missing or duplicate ID for ${member}`,
    );
    assert.ok(planners.has(name), `missing replay planner for ${member}`);
  }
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
    if (!p?.slots.every((s) => BigInt(n(s)) === s)) continue;
    const verdict = replayLine(line.status, line.out, p);
    if (verdict === "ok") replayed += 1;
    else differences.push(`${line.name} ${line.variant}: ${verdict}`);
  }
  console.log(`excel replay: ${String(replayed)} lines with equal bits`);
  assert.deepEqual(Object.fromEntries(unbound), {}, "fixture members without replay planners");
  assert.deepEqual(differences.slice(0, 20), []);
  assert.ok(replayed > 0, "no line was replayed");
});
