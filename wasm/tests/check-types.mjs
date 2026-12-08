// Checks that wasm/js/sampling.d.ts names what sampling.js exports, that `Functions` equals the
// members of `f64`, and that package.json is public (published as @ricemath/sampling) with no dependencies.
// Usage: node check-types.mjs [module.wasm]  (the module is read from target/wasm/sampling.wasm)
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { load } from '../js/sampling.js';

const dir = new URL('../js/', import.meta.url);
const js = readFileSync(new URL('sampling.js', dir), 'utf8');
const dts = readFileSync(new URL('sampling.d.ts', dir), 'utf8');
assert.ok(!/^export\s*\{/m.test(js) && !/export\s+default/.test(js), 'sampling.js must use only `export const|class|function`');

const jsNames = [...js.matchAll(/^export\s+(?:async\s+)?(?:const|class|function|let)\s+(\w+)/gm)].map((x) => x[1]);
const actual = Object.keys(await import(new URL('sampling.js', dir))).sort();
assert.deepEqual([...jsNames].sort(), actual, 'value exports of sampling.js differ from the module keys');

const value = [...dts.matchAll(/^export\s+(?:declare\s+)?(?:const|class|function)\s+(\w+)/gm)].map((x) => x[1]).sort();
assert.deepEqual(value, actual, 'value declarations of sampling.d.ts differ from the exports of sampling.js');

const block = dts.match(/export interface Functions \{([\s\S]*?)^\}/m);
assert.ok(block, 'no interface Functions');
const declared = [...block[1].matchAll(/^\s+(\w+)\(/gm)].map((x) => x[1]).sort();
const path = process.argv[2] ?? fileURLToPath(new URL('../../target/wasm/sampling.wasm', import.meta.url));
const m = await load(readFileSync(path));
assert.deepEqual(declared, Object.keys(m.f64).sort(), 'Functions differs from the members of f64');
assert.deepEqual(declared, Object.keys(m.f32).sort(), 'Functions differs from the members of f32');

const pkg = JSON.parse(readFileSync(new URL('package.json', dir), 'utf8'));
assert.ok(!('private' in pkg), 'package.json must not be private: it is the npm package @ricemath/sampling');
assert.equal(pkg.name, '@ricemath/sampling', 'package.json name');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.ok(!(key in pkg) || Object.keys(pkg[key]).length === 0, `package.json has ${key}`);
}
console.log(`types check: ${actual.length} value exports and ${declared.length} functions match`);
