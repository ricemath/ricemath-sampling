"""Fail when `version` in python/pyproject.toml differs from `version` in the root Cargo.toml.

Standard library only. `--self-test` runs the check on small texts.
"""
import re
import sys
from pathlib import Path


def package_version(text: str, section: str) -> str | None:
    """Return the `version` value of a TOML section, or None."""
    in_section = False
    for line in text.splitlines():
        header = re.fullmatch(r"\s*\[([^\]]+)\]\s*", line)
        if header:
            in_section = header[1] == section
            continue
        match = re.fullmatch(r'\s*version\s*=\s*"([^"]+)"\s*(#.*)?', line)
        if in_section and match:
            return match[1]
    return None


def check(cargo_text: str, pyproject_text: str) -> str | None:
    """Return an error text when the versions differ, else None."""
    crate = package_version(cargo_text, "package")
    python = package_version(pyproject_text, "project")
    if crate is None or python is None:
        return "version not found in Cargo.toml or python/pyproject.toml"
    if crate != python:
        return f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"
    return None


def self_test() -> None:
    """Run the check on small texts."""
    cargo = '[package]\nname = "x"\nversion = "0.1.1"\n'
    same = '[project]\nname = "p"\nversion = "0.1.1"\n'
    other = '[project]\nname = "p"\nversion = "0.1.0"\n'
    assert check(cargo, same) is None
    assert check(cargo, other) is not None
    assert check(cargo, "[project]\nname = 'p'\n") is not None


def main() -> int:
    """Run the check on the repository files."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    error = check(Path("Cargo.toml").read_text(), Path("python/pyproject.toml").read_text())
    if error:
        print("check_python_version: " + error, file=sys.stderr)
        return 1
    return 0


sys.exit(main())
