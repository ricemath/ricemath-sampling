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
  "c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran gnat gnatcheck gnatformat gnatprove gprbuild gprls go dotnet java javac javadoc gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove pyright python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(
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
      if (name === "pyright") body = "echo pyright 1.1.414";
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

const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';
const citation = readFileSync(
  new URL("../../CITATION.cff", import.meta.url),
  "utf8",
);

function releaseCheck(cff, zenodo) {
  const start = gate.indexOf(`${releaseStep}\n`);
  assert.notEqual(start, -1, "the gate must validate release files");
  const end = gate.indexOf("\nCHECK", start);
  assert.notEqual(end, -1, "the release check must be a Python heredoc");
  const root = mkdtempSync(join(tmpdir(), "sampling-release-"));
  try {
    writeFileSync(join(root, "CITATION.cff"), cff);
    writeFileSync(join(root, ".zenodo.json"), zenodo);
    return spawnSync(
      "/bin/bash",
      ["-ec", gate.slice(start + releaseStep.length, end + 6)],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 1000,
      },
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("release files pass with empty owner fields", () => {
  // Given the release files, when the gate checks them, then empty owner fields pass.
  const zenodo = readFileSync(
    new URL("../../.zenodo.json", import.meta.url),
    "utf8",
  );
  const result = releaseCheck(citation, zenodo);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(JSON.parse(zenodo).title, "ricemath-sampling");
});

for (const field of ["doi", "date-released", "orcid"]) {
  test(`filled CITATION.cff ${field} fails the release check`, () => {
    // Given a filled owner field, when the gate checks the copy, then it fails.
    const zenodo = readFileSync(
      new URL("../../.zenodo.json", import.meta.url),
      "utf8",
    );
    const result = releaseCheck(`${citation}\n${field}: "filled"\n`, zenodo);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, new RegExp(field));
  });
}

for (const field of ["doi", "publication_date", "orcid", "title", "license"]) {
  test(`invalid .zenodo.json ${field} fails the release check`, () => {
    const zenodo = JSON.parse(
      readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
    );
    if (field === "orcid") zenodo.creators[0].orcid = "filled";
    else zenodo[field] = "filled";
    const result = releaseCheck(citation, JSON.stringify(zenodo));
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, new RegExp(field));
  });
}

test("CI runs the gate in the shared image on pushes and pull requests", () => {
  // Given the CI workflow, when read, then both events run setup, tests and the gate in order.
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  const actions = workflow.split("\n").filter((line) => line.includes("uses:"));
  assert.equal(actions.length, 1);
  for (const action of actions)
    assert.match(action, /uses: actions\/[\w-]+@[a-f0-9]{40} # v\S+$/);
  assert.doesNotMatch(workflow, /dtolnay|setup-node|setup-go|rustup|apt-get/);
  const commands = [
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ];
  let previous = -1;
  for (const command of commands) {
    const position = workflow.indexOf(command);
    assert.ok(position > previous, `${command} must run in order`);
    previous = position;
  }
});

function ciWorkflow() {
  return readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
}

test("the job uses the image by its sha256 digest", () => {
  // Given the CI workflow, when read, then the gate job runs in the pinned image digest.
  assert.match(
    ciWorkflow(),
    /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9$/m,
  );
});

test("a container image without a digest fails the image check", () => {
  // Given an image tag instead of a digest, when checked, then it fails.
  const w = ciWorkflow().replace(
    /ricemath-gate@sha256:[a-f0-9]{64}/,
    "ricemath-gate:latest",
  );
  assert.notEqual(w, ciWorkflow());
  assert.doesNotMatch(w, /ricemath-gate@sha256:[a-f0-9]{64}$/m);
});

test("the checkout has fetch-depth 0", () => {
  // Given the checkout step, when read, then it fetches the full history.
  assert.match(
    ciWorkflow(),
    /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/,
  );
});

test("a shallow checkout fails the fetch-depth check", () => {
  // Given a checkout without fetch-depth 0, when checked, then the check fails.
  const w = ciWorkflow().replace("          fetch-depth: 0\n", "");
  assert.notEqual(w, ciWorkflow());
  assert.doesNotMatch(w, /fetch-depth: 0/);
});

test("the safe.directory line is there", () => {
  // Given the workflow, when read, then the workspace is marked safe for git.
  assert.match(
    ciWorkflow(),
    /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/,
  );
});

test("gate-setup.sh installs no tool", () => {
  // Given gate-setup.sh, when read, then it has no tool or language installation and only fetches crates.
  const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
  assert.doesNotMatch(
    setup,
    /apt-get|\binstall\b|\bnpm\b|\bpip\b|rustup|\bcurl\b|cmake|\balr\b|\bgo install\b|\bcargo install\b/,
  );
  assert.match(setup, /cargo fetch --locked --manifest-path/);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  const result = spawnSync("/bin/bash", ["-n"], {
    input: setup,
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
});

test("explicit empty citation fields and a nested creator orcid pass", () => {
  const zenodo = readFileSync(
    new URL("../../.zenodo.json", import.meta.url),
    "utf8",
  );
  const result = releaseCheck(
    `${citation.replace("    given-names:", '    orcid: ""\n    given-names:')}\ndoi: ""\ndate-released: ""\n`,
    zenodo,
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("a filled nested citation orcid fails", () => {
  const zenodo = readFileSync(
    new URL("../../.zenodo.json", import.meta.url),
    "utf8",
  );
  const result = releaseCheck(
    citation.replace(
      "    given-names:",
      '    orcid: "filled"\n    given-names:',
    ),
    zenodo,
  );
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /orcid/);
});

test("malformed Zenodo JSON fails", () => {
  assert.notEqual(releaseCheck(citation, "{").status, 0);
});

const packageStep = 'step "crates.io package: file list and size"';
const repository = new URL("../..", import.meta.url).pathname;
const cargoPath = `${process.env.HOME}/.cargo/bin:${process.env.PATH}`;

function packageCheck(list, status = 0, cwd = undefined) {
  const start = gate.indexOf(`${packageStep}\n`);
  assert.notEqual(start, -1, "the gate must check the crates.io package");
  const end = gate.indexOf("\nCHECK", start);
  assert.notEqual(end, -1, "the package check must be a Python heredoc");
  const root = mkdtempSync(join(tmpdir(), "sampling-package-"));
  try {
    writeFileSync(join(root, "list.txt"), list.join("\n") + "\n");
    writeFileSync(
      join(root, "cargo"),
      `#!/bin/bash\ncat '${join(root, "list.txt")}'\nexit ${status}\n`,
      { mode: 0o755 },
    );
    return spawnSync(
      "/bin/bash",
      ["-ec", gate.slice(start + packageStep.length, end + 6)],
      {
        cwd: cwd ?? root,
        encoding: "utf8",
        env: { ...process.env, PATH: `${root}:${process.env.PATH}` },
        timeout: 5000,
      },
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function repositoryList() {
  const result = spawnSync(
    "cargo",
    ["package", "--list", "--allow-dirty", "--offline"],
    { cwd: repository, encoding: "utf8", env: { ...process.env, PATH: cargoPath } },
  );
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split("\n").filter(Boolean);
}

test("the crates.io package list of this repository passes", () => {
  // Given the package list of this repository, when the gate checks it, then it passes.
  const list = repositoryList();
  const result = packageCheck(list, 0, repository);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, new RegExp(`${list.length} files, archive \\d+ bytes`));
});

test("an extra package path fails and is named", () => {
  // Given a list with tools/gate.sh, when the gate checks it, then it fails and names the path.
  const result = packageCheck([...repositoryList(), "tools/gate.sh"]);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /not allowed: tools\/gate\.sh/);
});

test("a package without LICENSE-MIT fails", () => {
  // Given a list without LICENSE-MIT, when the gate checks it, then it fails.
  const list = repositoryList().filter((path) => path !== "LICENSE-MIT");
  const result = packageCheck(list);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /missing: LICENSE-MIT/);
});

test("a failing cargo package fails the step", () => {
  // Given a cargo stub that exits 1, when the gate checks the package, then it fails.
  const result = packageCheck(["Cargo.toml"], 1);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /cargo package --list failed/);
});

function releaseWorkflowCheck(workflow) {
  // The release workflow uses trusted publishing: no stored token, and the check job runs no gate.
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.equal((workflow.match(/^on:/gm) ?? []).length, 1);
  assert.doesNotMatch(workflow, /pull_request|schedule/);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  const publish = workflow.indexOf("\n  publish-crate:\n");
  assert.notEqual(publish, -1);
  const check = workflow.slice(0, publish);
  const job = workflow.slice(publish);
  assert.doesNotMatch(check, /id-token/);
  assert.equal((job.match(/id-token: write/g) ?? []).length, 1);
  assert.match(job, /needs: check/);
  assert.match(job, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(job, /environment: crates-io/);
  assert.match(job, /permissions:\n      contents: read\n      id-token: write\n      attestations: write\n    steps:/);
  for (const line of workflow.split("\n").filter((l) => l.includes("uses:")))
    assert.match(line, /uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # \S+$/);
  assert.match(
    job,
    /      - run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/,
  );
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /run: cargo package --locked/);
  assert.doesNotMatch(workflow, /tools\/gate\.sh/);
}

const releaseText = () => readFileSync(new URL("./release.yml", import.meta.url), "utf8");

test("the release workflow publishes by tag with trusted publishing", () => {
  // Given release.yml, when read, then it uses OIDC trusted publishing and no stored token.
  releaseWorkflowCheck(releaseText());
});

test("the release workflow check fails when a secret is in the job env", () => {
  // Given a copy with a stored token in the job env, when checked, then it fails.
  const w = releaseText().replace(
    "    environment: crates-io\n",
    "    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
  );
  assert.notEqual(w, releaseText());
  assert.throws(() => releaseWorkflowCheck(w));
});

test("the release workflow check fails when a second step has a secret", () => {
  // Given a copy with a stored token in a second step, when checked, then it fails.
  const w = `${releaseText().trimEnd()}\n      - run: echo\n        env:\n          CARGO_REGISTRY_TOKEN: \${{ secrets.CARGO_REGISTRY_TOKEN }}\n`;
  assert.throws(() => releaseWorkflowCheck(w));
});

test("the release workflow check fails when the publish token is a stored secret", () => {
  // Given the publish step with a secrets token, when checked, then it fails.
  const w = releaseText().replace(
    "${{ steps.auth.outputs.token }}",
    "${{ secrets.CARGO_REGISTRY_TOKEN }}",
  );
  assert.notEqual(w, releaseText());
  assert.throws(() => releaseWorkflowCheck(w));
});

test("the release workflow check fails when id-token is in the check job", () => {
  // Given id-token write moved to the check job, when checked, then it fails.
  const w = releaseText().replace(
    "  check:\n    runs-on: ubuntu-24.04\n",
    "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
  );
  assert.notEqual(w, releaseText());
  assert.throws(() => releaseWorkflowCheck(w));
});

test("the release workflow check fails when the crates-io environment is removed", () => {
  // Given a copy without the crates-io environment, when checked, then it fails.
  const w = releaseText().replace("    environment: crates-io\n", "");
  assert.notEqual(w, releaseText());
  assert.throws(() => releaseWorkflowCheck(w));
});
