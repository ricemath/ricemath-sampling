// Replays the R lines of the native example fixture_results under Node and compares status,
// result bits (NaN by bits) and detail field. Usage: node replay.mjs <module.wasm> <results.tsv>
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { load } from '../js/sampling.js';

const [wasmPath, tsvPath] = process.argv.slice(2);
assert.ok(wasmPath && tsvPath, 'usage: node replay.mjs <module.wasm> <results.tsv>');
const bytes = readFileSync(wasmPath);
const module = await WebAssembly.compile(bytes);
assert.deepEqual(WebAssembly.Module.imports(module), [], 'the module has imports');
const m = await load(module);
const e = m.exports;

const hex = (v) => v.toString(16).padStart(16, '0');
const text = (raw) => {
  const end = raw.indexOf(0);
  return new TextDecoder().decode(end < 0 ? raw : raw.subarray(0, end));
};

/** One raw call: slots are BigInt bit patterns. */
function raw(entry, number, slots) {
  const ptr = e.rm_sampling_wasm_args(slots.length);
  const view = new DataView(e.memory.buffer);
  slots.forEach((v, i) => view.setBigUint64(ptr + 8 * i, v, true));
  const status = e[entry](number);
  const after = new DataView(e.memory.buffer);
  const base = e.rm_sampling_wasm_result_ptr();
  const results = Array.from({ length: e.rm_sampling_wasm_result_len() }, (_, i) => hex(after.getBigUint64(base + 8 * i, true)));
  const field = text(new Uint8Array(e.memory.buffer, e.rm_sampling_wasm_error_ptr() + 48, 32));
  return { status, results, field };
}

const lines = readFileSync(tsvPath, 'utf8').split('\n').filter((l) => l !== '');
const end = lines.at(-1).match(/^END (\d+)$/);
assert.ok(end, 'no END line');
const rows = lines.slice(0, -1);
let differences = 0;
const seen = new Set();
const say = (msg) => { if (++differences <= 20) console.error(msg); };
for (const line of rows) {
  const [tag, type, name, variant, args, results, status, field] = line.split(' ');
  if (tag !== 'R') { say(`not an R line: ${line}`); continue; }
  const number = m.functionNames.indexOf(name);
  if (number < 0) { say(`unknown function ${name}`); continue; }
  seen.add(number);
  const slots = args === '-' ? [] : args.split(',').map((h) => BigInt(`0x${h}`));
  const got = raw(type === 'f32' ? 'rm_sampling_wasm_call_f32' : 'rm_sampling_wasm_call', number, slots);
  const want = { status: Number(status), results: results === '-' ? [] : results.split(','), field: field === '-' ? '' : field };
  if (got.status !== want.status || got.field !== want.field || got.results.join() !== want.results.join()) {
    say(`${type} ${name} ${variant}: status ${got.status}/${want.status} field ${got.field}/${want.field} results ${got.results.join()} / ${want.results.join()}`);
  }
}
if (rows.length !== Number(end[1])) say(`count ${rows.length} differs from END ${end[1]}`);
m.functionNames.forEach((name, number) => { if (!seen.has(number)) say(`function ${number} (${name}) has no line`); });

// Three named members must give what `call` gives.
const words = [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn];
const same = (a, b, what) => { if (JSON.stringify(a, (_, v) => (typeof v === 'bigint' ? `${v}n` : v)) !== JSON.stringify(b, (_, v) => (typeof v === 'bigint' ? `${v}n` : v))) say(`member ${what} differs from call`); };
same(m.f64.normal(0, 1, words), m.f64.call('normal', [0, 1, words]), 'normal');
same(m.f64.uniformBelow(10n, words), m.f64.call('uniform_below', [10n, words]), 'uniformBelow');
same(m.f32.shuffle([1n, 2n, 3n], words), m.f32.call('shuffle', [[1n, 2n, 3n], words]), 'shuffle');

// D5.15: a copy of EDGE_KINDS of tests/sverif.rs (that test proves Rust gives it).
const edgeKinds = [
  ['exponential', ['rate', 'rate', 'rate', 'ok']],
  ['geometric', ['p', 'p', 'p', 'p']],
  ['bernoulli', ['p', 'ok', 'p', 'p']],
  ['chi_squared', ['degrees_of_freedom', 'degrees_of_freedom', 'degrees_of_freedom', 'ok']],
  ['student_t', ['degrees_of_freedom', 'degrees_of_freedom', 'degrees_of_freedom', 'ok']],
];
const kindOf = (f) => {
  try { f(); return 'ok'; } catch (err) { return err.name === 'SamplingError' ? err.input : String(err); }
};
const splitmix = (seed, count) => {
  const mask = (1n << 64n) - 1n;
  let state = BigInt(seed);
  return Array.from({ length: count }, () => {
    state = (state + 0x9e3779b97f4a7c15n) & mask;
    let z = state;
    z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & mask;
    z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & mask;
    return z ^ (z >> 31n);
  });
};
const edgeWords = splitmix(1, 64);
let edgeCalls = 0;
for (const [name, want] of edgeKinds) {
  for (const [precision, inputs] of [['f64', [NaN, 0, -1, Number.MAX_VALUE]], ['f32', [NaN, 0, -1, Math.fround(3.4028234663852886e38)]]]) {
    inputs.forEach((x, k) => {
      const got = kindOf(() => m[precision].call(name, [x, edgeWords]));
      if (got !== want[k]) say(`edge ${precision} ${name} input ${k}: ${got}, want ${want[k]}`);
      edgeCalls += 1;
    });
  }
}
// D5.16: an out buffer one element short of n * dim gives an error, and the module still works.
const before = m.f64.latinHypercube(2, 4, edgeWords);
const short = kindOf(() => m.f64.latinHypercube(2, 3, edgeWords));
if (short !== 'out') say(`latin_hypercube short out: ${short}`);
if (JSON.stringify(m.f64.latinHypercube(2, 4, edgeWords)) !== JSON.stringify(before)) say('call after the short buffer differs');
// D5.6: fresh uniform_below points (seeds outside the fixtures); Rust test fresh_exact_points
// checks Rust against the same rows, so an equal value means equal bits.
let fresh = 0;
for (const line of readFileSync(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url), 'utf8').split('\n')) {
  const f = line.split('\t');
  if (f[0] !== 'uniform_below') continue;
  const got = m.f64.uniformBelow(BigInt(f[3]), splitmix(f[2], 16));
  if (BigInt(got) !== BigInt(f[5])) say(`fresh uniform_below seed ${f[2]} n ${f[3]}: ${got}, want ${f[5]}`);
  fresh += 1;
}
if (fresh === 0) say('no fresh uniform_below rows');
console.log(`wasm edge table: ${edgeCalls} calls; short buffer checked; ${fresh} fresh words`);

if (differences > 0) {
  console.error(`wasm replay: ${differences} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows.length} fixture rows with equal bits`);

await import('./centered.mjs');
