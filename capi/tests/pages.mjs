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
  for (const name of names) assert.ok(page.includes(name), `missing ${name}`);
  const sections = ['Install', 'Quick start', 'Functions', 'Errors', 'Number types', 'Accuracy', 'Release notes', 'Help', 'Technical notes'];
  let previous = -1;
  for (const section of sections) {
    const index = page.indexOf(`\n## ${section}\n`);
    assert.ok(index > previous, `section ${section} follows the previous section`);
    previous = index;
  }
  const blocks = [...page.matchAll(/```c\n((?:(?!\n```)[\s\S])*?)\n```\n\n```text\n((?:(?!\n```)[\s\S])*?)\n```/g)];
  assert.ok(blocks.length >= 50, 'every function and both quick starts have checked output');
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
