// Given the C page, when its examples compile and run, then each printed result matches the page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const page = readFileSync(join(root, 'docs/c-api.md'), 'utf8');

test('C page has a section and a checked example for every exported function', async () => {
  const header = readFileSync(join(root, 'capi/include/ricemath_sampling.h'), 'utf8');
  const names = [...header.matchAll(/\b(rm_sampling_\w+)\(/g)].map((m) => m[1]);
  for (const name of names) {
    const base = name.replace(/^rm_sampling_/, '').replace(/_f32$/, '');
    let heading = base === 'shuffle_u64' ? 'shuffle' : base;
    if (['version', 'error_kind', 'error_kind_name', 'latin_hypercube_centred'].includes(base)) heading = `rm_sampling_${base}`;
    const section = page.split(`### \`${heading}\`\n`)[1]?.split(/\n#{2,3} /)[0];
    assert.ok(section, `missing section ${name}`);
    assert.ok(section.includes(name), `missing declaration ${name}`);
    for (const field of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${field}:**`), `${name}: missing ${field}`);
    }
    assert.ok(section.includes('| Meaning | Limits |'), `${name}: input table`);
    assert.match(section, /```c\n[^]*?int main\(void\)[^]*?\n```\n\n```text\n/, `${name}: checked example`);
  }
  const sections = ['Install', 'Quick start', 'Functions', 'Errors', 'Number types', 'Accuracy', 'Release notes', 'Help', 'Technical notes'];
  let previous = -1;
  for (const section of sections) {
    const index = page.indexOf(`\n## ${section}\n`);
    assert.ok(index > previous, `section ${section} follows the previous section`);
    previous = index;
  }
  const blocks = [...page.matchAll(/```c\n((?:(?!\n```)[\s\S])*?)\n```\n\n```text\n((?:(?!\n```)[\s\S])*?)\n```/g)];
  assert.equal(blocks.length, [...page.matchAll(/^int main\(void\)/gm)].length, 'every complete program has checked output');
  const work = mkdtempSync(join(tmpdir(), 'ricemath-c-page-'));
  try {
    for (const [index, block] of blocks.entries()) {
      writeFileSync(join(work, 'example.c'), block[1]);
      execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'), join(work, 'example.c'), join(root, 'target/release/libricemath_sampling_capi.a'), '-ldl', '-lpthread', '-lm', '-o', join(work, 'example')], { timeout: 10000 });
      const output = execFileSync(join(work, 'example'), { encoding: 'utf8', timeout: 1000 });
      assert.equal(output.trimEnd(), block[2], `C example ${index + 1}`);
    }
  } finally {
    await rm(work, { recursive: true });
  }
});
