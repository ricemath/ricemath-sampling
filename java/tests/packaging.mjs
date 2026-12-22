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
