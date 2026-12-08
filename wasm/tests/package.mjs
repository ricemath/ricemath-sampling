// Test of the npm package @ricemath/sampling (node --test wasm/tests/package.mjs).
// Needs the output of wasm/build-npm.sh in wasm/js/. Packs wasm/js with `npm pack`, installs the
// tarball offline into a temporary folder, imports the package from there, calls load() with no
// argument and load(bytes), and compares one result with the recorded fixture results.
// Fixture results: path in RICEMATH_SAMPLING_RESULTS, else target/wasm/fixture_results.tsv,
// else made with `cargo run -p ricemath-sampling-wasm --example fixture_results`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));

/** Cargo: $CARGO, else ~/.cargo/bin/cargo when PATH does not have it, else `cargo` on PATH. */
function cargoCommand() {
  if (process.env.CARGO) return process.env.CARGO;
  const home = join(homedir(), '.cargo', 'bin', 'cargo');
  return existsSync(home) ? home : 'cargo';
}

function fixtureRows() {
  const given = process.env.RICEMATH_SAMPLING_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  const tsv = existsSync(given)
    ? readFileSync(given, 'utf8')
    : execFileSync(cargoCommand(), ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-sampling-wasm', '--example', 'fixture_results'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
  return tsv.split('\n').filter((l) => l.startsWith('R ')).map((l) => l.split(' '));
}

/** One raw call of the module with the bit patterns of a fixture row; returns status and result bits. */
function replayRow(m, [, type, name, , args]) {
  const e = m.exports;
  const slots = args === '-' ? [] : args.split(',').map((h) => BigInt(`0x${h}`));
  const ptr = e.rm_sampling_wasm_args(slots.length);
  const view = new DataView(e.memory.buffer);
  slots.forEach((v, i) => view.setBigUint64(ptr + 8 * i, v, true));
  const status = e[type === 'f32' ? 'rm_sampling_wasm_call_f32' : 'rm_sampling_wasm_call'](m.functionNames.indexOf(name));
  const after = new DataView(e.memory.buffer);
  const base = e.rm_sampling_wasm_result_ptr();
  const results = Array.from({ length: e.rm_sampling_wasm_result_len() }, (_, i) => after.getBigUint64(base + 8 * i, true).toString(16).padStart(16, '0'));
  return { status, results: results.join(',') || '-' };
}

test('package.json is ready for publishing', () => {
  assert.equal(pkg.name, '@ricemath/sampling');
  assert.equal('private' in pkg, false, 'package.json has "private"');
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m);
  assert.ok(cargo, 'no version in the root Cargo.toml');
  assert.equal(pkg.version, cargo[1]);
  for (const f of ['sampling.js', 'sampling.d.ts', 'sampling.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `"files" does not name ${f}`);
  }
  assert.equal(pkg.publishConfig.access, 'public');
});

test('npm pack tarball installs offline; load() and load(bytes) give the recorded result', async () => {
  for (const f of ['sampling.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(js, f)), `wasm/js/${f} is missing: run wasm/build-npm.sh first`);
  }
  const work = mkdtempSync(join(tmpdir(), 'ricemath-sampling-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', work], { cwd: js, encoding: 'utf8' }));
    const listed = packed[0].files.map((f) => f.path).sort();
    const allowed = new Set([...pkg.files, 'package.json']);
    assert.ok(listed.includes('sampling.wasm'), 'the tarball has no sampling.wasm');
    assert.deepEqual(listed.filter((f) => !allowed.has(f)), [], 'the tarball has files outside "files"');
    assert.deepEqual(listed, [...allowed].sort(), 'the tarball misses a file of "files"');

    const app = join(work, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
    execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed[0].filename)], { cwd: app, stdio: 'pipe' });
    const installed = join(app, 'node_modules', '@ricemath', 'sampling');
    const { load } = await import(pathToFileURL(join(installed, 'sampling.js')).href);

    const rows = fixtureRows();
    assert.ok(rows.length > 0, 'no fixture rows');
    const row = rows.find((r) => r[1] === 'f64' && r[6] === '0' && r[5] !== '-') ?? rows[0];
    const want = { status: Number(row[6]), results: row[5] };

    const packagedModule = await load();
    assert.equal(packagedModule.version.length > 0, true);
    assert.deepEqual(replayRow(packagedModule, row), want, `load(): ${row.slice(0, 4).join(' ')}`);

    const fromBytes = await load(readFileSync(join(installed, 'sampling.wasm')));
    assert.deepEqual(replayRow(fromBytes, row), want, `load(bytes): ${row.slice(0, 4).join(' ')}`);
  } finally {
    await rm(work, { recursive: true });
  }
});
