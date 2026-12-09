"""Check the action pins in every workflow file (standard library only, no network).

Two rules:
  1. No workflow may pin pypa/gh-action-pypi-publish to the commit that does not exist
     in that repository (the old pin that broke the first release).
  2. Every `uses: owner/repo@<sha>` line must give a 40-character lowercase hex commit.

Run with --self-test to check that each rule rejects a bad file and accepts a correct one.
"""

import pathlib
import re
import sys

WORKFLOWS = pathlib.Path(".github/workflows")
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES_LINE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_REF = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/\S*)?@(\S+)$")
SHA_OK = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad line, naming the file and the line number."""
    errors: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            errors.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish is pinned to a commit "
                "that does not exist; use 7245906fb61fa33a13554f9d5fb856fe61758086 (# v1.14.3)"
            )
        match = USES_LINE.match(line)
        if not match:
            continue
        ref = SHA_REF.match(match.group(1).strip("\"'"))
        if ref and not SHA_OK.match(ref.group(1)):
            errors.append(
                f"{name}:{number}: uses: ref '{ref.group(1)}' is not a 40-character "
                "lowercase hex commit"
            )
    return errors


def self_test() -> int:
    """Each rule must reject its bad file and accept the correct one."""
    good = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
        " # v1.14.3\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
    )
    bad_pin = good.replace(
        "7245906fb61fa33a13554f9d5fb856fe61758086",
        "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b",
    )
    short_sha = good.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "3d3c42e")
    cases = (
        ("bad pin", bad_pin, False),
        ("short sha", short_sha, False),
        ("correct file", good, True),
    )
    failures = 0
    for label, text, want_ok in cases:
        got_ok = not check_text("self-test", text)
        if got_ok != want_ok:
            print(f"self-test FAILED: {label}: expected {'pass' if want_ok else 'fail'}")
            failures += 1
    if failures:
        return 1
    print("check_action_pins self-test ok")
    return 0


def main() -> int:
    """Check every workflow file in the repository."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    errors: list[str] = []
    files = sorted(WORKFLOWS.glob("*.yml")) + sorted(WORKFLOWS.glob("*.yaml"))
    if not files:
        print(f"no workflow files under {WORKFLOWS}")
        return 1
    for path in files:
        errors += check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error)
    if errors:
        return 1
    print(f"action pins ok in {len(files)} workflow file(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
