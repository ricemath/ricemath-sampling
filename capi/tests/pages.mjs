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
  for (const link of page.matchAll(/\]\(([^)]*)\)/g)) {
    assert.ok(link[1].startsWith('https://') || link[1].startsWith('#'), `invalid link ${link[1]}`);
  }
  let inputs = false;
  for (const line of page.split('\n')) {
    if (line.startsWith('| Name |')) inputs = true;
    else if (!line.startsWith('|')) inputs = false;
    if (inputs) assert.equal(line.split('|').length, 7, `five input columns: ${line}`);
  }
  const header = readFileSync(join(root, 'capi/include/ricemath_sampling.h'), 'utf8');
  const names = [...header.matchAll(/\b(rm_sampling_\w+)\(/g)].map((m) => m[1]);
  for (const name of names) {
    if (/_ratio$|_i64$/.test(name) && names.includes(name.replace(/_(ratio|i64)$/, ''))) {
      assert.ok(page.includes('## Number types\n'), 'forms are explained together');
      continue;
    }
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
    // Rename only the program entry and fixed callback so all examples can link once.
    const programs = blocks.map((block, index) =>
      `#define main example_${index}\n#define next_word next_word_${index}\n${block[1]}\n#undef main\n#undef next_word\n`);
    const dispatch = blocks.map((_, index) =>
      `    if (strcmp(argv[1], "${index}") == 0) return example_${index}();`).join('\n');
    writeFileSync(join(work, 'example.c'), `${programs.join('\n')}\n#include <string.h>\nint main(int argc, char **argv) {\n    if (argc != 2) return 2;\n${dispatch}\n    return 2;\n}\n`);
    execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'), join(work, 'example.c'), join(root, 'target/release/libricemath_sampling_capi.a'), '-ldl', '-lpthread', '-lm', '-o', join(work, 'example')], { timeout: 10000 });
    for (const [index, block] of blocks.entries()) {
      const output = execFileSync(join(work, 'example'), [String(index)], { encoding: 'utf8', timeout: 1000 });
      assert.equal(output.trimEnd(), block[2], `C example ${index + 1}`);
    }
  } finally {
    await rm(work, { recursive: true });
  }
});
