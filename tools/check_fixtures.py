"""Gate check of the fixtures (standard library only): python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file, of the generated table
src/tables.rs and of the generator sources (the three .py files of tools/oracle/), and the
number of data rows of each fixture file. A hand edit of a fixture, or a change of a
generator source without a new run of the generator, changes a sha256 and fails this check.
Every file in tests/fixtures/ must be listed, and each fixture file must start with the
generator header line.
"""

import hashlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"
NEEDED = [
    "src/tables.rs",
    "tools/oracle/methods.py",
    "tools/oracle/tables.py",
    "tools/oracle/gen_fixtures.py",
]
HEADER = "# generator: tools/oracle/gen_fixtures.py "
# the one fixture made by another generator (tools/oracle/gen_von_mises.py);
# no other file may use that header
OWN_HEADERS = {"tests/fixtures/von_mises.tsv": "# generator: tools/oracle/gen_von_mises.py "}


def check_file(rel: str, digest: str, rows: str, errors: list[str]) -> None:
    """Check one listed file: it exists, its sha256, and for a fixture its header and rows."""
    path = ROOT / rel
    if not path.is_file():
        errors.append(f"{rel}: listed in MANIFEST but missing")
        return
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
    if path.parent == FIX:
        text = data.decode("utf-8").splitlines()
        want = OWN_HEADERS.get(rel, HEADER)
        if not text or not text[0].startswith(want):
            errors.append(f"{rel}: first line is not the generator header")
        body = [t for t in text if not t.startswith("#")]
        header = 0 if rel in OWN_HEADERS else 1  # the own-header file has no header line
        if len(body) - header != int(rows):
            errors.append(f"{rel}: {len(body) - header} data rows, MANIFEST says {rows}")


def main() -> int:
    """Run the check; return the exit code."""
    errors: list[str] = []
    listed: set[pathlib.Path] = set()
    for line in (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        digest, rows, rel = line.split(None, 2)
        listed.add(ROOT / rel)
        check_file(rel, digest, rows, errors)
    errors += [f"{p.relative_to(ROOT)}: not listed in tests/fixtures/MANIFEST"
               for p in sorted(FIX.iterdir()) if p.name != "MANIFEST" and p not in listed]
    errors += [f"{rel}: must be listed in tests/fixtures/MANIFEST" for rel in NEEDED
               if ROOT / rel not in listed]
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST")
    return 0


if __name__ == "__main__":
    sys.exit(main())
