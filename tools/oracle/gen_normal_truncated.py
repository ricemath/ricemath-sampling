"""Make tests/data/normal_truncated.tsv and normal_truncated_f32.tsv.

Run: nice -n 10 python -I tools/oracle/gen_normal_truncated.py --date YYYY-MM-DD

Imports methods.py and gen_fixtures.py read-only. Route O is the stated method of
normal_truncated in mpmath at 60 digits on the same words; route X is its float64 mirror
(numpy); route S is a Kolmogorov-Smirnov test of mirror samples against the mpmath
distribution function of the truncated normal.
"""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys
from dataclasses import dataclass

import mpmath
import numpy as np
import scipy
from scipy import stats

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
m = importlib.import_module("methods")
g = importlib.import_module("gen_fixtures")
tables = importlib.import_module("tables")

VERSION = "1.0"
OUT = HERE.parent.parent / "tests" / "data"
INF = math.inf
INTERVALS = [("a0", 0.0, INF), ("a1b2", 1.0, 2.0), ("a3b301", 3.0, 3.01), ("a5", 5.0, INF),
             ("a10b1e3", 10.0, 1e3), ("m1p1", -1.0, 1.0), ("m01p01", -0.1, 0.1),
             ("ninf_m5", -INF, -5.0), ("a37b38", 37.0, 38.0)]
SEEDS = [1, 2, 3, 5, 8, 13]
DRAWS = [(s, i) for s in SEEDS for i in (0, 3)]


class TSampler(m.Sampler):
    """The sampler of methods.py with the truncated normal."""

    def uniform_proposal(self, lo: m.Num, hi: m.Num, log_ratio: object) -> tuple[m.Num, m.Num]:
        """Return (z, scale) of the uniform proposal with the acceptance test log_ratio."""
        a = self.a
        width = hi - lo
        for _ in range(m.ROUND_LIMIT):
            z = lo + width * self.open()
            z = z if z < hi else hi
            if self.decide(a.fn("ln", self.fine()), log_ratio(z), "<="):  # type: ignore[operator]
                return z, abs(lo) + abs(hi) if a.finite(hi) else abs(lo)
        raise m.RejectedError

    def core(self, lo: m.Num, hi: m.Num) -> tuple[m.Num, m.Num]:
        """Return (z, scale) for [lo, hi] with lo >= 0 or lo < 0 < hi."""
        a = self.a
        width = hi - lo
        if lo >= 0:
            if width <= a.c(1.0) / (lo if lo > 1 else a.c(1.0)):
                lo2 = lo * lo
                return self.uniform_proposal(lo, hi, lambda z: (lo2 - z * z) * a.c(0.5))
            for _ in range(m.ROUND_LIMIT):
                z, s = self.normal_tail(lo)
                if z <= hi:
                    return z, s
            raise m.RejectedError
        if width >= a.fn("sqrt", a.c(2.0) * a.pi(self.typ)):
            for _ in range(m.ROUND_LIMIT):
                z, s = self.standard_normal()
                if lo <= z <= hi:
                    return z, s
            raise m.RejectedError
        return self.uniform_proposal(lo, hi, lambda z: -(a.c(0.5) * z) * z)

    def normal_truncated(self, lower: m.Num, upper: m.Num) -> tuple[m.Num, m.Num]:
        """Return (z, scale) of the standard normal on [lower, upper]."""
        if upper <= 0:
            z, s = self.core(-upper, -lower)
            return -z, s
        return self.core(lower, upper)

    def normal_between(self, mean: m.Num, sd: m.Num, lower: m.Num, upper: m.Num) -> tuple:
        """Return (y, scale) of the normal on [lower, upper]."""
        z, s = self.normal_truncated((lower - mean) / sd, (upper - mean) / sd)
        y = mean + sd * z
        y = y if y > lower else lower
        y = y if y < upper else upper
        return y, abs(mean) + 2 * abs(sd) * s


@dataclass
class TGen(g.Gen):
    """The rows of one run, with the truncated sampler."""

    def sampler(self, kind: str, typ: m.Typ, seed: int) -> m.Sampler:
        """Return a truncated-normal sampler."""
        return TSampler(m.Arith(kind), typ, m.SplitMix64(seed), self.zig[0], self.zig[1])


def bad_truncated(p: list[float]) -> str | None:
    """Return the error of the arguments of normal_truncated."""
    if math.isnan(p[0]):
        return "InvalidInput:lower"
    if math.isnan(p[1]) or p[0] >= p[1]:
        return "InvalidInput:upper"
    return None


def bad_between(p: list[float]) -> str | None:
    """Return the error of the arguments of normal_between."""
    if not math.isfinite(p[0]):
        return "InvalidInput:mean"
    if not (math.isfinite(p[1]) and p[1] > 0):
        return "InvalidInput:std_dev"
    return bad_truncated([(p[2] - p[0]) / p[1], (p[3] - p[0]) / p[1]])


def rows(gen: TGen) -> None:
    """Add every row."""
    g.add_float(gen, "normal_truncated", lambda s, q: s.normal_truncated(q[0], q[1]),
                [(c, [lo, hi]) for c, lo, hi in INTERVALS]
                + [("nan_lower", [math.nan, 1.0]), ("nan_upper", [0.0, math.nan]),
                   ("equal", [1.0, 1.0]), ("reversed", [2.0, 1.0])],
                DRAWS, bad_truncated)
    g.add_float(gen, "normal_between", lambda s, q: s.normal_between(q[0], q[1], q[2], q[3]),
                [("std", [0.0, 1.0, -1.0, 2.0]), ("shift", [100.0, 5.0, 90.0, INF]),
                 ("narrow", [-3.0, 0.5, -3.1, -2.9]), ("below", [0.0, 1.0, -INF, -5.0]),
                 ("nan_mean", [math.nan, 1.0, 0.0, 1.0]), ("zero_sd", [0.0, 0.0, -1.0, 1.0]),
                 ("inf_sd", [0.0, INF, -1.0, 1.0]), ("empty", [0.0, 1.0, 1.0, 1.0])],
                [(s, i) for s in SEEDS for i in (0, 3)], bad_between)


def truncated_cdf(lo: float, hi: float) -> object:
    """Return the cdf of the standard normal truncated to [lo, hi] (mpmath, 30 digits)."""
    mpmath.mp.dps = 30
    cdf = mpmath.ncdf
    lo_m, hi_m = mpmath.mpf(lo), mpmath.mpf(hi)
    flip = hi_m <= 0  # use the upper tail so that the mpmath values keep their digits
    if flip:
        lo_m, hi_m = -hi_m, -lo_m
    p_lo, p_hi = (cdf(lo_m), cdf(hi_m)) if lo_m < 0 else (None, None)
    q_lo = mpmath.ncdf(-lo_m)  # P(X > lo)
    q_hi = mpmath.ncdf(-hi_m)

    def f(x: float) -> float:
        """Return P(X <= x | lo <= X <= hi)."""
        xm = -mpmath.mpf(x) if flip else mpmath.mpf(x)
        if p_lo is not None:
            val = (cdf(xm) - p_lo) / (p_hi - p_lo)
        else:
            val = (q_lo - mpmath.ncdf(-xm)) / (q_lo - q_hi)
        return float(1 - val) if flip else float(val)

    return f


def route_s(gen: TGen) -> None:
    """KS tests of 4000 float64 mirror samples (mirrored when the interval is below 0)."""
    for name, lo, hi in INTERVALS:
        s = gen.sampler("f64", m.F64, 20261201)
        vals = [float(s.normal_truncated(np.float64(lo), np.float64(hi))[0])
                for _ in range(g.KS_N)]
        d = g.ks(vals, truncated_cdf(lo, hi))  # type: ignore[arg-type]
        gen.notes.append(f"normal_truncated {name} {d:.2f}")
        if d > g.KS_C:
            msg = f"route S: KS test failed for {name}: {d}"
            raise RuntimeError(msg)


def route_x_note() -> str:
    """Return a scipy check of the interval [1, 2] mean (route X evidence)."""
    return f"scipy truncnorm [1,2] mean {stats.truncnorm.mean(1.0, 2.0):.6f}"


def write(typ: m.Typ, gen: TGen, ks_: dict, date: str) -> None:
    """Write one data file."""
    rs = gen.frows[typ.name]
    name = "normal_truncated.tsv" if typ.name == "f64" else "normal_truncated_f32.tsv"
    lines = [
        (f"# generator: tools/oracle/gen_normal_truncated.py {VERSION}; python"
         f" {platform.python_version()}; mpmath {mpmath.__version__}; numpy {np.__version__};"
         f" scipy {scipy.__version__}; date {date}"),
        f"# file: {typ.name} values of normal_truncated and normal_between; {len(rs)} rows",
        "# columns as tests/fixtures/values.tsv; the variant <case>/s<seed>/i<index> is sample"
        " number index of SplitMix64(seed)",
        "# route O: the stated method in mpmath at 60 digits; check |y - o| <= k * eps * scale",
        "# G9 bound: k is the smallest power of two >= 4 * (largest float mirror error), at least 16",
        "# route S: " + "; ".join(gen.notes),
        "# rows not written (G10): " + (", ".join(f"{k}: {v}" for k, v in
                                               sorted(gen.dropped.items())) or "none"),
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx",
    ]
    for r in rs:
        args = ",".join(g.text(a) for a in r.args)
        if r.error != "-":
            lines.append("\t".join([r.function, r.variant, args, r.error] + ["-"] * 5))
            continue
        k = ks_.get((typ.name, r.function), g.K_MIN)
        x = g.text(r.x) if r.x is not None and math.isfinite(r.x) and abs(
            r.x - float(r.o)) <= g.X_DROP * max(r.scale, 1e-300) else "-"
        lines.append("\t".join([r.function, r.variant, args, "-", g.cell(r.o),
                                mpmath.nstr(r.o, 30), g.text(r.scale), str(k), x]))
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Make the data files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    mpmath.mp.dps = g.DPS
    gen = TGen()
    r, v, xs, fs, worst = tables.table()
    if worst > 1e-40:
        msg = f"route S: the ziggurat layers differ in area: {worst}"
        raise RuntimeError(msg)
    gen.zig = ([float(x) for x in xs], [float(x) for x in fs])
    rows(gen)
    mpmath.mp.dps = 20
    route_s(gen)
    mpmath.mp.dps = g.DPS
    gen.notes.append(route_x_note())
    ks_ = g.set_k(gen)
    gen.notes.pop(-2)  # the mirror errors are in k; keep the header short
    for typ in (m.F64, m.F32):
        write(typ, gen, ks_, args.date)
    print({t: len(rs) for t, rs in gen.frows.items()}, dict(gen.dropped))


if __name__ == "__main__":
    main()
