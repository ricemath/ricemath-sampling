import { cp, mkdir, readFile, readdir, writeFile, access } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const root = fileURLToPath(new URL("../", import.meta.url));
const read = (path) => readFile(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: /boolean/.test(type) ? "boolean" : /string|Cell/.test(type) ? "any" : "number",
  dimensionality: /\[\]|Rows/.test(type) ? "matrix" : "scalar",
});
async function metadata(check) {
  const functions = [];
  for (const file of (await readdir(resolve(root, "src")))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = await read(`src/${file}`);
    const blocks = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\{]+)\{/g;
    for (const [, comment, name, signature, result] of source.matchAll(blocks)) {
      const lines = comment.split("\n").map((line) => line.replace(/^\s*\* ?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const description = lines.filter((line) => line && !line.startsWith("@")).join(" ");
      if (!description) fail(`${name}: missing description`);
      const parameters = signature
        .split(",")
        .filter((p) => p.trim())
        .map((param) => {
          const [key, type] = param
            .trim()
            .split(":")
            .map((s) => s.trim());
          const doc = lines
            .find((line) => line.startsWith(`@param ${key} `))
            ?.slice(key.length + 8)
            .trim();
          if (!doc) fail(`${name}: @param ${key} missing text`);
          return { name: key, description: doc, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${name}: duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  const output = JSON.stringify({ functions }, null, 2) + "\n";
  if (check) {
    const actual = (await read("generated/functions.json")).split("\n");
    const expected = output.split("\n");
    const line = expected.findIndex((value, i) => value !== actual[i]);
    if (line >= 0 || actual.length !== expected.length) {
      const index = line < 0 ? expected.length : line;
      const id = expected
        .slice(0, index + 1)
        .join("\n")
        .match(/"id": "([^"]+)"/g)
        ?.at(-1);
      fail(`${id ?? "functions.json"}: differs at line ${index + 1}`);
    }
  } else {
    await mkdir(resolve(root, "generated"), { recursive: true });
    await writeFile(resolve(root, "generated/functions.json"), output);
  }
}
function xmlElements(xml) {
  const stack = [],
    elements = [];
  const tokens = /<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<([^>]+)>|([^<]+)/g;
  let end = 0,
    roots = 0;
  for (const token of xml.matchAll(tokens)) {
    if (token.index !== end) fail("Invalid XML token");
    end = token.index + token[0].length;
    if (token[0].startsWith("<!") || token[0].startsWith("<?")) continue;
    if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token[0]))
      fail("Invalid XML entity");
    if (token[2] !== undefined) {
      if (!stack.length && token[2].trim()) fail("Invalid XML text");
      continue;
    }
    const tag = token[1];
    if (tag.startsWith("/")) {
      if (stack.pop() !== tag.slice(1).trim()) fail("Invalid XML closing tag");
    } else {
      const name = tag.match(/^[a-zA-Z_][\w:.-]*/)?.[0];
      if (!name) fail("Invalid XML name");
      const rest = tag.slice(name.length).replace(/\/$/, "");
      const attributes = [...rest.matchAll(/\s+([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(attributes).size !== attributes.length) fail("Invalid XML duplicate attribute");
      if (rest.replace(/\s+[\w:.-]+\s*=\s*(?:"[^"<>]*"|'[^'<>]*')/g, "").trim())
        fail("Invalid XML attributes");
      if (!stack.length) roots++;
      elements.push(token[0]);
      if (!tag.endsWith("/")) stack.push(name);
    }
  }
  if (end !== xml.length || stack.length || roots !== 1) fail("Invalid XML document");
  return elements;
}
const assets = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
  "excel/manifest.xml",
];
async function manifest() {
  const xml = await read("manifest.xml");
  const elements = xmlElements(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("Invalid manifest GUID");
  const version = JSON.parse(await read("package.json")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`))
    fail("Manifest Version differs from package.json");
  const namespace = xml.match(/<Namespace\s+resid="([^"]+)"\s*\/>/)?.[1];
  if (
    !namespace ||
    !elements.some((e) => e.includes(`id="${namespace}"`) && e.includes('DefaultValue="SAMPLING"'))
  )
    fail("Invalid namespace: expected SAMPLING");
  const resources = new Set(
    elements.flatMap((e) => [...e.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1])),
  );
  for (const [, id] of xml.matchAll(/\bresid="([^"]+)"/g))
    if (!resources.has(id)) fail(`Missing resource ${id}`);
  for (const [, url] of xml.matchAll(/(?:DefaultValue|SourceLocation)="(https?:[^\"]+)"/g)) {
    const path = new URL(url);
    const file = path.pathname.slice(1);
    if (path.origin !== "https://localhost:3000" || !assets.includes(file))
      fail(`Missing build resource ${url}`);
    await access(
      resolve(
        root,
        file === "excel/src/register.js" ? "src/register.ts" : file.replace(/^excel\//, ""),
      ),
    );
  }
}
async function build(out) {
  if (!out) fail("build requires an output directory");
  await manifest();
  const dest = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "tsconfig.json"), "--rootDir", resolve(root, ".."), "--outDir", dest],
    { stdio: "inherit" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) fail("TypeScript build failed");
  for (const file of [
    ...assets.filter((p) => !p.endsWith("register.js")),
    "wasm/js/sampling.js",
    "wasm/js/package.json",
    "excel/package.json",
  ]) {
    const target = resolve(dest, file);
    await mkdir(dirname(target), { recursive: true });
    await cp(resolve(root, "..", file), target);
  }
  const wasm = resolve(root, "../target/wasm/sampling.wasm");
  try {
    await access(wasm);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
    console.log("SKIPPED: sampling.wasm is not built");
    return;
  }
  await cp(wasm, resolve(dest, "excel/src/sampling.wasm"));
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json") await metadata(argument === "--check");
  else if (command === "check-manifest") await manifest();
  else if (command === "build") await build(argument);
  else fail("Expected functions-json [--check], check-manifest or build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
