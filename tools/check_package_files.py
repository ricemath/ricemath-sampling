"""Gate check of the packed files (standard library only): python3 -I tools/check_package_files.py.

Every [[bench]], [[test]] and [[example]] entry of Cargo.toml that has a name must have its
file in the list that `cargo package --list --allow-dirty --offline` prints. Without it, a
build from the packed source stops with "can't find ... bench". The file is either the
entry's own `path`, or Cargo's default: benches/<name>.rs, tests/<name>.rs, or
examples/<name>.rs (examples/<name>/main.rs also counts).

Self-test: python3 -I tools/check_package_files.py --self-test. It takes the folder
benches/ out of a copy of the packed list and requires the check to fail.
"""

import pathlib
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
SECTIONS = {"bench": "benches", "test": "tests", "example": "examples"}


def expected_paths(manifest: dict) -> list[str]:
    """Return the file path that each named target of the manifest must have in the package."""
    paths = []
    for section, folder in SECTIONS.items():
        for entry in manifest.get(section, []) or []:
            name = entry.get("name")
            if not name:
                continue
            if "path" in entry:
                paths.append(entry["path"])
            elif section == "example":
                paths.append(f"examples/{name}.rs")
                paths.append(f"examples/{name}/main.rs")
            else:
                paths.append(f"{folder}/{name}.rs")
    return paths


def missing(manifest: dict, listed: list[str]) -> list[str]:
    """Return the targets whose file is not in the listed package files."""
    packed = set(listed)
    out = []
    for section, folder in SECTIONS.items():
        for entry in manifest.get(section, []) or []:
            name = entry.get("name")
            if not name:
                continue
            if "path" in entry:
                candidates = [entry["path"]]
            elif section == "example":
                candidates = [f"examples/{name}.rs", f"examples/{name}/main.rs"]
            else:
                candidates = [f"{folder}/{name}.rs"]
            if not any(candidate in packed for candidate in candidates):
                out.append(f"{section} {name}: {candidates[0]}")
    return out


def packed_list() -> list[str]:
    try:
        result = subprocess.run(
            ["cargo", "package", "--list", "--allow-dirty", "--offline"],
            capture_output=True, text=True, check=False, cwd=ROOT,
        )
    except OSError as error:
        raise SystemExit(f"cargo package --list failed: {error}") from None
    if result.returncode != 0:
        raise SystemExit(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
    return [line.strip() for line in result.stdout.splitlines() if line.strip()]


def load_manifest() -> dict:
    with open(ROOT / "Cargo.toml", "rb") as handle:
        return tomllib.load(handle)


def self_test() -> None:
    manifest = load_manifest()
    listed = packed_list()
    if missing(manifest, listed):
        raise SystemExit(f"self-test: the real package lacks a target: {missing(manifest, listed)}")
    # A copy of the list without the folder benches/ must fail the check.
    copy = [path for path in listed if not path.startswith("benches/")]
    if len(copy) == len(listed):
        raise SystemExit("self-test: the packed list has no benches/ file to take out")
    if not missing(manifest, copy):
        raise SystemExit("self-test: the check passed a list without benches/")
    print("check_package_files self-test: ok")


def main() -> None:
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    manifest = load_manifest()
    listed = packed_list()
    lost = missing(manifest, listed)
    if lost:
        raise SystemExit("package: a target of Cargo.toml is not packed: " + "; ".join(lost))
    print(f"package: {len(expected_paths(manifest))} named targets are packed")


if __name__ == "__main__":
    main()
