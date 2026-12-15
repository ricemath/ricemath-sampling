import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sampling.js";
import { setEngine } from "../src/engine.ts";
import { line } from "./page_eval.ts";

const document = new URL("../../docs/excel.md", import.meta.url);

await test("Given each example block of the page, when its formula runs, then the result equals the page", async (): Promise<void> => {
  const path = process.env.RICEMATH_SAMPLING_WASM;
  assert.ok(path, "RICEMATH_SAMPLING_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  const text = await readFile(document, "utf8");
  const blocks = [...text.matchAll(/<!-- page-example -->\n```text\n(.*)\n```/g)];
  assert.ok(blocks.length >= 27, "every function has an example block");
  for (const block of blocks) {
    const shown = block[1] ?? "";
    const formula = shown.split(" | ")[0] ?? "";
    assert.equal(line(formula), shown, formula);
  }
});

await test("Given a changed example result, when compared, then the check fails", async (): Promise<void> => {
  const path = process.env.RICEMATH_SAMPLING_WASM;
  assert.ok(path, "RICEMATH_SAMPLING_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  assert.notEqual(line("=SAMPLING.EXPONENTIAL(2,A1:H8)"), "=SAMPLING.EXPONENTIAL(2,A1:H8) | 0");
});
