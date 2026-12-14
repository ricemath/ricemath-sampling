// Test of wasm/js/README.md, the npm page (node --test wasm/tests/readme.mjs).
// Executes all paired JavaScript and output blocks. The browser fetch is replayed with local bytes.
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
  '# @ricemath/sampling, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];

/** Headings outside code blocks. */
function headings() {
  let fenced = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) found.push(line);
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
      assert.ok((m[1].startsWith('https://') || m[1].startsWith('#')), `wasm/js/README.md line ${i + 1}: link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/<(?:a|img)\b[^>]*\b(?:href|src)="([^"]*)"/g)) {
      assert.ok((m[1].startsWith('https://') || m[1].startsWith('#')), `wasm/js/README.md line ${i + 1}: link ${m[1]} does not start with https://`);
    }
  });
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-sampling/blob/main/docs/wasm.md'));
});

test('every JavaScript example runs and matches its following output block', async () => {
  const blocks = [...readme.matchAll(/```js\n((?:(?!\n```)[\s\S])*?)\n```\n\n```text\n((?:(?!\n```)[\s\S])*?)\n```/g)];
  assert.ok(blocks.length >= 49, 'all function examples and quick starts have output blocks');
  const work = mkdtempSync(join(tmpdir(), 'ricemath-sampling-readme-'));
  try {
    copyFileSync(join(js, 'sampling.js'), join(work, 'sampling.js'));
    copyFileSync(wasmPath(), join(work, 'sampling.wasm'));
    for (const [index, block] of blocks.entries()) {
      let source = block[1].replaceAll("'@ricemath/sampling'", "'./sampling.js'");
      if (source.includes('fetch(')) {
        source = `globalThis.fetch = async (url) => {
          if (url !== '/assets/sampling.wasm') throw new Error('unexpected URL');
          const bytes = await (await import('node:fs/promises')).readFile(new URL('./sampling.wasm', import.meta.url));
          return { arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) };
        };\n${source}`;
      }
      writeFileSync(join(work, 'example.mjs'), source);
      const out = execFileSync(process.execPath, [join(work, 'example.mjs')], { encoding: 'utf8', timeout: 5000 });
      assert.equal(out.trimEnd(), block[2], `example ${index + 1}`);
    }
  } finally {
    await rm(work, { recursive: true });
  }
});

import '../../capi/tests/pages.mjs';
