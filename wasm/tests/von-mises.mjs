// Given the reference file tests/fixtures/von_mises.tsv, when vonMises draws with a SplitMix64 word list,
// then the mean of cos is within 5 standard errors of the reference; bad inputs throw invalid_input.
// Usage: node von-mises.mjs <module.wasm>
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { load, SamplingError, STATUS } from '../js/sampling.js';

const [wasmPath] = process.argv.slice(2);
assert.ok(wasmPath, 'usage: node von-mises.mjs <module.wasm>');
const m = await load(readFileSync(wasmPath));
const MASK = (1n << 64n) - 1n;

/** Words of SplitMix64 from a seed. */
function splitmix(seed, count) {
  let state = BigInt(seed);
  return Array.from({ length: count }, () => {
    state = (state + 0x9e3779b97f4a7c15n) & MASK;
    let z = state;
    z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK;
    z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK;
    return z ^ (z >> 31n);
  });
}

const reference = new Map(
  readFileSync(new URL('../../tests/fixtures/von_mises.tsv', import.meta.url), 'utf8')
    .split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
    .map((c) => [Number(c[1]), Number(c[2])]),
);

const N = 20000;
for (const type of ['f64', 'f32']) {
  for (const k of [0, 0.3, 1, 5, 20]) {
    const cs = [];
    let at = 0;
    const words = splitmix(7, 2 * N * 4);
    for (let i = 0; i < N; i += 1) {
      // Each call needs at least two words; four per call leave room for rejections.
      let x;
      for (;;) {
        try { x = m[type].vonMises(0.7, k, words.slice(at, at + 40)); break; } catch (e) { assert.ok(e instanceof SamplingError); at += 2; }
      }
      at += 2;
      assert.ok(x > -Math.PI - 1e-6 && x <= Math.PI + 1e-6, `range ${x}`);
      cs.push(Math.cos(x - 0.7));
    }
    const mean = cs.reduce((a, b) => a + b, 0) / N;
    const variance = cs.reduce((a, b) => a + (b - mean) ** 2, 0) / (N - 1);
    const se = Math.sqrt(variance / N);
    const slack = type === 'f32' ? 1e-5 : 0;
    assert.ok(Math.abs(mean - reference.get(k)) <= 5 * se + slack, `${type} k ${k}: mean ${mean} want ${reference.get(k)} se ${se}`);
  }
}

const w = splitmix(1, 8);
for (const [loc, k] of [[Number.NaN, 1], [Infinity, 1], [0, -1], [0, Number.NaN], [0, 2e15]]) {
  assert.throws(() => m.f64.vonMises(loc, k, w), (e) => e instanceof SamplingError && e.code === 'invalid_input', `${loc} ${k}`);
}
assert.throws(() => m.f64.vonMises(0, 1), (e) => e.status === STATUS.BAD_CALL);
assert.deepEqual(m.f64.vonMises(0.5, 3, w), m.f64.call('von_mises', [0.5, 3, w]));
console.log('von_mises under Node: ok');
