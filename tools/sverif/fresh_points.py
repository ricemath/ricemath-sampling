"""Fresh oracle points for the float samplers (SVERIF-2, D2.5, D2.13; SVERIF-FIX-1, F1).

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
from typing import TYPE_CHECKING, Protocol

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = pathlib.Path(__file__).resolve().parents[2]
for site in ROOT.glob("target/sverif-venv/lib/python3*/site-packages"):
    sys.path.insert(1, str(site))
sys.path.insert(0, str(ROOT / "tools/oracle"))

m = importlib.import_module("methods")
tables = importlib.import_module("tables")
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
ZIG: tuple[list[float], list[float]] = ([], [])
SEEDS = (900101, 900102)
FSEEDS = (900201, 900202, 900203)
MARGIN = {"f64": 2.0**-40, "f32": 2.0**-14}
# Other float functions: (function, parameter sets). Seeds FSEEDS, draw 0, none in tests/fixtures/.
OTHER = {
    "standard_normal": [[]],
    "normal": [[0.5, 2.0], [-30.0, 0.125]],
    "normal_tail": [[0.75], [3.0]],
    "gamma": [[2.25, 1.5], [0.35, 4.0], [40.0, 0.5]],
    "beta": [[1.5, 2.5], [0.4, 6.0]],
    "chi_squared": [[2.0], [7.0]],
    "student_t": [[4.0], [2.5]],
    "uniform_fine": [[]],
}
# Index functions: (function, [n, dim] sets); the row is output value `index` of one call.
STRATA = {"stratified": [[6.0, 0.0], [9.0, 0.0]], "latin_hypercube": [[5.0, 2.0], [7.0, 3.0]]}


class FloatType(Protocol):
    """The members of a float type of tools/oracle/methods.py used here."""

    name: str
    max: float
    tiny: float

    def round(self, v: float) -> float:
        """Round v to this type."""
        ...


class DrawSampler(Protocol):
    """The members of a sampler of tools/oracle/methods.py used here."""

    decisions: list

    def fine(self) -> float:
        """Return a fine uniform draw."""
        ...

    def standard_normal(self) -> tuple[float, float]:
        """Return a standard normal draw."""
        ...

    def __getattr__(self, name: str) -> Callable[..., tuple[float, float]]:
        """Return a named draw method."""
        ...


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


def draw_other(s: DrawSampler, fn: str, q: list) -> tuple:
    """Return (value, scale) of one draw of a float function."""
    if fn == "uniform_fine":
        v = s.fine()
        return v, abs(v)
    if fn == "standard_normal":
        return s.standard_normal()
    return getattr(s, fn)(*q)


def point_row(typ: FloatType, fn: str, args: list, seed: int) -> tuple | None:
    """Return the row of draw 0 of a float function, or None when it is not usable."""
    runs = []
    try:
        for kind in ("mp", typ.name):
            s = m.Sampler(m.Arith(kind), typ, m.SplitMix64(seed), *ZIG)
            runs.append((draw_other(s, fn, [s.a.c(a) for a in args]), s.decisions))
    except m.RejectedError:
        return None
    (value, scale), dec = runs[0]
    if [d for d, _ in dec] != [d for d, _ in runs[1][1]]:
        return None
    if any(mg < MARGIN[typ.name] for _, mg in dec):
        return None
    if abs(value) > typ.max or 0 < abs(value) < typ.tiny:
        return None
    sc = float(abs(value) + scale) if fn != "uniform_fine" else float(abs(value))
    return (fn, typ.name, seed, args, float(value), sc, 0)


def strata_rows(typ: FloatType, fn: str, n: int, dim: int, seed: int) -> list:
    """Return rows for the first, middle and last output value of one call."""
    s = m.Sampler(m.Arith("mp"), typ, m.SplitMix64(seed), [], [])
    vals = s.stratified(n) if fn == "stratified" else s.latin_hypercube(n, max(dim, 1))
    args = [n, dim] if dim else [n]
    return [
        (fn, typ.name, seed, args, float(vals[i]), float(2 * abs(vals[i])), i)
        for i in (0, len(vals) // 2, len(vals) - 1)
    ]


def other_rows(typ: FloatType, used: set) -> list:
    """Return rows of the functions of OTHER, and of STRATA, for one type."""
    rows = []
    for fn, sets in OTHER.items():
        for params in sets:
            args = [typ.round(p) for p in params]
            if args and (fn, tuple(args)) in used:
                continue
            found = (point_row(typ, fn, args, seed) for seed in FSEEDS)
            rows.extend(r for r in found if r is not None)
    for fn, sets in STRATA.items():
        for n, dim in sets:
            for seed in FSEEDS[:2]:
                rows.extend(strata_rows(typ, fn, int(n), int(dim), seed))
    return rows


def main() -> None:
    """Write the table."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ns = ap.parse_args()
    mpmath.mp.dps = 60
    used = fixture_keys()
    _r, _v, xs, fs, _w = tables.table()
    ZIG[0][:] = [float(x) for x in xs]
    ZIG[1][:] = [float(x) for x in fs]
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
                    rows.append((fn, typ.name, seed, args, float(value), scale, 0))
        rows.extend(other_rows(typ, used))
    out = pathlib.Path(ns.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    up = "none" if ns.upstream_src is None else "given"
    with out.open("w") as fh:
        fh.write(
            f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(tz=dt.UTC).date()} "
            f"mpmath {mpmath.__version__} upstream {up}\n"
        )
        fh.write(
            "# route O at 60 digits; seed = SplitMix64 seed, draw 0; index = output position "
            "(stratified, latin_hypercube: a = n, b = dim); o has 17 significant digits\n"
        )
        fh.write("function\ttype\tseed\ta\tb\to\tscale\tupstream\tindex\n")
        for fn, t, seed, args, o, scale, idx in rows:
            a = repr(args[0]) if args else "-"
            b = repr(args[1]) if len(args) > 1 else "-"
            fh.write(f"{fn}\t{t}\t{seed}\t{a}\t{b}\t{o:.16e}\t{scale:.6e}\t-\t{idx}\n")


if __name__ == "__main__":
    main()
