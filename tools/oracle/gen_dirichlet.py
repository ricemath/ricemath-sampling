"""Generate Dirichlet/F replay data: O mpmath, S beta/F CDFs, X scipy quantiles."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from collections import Counter
from functools import partial
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from gen_fixtures import Gen
    from methods import Sampler, Typ

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
# Loaded by name: only the oracle environment has mpmath and scipy.
mpmath = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
stats = importlib.import_module("scipy.stats")
m = importlib.import_module("methods")
tables = importlib.import_module("tables")
shared = importlib.import_module("gen_fixtures")

VERSION = "1.0"
OUT = HERE.parent.parent / "tests" / "data"
N = 4000
ALPHAS = {"a11": [1.0, 1.0], "a01": [0.1, 0.1, 0.1], "mixed": [2.0, 5.0, 0.5, 10.0],
          "skew": [1e3, 1e-2], "big": [1e6, 1e6]}
DOFS = {"f1_1": [1.0, 1.0], "f5_2": [5.0, 2.0], "f10_30": [10.0, 30.0], "f05_1e5": [0.5, 1e5]}
CASES = (("dirichlet", ALPHAS), ("fisher_f", DOFS))
BAD = [("dirichlet", "empty", [], "alpha"), ("dirichlet", "zero", [1.0, 0.0], "alpha"),
       ("dirichlet", "neg", [-1.0, 1.0], "alpha"), ("dirichlet", "nan", [1.0, math.nan], "alpha"),
       ("dirichlet", "inf", [math.inf, 1.0], "alpha"), ("fisher_f", "zero", [0.0, 1.0], "d1"),
       ("fisher_f", "inf", [math.inf, 1.0], "d1"), ("fisher_f", "nan", [1.0, math.nan], "d2"),
       ("fisher_f", "neg", [1.0, -1.0], "d2")]

PROBS = [0.1, 0.5, 0.9]

Pair = tuple

def dirichlet(s: Sampler, q: list) -> list[Pair]:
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

def fisher_f(s: Sampler, q: list) -> list[Pair]:
    """Return [(value, scale)] of one F sample (d1 drawn first)."""
    x, sx = s.chi_squared(q[0])
    y, sy = s.chi_squared(q[1])
    v = (x / q[0]) / (y / q[1])
    rel = (sx / x + sy / y + 3) if s.a.kind == "mp" else 0
    return [(v, abs(v) * rel)]

FUNCTIONS = {"dirichlet": dirichlet, "fisher_f": fisher_f}

def draws(s: Sampler, fn: str, params: list[float], n: int) -> list[list[Pair]]:
    """Return the first n samples of one sampler."""
    q = [s.a.c(p) for p in params]
    with np.errstate(all="ignore"):
        return [FUNCTIONS[fn](s, q) for _ in range(n)]

def rows(gen: Gen, typ: Typ) -> None:
    """Reuse the shared G10 checks for each selected component or sample."""
    for fn, cases in CASES:
        for case, raw in cases.items():
            params = [typ.round(p) for p in raw]
            for j in range(len(raw) if fn == "dirichlet" else 1):
                def draw(s, q, j=j, fn=fn):
                    """Select one component for the shared scalar replay helper."""
                    return FUNCTIONS[fn](s, q)[j]
                for seed in shared.seeds(6):
                    for index in (0,) if fn == "dirichlet" else (0, 3):
                        row = shared.run_float(gen, typ, fn, draw, case, params, seed, index)
                        if row is not None:
                            if fn == "dirichlet":
                                row.variant = f"{case}/s{seed}/j{j}"
                            gen.frows[typ.name].append(row)

def check_distribution(gen: Gen, name: str, xs: list[float], ts: list[float],
                       beta: tuple[float, float, list[float]]) -> None:
    """Check KS against beta(a,b) for ts and scipy quantiles for xs."""
    a, b, quantiles = beta
    stat = float(shared.ks(ts, partial(mpmath.betainc, a, b, 0, regularized=True)))
    gen.notes.append(f"{name} {stat:.2f}")
    if stat > shared.KS_C:
        msg = f"route S fails: {name} {stat}"
        raise RuntimeError(msg)
    for p, q in zip(PROBS, quantiles, strict=True):
        frac = sum(y <= q for y in xs) / len(xs)
        if abs(frac - p) > 4 * math.sqrt(p * (1 - p) / len(xs)):
            msg = f"route X fails: {name} p={p} fraction {frac}"
            raise RuntimeError(msg)

def distribution_tests(gen: Gen) -> None:
    """Test the mirror marginals (beta) and the F samples."""
    with mpmath.workdps(20):
        for fn, cases in CASES:
            for case, q in cases.items():
                if case in {"skew", "big"}:
                    continue  # extreme beta parameters: not tested by route S
                s = gen.sampler("f64", m.F64, 20261201)
                sample = [[float(v) for v, _ in d] for d in draws(s, fn, q, N)]
                if fn == "dirichlet":
                    for j, a in enumerate(q):
                        b = sum(q) - a
                        xs = [d[j] for d in sample]
                        check_distribution(gen, f"beta {case} j{j}", xs, xs,
                                           (a, b, stats.beta(a, b).ppf(PROBS)))
                else:
                    d1, d2 = q
                    xs = [d[0] for d in sample]
                    # t is increasing in x, so the KS statistic of t is that of x.
                    ts = [d1 * mpmath.mpf(x) / (d1 * mpmath.mpf(x) + d2) for x in xs]
                    check_distribution(gen, f"F {case}", xs, ts,
                                       (d1 / 2, d2 / 2, stats.f(d1, d2).ppf(PROBS)))

def write(gen: Gen, typ: Typ, date: str) -> None:
    """Write replay rows using the shared formatting and bound helpers."""
    rows(gen, typ)
    for fn, case, q, name in BAD:
        gen.frows[typ.name].append(shared.FRow(
            fn, f"{case}/s1/i0", [typ.round(p) for p in q], error=f"InvalidInput:{name}"))
    gen.frows[typ.name].append(shared.FRow(
        "dirichlet", "underflow/s1/j0", [typ.round(1e-20)] * 2, error="NoValue"))
    ks = shared.set_k(gen)
    found = gen.frows[typ.name]
    head = shared.header(typ, gen, len(found), date)
    head[0] = head[0].replace("gen_fixtures.py", "gen_dirichlet.py")
    head[2] = "# Dirichlet variant <case>/s<seed>/j<index> selects out[index] of one call."
    lines = ["function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"]
    for r in found:
        args = ",".join(shared.text(p) for p in r.args) or "-"
        fields = [r.function, r.variant, args, r.error]
        if r.error != "-":
            lines.append("\t".join(fields + ["-"] * 5))
            continue
        x = shared.text(r.x) if r.x is not None and abs(r.x - float(r.o)) <= 1e-6 * r.scale else "-"
        lines.append("\t".join([*fields, shared.cell(r.o), mpmath.nstr(r.o, 30),
                                      shared.text(r.scale), str(ks[typ.name, r.function]), x]))
    name = "dirichlet.tsv" if typ.name == "f64" else "dirichlet_f32.tsv"
    (OUT / name).write_text("\n".join(head + lines) + "\n", encoding="utf-8")
    print(name, len(found), dict(gen.dropped), gen.notes)

def main() -> None:
    """Make the two data files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    _r, _v, xs, fs, _worst = tables.table()
    gen = shared.Gen(zig=([float(x) for x in xs], [float(x) for x in fs]))
    with mpmath.workdps(shared.DPS):
        distribution_tests(gen)
        s_notes = gen.notes.copy()
        OUT.mkdir(exist_ok=True)
        for typ in (m.F64, m.F32):
            gen.notes, gen.dropped = s_notes.copy(), Counter()
            write(gen, typ, date)

if __name__ == "__main__":
    main()
