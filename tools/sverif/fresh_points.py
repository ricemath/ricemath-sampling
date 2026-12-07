"""Fresh oracle points for the six inversion samplers (SVERIF-2, D2.5, D2.13).

Route O: the method of tools/oracle/methods.py in mpmath at 60 digits on a seed that no row of
tests/fixtures/ uses. Needs mpmath and numpy (a venv under target/sverif-venv is searched).
`--upstream-src PATH` is accepted for route X; no upstream code was read, the column is `-`.
Writes tests/sverif/generated/fresh_points.tsv.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
for site in ROOT.glob("target/sverif-venv/lib/python3*/site-packages"):
    sys.path.insert(1, str(site))
sys.path.insert(0, str(ROOT / "tools/oracle"))

m = importlib.import_module("methods")
mpmath = importlib.import_module("mpmath")

# Parameter sets: main range, near the ends, each side of the shape 1 switch.
CASES = {
    "exponential": [[0.37], [2.5], [1e-30], [1e30], [123.456]],
    "weibull": [[1.5, 0.7], [0.999, 2.0], [1.001, 2.0], [0.05, 1.0], [30.0, 3.0]],
    "gumbel": [[0.0, 1.0], [-2.5, 0.3], [1e6, 1e-6], [3.0, 40.0]],
    "logistic": [[0.0, 1.0], [5.5, 0.25], [-1e3, 17.0], [1e-20, 1e-20]],
    "cauchy": [[0.0, 1.0], [2.5, 0.125], [-40.0, 9.0], [1e5, 1e-5]],
    "pareto": [[1.5, 0.7], [0.999, 2.0], [1.001, 2.0], [3.0, 1e-3], [8.0, 11.0]],
}
SEEDS = (900101, 900102)


def fixture_keys() -> set:
    """Return (function, args) of every row of the f64 and f32 fixtures."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests/fixtures" / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            args = () if f[2] == "-" else tuple(float(v) for v in f[2].split(","))
            keys.add((f[0], args))
    return keys


def main() -> None:
    """Write the table."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ns = ap.parse_args()
    mpmath.mp.dps = 60
    used = fixture_keys()
    rows = []
    for typ in (m.F64, m.F32):
        for fn, sets in CASES.items():
            for params in sets:
                args = [typ.round(p) for p in params]
                if (fn, tuple(args)) in used:
                    continue
                for seed in SEEDS:
                    s = m.Sampler(m.Arith("mp"), typ, m.SplitMix64(seed), [], [])
                    q = [s.a.c(a) for a in args]
                    value, _side, p = s.inversion(fn, q)
                    if abs(value) > typ.max or abs(value) < typ.tiny:
                        continue
                    lp = abs(float(mpmath.log(p)))
                    scale = float(abs(value)) + sum(abs(a) for a in args) * (1.0 + lp)
                    rows.append((fn, typ.name, seed, args, float(value), scale))
    out = pathlib.Path(ns.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    up = "none" if ns.upstream_src is None else "given"
    with out.open("w") as fh:
        fh.write(
            f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(tz=dt.UTC).date()} "
            f"mpmath {mpmath.__version__} upstream {up}\n"
        )
        fh.write(
            "# route O at 60 digits; seed = SplitMix64 seed, draw 0; o has 17 significant digits\n"
        )
        fh.write("function\ttype\tseed\ta\tb\to\tscale\tupstream\n")
        for fn, t, seed, args, o, scale in rows:
            b = repr(args[1]) if len(args) > 1 else "-"
            fh.write(f"{fn}\t{t}\t{seed}\t{args[0]!r}\t{b}\t{o:.16e}\t{scale:.6e}\t-\n")


if __name__ == "__main__":
    main()
