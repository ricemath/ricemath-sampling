"""Reference values for the von Mises sampler (route O: mpmath, shares no code with the crate).

Writes tests/fixtures/von_mises.tsv: for each concentration k, the mean of cos x under the von Mises
density exp(k cos x) / (2 pi I0(k)) on (-pi, pi], which is I1(k)/I0(k), at 50 digits; and the
normalising constant I0(k) for reference.
This table is a fixture: tools/check_fixtures.py accepts this generator header for tests/fixtures/von_mises.tsv only.

Run from the repository root:  python3 -I tools/oracle/gen_von_mises.py
"""

import hashlib
import pathlib
import sys

import mpmath

DIGITS = 50

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "von_mises.tsv"
CONCENTRATIONS = ["0", "0.1", "0.3", "1", "5", "10", "20", "100", "1000"]


def rows():
    yield "# generator: tools/oracle/gen_von_mises.py (mpmath 50 digits); route O"
    yield "# columns: function, k, mean_cos, I0"
    for text in CONCENTRATIONS:
        k = mpmath.mpf(text)
        if k == 0:
            mean = mpmath.mpf(0)
            i0 = mpmath.mpf(1)
        else:
            i0 = mpmath.besseli(0, k)
            mean = mpmath.besseli(1, k) / i0
        yield f"von_mises\t{text}\t{mpmath.nstr(mean, 40)}\t{mpmath.nstr(i0, 40)}"


def main():
    with mpmath.workdps(DIGITS):
        lines = list(rows())
    body = "\n".join(lines) + "\n"
    OUT.write_text(body, encoding="utf-8")
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    data_rows = len(lines) - 2
    rel = "tests/fixtures/von_mises.tsv"
    print(f"wrote {rel}: {data_rows} rows, sha256 {digest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
