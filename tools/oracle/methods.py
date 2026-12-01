"""The sampling methods of the crate, for the oracle and its float mirrors.

Each method follows the stub doc of its module in src/ step by step: the same random words in
the same order, the same operations in the same order. A method runs in one of three
arithmetics: mpmath at 60 digits (route O: every operation exact to the working precision, so
each accept or reject decision is the exact one), or numpy float64 or float32 (the mirror:
the float decisions, and the error that sets the tolerance factor k). Each decision is logged
with its relative margin; the generator drops a row where a float decision differs from the
exact one or where the exact margin is too small to trust.

The tables of the ziggurat come from tables.py; the mirror and the oracle use the same table
values, rounded to the type, as the crate does.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Any

import mpmath
import numpy as np

# A value of the sampling arithmetic: an mpmath number or a numpy float.
Num = mpmath.mpf | np.floating

MASK = (1 << 64) - 1
GOLDEN = 0x9E3779B97F4A7C15
ROUND_LIMIT = 1000
BELOW_ROUND_LIMIT = 64
MUL1 = 0xBF58476D1CE4E5B9
MUL2 = 0x94D049BB133111EB


class RejectedError(Exception):
    """A rejection loop reached its round limit (Error::NoConvergence in the crate)."""


class SplitMix64:
    """The SplitMix64 generator of tests/common/rng.rs."""

    def __init__(self, seed: int) -> None:
        """Start with the state `seed`."""
        self.state = seed & MASK
        self.count = 0

    def next(self) -> int:
        """Return the next 64-bit output."""
        self.count += 1
        self.state = (self.state + GOLDEN) & MASK
        return mix(self.state)


def mix(z: int) -> int:
    """Return the output mix of SplitMix64."""
    z = ((z ^ (z >> 30)) * MUL1) & MASK
    z = ((z ^ (z >> 27)) * MUL2) & MASK
    return z ^ (z >> 31)


def unxorshift(z: int, s: int) -> int:
    """Return the inverse of z -> z ^ (z >> s) on 64 bits."""
    out = z
    for _ in range(64 // s + 1):
        out = z ^ (out >> s)
    return out & MASK


def unmix(w: int) -> int:
    """Return the state whose mix is w (the mix is a bijection)."""
    z = unxorshift(w, 31)
    z = (z * pow(MUL2, -1, 1 << 64)) & MASK
    z = unxorshift(z, 27)
    z = (z * pow(MUL1, -1, 1 << 64)) & MASK
    return unxorshift(z, 30)


def seed_for(word: int, position: int) -> int:
    """Return a seed whose output number `position` (from 0) is `word`."""
    return (unmix(word) - (position + 1) * GOLDEN) & MASK


def uniform_open_value(bits: int, m: int) -> float:
    """Return uniform_open for a type with m significand bits (exact)."""
    j = bits >> (65 - m)
    return math.ldexp(2 * j + 1, -m)


def below(n: int, rng: SplitMix64) -> int:
    """Return uniform_below(n) (exact integers); raise RejectedError at the round limit."""
    m = rng.next() * n
    lo = m & MASK
    if lo < n:
        t = ((1 << 64) - n) % n
        rounds = 1
        while lo < t:
            if rounds >= BELOW_ROUND_LIMIT:
                raise RejectedError
            m = rng.next() * n
            lo = m & MASK
            rounds += 1
    return m >> 64


def shuffle(items: list[Any], rng: SplitMix64) -> None:
    """Shuffle in place (Fisher and Yates, from the last item down)."""
    for i in range(len(items) - 1, 0, -1):
        j = below(i + 1, rng)
        items[i], items[j] = items[j], items[i]


@dataclass(frozen=True)
class Typ:
    """A float type of the crate."""

    name: str  # "f64" or "f32"
    m: int  # significand bits
    min_exp: int  # MIN_EXP

    def round(self, v: float) -> float:
        """Return v rounded to the type (as a Python float)."""
        if self.name == "f64":
            return float(v)
        with np.errstate(over="ignore"):
            return float(np.float32(v))

    @property
    def eps(self) -> float:
        """Return the machine epsilon."""
        return math.ldexp(1.0, 1 - self.m)

    @property
    def max(self) -> float:
        """Return the largest finite value."""
        return float(np.finfo(np.float32).max) if self.name == "f32" else float(np.finfo(float).max)

    @property
    def tiny(self) -> float:
        """Return the smallest positive normal value."""
        return math.ldexp(1.0, self.min_exp - 1)


F64 = Typ("f64", 53, -1021)
F32 = Typ("f32", 24, -125)


@dataclass
class Arith:
    """One arithmetic: mpmath (exact decisions) or a numpy float type."""

    kind: str  # "mp", "f64" or "f32"

    def c(self, v: float) -> Num:
        """Return a constant (a value that is exact in the type) in this arithmetic."""
        if self.kind == "mp":
            return mpmath.mpf(v)
        if self.kind == "f64":
            return np.float64(v)
        return np.float32(v)

    def fn(self, name: str, v: Num) -> Num:
        """Apply ln, ln_1p, exp, sqrt, sin, cos or tan."""
        if self.kind == "mp":
            f = {"ln": mpmath.log, "ln_1p": mpmath.log1p, "exp": mpmath.exp, "sqrt": mpmath.sqrt,
                 "tan": mpmath.tan}[name]
            return f(v)
        f = {"ln": np.log, "ln_1p": np.log1p, "exp": np.exp, "sqrt": np.sqrt, "tan": np.tan}[name]
        with np.errstate(all="ignore"):
            return f(v)

    def pi(self, typ: Typ) -> Num:
        """Return Float::PI of the type (the crate uses the rounded constant)."""
        return self.c(typ.round(math.pi))

    def third(self, typ: Typ) -> Num:
        """Return ONE / 3 as the crate computes it (rounded in the type)."""
        return self.c(typ.round(1.0 / 3.0))

    def pow(self, a: Num, b: Num) -> Num:
        """Return a ** b (powf)."""
        if self.kind == "mp":
            return mpmath.power(a, b)
        with np.errstate(all="ignore"):
            return np.power(a, b)

    def finite(self, v: Num) -> bool:
        """Return True when v is finite."""
        if self.kind == "mp":
            return bool(mpmath.isfinite(v))
        return bool(np.isfinite(v))


@dataclass
class Sampler:
    """The methods of the crate in one arithmetic, for one type, with a decision log."""

    a: Arith
    typ: Typ
    rng: SplitMix64
    zig_x: list[float] = field(default_factory=list)
    zig_f: list[float] = field(default_factory=list)
    decisions: list[tuple[bool, float]] = field(default_factory=list)

    # ----- decisions and uniform values -----
    def decide(self, lhs: Num, rhs: Num, op: str) -> bool:
        """Return lhs < rhs or lhs <= rhs, and log the decision with its margin."""
        res = bool(lhs < rhs) if op == "<" else bool(lhs <= rhs)
        if self.a.kind == "mp":
            den = max(abs(lhs), abs(rhs), mpmath.mpf(10) ** -300)
            margin = float(abs(lhs - rhs) / den)
        else:
            margin = 1.0
        self.decisions.append((res, margin))
        return res

    def open(self) -> Num:
        """Return uniform_open of the next word."""
        return self.a.c(uniform_open_value(self.rng.next(), self.typ.m))

    def fine_value(self) -> float:
        """Return uniform_fine (exact) as a Python float."""
        m = self.typ.m
        cap = -self.typ.min_exp
        zeros = 0
        while True:
            w = self.rng.next()
            if w != 0:
                zeros += 64 - w.bit_length()
                break
            zeros += 64
            if zeros >= cap:
                break
        z = min(zeros, cap)
        t = self.rng.next() >> (65 - m)
        sig = (1 << (m - 1)) | t
        return math.ldexp(sig, 1 - m - z - 1)

    def fine(self) -> Num:
        """Return uniform_fine in this arithmetic."""
        return self.a.c(self.fine_value())

    def side_p(self) -> tuple[int, Num]:
        """Return (side, p): the top bit of one word, then HALF * uniform_fine (rounded)."""
        side = self.rng.next() >> 63
        v = self.fine_value()
        p = float(np.float32(v) * np.float32(0.5)) if self.typ.name == "f32" else v * 0.5
        return side, self.a.c(p)

    # ----- inversion -----
    def inversion(self, name: str, q: list[Any]) -> tuple[Num, int, Num]:
        """Return (value, side, p) of an inversion sampler."""
        a = self.a
        side, p = self.side_p()
        ln, l1p = (lambda v: a.fn("ln", v)), (lambda v: a.fn("ln_1p", v))
        one = a.c(1.0)
        if name == "exponential":
            e = -l1p(-p) if side == 0 else -ln(p)
            return e / q[0], side, p
        if name == "weibull":
            e = -l1p(-p) if side == 0 else -ln(p)
            return q[1] * a.pow(e, one / q[0]), side, p
        if name == "gumbel":
            inner = -ln(p) if side == 0 else -l1p(-p)
            return q[0] - q[1] * ln(inner), side, p
        if name == "logistic":
            lg = ln(p) - l1p(-p)
            return (q[0] + q[1] * lg if side == 0 else q[0] - q[1] * lg), side, p
        if name == "cauchy":
            c = q[1] / a.fn("tan", a.pi(self.typ) * p)
            return (q[0] - c if side == 0 else q[0] + c), side, p
        if name == "pareto":
            e = -l1p(-p) if side == 0 else -ln(p)
            return q[1] * a.fn("exp", e / q[0]), side, p
        raise ValueError(name)

    # ----- normal -----
    def zig_u(self, w: int) -> Num:
        """Return the top M bits of w as a value in [0, 1) (exact)."""
        m = self.typ.m
        return self.a.c(math.ldexp(w >> (64 - m), -m))

    def normal_tail(self, a_: Num) -> tuple[Num, Num]:
        """Return (x, scale) of the normal tail x > a (exponential rejection)."""
        a = self.a
        lam = (a_ + a.fn("sqrt", a_ * a_ + a.c(4.0))) * a.c(0.5)
        for _ in range(ROUND_LIMIT):
            e = -a.fn("ln", self.fine())
            t = e / lam
            x = a_ + t
            u = self.fine()
            d = x - lam
            if self.decide(a.fn("ln", u), -(a.c(0.5) * d) * d, "<="):
                return x, abs(a_) + 3 * abs(t)
        raise RejectedError

    def standard_normal(self) -> tuple[Num, Num]:
        """Return (z, scale) of the ziggurat normal."""
        a = self.a
        for _ in range(ROUND_LIMIT):
            w = self.rng.next()
            i = w & 0xFF
            neg = (w >> 8) & 1
            u = self.zig_u(w)
            xi = a.c(self.typ.round(self.zig_x[i]))
            x = u * xi
            if self.decide(x, a.c(self.typ.round(self.zig_x[i + 1])), "<"):
                return (-x if neg else x), abs(x)
            if i == 0:
                t, s = self.normal_tail(a.c(self.typ.round(self.zig_x[1])))
                return (-t if neg else t), s
            u2 = self.open()
            fi = a.c(self.typ.round(self.zig_f[i]))
            fi1 = a.c(self.typ.round(self.zig_f[i + 1]))
            y = fi + u2 * (fi1 - fi)
            if self.decide(y, a.fn("exp", -(a.c(0.5) * x) * x), "<"):
                return (-x if neg else x), abs(x)
        raise RejectedError

    def normal(self, mean: Num, sd: Num) -> tuple[Num, Num]:
        """Return (value, scale) of mean + sd z."""
        z, s = self.standard_normal()
        return mean + sd * z, abs(mean) + 2 * abs(sd) * s

    # ----- gamma family -----
    def gamma_std(self, alpha: Num) -> tuple[Num, Num]:
        """Return (g, scale) of a gamma value with shape alpha and scale 1 (Marsaglia, Tsang)."""
        a = self.a
        one = a.c(1.0)
        if alpha < one:
            g, sg = self.gamma_std(alpha + one)
            lu = a.fn("ln", self.fine())
            r = a.fn("exp", lu / alpha)
            v = g * r
            return v, abs(v) * (sg / abs(g) + 2 + abs(lu / alpha))
        d = alpha - a.third(self.typ)
        c = one / a.fn("sqrt", a.c(9.0) * d)
        for _ in range(ROUND_LIMIT):
            z, _s = self.standard_normal()
            v = one + c * z
            if not self.decide(a.c(0.0), v, "<"):
                continue
            v = (v * v) * v
            u = self.fine()
            rhs = (((a.c(0.5) * z) * z + d) - d * v) + d * a.fn("ln", v)
            if self.decide(a.fn("ln", u), rhs, "<"):
                g = d * v
                return g, 8 * abs(g)
        raise RejectedError

    def gamma(self, shape: Num, scale: Num) -> tuple[Num, Num]:
        """Return (value, scale) of scale * gamma_std(shape)."""
        g, s = self.gamma_std(shape)
        return scale * g, abs(scale) * s + abs(scale * g)

    def beta(self, x_a: Num, x_b: Num) -> tuple[Num, Num]:
        """Return (value, scale) of x / (x + y) with two gamma values."""
        x, sx = self.gamma_std(x_a)
        y, sy = self.gamma_std(x_b)
        s = x + y
        v = x / s
        rel = sx / abs(x) + (sx + sy) / abs(s) + 2
        return v, abs(v) * rel

    def chi_squared(self, k: Num) -> tuple[Num, Num]:
        """Return (value, scale) of 2 gamma_std(k / 2)."""
        g, s = self.gamma_std(self.a.c(0.5) * k)
        return self.a.c(2.0) * g, 2 * s

    def student_t(self, nu: Num) -> tuple[Num, Num]:
        """Return (value, scale) of z / sqrt(2 gamma_std(nu / 2) / nu)."""
        a = self.a
        z, sz = self.standard_normal()
        g, sg = self.gamma_std(a.c(0.5) * nu)
        g2 = a.c(2.0) * g
        v = z / a.fn("sqrt", g2 / nu)
        return v, abs(v) * (sz / max(abs(z), mpmath.mpf(10) ** -300) + sg / abs(g) + 3)

    # ----- stratified -----
    def stratified(self, n: int) -> list[Any]:
        """Return the n values (i + U) / n."""
        a = self.a
        return [(a.c(float(i)) + self.open()) / a.c(float(n)) for i in range(n)]

    def latin_hypercube(self, n: int, dim: int) -> list[Any]:
        """Return the n * dim values of a Latin hypercube (point-major order)."""
        a = self.a
        out: list[Any] = [None] * (n * dim)
        for j in range(dim):
            perm = list(range(n))
            shuffle(perm, self.rng)
            for i in range(n):
                out[i * dim + j] = (a.c(float(perm[i])) + self.open()) / a.c(float(n))
        return out

    # ----- geometric and weighted reservoir -----
    def geometric(self, p: Num) -> tuple[int, float]:
        """Return (g, margin): floor(ln(U) / ln_1p(-p)), U = uniform_fine (p = 1: 0, no draw).

        The margin is the relative distance of the ratio to the nearest integer (mpmath only).
        """
        a = self.a
        if p >= a.c(1.0):
            return 0, 1.0
        r = a.fn("ln", self.fine()) / a.fn("ln_1p", -p)
        f = mpmath.floor(r) if a.kind == "mp" else np.floor(r)
        margin = 1.0
        if a.kind == "mp":
            margin = float(min(r - f, f + 1 - r) / max(abs(r), 1))
        if not a.finite(f) or f >= a.c(2.0) ** 64:
            raise OverflowError
        return int(f), margin

    def weighted_reservoir(self, weights: list[Any], k: int) -> list[int]:
        """Return the items (storage order) after offering items 0, 1, ... with weights."""
        a = self.a
        items: list[int] = []
        keys: list[Any] = []
        for item, w in enumerate(weights):
            if not w > a.c(0.0):
                continue
            key = a.fn("ln", self.fine()) / w
            if len(items) < k:
                items.append(item)
                keys.append(key)
                continue
            m = 0
            for j in range(1, k):
                if self.decide(keys[j], keys[m], "<"):
                    m = j
            if self.decide(keys[m], key, "<"):
                items[m] = item
                keys[m] = key
        return items


def bernoulli_words(p: float, typ: Typ, rng: SplitMix64) -> bool:
    """Return bernoulli(p) by the word comparison of the binary expansion (exact integers)."""
    if p >= 1.0:
        return True
    if p <= 0.0:
        return False
    sig, e = decompose(p, typ)
    s = -e
    j = 0
    while True:
        sh = 64 * (j + 1) - s
        pj = (sig >> -sh) & MASK if sh <= 0 else (sig << sh) & MASK
        w = rng.next()
        if w < pj:
            return True
        if w > pj:
            return False
        if 64 * (j + 1) >= s:
            return False
        j += 1


def decompose(v: float, typ: Typ) -> tuple[int, int]:
    """Return (sig, exp) with |v| = sig 2^exp, as Float::decompose does."""
    if v == 0.0:
        return 0, 0
    m, e = math.frexp(abs(v))  # v = m 2^e, m in [0.5, 1)
    sig = int(m * (1 << typ.m))
    exp = e - typ.m
    lowest = typ.min_exp - typ.m  # exponent of the smallest subnormal
    if exp < lowest:
        sig >>= lowest - exp
        exp = lowest
    return sig, exp


def alias_build(weights: list[int]) -> tuple[int, list[int], list[int]]:
    """Return (total, threshold, alias) of the exact integer alias table (stub doc order)."""
    n = len(weights)
    total = sum(weights)
    threshold = [0] * n
    alias = [0] * n
    work = [0] * n
    ns = nl = 0
    for i, w in enumerate(weights):
        if w * n < total:
            work[ns] = i
            threshold[i] = w * n
            ns += 1
        else:
            work[n - 1 - nl] = i
            nl += 1
    cur = None
    while ns > 0 and nl > 0:
        ns -= 1
        small = work[ns]
        g = work[n - nl]
        if cur is None:
            cur = weights[g] * n
        alias[small] = g
        cur -= total - threshold[small]
        if cur < total:
            threshold[g] = cur
            nl -= 1
            work[ns] = g
            ns += 1
            cur = None
    for k in range(nl):
        g = work[n - 1 - k]
        threshold[g] = total
        alias[g] = g
    for k in range(ns):
        g = work[k]
        threshold[g] = total
        alias[g] = g
    return total, threshold, alias


def alias_sample(threshold: list[int], alias: list[int], total: int, rng: SplitMix64) -> int:
    """Return one index of the alias table."""
    i = below(len(threshold), rng)
    r = below(total, rng)
    return i if r < threshold[i] else alias[i]


def choose_sorted(n: int, k: int, rng: SplitMix64) -> list[int]:
    """Return a uniform k-subset of [0, n), sorted (Floyd, sorted insertion)."""
    out: list[int] = []
    for j in range(n - k, n):
        t = below(j + 1, rng)
        v = j if t in out else t
        pos = 0
        while pos < len(out) and out[pos] < v:
            pos += 1
        out.insert(pos, v)
    return out


def reservoir(n: int, k: int, rng: SplitMix64) -> list[int]:
    """Return the items after offering 0 .. n-1 to a plain reservoir of size k."""
    items = [0] * k
    for seen in range(n):
        if seen < k:
            items[seen] = seen
        else:
            j = below(seen + 1, rng)
            if j < k:
                items[j] = seen
    return items[: min(n, k)]
