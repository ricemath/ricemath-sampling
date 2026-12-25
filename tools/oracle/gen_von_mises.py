#!/usr/bin/env python3
"""Reference values for the von Mises sampler (route O: mpmath, shares no code with the crate).

Writes tests/fixtures/von_mises.tsv: for each concentration k, the mean of cos x under the von Mises
density exp(k cos x) / (2 pi I0(k)) on (-pi, pi], which is I1(k)/I0(k), at 50 digits; and the
normalising constant I0(k) for reference. Also writes the sha256 and row count into
tests/fixtures/MANIFEST (the line for the file is replaced, the rest is kept).

Run from the repository root:  python3 -I tools/oracle/gen_von_mises.py
"""

import hashlib
import pathlib
import sys

import mpmath

mpmath.mp.dps = 50

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "von_mises.tsv"
MANIFEST = ROOT / "tests" / "fixtures" / "MANIFEST"
CONCENTRATIONS = ["0", "0.1", "0.3", "1", "5", "10", "20", "100", "1000"]


def rows():
    yield "# generator: tools/oracle/gen_von_mises.py (mpmath 50 digits); route O"
    yield "k\tmean_cos\tI0"
    for text in CONCENTRATIONS:
        k = mpmath.mpf(text)
        if k == 0:
            mean = mpmath.mpf(0)
            i0 = mpmath.mpf(1)
        else:
            i0 = mpmath.besseli(0, k)
            mean = mpmath.besseli(1, k) / i0
        yield f"{text}\t{mpmath.nstr(mean, 40)}\t{mpmath.nstr(i0, 40)}"


def main():
    lines = list(rows())
    body = "\n".join(lines) + "\n"
    OUT.write_text(body, encoding="utf-8")
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    data_rows = len(lines) - 2
    rel = "tests/fixtures/von_mises.tsv"
    kept = []
    for line in MANIFEST.read_text(encoding="utf-8").splitlines():
        if line.endswith(" " + rel):
            continue
        kept.append(line)
    kept.append(f"{digest}  {data_rows}  {rel}")
    MANIFEST.write_text("\n".join(kept) + "\n", encoding="utf-8")
    print(f"wrote {rel}: {data_rows} rows, sha256 {digest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
