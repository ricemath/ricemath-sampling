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
import shutil
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
SECTIONS = {"bench": "benches", "test": "tests", "example": "examples"}


def targets(manifest: dict) -> list[tuple[str, list[str]]]:
    """Return (label, candidate paths) for each named target; any one candidate must be packed."""
    out = []
    for section, folder in SECTIONS.items():
        for entry in manifest.get(section, []) or []:
            name = entry.get("name")
            if not name:
                continue
            if "path" in entry:
                candidates = [entry["path"]]
            elif section == "example":
                candidates = [f"{folder}/{name}.rs", f"{folder}/{name}/main.rs"]
            else:
                candidates = [f"{folder}/{name}.rs"]
            out.append((f"{section} {name}", candidates))
    return out


def missing(manifest: dict, listed: list[str]) -> list[str]:
    """Return the targets whose file is not in the listed package files."""
    packed = set(listed)
    return [
        f"{label}: {candidates[0]}"
        for label, candidates in targets(manifest)
        if not any(candidate in packed for candidate in candidates)
    ]


def packed_list() -> list[str]:
    cargo = shutil.which("cargo")
    if cargo is None:
        raise SystemExit("cargo is not on PATH")
    try:
        result = subprocess.run(
            [cargo, "package", "--list", "--allow-dirty", "--offline"],
            capture_output=True, text=True, check=False, cwd=ROOT,
        )
    except OSError as error:
        message = f"cargo package --list failed: {error}"
        raise SystemExit(message) from None
    if result.returncode != 0:
        message = f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}"
        raise SystemExit(message)
    return [line.strip() for line in result.stdout.splitlines() if line.strip()]


def load_manifest() -> dict:
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))


def self_test() -> None:
    manifest = load_manifest()
    listed = packed_list()
    if missing(manifest, listed):
        message = f"self-test: the real package lacks a target: {missing(manifest, listed)}"
        raise SystemExit(message)
    # A copy of the list without the folder benches/ must fail the check.
    copy = [path for path in listed if not path.startswith("benches/")]
    if len(copy) == len(listed):
        message = "self-test: the packed list has no benches/ file to take out"
        raise SystemExit(message)
    if not missing(manifest, copy):
        message = "self-test: the check passed a list without benches/"
        raise SystemExit(message)
    print("check_package_files self-test: ok")


def main() -> None:
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    manifest = load_manifest()
    lost = missing(manifest, packed_list())
    if lost:
        message = "package: a target of Cargo.toml is not packed: " + "; ".join(lost)
        raise SystemExit(message)
    print(f"package: {len(targets(manifest))} named targets are packed")


if __name__ == "__main__":
    main()
