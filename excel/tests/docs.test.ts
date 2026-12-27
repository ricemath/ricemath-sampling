import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { example } from "../examples/example.ts";

const document = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
const outputBlock = (text: string): string => {
  const block = /```text\n([\s\S]*?)```/.exec(text.slice(text.indexOf(marker) + marker.length));
  assert.ok(text.includes(marker) && block, "example output marker and text block must exist");
  return block[1] ?? "";
};
const compareLines = (actual: string, expected: string): void => {
  const left = actual.trimEnd().split("\n");
  const right = expected.trimEnd().split("\n");
  for (let index = 0; index < Math.max(left.length, right.length); index++) {
    assert.equal(left[index], right[index], `example output line ${String(index + 1)}`);
  }
};

await test("Given the wasm module, when the example runs, then its output equals the document", async (): Promise<void> => {
  const path = process.env.RICEMATH_SAMPLING_WASM;
  assert.ok(path, "RICEMATH_SAMPLING_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      new URL("../examples/example.ts", import.meta.url).pathname,
      path,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, await example(path));
  compareLines(result.stdout, outputBlock(await readFile(document, "utf8")));
});

await test("Given a changed output line, when compared, then the failure names the line", async (): Promise<void> => {
  const text = await readFile(document, "utf8");
  const expected = outputBlock(text);
  const line = expected.split("\n")[2];
  assert.ok(line);
  const changed = text.replace(line, "changed output");
  assert.throws((): void => {
    compareLines(expected, outputBlock(changed));
  }, /example output line 3/);
});

await test("Given the document, when checked, then the source and every function id are present", async (): Promise<void> => {
  const text = await readFile(document, "utf8");
  const source = await readFile(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(/```ts\n([\s\S]*?)```/.exec(text)?.[1], source);
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(text.includes(`\`SAMPLING.${id}\``), id);
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(text.includes(`## ${section}\n`), section);
  }
  for (const section of ["How it works", "Lint and tests", "Example source"]) {
    assert.ok(text.includes(`### ${section}\n`), section);
  }
  assert.match(text, /by hand on your computer/i);
  assert.ok(!text.includes("TO" + "DO"));
});
