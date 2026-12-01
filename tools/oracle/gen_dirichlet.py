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
from functools import partial
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from gen_fixtures import Gen
    from methods import Num, Sampler, Typ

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

Pair = tuple[Any, Any]


def dirichlet(s: Any, q: list) -> list[Pair]:  # noqa: ANN401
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


def fisher_f(s: Any, q: list) -> list[Pair]:  # noqa: ANN401
    """Return [(value, scale)] of one F sample (d1 drawn first)."""
    x, sx = s.chi_squared(q[0])
    y, sy = s.chi_squared(q[1])
    v = (x / q[0]) / (y / q[1])
    rel = (sx / x + sy / y + 3) if s.a.kind == "mp" else 0
    return [(v, abs(v) * rel)]


FUNCTIONS = {"dirichlet": dirichlet, "fisher_f": fisher_f}


def draws(s: Any, fn: str, params: list[float], n: int) -> list[list[Pair]]:  # noqa: ANN401
    """Return the first n samples of one sampler."""
    q = [s.a.c(p) for p in params]
    with np.errstate(all="ignore"):
        return [FUNCTIONS[fn](s, q) for _ in range(n)]


def rows(gen: Any, fn: str, typ: Any, case: str, raw: list[float]) -> list[tuple]:  # noqa: ANN401
    """Return (function, variant, params, o, scale, mirror error, x) of a case (G10)."""
    params = [typ.round(p) for p in raw]
    out = []
    for seed in shared.seeds(6):
        for index in (0,) if fn == "dirichlet" else (0, 3):
            runs = []
            for kind in ("mp", typ.name, "f64"):
                s = gen.sampler(kind, typ, seed)
                runs.append((draws(s, fn, params, index + 1)[-1], s.decisions))
            (exact, dec), (mirror, fdec), (wide, _) = runs
            if ([d for d, _ in dec] != [d for d, _ in fdec]
                    or any(g < shared.MARGIN[typ.name] for _, g in dec)):
                gen.dropped["float decision differs or is too close"] += 1
                continue
            for j, (o, sc) in enumerate(exact):
                fv = float(mirror[j][0])
                if 0 < abs(o) < typ.tiny or abs(o) > typ.max or not math.isfinite(fv):
                    gen.dropped["value outside the normal range or mirror not finite"] += 1
                    continue
                scale = float(abs(o) + sc)
                err = float(abs(mpmath.mpf(fv) - o)) / (typ.eps * scale) if scale else 0.0
                tag = f"j{j}" if fn == "dirichlet" else f"i{index}"
                out.append((fn, f"{case}/s{seed}/{tag}", params, o, scale, err,
                            float(wide[j][0])))
    return out


def check_distribution(gen: Any, name: str, xs: list[float], ts: list[float],  # noqa: ANN401
                       beta: tuple[float, float, Any]) -> None:
    """Route S (KS of ts against the mpmath beta cdf) and route X (scipy quantiles of xs).

    `beta` is a and b of the beta law of ts, then the scipy distribution of xs.
    """
    a, b, law = beta
    stat = float(shared.ks(ts, partial(mpmath.betainc, a, b, 0, regularized=True)))
    gen.notes.append(f"{name} {stat:.2f}")
    if stat > shared.KS_C:
        msg = f"route S fails: {name} {stat}"
        raise RuntimeError(msg)
    for p in (0.1, 0.5, 0.9):
        q = law.ppf(p)
        frac = sum(y <= q for y in xs) / len(xs)
        if abs(frac - p) > 4 * math.sqrt(p * (1 - p) / len(xs)):
            msg = f"route X fails: {name} p={p} fraction {frac}"
            raise RuntimeError(msg)


def distribution_tests(gen: Any) -> None:  # noqa: ANN401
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
                                           (a, b, stats.beta(a, b)))
                else:
                    d1, d2 = q
                    xs = [d[0] for d in sample]
                    # t is increasing in x, so the KS statistic of t is that of x.
                    ts = [d1 * mpmath.mpf(x) / (d1 * mpmath.mpf(x) + d2) for x in xs]
                    check_distribution(gen, f"F {case}", xs, ts,
                                       (d1 / 2, d2 / 2, stats.f(d1, d2)))


def write(gen: Any, typ: Any, date: str) -> None:  # noqa: ANN401
    """Write one data file."""
    found = [r for fn, cases in CASES for case, q in cases.items()
             for r in rows(gen, fn, typ, case, q)]
    ks = {}
    for fn in FUNCTIONS:
        worst = max(r[5] for r in found if r[0] == fn)
        ks[fn] = shared.pow2_at_least(4 * worst)
        gen.notes.append(f"mirror error {fn} {typ.name} {worst:.2f}")
    lines = []
    for fn, variant, params, o, scale, _err, x in found:
        args = ",".join(repr(p) for p in params)
        xt = repr(x) if abs(x - float(o)) <= 1e-6 * scale else "-"
        lines.append("\t".join([fn, variant, args, "-", repr(float(o)), mpmath.nstr(o, 30),
                                repr(scale), str(ks[fn]), xt]))
    bad = [(fn, c, [typ.round(p) for p in q], f"InvalidInput:{n}") for fn, c, q, n in BAD]
    tiny = [1e-20, 1e-20]
    s = gen.sampler(typ.name, typ, 1)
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
        "# route S (KS D sqrt(N)) and mirror errors: " + "; ".join(gen.notes),
        "# rows not written (G10): " + (", ".join(f"{k}: {v}" for k, v in gen.dropped.items())
                                        or "none"),
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx",
    ]
    name = "dirichlet.tsv" if typ.name == "f64" else "dirichlet_f32.tsv"
    (OUT / name).write_text("\n".join(head + lines) + "\n", encoding="utf-8")
    print(name, len(lines), dict(gen.dropped), gen.notes)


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
