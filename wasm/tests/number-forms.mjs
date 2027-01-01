// Number-form coverage and conversion boundaries, independent of the generator.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, SamplingError } from '../js/sampling.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/sampling.wasm'));
const inventory = readFileSync('docs/number-forms.tsv', 'utf8').trim().split('\n');
const header = inventory.shift().split('\t');
const rows = inventory.map((line) => Object.fromEntries(line.split('\t').map((v, i) => [header[i], v])));
const camel = (name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const page = readFileSync('wasm/js/README.md', 'utf8');
const words = Array.from({ length: 128 }, (_, i) => [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn][i % 3]);
const examples = {
  standardNormal: [words], normal: [12, 2, words], normalTail: [2, words],
  exponential: [2, words], weibull: [2, 3, words], gumbel: [1, 2, words],
  logistic: [1, 2, words], cauchy: [1, 2, words], pareto: [2, 3, words],
  gamma: [2, 3, words], beta: [2, 3, words], chiSquared: [3, words], studentT: [3, words],
  uniformFine: [words], uniformOpen: [0x8000000000000000n], bernoulli: [0.5, words],
  geometric: [0.5, words], weightedReservoirOffer: [[1n], [-1], 1, 2n, 2, words],
  stratified: [2, words], latinHypercube: [2, 2, words],
  aliasWeightsFromFloat: [[1, 3]], aliasBuildFloat: [[1, 3]],
  poisson: [2, words], binomial: [10n, 0.5, words], multinomial: [10n, [1, 3], 2, words],
  dirichlet: [[2, 3], words], fisherF: [2, 3, words], normalTruncated: [-1, 1, words],
  normalBetween: [0, 1, -1, 1, words], choleskyLower: [[1, 0, 0, 1], 2],
  multivariateNormal: [[0, 0], [1, 0, 0, 1], 2, words], unitSphere: [2, words],
  unitBall: [2, words], latinHypercubeCentered: [2, 2, words],
  latinHypercubeCentred: [2, 2, words], jitteredGrid: [2, 2, words],
  reservoirSkipStart: [2n, words], reservoirSkipNext: [2n, 0.5, words], vonMises: [0, 2, words],
};

await test('each inventory form has a callable binding or a documented technical reason', () => {
  for (const row of rows) {
    const name = camel(row.function);
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      if (row[column] === '-') continue;
      if (typeof m.f64[name] !== 'function') {
        assert.ok(page.includes(`\`${name}\``), `no binding or page reason: ${name}`);
        continue;
      }
      assert.equal(typeof m.f64[name + suffix], 'function', `missing ${name + suffix}`);
      assert.equal(typeof m.f32[name + suffix], 'function', `missing f32.${name + suffix}`);
      if (column === 'f32') {
        assert.ok(examples[name], `missing example: ${name}`);
        assert.deepEqual(m.f64[name + suffix](...examples[name]), m.f32[name](...examples[name]));
        assert.deepEqual(m.f32[name + suffix](...examples[name]), m.f32[name](...examples[name]));
      } else {
        // Both enabled ratio rows use the inventory's weights [1, 3].
        const args = column === 'ratio' ? [[1n, { num: 3n, den: 1n }]] : [[1n, 3n]];
        assert.deepEqual(m.f64[name + suffix](...args), m.f64[name](...examples[name]));
        assert.deepEqual(m.f32[name + suffix](...args), m.f64[name](...examples[name]));
      }
    }
  }
});

await test('rounded ratio forms reject unsafe integers, zero denominators and out-of-range parts', () => {
  for (const name of ['aliasWeightsFromFloat', 'aliasBuildFloat']) {
    for (const api of [m.f64, m.f32]) {
      for (const value of [2n ** 53n + 1n, { num: 2n ** 53n + 1n, den: 1n }, { num: 1n, den: 0n }, 2n ** 63n, -(2n ** 63n) - 1n, { num: 1n, den: 2n ** 63n }]) {
        assert.throws(() => api[name + 'Ratio']([value]), SamplingError);
      }
      assert.throws(() => api[name + 'I64']([2n ** 53n + 1n]), SamplingError);
      assert.deepEqual(api[name + 'Ratio']([2n ** 53n, 1n]), m.f64[name]([2 ** 53, 1]));
      assert.deepEqual(api[name + 'Ratio']([{ num: -(2n ** 63n), den: -1n }, 1n]), m.f64[name]([2 ** 63, 1]));
      assert.deepEqual(api[name + 'Ratio']([{ num: 2n ** 53n + 1n, den: 2n ** 53n + 3n }, 1n]), m.f64[name]([1 - 2 ** -52, 1]));
      assert.deepEqual(api[name + 'Ratio']([{ num: -1n, den: -3n }, 1n]), m.f64[name]([1 / 3, 1]));
      assert.throws(() => api[name + 'I64']([{ num: 1n, den: 1n }]), SamplingError);
      assert.deepEqual(api[name + 'Ratio']([{ num: 2n, den: 3n }, 1n]), m.f64[name]([2 / 3, 1]));
    }
  }
});
await test('f32 forms round inputs and reject overflow through native validation', () => {
  assert.equal(m.f64.normalF32(1 + 2 ** -30, 0, words), 1);
  assert.throws(() => m.f64.normalF32(2 ** 128, 0, words), SamplingError);
  assert.equal(Math.fround(m.f64.normalF32(0, 1, words)), m.f64.normalF32(0, 1, words));
});
