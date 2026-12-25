"""Check .github/workflows/wheels.yml with plain text rules (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels), the id-token permission only on
publish, the version check before the upload, and a 40-hex commit pin with a version
comment on every uses: line. Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys
import tempfile

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
ML = re.MULTILINE
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"
Jobs = list[tuple[str, list[str]]]

# Each rule of the publish job: a regular expression that must match, and the error text.
PUBLISH_RULES = (
    (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need wheels"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$",
        "publish must run only when github.ref starts with refs/tags/py-v",
    ),
    (r"^    environment:\n      name: pypi\n", "publish must use the environment pypi"),
    (
        r"^      url: https://pypi\.org/p/pyrmathsampling\s*$",
        "publish environment url must be https://pypi.org/p/pyrmathsampling",
    ),
    (
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n",
        "publish must have permissions id-token: write",
    ),
    (r"^      contents: read\s*$", "publish must have permissions contents: read"),
)


def split_jobs(lines: list[str]) -> tuple[list[str], Jobs]:
    """Return the top-level lines and an ordered list of (job name, job lines)."""
    top: list[str] = []
    jobs: Jobs = []
    current: tuple[str, list[str]] | None = None
    in_jobs = False
    for line in lines:
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            top.append(line)
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), [])
            jobs.append(current)
        elif current is not None:
            current[1].append(line)
        else:
            top.append(line)
    return top, jobs


def check_trigger(top: list[str], errors: list[str]) -> None:
    """Check the on: block and the workflow-level permissions."""
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, ML):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, ML)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append(f"on.push.tags must be exactly py-v*, found {values}")
    if not re.search(r"^  workflow_dispatch:\s*$", text, ML):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check the job order and the settings of the publish job."""
    names = [name for name, _ in jobs]
    if names != ["wheels", "sdist", "freethreaded", "publish"]:
        errors.append(f"jobs must be wheels, sdist, freethreaded, publish, found {names}")
        return
    check_extra_jobs(jobs[1:3], errors)
    if "id-token" in "\n".join(jobs[0][1]):
        errors.append("id-token permission must be only on publish")
    publish_lines = jobs[3][1]
    publish = "\n".join(publish_lines) + "\n"
    errors.extend(message for rule, message in PUBLISH_RULES if not re.search(rule, publish, ML))
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)


def check_extra_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check that the sdist and freethreaded jobs upload only artifacts named extra-."""
    for name, lines in jobs:
        text = "\n".join(lines)
        names = re.findall(r"^\s+name: (\S.*?)\s*$", text, ML)
        artifacts = [n for n in names if n.startswith(("wheels-", "extra-"))]
        if not artifacts or not all(n.startswith("extra-") for n in artifacts):
            errors.append(f"{name} must upload artifacts named extra-...")
        if "wheels-" in text:
            errors.append(f"{name} must not name an artifact wheels-...")
    sdist = "\n".join(jobs[0][1])
    if "_lib" in sdist or "libricemath" in sdist or "cargo build" in sdist:
        errors.append("sdist must not build or copy the C library")
    if "tools/python/sdist_install_check.sh" not in sdist:
        errors.append("sdist must run tools/python/sdist_install_check.sh")
    free = "\n".join(jobs[1][1])
    for needle in ("3.14t", "--features free-threaded", "fail-fast: false", ".0.0"):
        if needle not in free:
            errors.append(f"freethreaded must have {needle}")


def step_lines(lines: list[str], number: int) -> list[str]:
    """Return the lines from `number` to the start of the next step."""
    end = number + 1
    while end < len(lines) and not lines[end].startswith("      - "):
        end += 1
    return lines[number:end]


def find_steps(lines: list[str]) -> tuple[int | None, int | None, int | None]:
    """Return the line numbers of the download, version check and upload steps."""
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and version is None:
            rest = "\n".join(step_lines(lines, number))
            if "${TAG#py-v}" in rest and "exit 1" in rest:
                version = number
        if PUBLISH_ACTION in line:
            upload = number
    return download, version, upload


def check_publish_steps(lines: list[str], errors: list[str]) -> None:
    """Check the steps of publish: download, version check, then upload."""
    download, version, upload = find_steps(lines)
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    settings = ("pattern: wheels-*", "merge-multiple: true", "path: dist")
    errors.extend(f"download-artifact needs '{s}'" for s in settings if s not in text)
    if version is None:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if "pyrmathsampling-*) ;;" not in text:
        errors.append("publish must check that every file in dist starts with pyrmathsampling-")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if download is None or version is None or upload is None:
        return
    if not download < version < upload:
        errors.append("publish step order must be download, version check, upload")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Check that every uses: line pins a 40-hex commit with a version comment."""
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not PIN.match(line):
            errors.append(f"line {number}: uses: must pin a 40-hex commit with a version comment")
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


RETIRED_RUNNER = re.compile(r"\bmacos-1[34]\b")


def check_retired_runners(text: str, errors: list[str]) -> None:
    """Reject the retired GitHub runners macos-13 and macos-14 (use macos-15-intel and macos-15)."""
    for number, line in enumerate(text.splitlines(), 1):
        if RETIRED_RUNNER.search(line):
            errors.append(f"line {number}: retired runner macos-13 or macos-14")


def check(text: str) -> list[str]:
    """Return the errors of the workflow text (empty when it is correct)."""
    lines = text.splitlines()
    errors: list[str] = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_pins(lines, errors)
    check_retired_runners(text, errors)
    return errors


MUTATIONS = (
    ("os: macos-15-intel,", "os: macos-13,"),
    ("os: macos-15,", "os: macos-14,"),
    ('tags: ["py-v*"]', 'tags: ["v*"]'),
    ('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]'),
    ("  workflow_dispatch:\n", ""),
    ("    needs: wheels\n", ""),
    ("      id-token: write\n", "      id-token: none\n"),
    ("permissions:\n  contents: read\n", "permissions:\n  contents: read\n  id-token: write\n"),
    ("    if: startsWith(github.ref, 'refs/tags/py-v')\n", ""),
    ("${TAG#py-v}", "${TAG}"),
    ("            exit 1\n", ""),
    ("pyrmathsampling-*) ;;", "*) ;;"),
    ("pattern: wheels-*", "pattern: wheel"),
    ("packages-dir: dist", "packages-dir: wheelhouse"),
    ("      name: pypi\n", "      name: release\n"),
    ("9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8"),
    (" # v7.0.2", ""),
    ("  publish:\n", "  upload:\n"),
    ("name: extra-sdist", "name: wheels-sdist"),
    ("name: extra-freethreaded-", "name: wheels-freethreaded-"),
    ("--features free-threaded", "--features abi3"),
    ("  sdist:\n", "  source:\n"),
)


def self_test(text: str) -> list[str]:
    """Return the failures: the real file must pass and each mutation must fail."""
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(text.replace(old, new, 1)):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    failures.extend(self_test_other_workflows())
    return failures


def other_workflow_errors(directory: pathlib.Path) -> list[str]:
    """Return retired-runner errors of the workflow files in directory, except the wheels file."""
    errors: list[str] = []
    for path in sorted(directory.iterdir()):
        if path.suffix in (".yml", ".yaml") and path != WORKFLOW:
            retired: list[str] = []
            check_retired_runners(path.read_text(encoding="utf-8"), retired)
            errors.extend(f"{path}: {error}" for error in retired)
    return errors


def self_test_other_workflows() -> list[str]:
    """Return the failures of the other-file scan: a retired runner must be rejected."""
    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        folder = pathlib.Path(tmp)
        (folder / "other.yml").write_text("runs-on: macos-14\n", encoding="utf-8")
        if not other_workflow_errors(folder):
            failures.append("other workflow file naming macos-14 is not rejected")
        (folder / "other.yml").write_text("runs-on: macos-15\n", encoding="utf-8")
        if other_workflow_errors(folder):
            failures.append("other workflow file naming macos-15 is rejected")
    return failures


def main() -> int:
    """Check the workflow, or run the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text)
        for failure in failures:
            print(f"check_wheels_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print(f"check_wheels_workflow self-test: {len(MUTATIONS)} mutations rejected")
        return 0
    errors = check(text)
    errors.extend(other_workflow_errors(pathlib.Path(".github/workflows")))
    for error in errors:
        print(f"gate: ERROR: {WORKFLOW}: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"{WORKFLOW}: trigger, jobs, permissions, version check and pins are correct")
    return 0


if __name__ == "__main__":
    sys.exit(main())
