"""Gate check of the packed files (standard library only).

Usage, fed by the gate with the output of cargo (the tool starts no process itself):
    cargo package --list --allow-dirty --offline | python3 -I tools/check_package_files.py
    cargo package --list --allow-dirty --offline | python3 -I tools/check_package_files.py --self-test

Every [[bench]], [[test]] and [[example]] entry of Cargo.toml that has a name must have its
file in the list that cargo prints. Without it, a build from the packed source stops with
"can't find ... bench". The file is either the entry's own `path`, or Cargo's default:
benches/<name>.rs, tests/<name>.rs, or examples/<name>.rs (examples/<name>/main.rs also counts).

Self-test: it takes the folder benches/ out of a copy of the packed list and requires the
check to fail.
"""

import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
SECTIONS = {"bench": "benches", "test": "tests", "example": "examples"}


def targets(manifest: dict) -> list[tuple[str, list[str]]]:
    """Return (label, candidate paths) for each named target; one candidate must be packed."""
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


def load_manifest() -> dict:
    """Read Cargo.toml of the repository."""
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))


def read_listed() -> list[str]:
    """Read the packed file list that cargo printed on standard input."""
    return [line.strip() for line in sys.stdin if line.strip()]


def self_test(manifest: dict, listed: list[str]) -> None:
    """Require the check to pass the real list and to fail a list without benches/."""
    if missing(manifest, listed):
        message = f"self-test: the real package lacks a target: {missing(manifest, listed)}"
        raise SystemExit(message)
    copy = [path for path in listed if not path.startswith("benches/")]
    if len(copy) == len(listed):
        message = "self-test: the packed list has no benches/ file to take out"
        raise SystemExit(message)
    if not missing(manifest, copy):
        message = "self-test: the check passed a list without benches/"
        raise SystemExit(message)
    print("check_package_files self-test: ok")


def main() -> None:
    """Check the packed list on standard input against Cargo.toml."""
    manifest = load_manifest()
    listed = read_listed()
    if "--self-test" in sys.argv[1:]:
        self_test(manifest, listed)
        return
    lost = missing(manifest, listed)
    if lost:
        message = "package: a target of Cargo.toml is not packed: " + "; ".join(lost)
        raise SystemExit(message)
    print(f"package: {len(targets(manifest))} named targets are packed")


if __name__ == "__main__":
    main()
