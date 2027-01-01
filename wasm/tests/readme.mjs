// Test of wasm/js/README.md, the npm page (node --test wasm/tests/readme.mjs).
// Executes all paired JavaScript and output blocks. The browser fetch is replayed with local bytes.
// Checks section order, function coverage and absolute or internal links.
// The .wasm file: wasm/js/sampling.wasm, else RICEMATH_SAMPLING_WASM, else target/wasm/sampling.wasm.
import '../../capi/tests/pages.mjs';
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

// Given the declarations, when the page is checked, then each function has all reference fields.
test('every declared JavaScript function has a complete reference section', () => {
  for (const link of readme.matchAll(/\]\(([^)]*)\)/g)) {
    assert.ok(link[1].startsWith('https://') || link[1].startsWith('#'), `invalid link ${link[1]}`);
  }
  let inputs = false;
  for (const line of readme.split('\n')) {
    if (line.startsWith('| Name |')) inputs = true;
    else if (!line.startsWith('|')) inputs = false;
    if (inputs) assert.equal(line.split('|').length, 7, `five input columns: ${line}`);
  }
  const declarations = readFileSync(join(js, 'sampling.d.ts'), 'utf8');
  const names = [...declarations.matchAll(/^  (\w+)\([^\n]*\): [^\n]+;/gm)].map((m) => m[1]);
  // Only generated forms share the checked Number types section.
  const generated = declarations.split('// BEGIN GENERATED NUMBER FORMS')[1]?.split('// END GENERATED NUMBER FORMS')[0];
  assert.ok(generated, 'missing generated number-form declarations');
  const forms = [...generated.matchAll(/^  (\w+)\(/gm)].map((m) => m[1]);
  const types = readme.split('## Number types\n')[1]?.split('## Accuracy')[0];
  assert.ok(types?.includes('nameF32') && types.includes('Ratio') && types.includes('I64'));
  names.splice(0, names.length, ...names.filter((name) => !forms.includes(name)));
  names.push('load');
  for (const name of names) {
    const section = readme.split(`### \`${name}\`\n`)[1]?.split(/\n#{2,3} /)[0];
    assert.ok(section, `missing section ${name}`);
    for (const field of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${field}:**`), `${name}: missing ${field}`);
    }
    assert.ok(section.includes('| Meaning | Limits |'), `${name}: input table`);
    assert.match(section, /```js\n[^]*?\n```\n\n```text\n/, `${name}: checked example`);
  }
});

test('every JavaScript example runs and matches its following output block', async () => {
  const blocks = [...readme.matchAll(/```js\n((?:(?!\n```)[\s\S])*?)\n```\n\n```text\n((?:(?!\n```)[\s\S])*?)\n```/g)];
  assert.equal(blocks.length, [...readme.matchAll(/^```js$/gm)].length, 'every JavaScript code block has a checked output');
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
