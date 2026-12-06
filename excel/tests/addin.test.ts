import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { access, cp, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { SamplingError, STATUS } from "../../wasm/js/sampling.js";
import { call } from "../src/engine.ts";
const root = new URL("../", import.meta.url);
let ready: (() => Promise<void>) | undefined;
const text = async (path: string): Promise<string> => readFile(new URL(path, root), "utf8");
const run = (dir: string, ...args: string[]): ReturnType<typeof spawnSync> =>
  spawnSync(process.execPath, [join(dir, "tools/addin.mjs"), ...args], { encoding: "utf8" });
await test("Given JSDoc, when metadata is checked, then all 46 functions match", async () => {
  const result = run(root.pathname, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const metadata = JSON.parse(await text("generated/functions.json")) as { functions: unknown[] };
  assert.equal(metadata.functions.length, 46);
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
      ["ricemath</ProviderName>", "rice&math</ProviderName>", /XML/i],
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
  Object.assign(globalThis, {
    Office: {
      onReady: (callback: () => Promise<void>): void => {
        ready = callback;
      },
    },
  });
  const { functions } = await import("../src/register.ts");
  const metadata = JSON.parse(await text("generated/functions.json")) as {
    functions: { id: string }[];
  };
  assert.deepEqual(Object.keys(functions).sort(), metadata.functions.map((f) => f.id).sort());
  assert.ok(Object.values(functions).every((fn) => typeof fn === "function"));
});
await test(
  "Given wasm, when Office is ready, then all functions associate and errors map",
  {
    skip: !process.env.RICEMATH_SAMPLING_WASM,
  },
  async () => {
    const bytes = await readFile(String(process.env.RICEMATH_SAMPLING_WASM));
    const fetch = globalThis.fetch;
    const ids: string[] = [];
    class ExcelError extends Error {
      readonly code: string;
      constructor(code: string, message: string) {
        super(message);
        this.code = code;
      }
    }
    Object.assign(globalThis, {
      CustomFunctions: {
        associate: (id: string): void => {
          ids.push(id);
        },
        Error: ExcelError,
        ErrorCode: { invalidNumber: "NUM", notAvailable: "NA", invalidValue: "VALUE" },
      },
    });
    globalThis.fetch = (url): Promise<Response> => {
      assert.ok(url instanceof URL);
      assert.match(url.pathname, /\/src\/sampling\.wasm$/);
      return Promise.resolve(new Response(bytes));
    };
    try {
      assert.ok(ready);
      await ready();
      assert.equal(ids.length, 46);
      for (const [status, code] of [
        [STATUS.INVALID_INPUT, "NUM"],
        [STATUS.BAD_CALL, "VALUE"],
      ] as const)
        assert.throws(
          () =>
            call(() => {
              throw new SamplingError(status, "p", "bad input");
            }),
          { code },
        );
    } finally {
      globalThis.fetch = fetch;
    }
  },
);
await test("Given tsc, when built, then every required resource exists", async () => {
  const dir = await mkdtemp(join(tmpdir(), "sampling-build-"));
  try {
    const result = run(root.pathname, "build", dir);
    assert.equal(result.status, 0, String(result.stderr));
    for (const path of [
      "excel/src/register.js",
      "excel/src/engine.js",
      "excel/src/functions.js",
      "wasm/js/sampling.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "excel/manifest.xml",
    ])
      await access(join(dir, path));
    if (process.env.RICEMATH_SAMPLING_WASM) await access(join(dir, "excel/src/sampling.wasm"));
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
