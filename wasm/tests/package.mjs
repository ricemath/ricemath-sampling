// Test of the npm package @ricemath/sampling (node --test wasm/tests/package.mjs).
// Needs the output of wasm/build-npm.sh in wasm/js/. Packs wasm/js with `npm pack`, installs the
// tarball offline into a temporary folder, imports the package from there, calls load() with no
// argument and load(bytes), and compares one result with the recorded fixture results.
// Fixture results: path in RICEMATH_SAMPLING_RESULTS, else target/wasm/fixture_results.tsv,
// else made with `cargo run -p ricemath-sampling-wasm --example fixture_results`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { join, relative } from 'node:path';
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

/** The root Cargo.toml field `repository` (the GitHub URL of the project). */
function cargoRepository() {
  const m = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^repository = "([^"]+)"/m);
  assert.ok(m, 'Cargo.toml: no "repository" field in the root package');
  return m[1];
}

/** Lists the files of a folder tree, relative to the folder. */
function walk(dir, base = dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = join(dir, e.name);
    return e.isDirectory() ? walk(p, base) : [relative(base, p)];
  });
}

test('package.json repository, homepage, bugs and version match the root Cargo.toml', () => {
  const repo = cargoRepository();
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'package.json field "repository.url" does not equal "git+" + Cargo.toml "repository" + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field "repository.directory" is not "wasm/js"');
  assert.ok(pkg.homepage?.startsWith(repo), 'package.json field "homepage" does not start with the Cargo.toml "repository"');
  assert.ok(pkg.bugs?.url?.startsWith(repo), 'package.json field "bugs.url" does not start with the Cargo.toml "repository"');
  assert.equal(repo, 'https://github.com/ricemath/ricemath-sampling', 'Cargo.toml field "repository" is not https://github.com/ricemath/ricemath-sampling');
  const cargoKeywords = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^keywords = \[([^\]]*)\]/m);
  assert.ok(cargoKeywords, 'Cargo.toml: no "keywords" field in the root package');
  const expectedKeywords = [...cargoKeywords[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]).concat(['webassembly', 'wasm']);
  assert.ok(Array.isArray(pkg.keywords), 'package.json field "keywords" is missing');
  assert.deepEqual(pkg.keywords, expectedKeywords, 'package.json field "keywords" is not the Cargo.toml keywords plus "webassembly" and "wasm"');
  const cargoVersion = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m)?.[1];
  assert.equal(pkg.version, cargoVersion, 'package.json field "version" does not equal the Cargo.toml version');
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
    const extracted = join(work, 'extracted');
    mkdirSync(extracted);
    execFileSync('tar', ['-xzf', join(work, packed[0].filename), '-C', extracted]);
    for (const f of walk(extracted)) {
      const text = readFileSync(join(extracted, f), 'latin1');
      assert.ok(!text.includes('ricemath-sampling-rust'), `tarball file ${f} contains "ricemath-sampling-rust"`);
    }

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
