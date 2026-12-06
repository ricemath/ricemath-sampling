import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sampling.js";
import { integerResult, setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
const path = process.env.RICEMATH_SAMPLING_WASM;
assert.ok(path);
const sampling = await load(await readFile(path));
setEngine(sampling);
const custom = fn as unknown as Record<string, (...args: unknown[]) => unknown>;
const wrapper = sampling.f64 as unknown as Record<string, (...args: unknown[]) => unknown>;
const column = (a: readonly unknown[]): unknown[][] => a.map((x) => [x]);
const cell = (x: unknown): unknown => (typeof x === "bigint" ? integerResult(x) : x);
const cases: [string, unknown[], string][] = [
  ["chi_squared", [4], "scalar"],
  ["student_t", [5], "scalar"],
  ["dirichlet", [[2, 3, 4, 5]], "list"],
  ["fisher_f", [4, 6], "scalar"],
  ["poisson", [3], "scalar"],
  ["binomial", [10n, 0.3], "scalar"],
  ["bernoulli", [0.3], "boolean"],
  ["bernoulli_ratio", [2n, 5n], "boolean"],
  ["geometric", [0.2], "scalar"],
  ["hypergeometric", [20n, 8n, 5n], "scalar"],
  ["multinomial", [10n, [1, 0, 2, 3], 4], "list"],
  ["stratified", [4], "list"],
  ["latin_hypercube", [2, 4], "list"],
  ["latin_hypercube_centered", [2, 4], "list"],
  ["latin_hypercube_centred", [2, 4], "list"],
  ["jittered_grid", [2, 2], "list"],
  ["choose_sorted", [10n, 3], "list"],
  ["reservoir_offer", [[1n, 2n], 2n, 9n], "struct"],
  ["reservoir_skip_start", [3n], "scalar"],
  ["reservoir_skip_next", [3n, 0.5], "struct"],
  ["weighted_reservoir_offer", [[1n, 2n], [-2, -1], 2, 9n, 2], "struct"],
];
for (const [name, raw, shape] of cases) {
  const member = name.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());
  const args = raw.map((x): unknown =>
    Array.isArray(x)
      ? (x as unknown[]).map((v): unknown[] => [typeof v === "bigint" ? Number(v) : v])
      : typeof x === "bigint"
        ? Number(x)
        : x,
  );
  await test(`${name}: two inputs match wrapper bits and Excel shape`, () => {
    assert.equal(typeof custom[name], "function", `missing ${name}`);
    for (const word of [2 ** 62, 2 ** 63]) {
      const rng = Array.from({ length: 256 }, () => [word, 2 ** 61]);
      const want = wrapper[member]?.(...raw, rng.flat().map(BigInt));
      const values = shape === "struct" ? Object.values(want as object).flat() : want;
      const expected =
        shape === "boolean"
          ? Boolean(want)
          : Array.isArray(values)
            ? shape === "struct"
              ? [values.map(cell)]
              : column(values.map(cell))
            : cell(values);
      assert.deepEqual(custom[name]?.(...args, rng), expected);
    }
  });
}
await test("invalid inputs from all five modules map to NUM", () => {
  for (const [name, args] of [
    ["chi_squared", [0, []]],
    ["bernoulli", [-1, []]],
    ["stratified", [0, []]],
    ["choose_sorted", [1, 2, []]],
    ["weighted_reservoir_offer", [[], [], 0, 1, 1, []]],
  ] as [string, unknown[]][])
    assert.throws(() => custom[name]?.(...args), { code: "#NUM!" });
});
await test("integer validation, empty slices, boolean endpoints and large result text", () => {
  for (const bad of [-1, 0.5, NaN, Infinity, 2 ** 32]) {
    assert.throws(() => custom.stratified?.(bad, []), { code: "#NUM!", message: /out/ });
    assert.throws(() => custom.latin_hypercube?.(bad, 4, []), { code: "#NUM!", message: /n/ });
  }
  assert.deepEqual(custom.choose_sorted?.(0, 0, []), []);
  assert.equal(custom.bernoulli?.(0, []), false);
  assert.equal(custom.bernoulli(1, []), true);
  const rng = [[2 ** 63, 2 ** 62]];
  assert.equal(
    custom.geometric?.(1e-18, rng),
    integerResult(sampling.f64.geometric(1e-18, rng.flat().map(BigInt))),
  );
  assert.throws(() => custom.stratified?.(2, []), { code: "#VALUE!" });
  assert.throws(() => custom.reservoir_offer?.([[1]], 0.5, 2, []), {
    code: "#NUM!",
    message: /seen/,
  });
});
