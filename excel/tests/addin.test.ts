import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cp, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../", import.meta.url);
const text = async (path: string): Promise<string> => readFile(new URL(path, root), "utf8");
const run = (dir: string, ...args: string[]): ReturnType<typeof spawnSync> =>
  spawnSync(process.execPath, [join(dir, "tools/addin.mjs"), ...args], { encoding: "utf8" });

await test("Given JSDoc, when metadata is checked, then all 45 functions match", async () => {
  const result = run(root.pathname, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const metadata = JSON.parse(await text("generated/functions.json")) as { functions: unknown[] };
  assert.equal(metadata.functions.length, 45);
});

await test("Given edited inputs, when checked, then stale metadata and bad manifests fail", async () => {
  const dir = await mkdtemp(join(tmpdir(), "sampling-addin-"));
  try {
    await cp(root, dir, { recursive: true });
    const original = await text("src/functions.ts");
    const check = (command: string, expected: RegExp): void => {
      const result = run(dir, command, ...(command === "functions-json" ? ["--check"] : []));
      assert.notEqual(result.status, 0);
      assert.match(String(result.stderr), expected);
    };
    await writeFile(
      join(dir, "src/functions.ts"),
      original.replace("word, whole", "word, changed"),
    );
    check("functions-json", /UNIFORM_OPEN.*line/i);
    for (const changed of [
      original.replace("Return a uniform value on the open unit grid.", ""),
      original.replace("bits Dimensionless u64 word, whole number in [0, 2^64).", "bits"),
    ]) {
      await writeFile(join(dir, "src/functions.ts"), changed);
      check("functions-json", /uniform_open/i);
    }
    const manifest = await text("manifest.xml");
    assert.equal(run(dir, "check-manifest").status, 0);
    for (const [before, after, message] of [
      ["SAMPLING", "WRONG", /namespace/i],
      ["excel/src/functions.html", "missing.html", /missing.html/i],
      ["</OfficeApp>", "</Broken>", /XML/i],
      ["0.1.0.0", "0.2.0.0", /version/i],
    ] as const) {
      await writeFile(join(dir, "manifest.xml"), manifest.replace(before, after));
      check("check-manifest", message);
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

await test("Given metadata, when registered, then the map has exactly its function ids", async () => {
  Object.assign(globalThis, { Office: { onReady: (): void => {} } });
  const { functions } = await import("../src/register.ts");
  const metadata = JSON.parse(await text("generated/functions.json")) as {
    functions: { id: string }[];
  };
  assert.deepEqual(Object.keys(functions).sort(), metadata.functions.map((f) => f.id).sort());
  assert.ok(Object.values(functions).every((fn) => typeof fn === "function"));
});
