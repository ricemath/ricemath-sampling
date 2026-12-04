import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, SamplingError, STATUS } from "../../wasm/js/sampling.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { shuffle, uniform_below, uniform_fine, uniform_open } from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_SAMPLING_WASM;
assert.ok(path, "RICEMATH_SAMPLING_WASM must name the wasm module");
const sampling = await load(await readFile(path));
setEngine(sampling);
const rng = [
  [2 ** 63, 2 ** 62],
  [2 ** 61, 2 ** 60],
];
const words = rng.flat().map((word: number): bigint => BigInt(word));
const bits = (value: number): bigint => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0);
};

await test("four custom functions replay the f64 wrapper", (): void => {
  for (const word of [0, 1, 2 ** 63, 2 ** 64 - 2048]) {
    assert.equal(bits(uniform_open(word)), bits(sampling.f64.uniformOpen(BigInt(word))));
  }
  assert.equal(bits(uniform_fine(rng)), bits(sampling.f64.uniformFine(words)));
  assert.equal(uniform_below(10, rng), Number(sampling.f64.uniformBelow(10n, words)));
  const items = [
    [3, 5],
    [7, 2 ** 63],
  ];
  assert.deepEqual(
    shuffle(items, rng),
    sampling.f64
      .shuffle(items.flat().map(BigInt), words)
      .map((v: bigint): [number | string] => [v > 2n ** 53n ? v.toString() : Number(v)]),
  );
  assert.equal(
    uniform_below(2 ** 64 - 2048, [[2 ** 63 + 2048]]),
    sampling.f64.uniformBelow(BigInt(2 ** 64 - 2048), [BigInt(2 ** 63 + 2048)]).toString(),
  );
  assert.deepEqual(shuffle([], []), []);
  assert.deepEqual(shuffle([[1]], []), [[1]]);
  assert.deepEqual(shuffle([[2 ** 53]], []), [[2 ** 53]]);
});

await test("exhausted random words report VALUE", (): void => {
  assert.throws((): unknown => uniform_fine([]), { code: "#VALUE!" });
  assert.throws((): unknown => uniform_below(10, []), { code: "#VALUE!" });
  assert.throws((): unknown => uniform_below(2 ** 64 - 2048, rng), {
    code: "#VALUE!",
    message: /uniform_below/,
  });
});

await test("invalid integers and core inputs name the input with NUM", (): void => {
  for (const n of [0, -1, 0.5, NaN, Infinity, 2 ** 64]) {
    assert.throws((): unknown => uniform_below(n, rng), { code: "#NUM!", message: /n/ });
  }
  assert.throws((): unknown => uniform_open(-1), { code: "#NUM!", message: /bits/ });
  assert.throws((): unknown => uniform_fine([[NaN]]), { code: "#NUM!", message: /rng/ });
  assert.throws((): unknown => shuffle([[0.5]], rng), { code: "#NUM!", message: /items/ });
});

await test("error kinds, factory and unrelated exceptions", (): void => {
  for (const status of [
    STATUS.INVALID_INPUT,
    STATUS.NO_VALUE,
    STATUS.NO_CONVERGENCE,
    STATUS.NULL_POINTER,
    STATUS.PANIC,
    STATUS.UNKNOWN_ERROR,
    STATUS.BAD_CALL,
  ]) {
    const error = new SamplingError(status, "n", "reason");
    assert.throws(
      (): unknown =>
        call((): never => {
          throw error;
        }),
      {
        code: status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!",
        message: /n.*reason/,
      },
    );
  }
  const other = new Error("unchanged");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    (e: unknown): boolean => e === other,
  );
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  assert.throws((): unknown => uniform_below(0, rng), /#NUM!.*n/);
});
