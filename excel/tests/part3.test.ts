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
const cases: [string, string, unknown[], unknown[], string][] = [
  ["chi_squared", "chiSquared", [4], [4], "scalar"],
  ["student_t", "studentT", [5], [5], "scalar"],
  [
    "dirichlet",
    "dirichlet",
    [
      [
        [2, 3],
        [4, 5],
      ],
    ],
    [[2, 3, 4, 5]],
    "list",
  ],
  ["fisher_f", "fisherF", [4, 6], [4, 6], "scalar"],
  ["poisson", "poisson", [3], [3], "scalar"],
  ["binomial", "binomial", [10, 0.3], [10n, 0.3], "scalar"],
  ["bernoulli", "bernoulli", [0.3], [0.3], "boolean"],
  ["bernoulli_ratio", "bernoulliRatio", [2, 5], [2n, 5n], "boolean"],
  ["geometric", "geometric", [0.2], [0.2], "scalar"],
  ["hypergeometric", "hypergeometric", [20, 8, 5], [20n, 8n, 5n], "scalar"],
  [
    "multinomial",
    "multinomial",
    [
      10,
      [
        [1, 0],
        [2, 3],
      ],
      4,
    ],
    [10n, [1, 0, 2, 3], 4],
    "list",
  ],
  ["stratified", "stratified", [4], [4], "list"],
  ["latin_hypercube", "latinHypercube", [2, 4], [2, 4], "list"],
  ["latin_hypercube_centred", "latinHypercubeCentred", [2, 4], [2, 4], "list"],
  ["jittered_grid", "jitteredGrid", [2, 2], [2, 2], "list"],
  ["choose_sorted", "chooseSorted", [10, 3], [10n, 3], "list"],
  ["reservoir_offer", "reservoirOffer", [[[1, 2]], 2, 9], [[1n, 2n], 2n, 9n], "struct"],
  ["reservoir_skip_start", "reservoirSkipStart", [3], [3n], "scalar"],
  ["reservoir_skip_next", "reservoirSkipNext", [3, 0.5], [3n, 0.5], "struct"],
  [
    "weighted_reservoir_offer",
    "weightedReservoirOffer",
    [[[1, 2]], [[-2, -1]], 2, 9, 2],
    [[1n, 2n], [-2, -1], 2, 9n, 2],
    "struct",
  ],
];
for (const [name, member, args, raw, shape] of cases) {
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
  assert.equal(custom.bernoulli?.(1, []), true);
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
