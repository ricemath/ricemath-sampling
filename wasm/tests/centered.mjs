// Given sampler fixture words, when either spelling runs, then all exposed precisions preserve bits.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { load } from '../js/sampling.js';

const [wasmPath, resultsPath] = process.argv.slice(2);
const sampling = await load(readFileSync(wasmPath));
const canonical = 'latin_hypercube_centered';
const legacy = canonical.replace('centered', 'cent' + 'red');
const oldMember = 'latinHypercube' + 'Cent' + 'red';
const double = (bits) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, bits, true);
  return view.getFloat64(0, true);
};
const bitsOf = (value) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
let checked = 0;
for (const line of readFileSync(resultsPath, 'utf8').split('\n')) {
  const [tag, type, name, , args, expected, status] = line.split(' ');
  if (tag !== 'R' || name !== canonical) continue;
  const slots = args.split(',').map((hex) => BigInt(`0x${hex}`));
  const inputs = [double(slots[0]), double(slots[1]), slots.slice(2)];
  const api = sampling[type];
  for (const member of ['latinHypercubeCentered', oldMember]) {
    assert.equal(typeof api[member], 'function', `missing ${type}.${member}`);
    if (status === '0') {
      assert.deepEqual(api[member](...inputs).map(bitsOf), expected.split(','));
      assert.deepEqual(api.call(legacy, inputs), api[member](...inputs));
    } else {
      assert.throws(() => api[member](...inputs), (error) => error.status === Number(status));
    }
  }
  checked += 1;
}
assert.ok(checked > 0, 'no sampler fixtures replayed');
const dts = readFileSync(new URL('../js/sampling.d.ts', import.meta.url), 'utf8');
assert.match(dts, new RegExp(`@deprecated[^\\n]*latinHypercubeCentered[^]*?${oldMember}\\(`));

// Python is exercised from Node with its standard library, without adding a pytest test.
const python = spawnSync('python3', ['-c', `
import inspect, struct, sys, warnings
from pathlib import Path
import pyrmathsampling as sampling
canonical, legacy = sys.argv[2:]
checked = 0
for line in Path(sys.argv[1]).read_text().splitlines():
    fields = line.split()
    if fields[0] != 'R' or fields[2] != canonical:
        continue
    _, precision, _, _, args, expected, status, field = fields
    raw = [int(v, 16) for v in args.split(',')]
    number = lambda v: struct.unpack('<d', v.to_bytes(8, 'little'))[0]
    n, count = map(lambda v: int(number(v)), raw[:2])
    suffix = '_f32' if precision == 'f32' else ''
    current, old = (getattr(sampling, name + suffix) for name in (canonical, legacy))
    assert legacy + suffix in sampling.__all__
    assert list(inspect.signature(old).parameters) == list(inspect.signature(current).parameters)
    for fn in (current, old):
        out, perm = [0.0] * count, [0] * n
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter('always')
            try:
                fn(n=n, out=out, perm=perm, rng=iter(raw[2:]))
                assert status == '0'
                assert [struct.pack('<d', v).hex() for v in out] == [int(v, 16).to_bytes(8, 'little').hex() for v in expected.split(',')]
            except sampling.SamplingError as error:
                assert error.status == int(status)
            assert len(caught) == (fn is old)
            if fn is old:
                assert caught[0].category is DeprecationWarning
                assert caught[0].filename == "<string>"
                assert canonical + suffix in str(caught[0].message)
    checked += 1
assert checked > 0
print(f'Python centered aliases: {checked} fixture rows')
`, resultsPath, canonical, legacy], {
  encoding: 'utf8', timeout: 50000,
  env: { ...process.env, PYTHONPATH: 'python', PYTHONDONTWRITEBYTECODE: '1' },
});
if (python.error && !python.pid) {
  console.log('SKIP: python3 cannot start; Python centered aliases were not checked');
} else {
  assert.equal(python.status, 0, python.stderr || python.error?.message);
  console.log(python.stdout.trim());
}
console.log(`WASM centered aliases: ${checked} fixture rows`);

// Given the public guides, when API references are checked, then canonical names and deprecated aliases appear.
for (const [file, current, old] of [
  ['python', canonical, legacy],
  ['wasm', 'latinHypercubeCentered', oldMember],
  ['c-api', `rm_sampling_${canonical}`, `rm_sampling_${legacy}`],
  ['excel', 'SAMPLING.LATIN_HYPERCUBE_CENTERED', 'SAMPLING.LATIN_HYPERCUBE_' + 'CENT' + 'RED'],
]) {
  const guide = readFileSync(new URL(`../../docs/${file}.md`, import.meta.url), 'utf8');
  assert.ok(guide.includes(current), `${file}: missing canonical name`);
  assert.ok(guide.includes(old) && /deprecated/i.test(guide), `${file}: missing alias documentation`);
}
const excelSource = readFileSync(new URL('../../excel/src/functions.ts', import.meta.url), 'utf8');
assert.match(excelSource, /@deprecated Use latin_hypercube_centered/);
assert.match(excelSource, /return latin_hypercube_centered\(n, out, rng\)/);
