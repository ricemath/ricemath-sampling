// Test of wasm/js/README.md, the npm page (node --test wasm/tests/readme.mjs).
// Runs the first "## Example (Node)" code block against sampling.js and the built .wasm file, and
// compares the output with the "// Output:" comment lines of the block. Checks the section order,
// that every link starts with https:// and that no line names the old repository name.
// The .wasm file: wasm/js/sampling.wasm, else RICEMATH_SAMPLING_WASM, else target/wasm/sampling.wasm.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const readme = readFileSync(join(js, 'README.md'), 'utf8');
const lines = readme.split('\n');

const SECTIONS = [
  '# @ricemath/sampling', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

/** Headings outside code blocks. */
function headings() {
  let fenced = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && line.startsWith('#')) found.push(line);
  }
  return found;
}

function wasmPath() {
  const candidates = [join(js, 'sampling.wasm'), process.env.RICEMATH_SAMPLING_WASM, join(root, 'target', 'wasm', 'sampling.wasm')];
  const found = candidates.find((p) => p && existsSync(p));
  assert.ok(found, 'no built sampling.wasm file: run wasm/build-npm.sh or the gate WebAssembly step first');
  return found;
}

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(), SECTIONS);
});

test('every link starts with https:// and no line names ricemath-sampling-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-sampling-rust'), `wasm/js/README.md line ${i + 1} names ricemath-sampling-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `wasm/js/README.md line ${i + 1}: link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/<(?:a|img)\b[^>]*\b(?:href|src)="([^"]*)"/g)) {
      assert.ok(m[1].startsWith('https://'), `wasm/js/README.md line ${i + 1}: link ${m[1]} does not start with https://`);
    }
  });
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-sampling/blob/HEAD/docs/wasm.md'));
});

test('the first Node example runs and prints the output of its comments', async () => {
  const start = lines.indexOf('## Example (Node)');
  assert.ok(start >= 0, 'no "## Example (Node)" section');
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  assert.ok(open >= 0, 'no js code block in the Node example');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(close > open, 'the js code block does not end');
  const code = lines.slice(open + 1, close);
  const expected = code.filter((l) => l.startsWith('// Output: ')).map((l) => l.slice('// Output: '.length));
  assert.ok(expected.length > 0, 'the example has no "// Output: " comment lines');

  const work = mkdtempSync(join(tmpdir(), 'ricemath-sampling-readme-'));
  try {
    copyFileSync(join(js, 'sampling.js'), join(work, 'sampling.js'));
    copyFileSync(wasmPath(), join(work, 'sampling.wasm'));
    const source = code.join('\n').replace("'@ricemath/sampling'", "'./sampling.js'");
    assert.notEqual(source, code.join('\n'), 'the example does not import @ricemath/sampling');
    writeFileSync(join(work, 'example.mjs'), source);
    const out = execFileSync(process.execPath, [join(work, 'example.mjs')], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    await rm(work, { recursive: true });
  }
});
