"""Make the fixtures of ricemath-sampling: python3 -I tools/oracle/gen_fixtures.py --date D.

Writes tests/fixtures/values.tsv and values_f32.tsv (samplers with a float value),
tests/fixtures/integers.tsv (samplers with integer values, exact), src/tables.rs (the
ziggurat table) and tests/fixtures/MANIFEST. The methods are in methods.py, the table in
tables.py. Every sample is replayed from SplitMix64 seeds (tests/common/rng.rs): the crate
must give the same value from the same words.

Routes: O = the stated method in mpmath at 60 digits on the same words, with the table values
and the constants rounded to the type, each decision exact (column o). S = an independent
check: the quantile by a root of the distribution function (inversion samplers), the
equal-area check of the ziggurat table, the exact probabilities of an alias table, the
enumeration of every word sequence of small cases (shuffle, choose_sorted, reservoir), and a
distribution test of the float64 mirror (Kolmogorov-Smirnov or chi-square) for the rejection
samplers. The generator stops when a route S check fails. X = scipy.stats quantiles
(inversion samplers) or the float64 mirror of the method (others), column x.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from collections import Counter
from collections.abc import Callable
from dataclasses import dataclass, field
from itertools import permutations, product

import mpmath
import numpy as np
import scipy
from scipy import stats

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

m = importlib.import_module("methods")
tables = importlib.import_module("tables")

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
OUT = FIX  # the folder of the output; --density K > 1 sets it to --out
DPS = 60
S_TOL = mpmath.mpf(10) ** -40
K_MIN = 16
X_DROP = 1e-6
MARGIN = {"f64": 2.0**-40, "f32": 2.0**-14}
SOURCES = [
    "tools/oracle/methods.py",
    "tools/oracle/tables.py",
    "tools/oracle/gen_fixtures.py",
]
TABLE_RS = "src/tables.rs"
SEEDS = [1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233]
INDICES = [0, 1, 2, 7, 30]
KS_N = 4000
KS_C = 1.95  # D * sqrt(N) above this is a failure (p about 0.001)
CHI2_LIMIT = 3.0  # (chi2 - dof) / sqrt(2 dof) above this is a failure
DENSITY = 1  # --density K: K times the points of every grid (1: the committed fixtures)


def dseeds(base: list[int] | tuple[int, ...]) -> list[int]:
    """Return grid seeds as u64, matching the masked state of SplitMix64."""
    if DENSITY == 1:
        return [s & m.MASK for s in base]
    return [v & m.MASK for s in base
            for v in (s, *(s * 1_000_003 + j for j in range(1, DENSITY)))]


def seeds(n: int | None = None) -> list[int]:
    """Return the first n seeds of SEEDS (all when n is None) at the density."""
    return dseeds(SEEDS if n is None else SEEDS[:n])


def dindex(base: tuple[int, ...] | list[int]) -> list[int]:
    """Return the sample indices of a grid at the density: the base, then the next missing ones."""
    if DENSITY == 1:
        return list(base)
    out = list(base)
    v = 0
    while len(out) < len(base) * DENSITY:
        if v not in out:
            out.append(v)
        v += 1
    return out


@dataclass
class FRow:
    """One row of values.tsv or values_f32.tsv."""

    function: str
    variant: str
    args: list[float]
    error: str = "-"
    o: mpmath.mpf | None = None
    scale: float = 0.0
    x: float | None = None
    mirror_err: float = 0.0


@dataclass
class Gen:
    """The rows and the statistics of one run."""

    frows: dict[str, list[FRow]] = field(default_factory=lambda: {"f64": [], "f32": []})
    irows: list[tuple[str, str, str, str, str]] = field(default_factory=list)
    dropped: Counter[str] = field(default_factory=Counter)
    s_worst: float = 0.0
    s_count: int = 0
    notes: list[str] = field(default_factory=list)
    zig: tuple[list[float], list[float]] = ([], [])

    def sampler(self, kind: str, typ: m.Typ, seed: int) -> m.Sampler:
        """Return a sampler of one arithmetic for one type."""
        return m.Sampler(m.Arith(kind), typ, m.SplitMix64(seed), self.zig[0], self.zig[1])


def text(v: float) -> str:
    """Return the shortest round-trip text of a float (nan, inf, -inf)."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two >= v, at least K_MIN."""
    k = K_MIN
    while k < v:
        k *= 2
    return k


def variant_of(case: str, seed: int, index: int) -> str:
    """Return the variant text <case>/s<seed>/i<index>."""
    return f"{case}/s{seed}/i{index}"


# ---------------------------------------------------------------- float samplers

Draw = Callable[[m.Sampler, list], tuple]


class EarlyOverflowError(Exception):
    """A sample before the sample of the row has no value (the Rust sampler stops there)."""


DROP_REASON = {m.RejectedError: "round limit",
               EarlyOverflowError: "an earlier sample of the seed has no value"}


def draw_to(draw: Draw, s: m.Sampler, q: list, index: int, limit: float | None) -> tuple:
    """Return draw number `index`; raise EarlyOverflowError when an earlier one exceeds `limit`."""
    for k in range(index + 1):
        value, scale = draw(s, q)
        if k < index and limit is not None and abs(value) > limit:
            raise EarlyOverflowError
    return value, scale


def run_float(gen: Gen, typ: m.Typ, sampler: tuple[str, Draw], case: tuple[str, list[float]],
              pick: tuple[int, int]) -> FRow | None:
    """Return the row of draw number `index` of a seed, or None when it is dropped.

    `sampler` is (function name, draw), `case` is (case name, parameters), `pick` is
    (seed, index).
    """
    fn, draw = sampler
    case_name, params = case
    seed, index = pick
    row = FRow(fn, variant_of(case_name, seed, index), params)
    runs = {}
    for kind in ("mp", typ.name):
        s = gen.sampler(kind, typ, seed)
        q = [s.a.c(p) for p in params]
        try:
            value, scale = draw_to(draw, s, q, index, typ.max if kind == "mp" else None)
        except (m.RejectedError, EarlyOverflowError) as e:
            gen.dropped[DROP_REASON[type(e)]] += 1
            return None
        runs[kind] = (value, scale, s.decisions)
    o, scale, dec = runs["mp"]
    fv, _fs, fdec = runs[typ.name]
    if [d for d, _ in dec] != [d for d, _ in fdec]:
        gen.dropped["a float decision differs from the exact one"] += 1
        return None
    if any(mg < MARGIN[typ.name] for _, mg in dec):
        gen.dropped["an exact decision is too close to its threshold"] += 1
        return None
    if abs(o) > typ.max:
        row.error = "NoValue"
        return row
    if 0 < abs(o) < typ.tiny:
        gen.dropped["value below the smallest normal value of the type"] += 1
        return None
    row.o = o
    row.scale = float(abs(o) + scale) if scale is not None else float(abs(o))
    unit = typ.eps * row.scale
    row.mirror_err = 0.0 if unit == 0 else float(abs(mpmath.mpf(float(fv)) - o)) / unit
    if fn not in INVERSION:
        xs = gen.sampler("f64", typ, seed)
        q = [xs.a.c(p) for p in params]
        for _ in range(index + 1):
            xv, _ = draw(xs, q)
        row.x = float(xv)
    return row


def add_float(gen: Gen, sampler: tuple[str, Draw], cases: list[tuple[str, list[float]]],
              draws: list[tuple[int, int]], invalid: Callable[[list[float]], str | None]) -> None:
    """Add the rows of one float sampler (function name, draw) for both types."""
    fn = sampler[0]
    for typ in (m.F64, m.F32):
        for case, raw in cases:
            params = [typ.round(p) for p in raw]
            bad = invalid(params)
            if bad is not None:
                gen.frows[typ.name].append(FRow(fn, f"{case}/s1/i0", params, error=bad))
                continue
            for seed, index in draws:
                row = run_float(gen, typ, sampler, (case, params), (seed, index))
                if row is not None:
                    gen.frows[typ.name].append(row)


def check_s(gen: Gen, a: mpmath.mpf, b: mpmath.mpf, scale: float, what: str) -> None:
    """Record a route S difference; stop when it is too large."""
    d = abs(a - b) / max(mpmath.mpf(scale), mpmath.mpf(10) ** -300)
    gen.s_count += 1
    gen.s_worst = max(gen.s_worst, float(d))
    if d > S_TOL:
        msg = f"route S differs from route O: {what}: {a} {b}"
        raise RuntimeError(msg)


def pos(name: str) -> Callable[[float], str | None]:
    """Return a check: finite and > 0."""
    return lambda v: None if math.isfinite(v) and v > 0 else f"InvalidInput:{name}"


def fin(name: str) -> Callable[[float], str | None]:
    """Return a check: finite."""
    return lambda v: None if math.isfinite(v) else f"InvalidInput:{name}"


def rules(*checks: Callable[[float], str | None]) -> Callable[[list[float]], str | None]:
    """Return the check of a parameter list: the first failing check in order."""
    def run(params: list[float]) -> str | None:
        for c, p in zip(checks, params, strict=True):
            bad = c(p)
            if bad is not None:
                return bad
        return None
    return run


# ---------------------------------------------------------------- inversion

INVERSION = {
    "exponential": (["rate"], rules(pos("rate"))),
    "weibull": (["shape", "scale"], rules(pos("shape"), pos("scale"))),
    "gumbel": (["location", "scale"], rules(fin("location"), pos("scale"))),
    "logistic": (["location", "scale"], rules(fin("location"), pos("scale"))),
    "cauchy": (["location", "scale"], rules(fin("location"), pos("scale"))),
    "pareto": (["shape", "scale"], rules(pos("shape"), pos("scale"))),
}
INV_CASES = {
    "exponential": [("one", [1.0]), ("fast", [1e6]), ("slow", [1e-6]), ("third", [0.3])],
    "weibull": [("k1", [1.0, 1.0]), ("k05", [0.5, 2.0]), ("k3", [3.0, 0.1]), ("k20", [20.0, 1e3])],
    "gumbel": [("std", [0.0, 1.0]), ("shift", [100.0, 0.25]), ("neg", [-3.0, 7.0])],
    "logistic": [("std", [0.0, 1.0]), ("shift", [5.0, 0.5]), ("wide", [-1e3, 1e2])],
    "cauchy": [("std", [0.0, 1.0]), ("shift", [2.0, 0.01]), ("wide", [-50.0, 1e4])],
    "pareto": [("a1", [1.0, 1.0]), ("a3", [3.0, 0.5]), ("heavy", [0.2, 2.0]),
               ("huge", [0.002, 1.0])],
}
INV_BAD = {
    "exponential": [("zero_rate", [0.0]), ("nan_rate", [math.nan]), ("inf_rate", [math.inf])],
    "weibull": [("neg_shape", [-1.0, 1.0]), ("zero_scale", [1.0, 0.0])],
    "gumbel": [("inf_location", [math.inf, 1.0]), ("neg_scale", [0.0, -1.0])],
    "logistic": [("nan_location", [math.nan, 1.0]), ("zero_scale", [0.0, 0.0])],
    "cauchy": [("nan_scale", [0.0, math.nan])],
    "pareto": [("zero_shape", [0.0, 1.0]), ("inf_scale", [1.0, math.inf])],
}


def cdf_root(fn: str, q: list[mpmath.mpf], tail: tuple[int, mpmath.mpf, mpmath.mpf],
             start: mpmath.mpf) -> mpmath.mpf:
    """Return route S: x with F(x) = p (side 0) or 1 - F(x) = p (side 1), by findroot.

    The Cauchy tail probability is atan(scale / |x - location|) / pi_t, with the constant pi of
    the type (pi_t), as the method uses it.
    """
    side, p, pi_t = tail
    a, b = (q[0], q[1]) if len(q) > 1 else (q[0], q[0])
    lower = {
        "exponential": lambda x: -mpmath.expm1(-a * x),
        "weibull": lambda x: -mpmath.expm1(-((x / b) ** a)),
        "gumbel": lambda x: mpmath.exp(-mpmath.exp(-(x - a) / b)),
        "logistic": lambda x: 1 / (1 + mpmath.exp(-(x - a) / b)),
        "cauchy": lambda x: mpmath.atan(b / (a - x)) / pi_t,
        "pareto": lambda x: -mpmath.expm1(a * mpmath.log(b / x)),
    }
    upper = {
        "exponential": lambda x: mpmath.exp(-a * x),
        "weibull": lambda x: mpmath.exp(-((x / b) ** a)),
        "gumbel": lambda x: -mpmath.expm1(-mpmath.exp(-(x - a) / b)),
        "logistic": lambda x: 1 / (1 + mpmath.exp((x - a) / b)),
        "cauchy": lambda x: mpmath.atan(b / (x - a)) / pi_t,
        "pareto": lambda x: (b / x) ** a,
    }
    g = (lower if side == 0 else upper)[fn]
    if fn in {"exponential", "weibull", "pareto"}:
        y = mpmath.findroot(lambda y: mpmath.log(g(mpmath.exp(y))) - mpmath.log(p),
                            mpmath.log(start), verify=False)
        return mpmath.exp(y)
    return mpmath.findroot(lambda x: mpmath.log(g(x)) - mpmath.log(p), start, verify=False)


def scipy_quantile(fn: str, q: list[float], side: int, p: float) -> float:
    """Return route X: the scipy.stats quantile (ppf for side 0, isf for side 1)."""
    dist = {
        "exponential": lambda: stats.expon(scale=1 / q[0]),
        "weibull": lambda: stats.weibull_min(q[0], scale=q[1]),
        "gumbel": lambda: stats.gumbel_r(loc=q[0], scale=q[1]),
        "logistic": lambda: stats.logistic(loc=q[0], scale=q[1]),
        "cauchy": lambda: stats.cauchy(loc=q[0], scale=q[1]),
        "pareto": lambda: stats.pareto(q[0], scale=q[1]),
    }[fn]()
    with np.errstate(all="ignore"):
        return float(dist.ppf(p) if side == 0 else dist.isf(p))


def deep_tail_seeds() -> list[tuple[int, int]]:
    """Return seeds whose first fine word has 3, 20, 40 and 63 leading zeros, each side once.

    Word 1 of the seed is set (seed_for); word 0 (the side bit) follows from it, so the low
    bits of word 1 are stepped until each side is found.
    """
    out = []
    for zeros in (3, 20, 40, 63):
        sides: dict[int, int] = {}
        step = 0
        while len(sides) < 2:
            word = (1 << (63 - zeros)) | step
            seed = m.seed_for(word, 1)
            sides.setdefault(m.SplitMix64(seed).next() >> 63, seed)
            step += 1
        out += [(sides[0], 0), (sides[1], 0)]
    return out


def inversion_rows(gen: Gen) -> None:
    """Add the rows of the inversion samplers (routes O, S, X)."""
    draws = [(s, i) for s in seeds(6) for i in dindex((0, 3))] + deep_tail_seeds()
    for fn, (_names, check) in INVERSION.items():
        def draw(s: m.Sampler, q: list, fn: str = fn) -> tuple:
            return s.inversion(fn, q)[0], None
        cases = INV_CASES[fn] + INV_BAD[fn]
        add_float(gen, (fn, draw), cases, draws, check)
    for typ in (m.F64, m.F32):
        for row in gen.frows[typ.name]:
            if row.function not in INVERSION or row.error != "-":
                continue
            seed, index = (int(t[1:]) for t in row.variant.split("/")[-2:])
            s = gen.sampler("mp", typ, seed)
            q = [s.a.c(p) for p in row.args]
            for _ in range(index + 1):
                _v, side, p = s.inversion(row.function, q)
            fn = row.function
            dq = [mpmath.mpf(v) for v in row.args]
            pi_t = mpmath.mpf(typ.round(math.pi))
            row.scale = float(abs(row.o) + derivative_scale(fn, dq, side, p, pi_t))
            try:
                root = cdf_root(fn, dq, (side, p, pi_t), row.o)
            except ValueError as e:
                msg = f"route S: no root for {fn} {row.variant} {row.args} side={side} p={p}"
                raise RuntimeError(msg) from e
            check_s(gen, root, row.o, row.scale, row.variant)
            x = scipy_quantile(fn, [float(v) for v in row.args], side, float(p))
            row.x = x
            mirror = gen.sampler(typ.name, typ, seed)
            mq = [mirror.a.c(p_) for p_ in row.args]
            for _ in range(index + 1):
                fv, _s, _p = mirror.inversion(fn, mq)
            row.mirror_err = float(abs(mpmath.mpf(float(fv)) - row.o)) / (typ.eps * row.scale)


def closed_form(fn: str, q: list[mpmath.mpf], side: int, p: mpmath.mpf,
                pi_t: mpmath.mpf) -> mpmath.mpf:
    """Return the quantile (for the derivatives of the scale)."""
    lo = side == 0
    e = -mpmath.log1p(-p) if lo else -mpmath.log(p)
    if fn == "exponential":
        return e / q[0]
    if fn == "weibull":
        return q[1] * e ** (1 / q[0])
    if fn == "pareto":
        return q[1] * mpmath.exp(e / q[0])
    if fn == "gumbel":
        inner = -mpmath.log(p) if lo else -mpmath.log1p(-p)
        return q[0] - q[1] * mpmath.log(inner)
    lg = mpmath.log(p) - mpmath.log1p(-p)
    if fn == "logistic":
        return q[0] + q[1] * lg if lo else q[0] - q[1] * lg
    c = q[1] / mpmath.tan(pi_t * p)
    return q[0] - c if lo else q[0] + c


def derivative_scale(fn: str, q: list[mpmath.mpf], side: int, p: mpmath.mpf,
                     pi_t: mpmath.mpf) -> mpmath.mpf:
    """Return sum |a do/da| over the parameters and p (the conditioning of the result).

    Each term is the derivative in t of the quantile with a * exp(t) in place of a, at t = 0.
    """
    total = abs(mpmath.diff(lambda t: closed_form(fn, q, side, p * mpmath.exp(t), pi_t), 0))
    for k in range(len(q)):
        def g(t: mpmath.mpf, k: int = k) -> mpmath.mpf:
            qq = list(q)
            qq[k] = q[k] * mpmath.exp(t)
            return closed_form(fn, qq, side, p, pi_t)
        total += abs(mpmath.diff(g, 0))
    return total


# ---------------------------------------------------------------- normal and gamma

def normal_rows(gen: Gen) -> None:
    """Add the rows of standard_normal, normal and normal_tail."""
    tail_words = [0xFFFF_F000_0000_0000, 0xFFE0_0000_0000_0000 | 0x100]
    wedge_words = [0xFFF0_0000_0000_0000 | 200, 0xFF00_0000_0000_0000 | 255,
                   0xFFC0_0000_0000_0000 | 0x17F, 0xFFFF_0000_0000_0000 | 1]
    crafted = [(m.seed_for(w, 0), 0) for w in tail_words + wedge_words]
    draws = [(s, i) for s in seeds() for i in dindex(INDICES)] + crafted
    add_float(gen, ("standard_normal", lambda s, _q: s.standard_normal()), [("std", [])],
              draws, lambda _p: None)
    add_float(gen, ("normal", lambda s, q: s.normal(q[0], q[1])),
              [("std", [0.0, 1.0]), ("shift", [1e3, 0.5]), ("small", [-2e-3, 1e-6]),
               ("zero_sd", [4.0, 0.0]), ("big", [0.0, 1e300]),
               ("nan_mean", [math.nan, 1.0]), ("neg_sd", [0.0, -1.0]),
               ("inf_sd", [0.0, math.inf])],
              [(s, i) for s in seeds(6) for i in dindex((0, 2))],
              rules(fin("mean"), lambda v: None if math.isfinite(v) and v >= 0
                    else "InvalidInput:standard_deviation"))
    deep = [(m.seed_for(w, 0), 0) for w in (1 << 3, 1 << 30, 1)]
    add_float(gen, ("normal_tail", lambda s, q: s.normal_tail(q[0])),
              [("a0", [0.0]), ("a1", [1.0]), ("r", [3.6541528853610088]), ("a10", [10.0]),
               ("a1e3", [1e3]), ("a2p32", [4294967296.0]), ("neg", [-1.0]),
               ("nan", [math.nan]), ("big", [1e10])],
              [(s, i) for s in seeds(8) for i in dindex((0, 4))] + deep,
              rules(lambda v: None if math.isfinite(v) and 0 <= v <= 2.0**32
                    else "InvalidInput:a"))


def gamma_rows(gen: Gen) -> None:
    """Add the rows of gamma, beta, chi_squared and student_t."""
    draws = [(s, i) for s in seeds(8) for i in dindex((0, 3))]
    add_float(gen, ("gamma", lambda s, q: s.gamma(q[0], q[1])),
              [("a1", [1.0, 1.0]), ("a2_5", [2.5, 0.1]), ("a100", [100.0, 3.0]),
               ("a1e6", [1e6, 1.0]), ("a03", [0.3, 1.0]), ("a01", [0.1, 2.0]),
               ("zero_shape", [0.0, 1.0]), ("neg_scale", [1.0, -2.0]),
               ("inf_shape", [math.inf, 1.0])],
              draws, rules(pos("shape"), pos("scale")))
    add_float(gen, ("beta", lambda s, q: s.beta(q[0], q[1])),
              [("half", [0.5, 0.5]), ("a2b5", [2.0, 5.0]), ("a01b3", [0.1, 3.0]),
               ("big", [300.0, 200.0]), ("zero_a", [0.0, 1.0]), ("nan_b", [1.0, math.nan])],
              draws, rules(pos("a"), pos("b")))
    add_float(gen, ("chi_squared", lambda s, q: s.chi_squared(q[0])),
              [("k1", [1.0]), ("k3", [3.0]), ("k50", [50.0]), ("k05", [0.5]),
               ("zero", [0.0])],
              draws, rules(pos("degrees_of_freedom")))
    add_float(gen, ("student_t", lambda s, q: s.student_t(q[0])),
              [("nu1", [1.0]), ("nu3", [3.0]), ("nu30", [30.0]), ("nu05", [0.5]),
               ("nu1e6", [1e6]), ("neg", [-1.0])],
              draws, rules(pos("degrees_of_freedom")))


# ---------------------------------------------------------------- uniform and stratified

def uniform_rows(gen: Gen) -> None:
    """Add the rows of uniform_open (exact) and uniform_fine (exact)."""
    words = [0, 1, (1 << 11) - 1, 1 << 11, 1 << 40, 1 << 63, (1 << 63) - 1, (1 << 64) - 1,
             0x9E3779B97F4A7C15, 0x0123456789ABCDEF, (1 << 64) - (1 << 11), 3 << 62]
    for typ in (m.F64, m.F32):
        for w in words:
            v = m.uniform_open_value(w, typ.m)
            gen.frows[typ.name].append(FRow("uniform_open", f"b{w}", [], o=mpmath.mpf(v)))
    crafted = [(m.seed_for(w, 0), 0) for w in (1, 1 << 10, 1 << 63, (1 << 64) - 1, 1 << 40)]
    draws = [(s, i) for s in seeds() for i in dindex((0, 5))] + crafted
    add_float(gen, ("uniform_fine", lambda s, _q: (s.fine(), None)), [("fine", [])], draws,
              lambda _p: None)
    for typ in (m.F64, m.F32):
        for row in gen.frows[typ.name]:
            if row.function in {"uniform_open", "uniform_fine"}:
                row.scale = 0.0


def stratified_rows(gen: Gen) -> None:
    """Add the rows of stratified and latin_hypercube (value i of the output slice)."""
    for typ in (m.F64, m.F32):
        for n0, seed in ((1, 3), (4, 5), (10, 8)):
            n = n0 * DENSITY
            vals = gen.sampler("mp", typ, seed).stratified(n)
            mir = gen.sampler(typ.name, typ, seed).stratified(n)
            xs = gen.sampler("f64", typ, seed).stratified(n)
            for i in range(n):
                gen.frows[typ.name].append(stratum_row(
                    ("stratified", f"n{n}", [float(n)]), (seed, i),
                    (vals[i], mir[i], xs[i]), typ))
            check_strata([vals], n, "stratified")
        gen.frows[typ.name].append(FRow("stratified", "empty/s1/i0", [0.0],
                                        error="InvalidInput:out"))
        for n0, dim, seed in ((1, 2, 2), (5, 1, 3), (7, 3, 13), (16, 2, 21)):
            n = n0 * DENSITY
            vals = gen.sampler("mp", typ, seed).latin_hypercube(n, dim)
            mir = gen.sampler(typ.name, typ, seed).latin_hypercube(n, dim)
            xs = gen.sampler("f64", typ, seed).latin_hypercube(n, dim)
            for i in range(n * dim):
                gen.frows[typ.name].append(stratum_row(
                    ("latin_hypercube", f"n{n}/d{dim}", [float(n), float(dim)]), (seed, i),
                    (vals[i], mir[i], xs[i]), typ))
            check_strata([vals[j::dim] for j in range(dim)], n, "latin_hypercube")
        for case, args, err in (("zero_n", [0.0, 1.0], "InvalidInput:n"),
                                ("zero_dim", [3.0, 0.0], "InvalidInput:out")):
            gen.frows[typ.name].append(FRow("latin_hypercube", f"{case}/s1/i0", args, error=err))


def stratum_row(name: tuple[str, str, list[float]], pick: tuple[int, int],
                vals: tuple[mpmath.mpf, float, float], typ: m.Typ) -> FRow:
    """Return one row of a stratified sample.

    `name` is (function, case, arguments), `pick` is (seed, index), `vals` is (exact value,
    mirror value, route X value).
    """
    fn, case, args = name
    seed, i = pick
    o, mir, x = vals
    scale = float(2 * abs(o))
    err = float(abs(mpmath.mpf(float(mir)) - o)) / (typ.eps * scale)
    return FRow(fn, variant_of(case, seed, i), args, o=o, scale=scale, x=float(x),
                mirror_err=err)


def check_strata(columns: list[list[mpmath.mpf]], n: int, what: str) -> None:
    """Route S: each column has one value in each stratum [k / n, (k + 1) / n)."""
    for col in columns:
        if sorted(int(mpmath.floor(v * n)) for v in col) != list(range(n)):
            msg = f"route S: {what}: a column is not a Latin permutation"
            raise RuntimeError(msg)


# ---------------------------------------------------------------- integer samplers

def int_row(gen: Gen, fn: str, variant: str, args: list, out: list[int] | str) -> None:
    """Add one row of integers.tsv; `out` is the list of integers, or the error name."""
    a = ",".join(str(v) for v in args) if args else "-"
    if isinstance(out, str):
        gen.irows.append((fn, variant, a, out, "-"))
    else:
        gen.irows.append((fn, variant, a, "-", ",".join(str(v) for v in out) or "-"))


def integer_rows(gen: Gen) -> None:
    """Add the rows of the exact integer samplers."""
    splitmix_rows(gen)
    below_rows(gen)
    permutation_rows(gen)
    alias_rows(gen)
    bernoulli_rows(gen)
    weighted_rows(gen)


def splitmix_rows(gen: Gen) -> None:
    """Add the exact test-generator rows, including the density-10 regressions."""
    # Density 10 expanded this seed past u64; retain all nine failing inputs.
    splitmix_seeds = (0, 1, 0x9E3779B97F4A7C15, *(
        0x9E3779B97F4A7C15 * 1_000_003 + offset
        for offset in (1, 2, 3, 4, 5, 6, 7, 8, 9)
    ))
    for seed in dseeds(splitmix_seeds):
        r = m.SplitMix64(seed)
        int_row(gen, "splitmix64", f"s{seed}", [], [r.next() for _ in range(4)])


def below_rows(gen: Gen) -> None:
    """Add the rows of uniform_below."""
    big =[1, 2, 3, 10, 1000, (1 << 32) + 1, (1 << 63) + 1, (1 << 64) - 1, 6, (1 << 62) * 3]
    for n in big:
        for seed in seeds(5):
            for index in dindex((0, 3)):
                r = m.SplitMix64(seed)
                for _ in range(index + 1):
                    v = m.below(n, r)
                int_row(gen, "uniform_below", variant_of(f"n{n}", seed, index), [n], [v])
    int_row(gen, "uniform_below", "n0/s1/i0", [0], "InvalidInput:n")


def permutation_rows(gen: Gen) -> None:
    """Add the rows of shuffle, choose_sorted and reservoir_offer."""
    for n in (0, 1, 2, 5, 12, 52):
        for seed in dseeds((1, 2, 3)):
            items = list(range(n))
            m.shuffle(items, m.SplitMix64(seed))
            int_row(gen, "shuffle", f"n{n}/s{seed}", [n], items)
    for n, k in ((5, 0), (5, 5), (10, 3), (1000, 7), ((1 << 64) - 1, 4), (52, 13), (1, 1)):
        for seed in dseeds((1, 2)):
            int_row(gen, "choose_sorted", f"n{n}/k{k}/s{seed}", [n, k],
                    m.choose_sorted(n, k, m.SplitMix64(seed)))
    int_row(gen, "choose_sorted", "n3/k4/s1", [3, 4], "InvalidInput:out")
    for n, k in ((3, 5), (5, 5), (20, 3), (1000, 10), (100, 1)):
        for seed in dseeds((1, 2)):
            int_row(gen, "reservoir_offer", f"n{n}/k{k}/s{seed}", [n, k],
                    m.reservoir(n, k, m.SplitMix64(seed)))
    int_row(gen, "reservoir_offer", "n3/k0/s1", [3, 0], "InvalidInput:items")


ALIAS_CASES = [
    ("one", [7]), ("two", [1, 3]), ("equal", [5, 5, 5, 5]), ("zeros", [0, 4, 0, 1]),
    ("skew", [1, 1, 1, 1000000]), ("primes", [2, 3, 5, 7, 11, 13, 17]),
    ("big", [(1 << 63) - 1, 1 << 62, 1 << 62]), ("ten", [3, 1, 4, 1, 5, 9, 2, 6, 5, 3]),
]


def alias_rows(gen: Gen) -> None:
    """Add the rows of alias_build and alias_sample; route S: the exact probabilities."""
    for case, w in ALIAS_CASES:
        total, th, al = m.alias_build(w)
        n = len(w)
        for i in range(n):
            mass = th[i] + sum(total - th[j] for j in range(n) if al[j] == i and j != i)
            if mass != w[i] * n:
                msg = f"route S: alias table {case}: index {i}"
                raise RuntimeError(msg)
        int_row(gen, "alias_build", case, w, [total, *th, *al])
        for seed in dseeds((1, 2, 3)):
            for index in (0, 4):
                r = m.SplitMix64(seed)
                for _ in range(index + 1):
                    v = m.alias_sample(th, al, total, r)
                int_row(gen, "alias_sample", variant_of(case, seed, index), w, [v])
    for case, w, err in (("empty", [], "InvalidInput:weights"),
                         ("all_zero", [0, 0], "InvalidInput:weights"),
                         ("overflow", [(1 << 64) - 1, 1], "InvalidInput:weights")):
        int_row(gen, "alias_build", case, w, err)


def bernoulli_rows(gen: Gen) -> None:
    """Add the rows of bernoulli, bernoulli_ratio and geometric."""
    probs = [0.5, 0.25, 0.1, 1.0 / 3.0, 0.999, 1e-3, 2.0**-60, 1.0, 0.0, 0.75,
             5e-324, 1.0 - 2.0**-53]
    for typ in (m.F64, m.F32):
        for p in probs:
            pt = typ.round(p)
            first = int(pt * 2**64) if pt < 1 else 0
            for seed in (1, 2, 3, m.seed_for(0, 0), m.seed_for(first, 0)):
                out = m.bernoulli_words(pt, typ, m.SplitMix64(seed))
                int_row(gen, "bernoulli", f"{typ.name}/p/s{seed}/i0", [text(pt)], [int(out)])
        for bad in (-0.5, 1.5, math.nan):
            int_row(gen, "bernoulli", f"{typ.name}/bad/s1/i0", [text(bad)], "InvalidInput:p")
    for num, den in ((0, 1), (1, 1), (1, 3), (2, 3), (999, 1000), (1, (1 << 64) - 1)):
        for seed in dseeds((1, 2, 3)):
            out = m.below(den, m.SplitMix64(seed)) < num
            int_row(gen, "bernoulli_ratio", f"r/s{seed}/i0", [num, den], [int(out)])
    int_row(gen, "bernoulli_ratio", "zero_den/s1/i0", [0, 0], "InvalidInput:denominator")
    int_row(gen, "bernoulli_ratio", "num_above/s1/i0", [4, 3], "InvalidInput:numerator")
    geometric_rows(gen)


def geometric_rows(gen: Gen) -> None:
    """Add the rows of geometric; route S: (1 - p)^(g + 1) < U <= (1 - p)^g."""
    for typ in (m.F64, m.F32):
        for p in (0.5, 0.1, 1e-3, 0.9, 1.0, 1e-6, 0.3):
            pt = typ.round(p)
            for seed in (*seeds(6), m.seed_for(1 << 8, 0)):
                s = gen.sampler("mp", typ, seed)
                g, margin = s.geometric(s.a.c(pt))
                f = gen.sampler(typ.name, typ, seed)
                gf, _ = f.geometric(f.a.c(pt))
                if gf != g or margin < MARGIN[typ.name]:
                    gen.dropped["geometric: the float floor differs or is too close"] += 1
                    continue
                if pt < 1:
                    u = mpmath.mpf(gen.sampler("mp", typ, seed).fine_value())
                    q = 1 - mpmath.mpf(pt)
                    if not (q ** (g + 1) < u <= q**g):
                        msg = f"route S: geometric p={pt} seed={seed}"
                        raise RuntimeError(msg)
                int_row(gen, "geometric", f"{typ.name}/p/s{seed}/i0", [text(pt)], [g])
        for bad in (0.0, -1.0, 2.0, math.nan):
            int_row(gen, "geometric", f"{typ.name}/bad/s1/i0", [text(bad)], "InvalidInput:p")


def weighted_rows(gen: Gen) -> None:
    """Add the rows of weighted_reservoir_offer (items in storage order)."""
    cases = [
        ("k1", 1, [1.0, 2.0, 3.0, 4.0]), ("k2", 2, [5.0, 0.0, 1.0, 1.0, 10.0, 0.5]),
        ("k3", 3, [1.0] * 12), ("tiny", 2, [1e-30, 1e30, 1.0, 1e-300]),
        ("short", 4, [2.0, 3.0]),
    ]
    for typ in (m.F64, m.F32):
        for case, k, raw in cases:
            w = [typ.round(v) for v in raw]
            for seed in dseeds((1, 2, 3, 4)):
                s = gen.sampler("mp", typ, seed)
                items = s.weighted_reservoir([s.a.c(v) for v in w], k)
                f = gen.sampler(typ.name, typ, seed)
                fitems = f.weighted_reservoir([f.a.c(v) for v in w], k)
                if items != fitems or any(mg < MARGIN[typ.name] for _, mg in s.decisions):
                    gen.dropped["weighted reservoir: a key comparison differs"] += 1
                    continue
                int_row(gen, "weighted_reservoir_offer", f"{typ.name}/{case}/k{k}/s{seed}",
                        [text(v) for v in w], items)
        int_row(gen, "weighted_reservoir_offer", f"{typ.name}/neg/k1/s1", ["1.0", "-1.0"],
                "InvalidInput:weight")


# ---------------------------------------------------------------- route S: distribution tests

def ks(values: list[float], cdf: Callable[[float], float]) -> float:
    """Return D * sqrt(N) of the Kolmogorov-Smirnov test."""
    xs = sorted(values)
    n = len(xs)
    d = 0.0
    for i, x in enumerate(xs):
        c = cdf(x)
        d = max(d, (i + 1) / n - c, c - i / n)
    return d * math.sqrt(n)


def mirror_values(gen: Gen, draw: Draw, params: list[float], n: int) -> list[float]:
    """Return n float64 mirror samples of one generator."""
    s = gen.sampler("f64", m.F64, 20261201)
    q = [s.a.c(p) for p in params]
    return [float(draw(s, q)[0]) for _ in range(n)]


def distribution_tests(gen: Gen) -> None:
    """Route S of the rejection samplers: KS tests of float64 mirror samples."""
    mpmath.mp.dps = 20
    tests: list[tuple[str, Draw, list[float], Callable[[float], float]]] = [
        ("standard_normal", lambda s, _q: s.standard_normal(), [], phi),
        ("normal_tail a=0.5", lambda s, q: s.normal_tail(q[0]), [0.5],
         lambda x: 1 - (1 - phi(x)) / (1 - phi(0.5))),
        ("normal_tail a=4", lambda s, q: s.normal_tail(q[0]), [4.0],
         lambda x: 1 - math.erfc(x / math.sqrt(2)) / math.erfc(4 / math.sqrt(2))),
        ("gamma 0.4", lambda s, q: s.gamma(q[0], q[1]), [0.4, 1.0],
         lambda x: float(mpmath.gammainc(0.4, 0, x, regularized=True))),
        ("gamma 3.5", lambda s, q: s.gamma(q[0], q[1]), [3.5, 1.0],
         lambda x: float(mpmath.gammainc(3.5, 0, x, regularized=True))),
        ("beta 2,5", lambda s, q: s.beta(q[0], q[1]), [2.0, 5.0],
         lambda x: float(mpmath.betainc(2, 5, 0, x, regularized=True))),
        ("student_t 3", lambda s, q: s.student_t(q[0]), [3.0], t_cdf(3.0)),
    ]
    for name, draw, params, cdf in tests:
        stat = ks(mirror_values(gen, draw, params, KS_N), cdf)
        gen.notes.append(f"{name} {stat:.2f}")
        if stat > KS_C:
            msg = f"route S: the distribution test of {name} fails: {stat}"
            raise RuntimeError(msg)
    mpmath.mp.dps = DPS


def phi(x: float) -> float:
    """Return the standard normal CDF."""
    return 0.5 * math.erfc(-x / math.sqrt(2))


def t_cdf(nu: float) -> Callable[[float], float]:
    """Return the CDF of the t distribution (incomplete beta function)."""
    def cdf(t: float) -> float:
        x = nu / (nu + t * t)
        tail = 0.5 * float(mpmath.betainc(nu / 2, 0.5, 0, x, regularized=True))
        return 1 - tail if t > 0 else tail
    return cdf


class Fixed:
    """A source of uniform_below results taken from a fixed sequence."""

    def __init__(self, seq: tuple[int, ...]) -> None:
        """Keep the sequence."""
        self.seq = list(seq)

    def below(self, _n: int) -> int:
        """Return the next result of the sequence."""
        return self.seq.pop(0)


def enum_run(fn: Callable[[Callable[[int], int]], tuple], bounds: list[int]) -> Counter:
    """Count the outputs of `fn` over every result sequence within `bounds`."""
    out: Counter = Counter()
    for seq in product(*(range(b) for b in bounds)):
        out[fn(Fixed(seq).below)] += 1
    return out


def enum_shuffle4(below: Callable[[int], int]) -> tuple:
    """Shuffle 4 items with the given uniform_below."""
    v = list(range(4))
    for i in range(3, 0, -1):
        j = below(i + 1)
        v[i], v[j] = v[j], v[i]
    return tuple(v)


def enum_choose(below: Callable[[int], int]) -> tuple:
    """Choose 3 of 6 with the given uniform_below."""
    out: list[int] = []
    for j in range(3, 6):
        t = below(j + 1)
        out.append(j if t in out else t)
    return tuple(sorted(out))


def enum_reservoir(below: Callable[[int], int]) -> tuple:
    """Reservoir of 2 over 5 items with the given uniform_below."""
    items = [0, 1]
    for seen in range(2, 5):
        j = below(seen + 1)
        if j < 2:
            items[j] = seen
    return tuple(sorted(items))


def enumeration_tests(gen: Gen) -> None:
    """Route S of shuffle, choose_sorted and reservoir: every choice sequence of small cases.

    The draws of uniform_below are replaced by every sequence of results; each output must
    come from the same number of sequences (the exact uniform law).
    """
    for name, fn, bounds, size in (("shuffle", enum_shuffle4, [4, 3, 2], 24),
                                   ("choose_sorted", enum_choose, [4, 5, 6], 20),
                                   ("reservoir", enum_reservoir, [3, 4, 5], 10)):
        c = enum_run(fn, bounds)
        if len(c) != size or len(set(c.values())) != 1:
            msg = f"route S: the enumeration of {name} is not uniform"
            raise RuntimeError(msg)
    if set(enum_run(enum_shuffle4, [4, 3, 2])) != set(permutations(range(4))):
        msg = "route S: shuffle misses an order"
        raise RuntimeError(msg)
    gen.notes.append("enumeration: shuffle 4 items, choose 3 of 6, reservoir 2 of 5: uniform")


def frequency_tests(gen: Gen) -> None:
    """Route S: chi-square tests of bernoulli and weighted_reservoir_offer (k = 1)."""
    r = m.SplitMix64(99)
    n = 20000
    for p in (0.3, 1.0 / 3.0, 0.001):
        hits = sum(m.bernoulli_words(p, m.F64, r) for _ in range(n))
        z = (hits - n * p) / math.sqrt(n * p * (1 - p))
        gen.notes.append(f"bernoulli p={p:.4g} z={z:.2f}")
        if abs(z) > 4:
            msg = "route S: bernoulli frequency"
            raise RuntimeError(msg)
    w = [1.0, 2.0, 3.0, 4.0]
    s = gen.sampler("f64", m.F64, 7)
    counts = Counter(s.weighted_reservoir([s.a.c(v) for v in w], 1)[0] for _ in range(n))
    chi2 = sum((counts[i] - n * w[i] / 10) ** 2 / (n * w[i] / 10) for i in range(4))
    gen.notes.append(f"weighted_reservoir k=1 chi2={chi2:.2f} (3 dof)")
    if (chi2 - 3) / math.sqrt(6) > CHI2_LIMIT:
        msg = "route S: weighted reservoir frequencies"
        raise RuntimeError(msg)


# ---------------------------------------------------------------- output

def set_k(gen: Gen) -> dict[tuple[str, str], int]:
    """Set the tolerance factor k of each (type, function); return them."""
    ks_: dict[tuple[str, str], int] = {}
    worst: dict[tuple[str, str], float] = {}
    for t, rows in gen.frows.items():
        for row in rows:
            if row.error == "-":
                key = (t, row.function)
                worst[key] = max(worst.get(key, 0.0), row.mirror_err)
    for key, w in worst.items():
        ks_[key] = pow2_at_least(4 * w)
    gen.notes.append("largest error of the float mirror (units of eps * scale): " + ", ".join(
        f"{f} {t} {w:.2f}" for (t, f), w in sorted(worst.items())))
    return ks_


def cell(v: mpmath.mpf | None) -> str:
    """Return the o column: the nearest binary64 value."""
    return "-" if v is None else text(float(v))


def density_lines() -> list[str]:
    """Return the header line that states the density (none at density 1)."""
    if DENSITY == 1:
        return []
    return [f"# density: {DENSITY} (K times the points of every grid; not the committed fixtures)"]


def header(typ: m.Typ, gen: Gen, count: int, date: str) -> list[str]:
    """Return the header lines of a values file."""
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
        f" mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
        f" date {date}"),
        f"# file: {typ.name} values of the float samplers; {count} rows",
        (f"# eps = 2^-{typ.m - 1}; a row replays one sample: the variant <case>/s<seed>/i<index>"
        " is sample number index (from 0) of the generator SplitMix64(seed) (tests/common/rng.rs)"
        " with the arguments of the row; for stratified and latin_hypercube index is the"
        " position in the output slice of one call; uniform_open: variant b<bits>"),
        ("# columns: function; variant; args (the parameters in the order of the signature,"
        " rounded to the type); error ('-', NoValue, NoConvergence or InvalidInput:<name>);"
        " o (route O, the nearest binary64 value); o_dec (30 digits); scale; k; x (route X)"),
        ("# route O: the stated method in mpmath at 60 digits on the same words, the table and"
        " the constants rounded to the type; check |y - o| <= k * eps * scale; scale 0: exact"),
        ("# scale: |o| + the sizes of the terms of the method (inversion: + sum over the"
        " parameters a and the tail probability p of |a do/da|)"),
        ("# k: the smallest power of two >= 4 * (largest error of the float mirror of the stated"
        " method in this type, numpy, in units of eps * scale), at least 16"),
        ("# x (route X): scipy.stats ppf / isf at the same p (inversion samplers), else the"
        " float64 mirror of the method; check |y - x| <= k * eps * scale + |x - o|; x farther"
        f" than {X_DROP} * scale from o is dropped"),
        f"# route S: largest relative difference to route O {gen.s_worst:.2e} over"
        f" {gen.s_count} rows; " + "; ".join(gen.notes),
        "# rows not written: " + (", ".join(f"{k}: {v}" for k, v in sorted(gen.dropped.items()))
                                  or "none"),
    ]


def write_values(typ: m.Typ, gen: Gen, ks_: dict[tuple[str, str], int], date: str) -> str:
    """Write one values file; return its name."""
    rows = gen.frows[typ.name]
    name = "values.tsv" if typ.name == "f64" else "values_f32.tsv"
    lines = header(typ, gen, len(rows), date)
    lines[2:2] = density_lines()
    lines.append("function\tvariant\targs\terror\to\to_dec\tscale\tk\tx")
    for r in rows:
        args = ",".join(text(a) for a in r.args) if r.args else "-"
        if r.error != "-":
            lines.append("\t".join([r.function, r.variant, args, r.error] + ["-"] * 5))
            continue
        k = ks_.get((typ.name, r.function), K_MIN)
        x = "-"
        if r.x is not None and math.isfinite(r.x) and abs(r.x - float(r.o)) <= X_DROP * max(
                r.scale, 1e-300):
            x = text(r.x)
        elif r.x is not None:
            gen.dropped[f"x values dropped ({typ.name})"] += 1
        lines.append("\t".join([r.function, r.variant, args, "-", cell(r.o),
                                mpmath.nstr(r.o, 30), text(r.scale), str(k), x]))
    (OUT / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    return name


def write_integers(gen: Gen, date: str) -> None:
    """Write integers.tsv."""
    lines = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
        f" mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
        f" date {date}"),
        f"# file: the samplers with integer values (exact); {len(gen.irows)} rows",
        ("# variant: <case>/s<seed>/i<index> (sample number index of SplitMix64(seed)) or"
        " <case>/s<seed> (one call); a typed sampler starts with f64/ or f32/ (the float type"
        " of the call); splitmix64: the first 4 outputs of the test generator"),
        ("# args: the integer or float arguments in the order of the signature; error: '-' or"
        " InvalidInput:<name>; o: the exact result (a list for a slice; alias_build: total,"
        " then threshold, then alias)"),
        "function\tvariant\targs\terror\to",
    ]
    lines[2:2] = density_lines()
    lines += ["\t".join(r) for r in gen.irows]
    (OUT / "integers.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


def manifest() -> None:
    """Write tests/fixtures/MANIFEST."""
    out = [("# sha256 of each fixture file, of the generated table and of the generator sources;"
           " rows = data rows (0 for another file). Written by tools/oracle/gen_fixtures.py;"
           " checked by tools/check_fixtures.py.")]
    for name in ("values.tsv", "values_f32.tsv", "integers.tsv"):
        data = (OUT / name).read_bytes()
        body = [t for t in data.decode().splitlines() if not t.startswith("#")]
        out.append(f"{hashlib.sha256(data).hexdigest()}  {len(body) - 1}  tests/fixtures/{name}")
    out += [f"{hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()}  0  {rel}"
            for rel in ([TABLE_RS, *SOURCES] if DENSITY == 1 else SOURCES)]
    (OUT / "MANIFEST").write_text("\n".join(out) + "\n", encoding="utf-8")


def main() -> None:
    """Make every fixture."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1,
                    help="K times the points of every grid (default 1: the committed fixtures)")
    ap.add_argument("--out", type=pathlib.Path, help="output folder; required when density > 1")
    args = ap.parse_args()
    global DENSITY, OUT
    if args.density < 1:
        ap.error("--density must be at least 1")
    if args.density > 1:
        if args.out is None:
            ap.error("--out is required when --density is above 1")
        out = args.out.resolve()
        if out in (FIX, ROOT) or FIX in out.parents:
            ap.error("--out must not be tests/fixtures/ or the repository root")
        out.mkdir(parents=True, exist_ok=True)
        DENSITY, OUT = args.density, out
    mpmath.mp.dps = DPS
    gen = Gen()
    r, v, xs, fs, worst = tables.table()
    if worst > 1e-40:
        msg = f"route S: the ziggurat layers differ in area: {worst}"
        raise RuntimeError(msg)
    gen.notes.append(f"ziggurat layer areas equal V within {worst:.1e}")
    if DENSITY == 1:
        (ROOT / TABLE_RS).write_text(tables.rust_file(r, v, xs, fs), encoding="utf-8")
    gen.zig = ([float(x) for x in xs], [float(x) for x in fs])
    uniform_rows(gen)
    inversion_rows(gen)
    normal_rows(gen)
    gamma_rows(gen)
    stratified_rows(gen)
    integer_rows(gen)
    distribution_tests(gen)
    enumeration_tests(gen)
    frequency_tests(gen)
    ks_ = set_k(gen)
    for typ in (m.F64, m.F32):
        write_values(typ, gen, ks_, args.date)
    write_integers(gen, args.date)
    manifest()
    print("rows:", {t: len(rs) for t, rs in gen.frows.items()}, "integers:", len(gen.irows))
    print("dropped:", dict(gen.dropped))
    print("notes:", gen.notes)


if __name__ == "__main__":
    main()
