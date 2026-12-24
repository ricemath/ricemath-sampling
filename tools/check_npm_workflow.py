"""Check .github/workflows/npm.yml with plain text rules (standard library only).

The workflow publishes @ricemath/sampling to npm. It must publish only on a tag npm-v<version>
from the environment npm. A manual run (workflow_dispatch) must only do a dry run. The rules:
the tag pattern is npm-v*; every npm publish without --dry-run sits in a job that runs only on
a npm-v tag and uses environment npm; a step checks the tag against the package version; every
uses: line is pinned by a 40-hex commit sha with a version comment; the build of
ricemath-sampling-capi comes before the first step that runs a wasm/tests file.
Run with --self-test to check that each rule rejects a bad file.

Usage: python3 -I tools/check_npm_workflow.py [FILE]
"""

import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/npm.yml")
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_PATTERN = re.compile(r"^    tags: \[\s*['\"]?npm-v\*['\"]?\s*\]\s*$")
TAG_LINE = re.compile(r"^\s*tags:")
TAG_IF = re.compile(r"github\.ref_type == 'tag'")
NPM_TAG_IF = re.compile(r"startsWith\(github\.ref_name, 'npm-v'\)")
ENVIRONMENT = re.compile(r"^    environment: npm\s*$", re.MULTILINE)
JOB_IF = re.compile(r"^    if:(.*)$", re.MULTILINE)
VERSION_CHECK = "npm-v$version"
STEP_NAME = re.compile(r"^\s*(?:-\s+)?name:\s*(.+?)\s*$")
CAPI_BUILD = re.compile(r"cargo build\b.*ricemath-sampling-capi")
WASM_TEST = re.compile(r"wasm/tests/\S+\.mjs")

Job = tuple[str, int, list[str]]


def split_jobs(lines: list[str]) -> list[Job]:
    """Return a list of (job name, index of the job line, lines of the job)."""
    jobs: list[Job] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            jobs.append((match.group(1), index, []))
        elif jobs:
            jobs[-1][2].append(line)
    return jobs


def check_tags(lines: list[str], path: str) -> list[str]:
    """Check the tag pattern of on.push and the tag/version check."""
    errors: list[str] = []
    tag_lines = [i for i, line in enumerate(lines) if TAG_LINE.match(line)]
    if not tag_lines:
        errors.append(f"{path}: on.push needs a tags line with the pattern npm-v*")
    errors.extend(
        f"{path}:{i + 1}: the tag pattern must be npm-v* only"
        for i in tag_lines
        if not TAG_PATTERN.match(lines[i])
    )
    if not any(VERSION_CHECK in line for line in lines):
        errors.append(
            f"{path}: missing the tag/version check (the tag must be npm-v + the version "
            "of wasm/js/package.json)"
        )
    return errors


def publish_problems(
    path: str, job_name: str, line_no: int, *, gated: bool, env_ok: bool
) -> list[str]:
    """Return the problems of one npm publish line: not gated, or no environment npm."""
    dispatch_text = (
        f"{path}:{line_no}: npm publish without --dry-run can run on "
        f"workflow_dispatch (job {job_name} must run only on a npm-v tag)"
    )
    env_text = f"{path}:{line_no}: the publish in job {job_name} has no environment: npm"
    candidates = [(not gated, dispatch_text), (not env_ok, env_text)]
    return [message for failed, message in candidates if failed]


def job_errors(job: Job, path: str) -> list[str]:
    """Return the errors for one job: publish gating and environment for each real publish."""
    job_name, start, body = job
    job_text = "\n".join(body)
    match = JOB_IF.search(job_text)
    job_if = match.group(1) if match else ""
    gated = bool(TAG_IF.search(job_if) and NPM_TAG_IF.search(job_if))
    env_ok = bool(ENVIRONMENT.search(job_text))
    publish_lines = [
        start + offset + 2
        for offset, line in enumerate(body)
        if PUBLISH.search(line) and "--dry-run" not in line
    ]
    return [
        problem
        for line_no in publish_lines
        for problem in publish_problems(
            path, job_name, line_no, gated=gated, env_ok=env_ok
        )
    ]


def check_jobs(lines: list[str], path: str) -> list[str]:
    """Check that every npm publish without --dry-run is gated and has environment npm."""
    return [
        error for job in split_jobs(lines) for error in job_errors(job, path)
    ]


def check_pins(lines: list[str], path: str) -> list[str]:
    """Check that every uses: line is pinned by a 40-hex commit sha."""
    return [
        f"{path}:{i + 1}: action must be pinned by a 40-character commit sha "
        "with a version comment"
        for i, line in enumerate(lines)
        if USES.match(line) and not PIN.match(line)
    ]


def step_name(lines: list[str], index: int) -> str:
    """Return the name of the nearest step (a '- name:' line) at or above index."""
    for i in range(index, -1, -1):
        match = STEP_NAME.match(lines[i])
        if match:
            return match.group(1)
    return "(unnamed step)"


def check_build_order(lines: list[str], path: str) -> list[str]:
    """Check that the C library build comes before the first step that runs a wasm/tests file."""
    replay = next((i for i, line in enumerate(lines) if WASM_TEST.search(line)), None)
    if replay is None:
        return []
    build = next((i for i, line in enumerate(lines) if CAPI_BUILD.search(line)), None)
    if build is not None and build < replay:
        return []
    name = step_name(lines, replay)
    return [
        f"{path}:{replay + 1}: the build of ricemath-sampling-capi must come before the "
        f"step '{name}' that runs a wasm/tests file"
    ]


def check(text: str, path: str = "npm.yml") -> list[str]:
    """Return a list of 'path:line: message' errors for the workflow text."""
    lines = text.split("\n")
    return (
        check_tags(lines, path)
        + check_jobs(lines, path)
        + check_pins(lines, path)
        + check_build_order(lines, path)
    )


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        run: |
          if [ "$GITHUB_REF_NAME" != "npm-v$version" ]; then exit 1; fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
"""

GATED_JOB = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"


def self_test_cases() -> list[tuple[str, str, str | None]]:
    """Return (name, workflow text, expected error text or None for a good file)."""
    ungated = GOOD.replace(GATED_JOB, "    if: always()", 1).replace(
        "    environment: npm\n", "", 1
    )
    build_step = "\n".join(
        [
            "      - name: Build the C API library",
            "        run: cargo build --locked --release -p ricemath-sampling-capi",
            "",
        ]
    )
    replay_step = "\n".join(
        [
            "      - name: Replay the recorded results",
            "        run: node wasm/tests/replay.mjs wasm/js/sampling.wasm out.tsv",
            "",
        ]
    )
    replay_first = GOOD.replace(
        "      - name: Dry run\n", replay_step + build_step + "      - name: Dry run\n", 1
    )
    build_first = GOOD.replace(
        "      - name: Dry run\n", build_step + replay_step + "      - name: Dry run\n", 1
    )
    return [
        ("build after replay", replay_first, "before the step 'Replay the recorded results'"),
        ("build before replay", build_first, None),
        ("good file passes", GOOD, None),
        ("publish on dispatch", ungated, "npm publish without --dry-run"),
        (
            "no environment",
            GOOD.replace("    environment: npm\n", "", 1),
            "has no environment: npm",
        ),
        (
            "wrong tag pattern",
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern must be npm-v* only",
        ),
        (
            "no tag version check",
            GOOD.replace('"npm-v$version"', '"v"'),
            "missing the tag/version check",
        ),
        (
            "unpinned action",
            GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                "actions/checkout@v4",
            ),
            "pinned by a 40-character commit sha",
        ),
    ]


def self_test() -> int:
    """Check that the good file passes and that each bad file fails with its rule."""
    failed: list[str] = []
    for name, text, expect in self_test_cases():
        errors = check(text, "self-test")
        if expect is None and errors:
            failed.append(f"{name}: unexpected errors {errors}")
        elif expect is not None and not any(expect in error for error in errors):
            failed.append(f"{name}: expected an error with '{expect}', got {errors}")
    for message in failed:
        print(f"check_npm_workflow self-test: {message}", file=sys.stderr)
    if failed:
        return 1
    print("check_npm_workflow self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named on the command line, or run the self-test."""
    if argv[1:2] == ["--self-test"]:
        return self_test()
    path = pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOW
    errors = check(path.read_text(), str(path))
    for error in errors:
        print(f"check_npm_workflow: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
