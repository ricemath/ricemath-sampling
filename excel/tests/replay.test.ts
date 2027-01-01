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
const n = Number;
const col = (v: readonly (number | bigint)[]): number[][] => v.map((x): number[] => [n(x)]);
const no = (): boolean => false;
const plan = (run: () => unknown, slots: Slots = [], isInt: Plan["isInt"] = no): Plan => ({
  run,
  slots,
  isInt,
});
const funcs = fn as unknown as Record<string, (...x: unknown[]) => unknown>;
// Read the wrapper's declarative ABI table, independently of the Excel adapters.
const wrapper = await readFile(new URL("../../wasm/js/sampling.js", import.meta.url), "utf8");
const rows = new Map(
  Array.from(
    wrapper.matchAll(/\['(\w+)', '(\w+)', '([^']+)', '([^']+)'\]/g),
    ([, member = "", name = "", args = "", result = ""]) => [name, { member, args, result }],
  ),
);
function fixturePlan(name: string, a: Slots, length: number): Plan | undefined {
  const row = rows.get(name);
  assert.ok(row, `missing wrapper descriptor for ${name}`);
  const args: unknown[] = [],
    exact: bigint[] = [];
  let at = 0;
  for (const token of row.args.split(" ")) {
    const integer = token === "R" || token.includes(":U");
    const list = token === "R" || token.endsWith("...") || token.startsWith("[");
    const count = token.startsWith("[") ? f(a[at++] ?? 0n) : list ? a.length - at : 1;
    const part = a.slice(at, at + count);
    at += count;
    if (integer) exact.push(...part);
    const values = part.map((v) => (integer ? n(v) : f(v)));
    args.push(list ? (integer ? col(part) : values.map((v) => [v])) : values[0]);
  }
  // The optional malformed Cholesky output length has no Excel argument.
  if (at !== a.length && name === "cholesky_lower" && at + 1 === a.length) return undefined;
  assert.equal(at, a.length, `unexpected fixture slots for ${name}`);
  const fields = row.result.split(" ").map((t) => t.split(":").at(-1) ?? "");
  const stars = fields.filter((t) => t.endsWith("*")).length;
  const share = stars ? (length - fields.length + stars) / stars : 1;
  const kinds = fields.flatMap((t) =>
    Array.from({ length: t.endsWith("*") ? share : 1 }, () => t.startsWith("u")),
  );
  const customName = name;
  return plan(
    () => funcs[customName]?.(...args),
    exact,
    (i) => kinds[i] ?? false,
  );
}
await test("unexpected fixture slots fail instead of silently skipping replay", () => {
  assert.throws(() => fixturePlan("uniform_open", [0n, 0n], 1), /unexpected fixture slots/);
});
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
await test("every representable f64 R line gives equal bits or the mapped error", async () => {
  const resultsPath = process.env.RICEMATH_SAMPLING_RESULTS;
  const wasmPath = process.env.RICEMATH_SAMPLING_WASM;
  assert.ok(resultsPath && wasmPath, "RICEMATH_SAMPLING_RESULTS and _WASM are required");
  const sampling = await load(await readFile(wasmPath));
  setEngine(sampling);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(sampling.f64).filter((m) => m !== "call")) {
    // These generated number forms share the plain custom function; cells hold doubles,
    // and Office.js cannot carry BigInt ratio parts. Check the base binding still exists.
    const form = /(?:F32|Ratio|I64)$/.exec(member);
    if (form && member !== "bernoulliRatio") {
      const base = member.slice(0, -form[0].length);
      const custom = base.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
      assert.equal(typeof funcs[custom], "function", `missing base custom function for ${member}`);
      continue;
    }
    const name = member.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
    const check = (bindings: typeof funcs): void => {
      assert.equal(typeof bindings[name], "function", `missing custom function for ${member}`);
    };
    check(funcs);
    assert.throws(() => {
      check({ ...funcs, [name]: undefined } as typeof funcs);
    }, new RegExp(member));
    assert.equal(
      (source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g")) ?? []).length,
      1,
      `missing or duplicate ID for ${member}`,
    );
    assert.equal(
      rows.get(name.replace("centred", "centered"))?.member,
      member.replace("Centred", "Centered"),
      `missing replay descriptor for ${member}`,
    );
  }
  const { lines, end } = readResults(resultsPath);
  assert.equal(lines.length, end, "R line count differs from END");
  let excluded = 0;
  const differences: string[] = [];
  let replayed = 0;
  for (const line of lines.filter((l) => l.type === "f64")) {
    const p = fixturePlan(line.name, line.args, line.out.length);
    // Excel doubles cannot carry every u64 word exactly.
    if (!p?.slots.every((s) => BigInt(n(s)) === s)) {
      excluded += 1;
      continue;
    }
    const verdict = replayLine(line.status, line.out, p);
    if (verdict === "ok") replayed += 1;
    else differences.push(`${line.name} ${line.variant}: ${verdict}`);
  }
  console.log(`excel replay: ${String(replayed)} lines with equal bits`);
  console.log(`excel replay: ${String(excluded)} rows outside the numeric-cell ABI`);
  assert.deepEqual(differences.slice(0, 20), []);
  assert.ok(replayed > 0, "no line was replayed");
});
