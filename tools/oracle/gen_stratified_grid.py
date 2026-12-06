"""Generate the centred Latin hypercube and jittered grid reference data."""
from __future__ import annotations

import argparse
import datetime as dt
import importlib
import pathlib
import sys

import mpmath
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
m = importlib.import_module("methods")
ROOT = HERE.parent.parent
# The canonical name and the names that forward to it replay the same values.
ALIASES = {"latin_hypercube_centered": ["latin_hypercube_centered", "latin_hypercube_centered_f32",
                                        "latin_hypercube_centred", "latin_hypercube_centred_f32"]}
OUT = ROOT / "tests" / "data"
CASES = [("centred", (1, 1)), ("centred", (3, 2)), ("centred", (7, 3)),
         ("centred", (1000, 2)), ("grid", (1, 3)), ("grid", (2, 2)),
         ("grid", (3, 3)), ("grid", (16, 2))]
SEEDS = (1, 2, 3, 5)


def generate(typ: m.Typ, date: str) -> str:
    """Return fixture rows for one floating point type."""
    header = (
        f"# generator=gen_stratified_grid.py 1.0 python={sys.version.split()[0]} "
        f"mpmath={mpmath.__version__} numpy={np.__version__} scipy={scipy.__version__} "
        f"date={date} precision=60"
    )
    rows = [header, "# G9 bound: |y-o| <= k eps scale; scale=1; k=16",
            "function\tvariant\targs\terror\to\tscale\tk"]
    for case, args in CASES:
        for seed in SEEDS:
            rng = m.SplitMix64(seed)
            if case == "centred":
                n, d = args
                out = [None] * (n * d)
                for j in range(d):
                    perm = list(range(n))
                    m.shuffle(perm, rng)
                    for i, p in enumerate(perm):
                        out[i * d + j] = mpmath.mpf(2 * p + 1) / (2 * n)
                name = "latin_hypercube_centered"
            else:
                k, d = args
                out = []
                for p in range(k ** d):
                    for j in range(d):
                        digit = (p // (k ** (d - j - 1))) % k
                        u = mpmath.mpf(m.uniform_open_value(rng.next(), typ.m))
                        out.append((mpmath.mpf(digit) + u) / k)
                name = "jittered_grid"
            # Fixtures select an indexed result. Keep a bounded representative set per case.
            picks = sorted({0, len(out) // 2, len(out) - 1})
            for index in picks:
                val = float(out[index])
                rows.extend(
                    f"{alias}\t{case}/s{seed}/i{index}\t{args[0]},{args[1]}\t-\t{val:.17g}\t1\t16"
                    for alias in ALIASES.get(name, [name])
                )
    rows.extend([f"{a}\terror/s1/i0\t0,1\tn\t-\t1\t0" for a in ALIASES["latin_hypercube_centered"]])
    rows.extend(["jittered_grid\terror/s1/i0\t0,1\tk\t-\t1\t0"])
    return "\n".join(rows) + "\n"


def main() -> None:
    """Write the generated f64 and f32 fixtures."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(tz=dt.UTC).date().isoformat())
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "stratified_grid.tsv").write_text(generate(m.F64, args.date), encoding="utf-8")
    (OUT / "stratified_grid_f32.tsv").write_text(generate(m.F32, args.date), encoding="utf-8")


if __name__ == "__main__":
    main()
