import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

test("only version tags publish with pinned actions after every jar replay", () => {
  // Given the workflow, when inspected, then publication is tag-only and all runners test the jar.
  const workflow = read("../../.github/workflows/maven.yml");
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  const publish = workflow.slice(workflow.indexOf("\n  publish:"));
  assert.match(publish, /needs: replay/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /MAVEN_CENTRAL_USERNAME/);
  assert.match(publish, /GPG_PRIVATE_KEY/);
  assert.match(publish, /already on Maven Central/);
  assert.match(publish, /central:publish/);
  const c = read("../../.github/workflows/c-release.yml");
  for (const [, target, os] of c.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)) {
    assert.ok(workflow.includes(`target: ${target}\n            os: ${os}`), target);
  }
  for (const line of workflow.split("\n").filter((line) => line.includes("uses:"))) {
    assert.match(line, /uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # \S+/);
    assert.doesNotMatch(line, /uses: ricemath\//);
  }
  assert.match(workflow, /pattern: java-native-\*/);
  assert.match(workflow, /java\/test-jar.sh/);
});

test("gate validates Maven metadata and runs the jar without a library override", () => {
  const gate = read("../../tools/gate.sh");
  assert.match(gate, /python3 -I java\/check_pom.py/);
  assert.match(gate, /bash java\/test-jar.sh/);
});

test("Maven metadata rejects malformed XML, version drift and incomplete Central fields", async () => {
  // Given damaged metadata, when the offline validator reads it, then it reports the field.
  const { mkdtempSync, writeFileSync, rmSync } = await import("node:fs");
  const { tmpdir } = await import("node:os");
  const { join } = await import("node:path");
  const { spawnSync } = await import("node:child_process");
  const dir = mkdtempSync(join(tmpdir(), "sampling-pom-"));
  const source = read("../pom.xml");
  try {
    for (const [old, replacement, error] of [
      ["<version>0.1.2</version>", "<version>0.0.0</version>", /version/],
      ["<name>RiceMath Sampling</name>", "", /name/],
      ["<name>MIT</name>", "<name>Other</name>", /licenses/],
      ["<developer><name>Kevin J. Rice</name>", "<developer><name></name>", /developers/],
      ["<scm>", "<invalid>", /mismatched tag/],
      ["<build>", "<dependencies><dependency/></dependencies><build>", /dependency/],
    ]) {
      const pom = join(dir, "pom.xml");
      assert.ok(source.includes(old));
      writeFileSync(pom, source.replace(old, replacement));
      const result = spawnSync("python3", ["-I", "java/check_pom.py", pom], {
        encoding: "utf8", timeout: 1000,
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, error);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("Maven metadata reports a missing Cargo version without a traceback", async () => {
  // Given no Cargo version, when validation runs, then it names the missing field.
  const { mkdtempSync, writeFileSync, rmSync } = await import("node:fs");
  const { tmpdir } = await import("node:os");
  const { join } = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const { spawnSync } = await import("node:child_process");
  const dir = mkdtempSync(join(tmpdir(), "sampling-cargo-version-"));
  try {
    writeFileSync(join(dir, "Cargo.toml"), "[package]\n");
    const checker = fileURLToPath(new URL("../check_pom.py", import.meta.url));
    const pom = fileURLToPath(new URL("../pom.xml", import.meta.url));
    const result = spawnSync("python3", ["-I", checker, pom], {
      cwd: dir, encoding: "utf8", timeout: 1000,
    });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /Cargo.toml.*version/);
    assert.doesNotMatch(result.stderr, /Traceback/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("Central version probe skips existing releases and fails closed on HTTP errors", async () => {
  // Given Central responses, when the probe runs, then only a missing version permits publishing.
  const { mkdtempSync, readFileSync: readFile, rmSync } = await import("node:fs");
  const { tmpdir } = await import("node:os");
  const { join } = await import("node:path");
  const { spawnSync } = await import("node:child_process");
  const workflow = read("../../.github/workflows/maven.yml");
  const script = workflow.match(/python3 - <<'PY'\n([\s\S]*?)\n          PY/)[1]
    .replace(/^ {10}/gm, "");
  const version = read("../pom.xml").match(/<version>([^<]+)<\/version>/)[1];
  const dir = mkdtempSync(join(tmpdir(), "sampling-central-"));
  try {
    for (const [status, tag, outcome] of [
      [200, `v${version}`, "false"], [404, `v${version}`, "true"],
      [503, `v${version}`, null], [200, "v0.0.0", null],
    ]) {
      const output = join(dir, `output-${status}-${tag}`);
      const stub = `import contextlib, urllib.request, urllib.error

def response(*args, **kwargs):
    if ${status} != 200:
        raise urllib.error.HTTPError('mock', ${status}, 'mock response', None, None)
    return contextlib.nullcontext()
urllib.request.urlopen = response
`;
      const result = spawnSync("python3", ["-I", "-c", stub + script], {
        encoding: "utf8", timeout: 1000,
        env: { ...process.env, GITHUB_REF_NAME: tag, GITHUB_OUTPUT: output },
      });
      if (outcome === null) assert.notEqual(result.status, 0);
      else {
        assert.equal(result.status, 0, result.stderr);
        assert.equal(readFile(output, "utf8"), `publish=${outcome}\n`);
        if (status === 200) assert.match(result.stdout, /already on Maven Central/);
      }
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("publication names each missing secret before invoking GPG or Maven", async () => {
  // Given an absent credential, when publication starts, then it stops with its name.
  const { spawnSync } = await import("node:child_process");
  const workflow = read("../../.github/workflows/maven.yml");
  const start = workflow.indexOf("          for name in MAVEN_CENTRAL_USERNAME");
  const end = workflow.indexOf("          export GNUPGHOME", start);
  assert.ok(start > 0 && end > start);
  const script = workflow.slice(start, end);
  const names = ["MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD", "GPG_PRIVATE_KEY", "MAVEN_GPG_PASSPHRASE"];
  for (const name of names) {
    const env = Object.fromEntries(names.map((key) => [key, "test-placeholder"]));
    env[name] = "";
    const result = spawnSync("bash", ["-euc", script], {
      env, encoding: "utf8", timeout: 1000,
    });
    assert.equal(result.status, 1);
    assert.ok(result.stderr.includes(`secret ${name} is not set`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /test-placeholder/);
  }
});


test("Java packaging checks for the jar tool before building", async () => {
  // Given no jar executable, when the Java stage starts, then it names the missing tool.
  const { spawnSync } = await import("node:child_process");
  const gate = read("../../tools/gate.sh");
  const stage = gate.slice(gate.indexOf('step "Java:'));
  assert.match(stage, /^step [^\n]+\nrequire_tool jar\n/);
  const helpers = gate.slice(gate.indexOf("fail()"), gate.indexOf("require_target()"));
  const result = spawnSync("/bin/bash", ["-ec", helpers + "\nrequire_tool jar"], {
    env: { PATH: "/nonexistent" }, encoding: "utf8", timeout: 1000,
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required tool jar is not installed/);
});
