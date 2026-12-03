// Example of docs/wasm.md: node wasm/js/example.mjs <module.wasm>
import { readFile } from 'node:fs/promises';
import { load, SamplingError } from './sampling.js';

const m = await load(await readFile(process.argv[2]));
const words = [0x9e3779b97f4a7c15n, 0xbf58476d1ce4e5b9n, 0x94d049bb133111ebn];
const show = (name, value) => console.log(`${name} ${JSON.stringify(value, (_, v) => (typeof v === 'bigint' ? `${v}n` : v))}`);

console.log(`version ${m.version}, ${m.functionNames.length} functions`);
show('standardNormal', m.f64.standardNormal(words));
show('exponential', m.f64.exponential(2, words));
show('uniformBelow', m.f64.uniformBelow(10n, words));
show('poisson', m.f64.poisson(4, words));
show('normal f32', m.f32.normal(0, 1, words));
try {
  m.f64.exponential(-1, words);
} catch (e) {
  if (!(e instanceof SamplingError)) throw e;
  console.log(`error status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
