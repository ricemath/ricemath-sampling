import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  mkdtempSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
  symlinkSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const gate = readFileSync(
  new URL("../../tools/gate.sh", import.meta.url),
  "utf8",
);
const tools =
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(
    " ",
  );
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];

test("the declared Rust toolchain provisions every gate target", () => {
  // Given a fresh checkout, when rustup loads the toolchain, then all gate targets are requested.
  const toolchain = readFileSync(
    new URL("../../rust-toolchain.toml", import.meta.url),
    "utf8",
  );
  const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m);
  assert.ok(declared, "rust-toolchain.toml must declare the gate targets");
  const names = [...declared[1].matchAll(/"([^"]+)"/g)].map(
    (match) => match[1],
  );
  for (const target of targets) {
    assert.ok(names.includes(target), `toolchain must provision ${target}`);
  }
});

function run({
  missingTool,
  missingTarget,
  rustupFails,
  missingModule,
  component,
  workflow,
  missingPackage,
} = {}) {
  const root = mkdtempSync(join(tmpdir(), "sampling-gate-"));
  try {
    const bin = join(root, "bin");
    const prefix = join(root, "js-tools");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    mkdirSync(join(root, ".github", "workflows"), { recursive: true });
    writeFileSync(join(root, "tools", "gate.sh"), gate);
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    for (const name of [...tools, "eslint", "prettier"]) {
      if (name === missingTool) continue;
      let body = "exit 0";
      if (name === "cargo")
        body = `case "$*" in
"fmt --version") exit ${component === "rustfmt" ? 1 : 0} ;;
"clippy --version") exit ${component === "clippy" ? 1 : 0} ;;
*) echo 'unexpected cargo invocation' >&2; exit 73 ;;
esac`;
      if (name === "rustup")
        body = rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((t) => t !== missingTarget).join(" ")}`;
      if (name === "perl" && missingModule)
        body = `case "$*" in *"-M${missingModule}"*) exit 1;; esac`;
      if (name === "python3" && missingModule === "pytest") body = "exit 1";
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== missingPackage)
        mkdirSync(join(prefix, "node_modules", name), { recursive: true });
    }
    if (workflow !== undefined)
      writeFileSync(join(root, ".github", "workflows", "ci.yml"), workflow);
    return spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: root,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: prefix },
      encoding: "utf8",
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function rejects(options, message) {
  const result = run(options);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR:/);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

for (const name of [...tools, "eslint", "prettier"]) {
  test(`missing tool ${name} fails before builds`, () =>
    rejects({ missingTool: name }, `required tool ${name} is not installed`));
}
for (const name of targets) {
  test(`missing target ${name} fails before builds`, () =>
    rejects(
      { missingTarget: name },
      `required Rust target ${name} is not installed (rustup target add ${name})`,
    ));
}
test("rustup failure is explicit", () =>
  rejects({ rustupFails: true }, "cannot list installed Rust targets"));
for (const name of ["FFI::Platypus", "Test2::V0", "pytest"]) {
  test(`missing module ${name} fails before builds`, () =>
    rejects(
      { missingModule: name },
      `required ${name === "pytest" ? "Python" : "Perl"} module ${name} is missing`,
    ));
}
for (const name of ["@types/node", "typescript-eslint"]) {
  test(`missing Office.js package ${name} fails`, () =>
    rejects(
      { missingPackage: name },
      `required JavaScript package ${name} is missing`,
    ));
}
for (const name of ["rustfmt", "clippy"]) {
  test(`missing Rust component ${name} fails`, () =>
    rejects(
      { component: name },
      `required Rust component ${name} is not installed`,
    ));
}
for (const action of [
  "actions/checkout@v4",
  `actions/checkout@${"a".repeat(39)} # v4`,
  `actions/checkout@${"a".repeat(41)} # v4`,
  `actions/checkout@${"z".repeat(40)} # v4`,
  `actions/checkout@${"a".repeat(40)}`,
]) {
  test(`invalid workflow action ${action} fails`, () =>
    rejects(
      { workflow: `steps:\n  - uses: ${action}\n` },
      "workflow action must be pinned by full commit hash",
    ));
}
for (const workflow of [
  undefined,
  "steps:\n  - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4\n",
  `steps:\n  - uses: owner/repo/sub/action@${"A".repeat(40)} # v1`,
]) {
  test(`workflow validation accepts ${workflow ? "a full commit hash" : "no workflows"}`, () => {
    const result = run({ workflow });
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(
      result.stdout,
      /workflow actions are pinned by full commit hash/,
    );
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}
test("only repository-file guards retain skip paths", () => {
  for (const line of gate
    .split("\n")
    .filter((line) => line.includes("SKIPPED"))) {
    assert.match(
      line,
      /SKIPPED: (no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/,
    );
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|xll_ready|CGO_ENABLED=0 go test/);
});

test("gate shell syntax is valid", () => {
  const result = spawnSync("/bin/bash", ["-n"], {
    input: gate,
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
});

for (const status of [0, 17]) {
  test(`Wine receives a Windows DLL path and preserves exit status ${status}`, () => {
    const root = mkdtempSync(join(tmpdir(), "sampling-wine-"));
    try {
      const command = gate
        .split("\n")
        .find((line) => line.includes(" wine target/xll/harness.exe "));
      assert.ok(command, "the Wine harness must run unconditionally");
      writeFileSync(
        join(root, "wine"),
        `#!/bin/bash
[[ "$1" == target/xll/harness.exe ]] || exit 71
[[ "$2" == 'target\\xll\\ricemath_sampling.xll' ]] || exit 72
[[ "$3" == target/xll/fixture_results.tsv && "$4" == tests/fixtures ]] || exit 74
printf '%s\\n' "$2"
exit ${status}
`,
        { mode: 0o755 },
      );
      const result = spawnSync("/bin/bash", ["-ec", command], {
        cwd: root,
        env: { PATH: root },
        encoding: "utf8",
        timeout: 1000,
      });
      assert.equal(result.status, status, result.stdout + result.stderr);
      assert.equal(result.stdout.trim(), "target\\xll\\ricemath_sampling.xll");
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test("XLL links the GCC runtime statically for Wine and Excel", () => {
  const root = mkdtempSync(join(tmpdir(), "sampling-xll-link-"));
  try {
    const commands = gate
      .split("\n")
      .filter((line) => line.startsWith('"$XLL_CC" '));
    assert.equal(commands.length, 2, "build both the XLL and its harness");
    writeFileSync(
      join(root, "linker"),
      `#!/bin/bash
for arg in "$@"; do
  if [[ "$arg" == -static-libgcc ]]; then exit 0; fi
done
echo 'GCC runtime would require an external DLL' >&2
exit 72
`,
      { mode: 0o755 },
    );
    for (const command of commands) {
      const result = spawnSync("/bin/bash", ["-ec", command], {
        cwd: root,
        env: {
          XLL_CC: join(root, "linker"),
          XLL_FLAGS: "",
          XLL_TARGET: targets[2],
          NATIVE: "-lkernel32",
        },
        encoding: "utf8",
        timeout: 1000,
      });
      assert.equal(result.status, 0, result.stdout + result.stderr);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
