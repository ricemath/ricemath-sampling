"""Make tests/data/dirichlet*.tsv: python -I tools/oracle/gen_dirichlet.py --date YYYY-MM-DD.

Route O: the method of src/gamma.rs in mpmath at 60 digits on the same words (methods.py).
Route S: Kolmogorov-Smirnov tests of float64 mirror samples (beta marginals of dirichlet, F)
against mpmath CDFs. Route X: column x is the float64 mirror; the generator also stops when
mirror quantiles disagree with scipy.stats beta / f.
"""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys
from collections import Counter

import mpmath
import numpy as np
import scipy
from scipy import stats

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
m = importlib.import_module("methods")
tables = importlib.import_module("tables")

VERSION = "1.0"
OUT = HERE.parent.parent / "tests" / "data"
SEEDS = [1, 2, 3, 5, 8, 13]
MARGIN = {"f64": 2.0**-40, "f32": 2.0**-14}
N = 4000
KS_C = 1.95
ALPHAS = {"a11": [1.0, 1.0], "a01": [0.1, 0.1, 0.1], "mixed": [2.0, 5.0, 0.5, 10.0],
          "skew": [1e3, 1e-2], "big": [1e6, 1e6]}
DOFS = {"f1_1": [1.0, 1.0], "f5_2": [5.0, 2.0], "f10_30": [10.0, 30.0], "f05_1e5": [0.5, 1e5]}
BAD = [("dirichlet", "empty", [], "alpha"), ("dirichlet", "zero", [1.0, 0.0], "alpha"),
       ("dirichlet", "neg", [-1.0, 1.0], "alpha"), ("dirichlet", "nan", [1.0, math.nan], "alpha"),
       ("dirichlet", "inf", [math.inf, 1.0], "alpha"), ("fisher_f", "zero", [0.0, 1.0], "d1"),
       ("fisher_f", "inf", [math.inf, 1.0], "d1"), ("fisher_f", "nan", [1.0, math.nan], "d2"),
       ("fisher_f", "neg", [1.0, -1.0], "d2")]

Pair = tuple[m.Num, m.Num]


def dirichlet(s: m.Sampler, q: list) -> list[Pair]:
    """Return (value, scale) of each component; scale is the size of the error terms."""
    gs = [s.gamma_std(a) for a in q]
    total, spread = s.a.c(0.0), s.a.c(0.0)
    for g, sg in gs:
        total, spread = total + g, spread + sg
    out = []
    for g, sg in gs:
        v = g / total
        rel = (sg / g + spread / total + len(q)) if s.a.kind == "mp" else 0
        out.append((v, abs(v) * rel))
    return out


def fisher_f(s: m.Sampler, q: list) -> list[Pair]:
    """Return [(value, scale)] of one F sample (d1 drawn first)."""
    x, sx = s.chi_squared(q[0])
    y, sy = s.chi_squared(q[1])
    v = (x / q[0]) / (y / q[1])
    rel = (sx / x + sy / y + 3) if s.a.kind == "mp" else 0
    return [(v, abs(v) * rel)]


FUNCTIONS = {"dirichlet": dirichlet, "fisher_f": fisher_f}


class Run:
    """The tables, the dropped rows and the notes of one run."""

    def __init__(self) -> None:
        """Make the ziggurat table of methods.py."""
        _r, _v, xs, fs, _worst = tables.table()
        self.zig = ([float(x) for x in xs], [float(x) for x in fs])
        self.dropped: Counter[str] = Counter()
        self.notes: list[str] = []

    def sampler(self, kind: str, typ: m.Typ, seed: int) -> m.Sampler:
        """Return a sampler of one arithmetic."""
        return m.Sampler(m.Arith(kind), typ, m.SplitMix64(seed), *self.zig)

    def call(self, fn: str, kind: str, typ: m.Typ, seed: int, params: list[float],
             index: int) -> tuple[list[Pair], list]:
        """Return sample number `index` of a seed and the decision log."""
        s = self.sampler(kind, typ, seed)
        q = [s.a.c(p) for p in params]
        with np.errstate(all="ignore"):
            for _ in range(index + 1):
                out = FUNCTIONS[fn](s, q)
        return out, s.decisions

    def rows(self, fn: str, typ: m.Typ, case: str, raw: list[float]) -> list[tuple]:
        """Return (function, variant, params, o, scale, mirror error, x) of a case (G10)."""
        params = [typ.round(p) for p in raw]
        out = []
        for seed in SEEDS:
            for index in (0,) if fn == "dirichlet" else (0, 3):
                exact, dec = self.call(fn, "mp", typ, seed, params, index)
                mirror, fdec = self.call(fn, typ.name, typ, seed, params, index)
                wide, _ = self.call(fn, "f64", typ, seed, params, index)
                if ([d for d, _ in dec] != [d for d, _ in fdec]
                        or any(g < MARGIN[typ.name] for _, g in dec)):
                    self.dropped["float decision differs or is too close"] += 1
                    continue
                for j, (o, sc) in enumerate(exact):
                    fv = float(mirror[j][0])
                    if 0 < abs(o) < typ.tiny or abs(o) > typ.max or not math.isfinite(fv):
                        self.dropped["value outside the normal range or mirror not finite"] += 1
                        continue
                    scale = float(abs(o) + sc)
                    err = float(abs(mpmath.mpf(fv) - o)) / (typ.eps * scale) if scale else 0.0
                    tag = f"j{j}" if fn == "dirichlet" else f"i{index}"
                    out.append((fn, f"{case}/s{seed}/{tag}", params, o, scale, err,
                                float(wide[j][0])))
        return out


def check_distribution(run: Run, name: str, xs: list[float], dist: object,
                       cdf: object) -> None:
    """Route S (KS against the mpmath cdf) and route X (scipy quantiles)."""
    ys = sorted(xs)
    d = 0.0
    for i, y in enumerate(ys):
        c = float(cdf(y))
        d = max(d, (i + 1) / len(ys) - c, c - i / len(ys))
    stat = d * math.sqrt(len(ys))
    run.notes.append(f"{name} {stat:.2f}")
    if stat > KS_C:
        msg = f"route S fails: {name} {stat}"
        raise RuntimeError(msg)
    for p in (0.1, 0.5, 0.9):
        frac = sum(y <= dist.ppf(p) for y in ys) / len(ys)
        if abs(frac - p) > 4 * math.sqrt(p * (1 - p) / len(ys)):
            msg = f"route X fails: {name} p={p} fraction {frac}"
            raise RuntimeError(msg)


def distribution_tests(run: Run) -> None:
    """Test the mirror marginals (beta) and the F samples."""
    mpmath.mp.dps = 20
    for fn, cases in (("dirichlet", ALPHAS), ("fisher_f", DOFS)):
        for case, q in cases.items():
            if case in {"skew", "big"}:
                continue  # extreme beta parameters: not tested by route S
            s = run.sampler("f64", m.F64, 20261201)
            args = [s.a.c(p) for p in q]
            draws = [[float(v) for v, _ in FUNCTIONS[fn](s, args)] for _ in range(N)]
            if fn == "dirichlet":
                for j, a in enumerate(q):
                    b = sum(q) - a
                    check_distribution(
                        run, f"beta {case} j{j}", [d[j] for d in draws], stats.beta(a, b),
                        lambda x, a=a, b=b: mpmath.betainc(a, b, 0, x, regularized=True))
            else:
                d1, d2 = q
                check_distribution(
                    run, f"F {case}", [d[0] for d in draws], stats.f(d1, d2),
                    lambda x, d1=d1, d2=d2: mpmath.betainc(
                        d1 / 2, d2 / 2, 0, d1 * mpmath.mpf(x) / (d1 * mpmath.mpf(x) + d2),
                        regularized=True))
    mpmath.mp.dps = 60


def write(run: Run, typ: m.Typ, date: str) -> None:
    """Write one data file."""
    rows = [r for fn, cases in (("dirichlet", ALPHAS), ("fisher_f", DOFS))
            for case, q in cases.items() for r in run.rows(fn, typ, case, q)]
    ks = {}
    for fn in FUNCTIONS:
        worst = max(r[5] for r in rows if r[0] == fn)
        ks[fn] = 16
        while ks[fn] < 4 * worst:
            ks[fn] *= 2
        run.notes.append(f"mirror error {fn} {typ.name} {worst:.2f}")
    lines = []
    for fn, variant, params, o, scale, _err, x in rows:
        args = ",".join(repr(p) for p in params)
        xt = repr(x) if abs(x - float(o)) <= 1e-6 * scale else "-"
        lines.append("\t".join([fn, variant, args, "-", repr(float(o)), mpmath.nstr(o, 30),
                                repr(scale), str(ks[fn]), xt]))
    bad = [(fn, c, [typ.round(p) for p in q], f"InvalidInput:{n}") for fn, c, q, n in BAD]
    tiny = [1e-20, 1e-20]
    s = run.sampler(typ.name, typ, 1)
    with np.errstate(all="ignore"):
        if any(s.gamma_std(s.a.c(typ.round(p)))[0] != 0 for p in tiny):
            msg = "the NoValue case does not underflow"
            raise RuntimeError(msg)
    bad.append(("dirichlet", "underflow", [typ.round(p) for p in tiny], "NoValue"))
    for fn, case, params, error in bad:
        args = ",".join(repr(p) for p in params) or "-"
        lines.append("\t".join([fn, f"{case}/s1/{'j0' if fn == 'dirichlet' else 'i0'}", args,
                                error] + ["-"] * 5))
    head = [
        (f"# generator: tools/oracle/gen_dirichlet.py {VERSION}; python"
         f" {platform.python_version()}; mpmath {mpmath.__version__}; numpy {np.__version__};"
         f" scipy {scipy.__version__}; date {date}"),
        f"# {typ.name}; {len(lines)} rows; route O mpmath 60 digits; x: float64 mirror",
        ("# bound (G9): |y - o| <= k eps scale; scale = |o| + the sizes of the terms; k: the"
         " smallest power of two >= 4 * largest float mirror error, at least 16"),
        "# route S (KS D sqrt(N)) and mirror errors: " + "; ".join(run.notes),
        "# rows not written (G10): " + (", ".join(f"{k}: {v}" for k, v in run.dropped.items())
                                        or "none"),
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx",
    ]
    name = "dirichlet.tsv" if typ.name == "f64" else "dirichlet_f32.tsv"
    (OUT / name).write_text("\n".join(head + lines) + "\n", encoding="utf-8")
    print(name, len(lines), dict(run.dropped), run.notes)


def main() -> None:
    """Make the two data files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    mpmath.mp.dps = 60
    run = Run()
    distribution_tests(run)
    s_notes = list(run.notes)
    OUT.mkdir(exist_ok=True)
    for typ in (m.F64, m.F32):
        run.notes, run.dropped = list(s_notes), Counter()
        write(run, typ, date)


if __name__ == "__main__":
    main()
