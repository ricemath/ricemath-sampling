import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const helpers = gate.slice(gate.indexOf("fail()"), gate.indexOf("# Check all"));
const start = gate.indexOf('step "ARM64 SIMD: required tools and target"');
assert.ok(start >= 0, "ARM64 prerequisites must be mandatory");
const checks = gate.slice(
  start,
  gate.indexOf(
    'step "ARM64 SIMD: clippy and batch equality under NEON"',
    start,
  ),
);

function run(missing = "", staticOnly = false) {
  return spawnSync(
    "/bin/bash",
    [
      "-c",
      `set -euo pipefail
step() { :; }
command() {
  if [[ "$2" == qemu-aarch64 ]]; then
    [[ "$MISSING" != emulator && "$STATIC_ONLY" == false ]]
  elif [[ "$2" == qemu-aarch64-static ]]; then
    [[ "$MISSING" != emulator && "$STATIC_ONLY" == true ]]
  else
    [[ "$2" != "$MISSING" ]]
  fi
}
rustup() {
  if [[ "$MISSING" != target ]]; then echo aarch64-unknown-linux-gnu; fi
}
${helpers}
${checks}
printf '%s\\n' "$QEMU_AARCH64"`,
    ],
    {
      env: { MISSING: missing, STATIC_ONLY: String(staticOnly) },
      encoding: "utf8",
      timeout: 1000,
    },
  );
}

for (const [missing, name] of [
  ["emulator", "qemu-aarch64"],
  ["aarch64-linux-gnu-gcc", "aarch64-linux-gnu-gcc"],
  ["target", "aarch64-unknown-linux-gnu"],
]) {
  test(`missing ${name} fails the ARM64 gate`, () => {
    // Given a missing prerequisite, when checks run, then the gate fails and names it.
    const result = run(missing);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(name), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}

for (const staticOnly of [false, true]) {
  test(`ARM64 prerequisites accept ${staticOnly ? "static" : "dynamic"} QEMU`, () => {
    // Given either emulator, when prerequisites exist, then the selected runner is usable.
    const result = run("", staticOnly);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(
      result.stdout.trim(),
      staticOnly ? "qemu-aarch64-static" : "qemu-aarch64",
    );
  });
}
