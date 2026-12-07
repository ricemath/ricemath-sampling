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
from typing import TYPE_CHECKING, Any, Protocol, SupportsFloat, TextIO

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
# Exact functions (SVERIF-FIX-R2-1): seeds DSEEDS, none in tests/fixtures/ (fixtures use small
# seeds and seed_for words). Integer-only functions have type `int`.
DSEEDS = (900301, 900302, 900303)
BELOW_N = [7, 1000003, (1 << 63) + 5]
SHUFFLE_N = [3, 9, 30]
RATIOS = [(5, 7), (3, 1000003), (123456789, 1 << 40)]
ALIAS_W = [[4, 1, 6, 2], [1, 2, 3, 4, 5, 6, 7, 8, 9], [10**12, 3, 77]]
CHOOSE = [(20, 4), (500, 6), (1 << 40, 3)]
RESERVOIR = [(8, 3), (50, 5), (300, 2)]
PROBS = [0.3, 0.6, 0.0125, 2.0**-10 + 2.0**-30]
GEOM_P = [0.2, 0.05, 0.6, 2e-4]
WEIGHTED = [(2, [2.5, 0.5, 7.0, 1.25, 3.0]), (1, [0.2, 0.3, 0.1]), (3, [1.5] * 8 + [0.0, 4.0])]
# D2.6: standard_normal rows for each ziggurat branch of the first word (seeds from 900401).
BRANCH_SEED0 = 900401


class FloatType(Protocol):
    """The members of a float type of tools/oracle/methods.py used here."""

    name: str
    m: int
    max: float
    tiny: float

    def round(self, v: float) -> float:
        """Round v to this type."""
        ...


class Arith(Protocol):
    """The arithmetic of a sampler: c converts one value to the sampler type."""

    def c(self, v: float) -> float:
        """Return v as a value of the sampler type."""
        ...


class DrawSampler(Protocol):
    """The members of a sampler of tools/oracle/methods.py used here."""

    decisions: list
    a: Arith

    def fine(self) -> float:
        """Return a fine uniform draw."""
        ...

    def standard_normal(self) -> tuple[float, float]:
        """Return a standard normal draw."""
        ...

    def __getattr__(self, name: str) -> Callable[..., tuple[Any, Any]]:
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


LAW_LEVEL = 1e-3


def law_args(words: list) -> tuple[list, dict]:
    """Split `name=value` words into keyword arguments and the rest into positional ones."""
    args: list = []
    kw: dict = {}
    for w in words:
        if "=" in w:
            k, v = w.split("=", 1)
            kw[k] = float(v)
        else:
            args.append(float(w))
    return args, kw


def law_pvalue(head: list, values: list) -> float:
    """Return the p value of one sample file (D2.16, D4.6 to D4.8, D4.14).

    `ks DIST ARGS`: scipy.stats kstest against the cdf of DIST. `chisq DIST ARGS`: chisquare of
    the integer counts against the pmf of DIST; the tails are lumped so that each class expects
    at least 5. `chisqw W0 W1 ...`: chisquare of the category indices against weight / sum.
    """
    stats = importlib.import_module("scipy.stats")
    np = importlib.import_module("numpy")
    x = np.asarray(values, dtype=float)
    if head[0] == "ks":
        args, kw = law_args(head[2:])
        return float(stats.kstest(x, getattr(stats, head[1])(*args, **kw).cdf).pvalue)
    if head[0] == "chisqw":
        w = np.asarray([float(v) for v in head[1:]])
        counts = np.bincount(x.astype(int), minlength=len(w)).astype(float)
        keep = w > 0
        exp = w[keep] / w[keep].sum() * len(x)
        return float(stats.chisquare(counts[keep], exp).pvalue)
    args, kw = law_args(head[2:])
    dist = getattr(stats, head[1])(*args, **kw)
    n = len(x)
    lo, hi = dist.ppf(1e-12), dist.ppf(1.0 - 1e-12)
    ks = np.arange(int(lo), int(hi) + 1)
    pm = dist.pmf(ks) * n
    big = np.nonzero(pm >= 5.0)[0]
    a, b = int(ks[big[0]]), int(ks[big[-1]])
    edges = np.arange(a, b + 1)
    exp = dist.pmf(edges) * n
    exp[0] = dist.cdf(a) * n
    exp[-1] = dist.sf(b - 1) * n
    obs = np.asarray([np.sum(x == k) for k in edges], dtype=float)
    obs[0] = np.sum(x <= a)
    obs[-1] = np.sum(x >= b)
    return float(stats.chisquare(obs, exp * (n / exp.sum())).pvalue)


def law_main(folder: pathlib.Path) -> int:
    """Check every `*.txt` sample file of folder; print `name p`; return 1 when p <= LAW_LEVEL."""
    bad = 0
    for path in sorted(folder.glob("*.txt")):
        lines = path.read_text().split("\n")
        p = law_pvalue(lines[0].split(), [float(v) for v in lines[1:] if v])
        ok = p > LAW_LEVEL
        bad += 0 if ok else 1
        sys.stdout.write(f"{path.stem}\t{p:.6g}\t{'ok' if ok else 'FAIL'}\n")
    return 1 if bad else 0


def j(v: list) -> str:
    """Return a list as text joined by ';'."""
    return ";".join(repr(x) if isinstance(x, float) else str(x) for x in v) if v else "-"


def exact_rows(typ: FloatType) -> list:
    """Return the rows of the exact functions with a float type (o: the exact result)."""
    rows = []
    for seed in DSEEDS:
        bits = m.SplitMix64(seed).next()
        v = m.uniform_open_value(bits, typ.m)
        rows.append(("uniform_open", typ.name, seed, [], repr(float(v)), 0))
    for p in PROBS:
        pt = typ.round(p)
        for seed in DSEEDS:
            out = m.bernoulli_words(pt, typ, m.SplitMix64(seed))
            rows.append(("bernoulli", typ.name, seed, [pt], str(int(out)), 0))
    for p in GEOM_P:
        pt = typ.round(p)
        for seed in DSEEDS:
            s = m.Sampler(m.Arith("mp"), typ, m.SplitMix64(seed), [], [])
            g, margin = s.geometric(s.a.c(pt))
            f = m.Sampler(m.Arith(typ.name), typ, m.SplitMix64(seed), [], [])
            gf, _ = f.geometric(f.a.c(pt))
            if gf == g and margin >= MARGIN[typ.name]:
                rows.append(("geometric", typ.name, seed, [pt], str(g), 0))
    for k, raw in WEIGHTED:
        w = [typ.round(v) for v in raw]
        for seed in DSEEDS:
            s = m.Sampler(m.Arith("mp"), typ, m.SplitMix64(seed), [], [])
            items = s.weighted_reservoir([s.a.c(v) for v in w], k)
            f = m.Sampler(m.Arith(typ.name), typ, m.SplitMix64(seed), [], [])
            fitems = f.weighted_reservoir([f.a.c(v) for v in w], k)
            if items == fitems and all(mg >= MARGIN[typ.name] for _, mg in s.decisions):
                rows.append(("weighted_reservoir_offer", typ.name, seed, [w, k], j(items), 0))
    return rows


def int_rows() -> list:
    """Return the rows of the integer-only functions (type `int`, o: the exact result)."""
    rows = []
    for seed in DSEEDS:
        rows.extend(
            ("uniform_below", "int", seed, [n], str(m.below(n, m.SplitMix64(seed))), 0)
            for n in BELOW_N
        )
        for n in SHUFFLE_N:
            items = list(range(n))
            m.shuffle(items, m.SplitMix64(seed))
            rows.append(("shuffle", "int", seed, [n], j(items), 0))
        for num, den in RATIOS:
            out = m.below(den, m.SplitMix64(seed)) < num
            rows.append(("bernoulli_ratio", "int", seed, [num, den], str(int(out)), 0))
        for n, k in CHOOSE:
            rows.append(("choose_sorted", "int", seed, [n, k],
                         j(m.choose_sorted(n, k, m.SplitMix64(seed))), 0))
        for n, k in RESERVOIR:
            rows.append(("reservoir_offer", "int", seed, [n, k],
                         j(m.reservoir(n, k, m.SplitMix64(seed))), 0))
        for w in ALIAS_W:
            total, th, al = m.alias_build(w)
            v = m.alias_sample(th, al, total, m.SplitMix64(seed))
            rows.append(("alias_sample", "int", seed, [w], str(v), 0))
    for w in ALIAS_W:
        total, th, al = m.alias_build(w)
        rows.append(("alias_build", "int", 0, [w], j([total, *th, *al]), 0))
    return rows


def branch_seeds(typ: FloatType) -> dict:
    """Return 3 seeds for each ziggurat branch (rect, wedge, tail) of the first word."""
    found: dict = {"rect": [], "wedge": [], "tail": []}
    seed = BRANCH_SEED0
    while any(len(v) < 3 for v in found.values()):
        w = m.SplitMix64(seed).next()
        i = w & 0xFF
        x = mpmath.ldexp(w >> (64 - typ.m), -typ.m) * mpmath.mpf(typ.round(ZIG[0][i]))
        b = "rect" if x < mpmath.mpf(typ.round(ZIG[0][i + 1])) else ("tail" if i == 0 else "wedge")
        if len(found[b]) < 3:
            found[b].append(seed)
        seed += 1
    return found


def branch_rows(typ: FloatType) -> list:
    """Return standard_normal rows for each ziggurat branch, with the branch name."""
    rows = []
    for b, seeds in branch_seeds(typ).items():
        for seed in seeds:
            r = point_row(typ, "standard_normal", [], seed)
            if r is not None:
                rows.append((*r, b))
    return rows


# D1.4 functions (SVERIF-FIX-R3-1, D2.13, D2.14): the methods of tools/oracle/gen_*.py on seeds
# D14_SEED0 + k, none in tests/fixtures/ or tests/data/ (those use seeds below 100).
D14_SEED0 = 900501
D14 = {
    "poisson": [[3.7], [15.5], [40.25], [0.6], [100.5]],
    "binomial": [[10, 0.3], [40, 0.55], [17, 0.125], [1000, 0.01], [64, 0.9]],
    "hypergeometric": [[20, 7, 5], [100, 30, 60], [37, 36, 10], [500, 250, 3], [12, 5, 11]],
    "multinomial": [[10, [0.2, 0.3, 0.5]], [50, [1.0, 2.0, 3.0, 4.0]], [7, [0.5, 0.5]],
                    [100, [0.1, 0.0, 0.9]], [30, [3.0, 1.0, 1.0, 1.0, 1.0]]],
    "dirichlet": [[[1.5, 2.5]], [[0.3, 0.7, 2.0]], [[4.0, 4.0, 4.0]], [[0.9, 1.1]],
                  [[7.5, 0.25]]],
    "fisher_f": [[3.0, 7.0], [1.5, 2.5], [20.0, 4.0], [0.75, 9.0], [6.0, 60.0]],
    "normal_truncated": [[0.5, 1.25], [-2.0, -0.5], [2.5, float("inf")], [-1.0, 3.0],
                         [-0.2, 0.3]],
    "normal_between": [[1.0, 2.0, 0.0, 5.0], [-3.0, 0.5, -3.5, -2.0],
                       [10.0, 3.0, 12.0, float("inf")], [0.0, 1.0, -0.25, 0.25],
                       [50.0, 10.0, 20.0, 40.0]],
    "cholesky_lower": [[[[4.0, 2.0], [2.0, 3.0]]], [[[9.0, 3.0, 1.0], [3.0, 5.0, 2.0],
                       [1.0, 2.0, 6.0]]], [[[2.5]]], [[[1.0, 0.5, 0.25], [0.5, 1.0, 0.5],
                       [0.25, 0.5, 1.0]]], [[[16.0, -4.0], [-4.0, 5.0]]]],
    "multivariate_normal": [[[1.0, -1.0], [[4.0, 2.0], [2.0, 3.0]]], [[0.0], [[2.5]]],
                            [[5.0, 0.0, -5.0], [[9.0, 3.0, 1.0], [3.0, 5.0, 2.0],
                                                [1.0, 2.0, 6.0]]],
                            [[0.5, 0.5], [[16.0, -4.0], [-4.0, 5.0]]],
                            [[-2.0, 3.0], [[1.0, 0.75], [0.75, 1.0]]]],
    "unit_sphere": [[5], [6], [7], [8], [9], [11]],
    "unit_ball": [[5], [6], [7], [8], [9], [11]],
    "latin_hypercube_centered": [[4, 2], [5, 3], [9, 2], [2, 4], [12, 1]],
    "latin_hypercube_centred": [[4, 2], [5, 3], [9, 2], [2, 4], [12, 1]],
    "jittered_grid": [[2, 3], [3, 2], [4, 2], [5, 1], [2, 4], [6, 1]],
    "reservoir_skip_start": [[6], [3], [10], [9], [7], [11]],
    "reservoir_skip_next": [[11], [14], [17], [23], [26], [29]],
    "alias_weights_from_float": [[[0.3, 0.7]], [[1.5, 2.25, 0.125]], [[1e-5, 1.0, 3.0]],
                                 [[2.0**-60, 5.0]], [[7.0, 7.0, 1.0, 0.5]]],
}
D14["alias_build_float"] = D14["alias_weights_from_float"]
# Functions with a closed or integer method (d14_fixed); the others run in mp and in the type.
D14_FIXED = ("hypergeometric", "cholesky_lower", "alias_weights_from_float", "alias_build_float",
             "latin_hypercube_centered", "latin_hypercube_centred", "jittered_grid",
             "reservoir_skip_start", "reservoir_skip_next")
# The f32-only names of the spec (latin_hypercube_*_f32) share the rows of their generic name.
D14_F32 = ("latin_hypercube_centered_f32", "latin_hypercube_centred_f32")


def rnd(typ: FloatType, v: object) -> object:
    """Round a number, or each number of a nested list, to the type; leave integers."""
    if isinstance(v, list):
        return [rnd(typ, x) for x in v]
    return typ.round(v) if isinstance(v, float) else v


def flat(v: object) -> list:
    """Return the numbers of a nested list in order."""
    return [y for x in v for y in flat(x)] if isinstance(v, list) else [v]


def _draw_poisson(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Poisson: one exact output."""
    del fn
    pb = importlib.import_module("gen_poisson_binomial")
    return [pb.poisson(s, s.a.c(q[0]))], 0.0


def _draw_binomial(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Binomial: one exact output."""
    del fn
    pb = importlib.import_module("gen_poisson_binomial")
    return [pb.binomial(s, q[0], s.a.c(q[1]))], 0.0


def _draw_multinomial(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Multinomial: exact counts."""
    del fn
    return importlib.import_module("gen_multinomial").draw(s, q[0], q[1]), 0.0


def _draw_dirichlet(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Dirichlet or Fisher F: values with their error sizes."""
    a = s.a
    gd = importlib.import_module("gen_dirichlet")
    out = gd.dirichlet(s, [a.c(x) for x in q[0]]) if fn == "dirichlet" else gd.fisher_f(
        s, [a.c(x) for x in q])
    return [v for v, _ in out], max(float(abs(v) + sc) for v, sc in out)


def _draw_truncated(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Draw a normal truncated or normal between value with its error size."""
    a = s.a
    if fn == "normal_truncated":
        v, sc = s.normal_truncated(a.c(q[0]), a.c(q[1]))
    else:
        v, sc = s.normal_between(*[a.c(x) for x in q])
    return [v], float(abs(v) + sc)


def _draw_mvn(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Multivariate normal: mean plus the lower factor times standard normals."""
    del fn
    a = s.a
    n = len(q[0])
    z = [s.standard_normal() for _ in range(n)]
    low = [a.c(x) for x in q[1]]
    out, size = [], 0.0
    for j in range(n):
        acc, sz = a.c(0.0), a.c(0.0)
        for k in range(j + 1):
            acc = acc + low[j * n + k] * z[k][0]
            sz = sz + abs(low[j * n + k]) * z[k][1]
        out.append(a.c(q[0][j]) + acc)
        size = max(size, float(abs(q[0][j]) + 2 * sz + abs(out[-1])))
    return out, size


def _draw_sphere(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Draw a point on the unit sphere or in the unit ball."""
    out = importlib.import_module("gen_sphere").sample(s, q[0], ball=fn == "unit_ball")
    return out, 4.0 * q[0]


D14_DRAW = {
    "poisson": _draw_poisson, "binomial": _draw_binomial, "multinomial": _draw_multinomial,
    "dirichlet": _draw_dirichlet, "fisher_f": _draw_dirichlet,
    "normal_truncated": _draw_truncated, "normal_between": _draw_truncated,
    "multivariate_normal": _draw_mvn, "unit_sphere": _draw_sphere, "unit_ball": _draw_sphere,
}


def d14_draw(fn: str, s: DrawSampler, q: list) -> tuple[list, float]:
    """Return (outputs, scale) of one call; scale 0 marks exact outputs."""
    return D14_DRAW[fn](fn, s, q)


def d14_random(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Run the method in mp and in the type; None when a decision differs or is too close."""
    nt = importlib.import_module("gen_normal_truncated")
    runs = []
    try:
        for kind in ("mp", typ.name):
            s = nt.TSampler(m.Arith(kind), typ, m.SplitMix64(seed), *ZIG)
            runs.append((d14_draw(fn, s, q), s.decisions))
    except m.RejectedError:
        return None
    (out, scale), dec = runs[0]
    if [d for d, _ in dec] != [d for d, _ in runs[1][1]]:
        return None
    if any(mg < MARGIN[typ.name] for _, mg in dec):
        return None
    if scale == 0 and [int(v) for v in out] != [int(v) for v in runs[1][0][0]]:
        return None
    return out, scale


def _fixed_hypergeometric(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Hypergeometric: one exact output."""
    del typ, fn
    hg = importlib.import_module("gen_hypergeometric")
    return [hg.sample(*q, m.SplitMix64(seed))], 0.0, "-"


def _fixed_alias(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Alias weights from float, or the alias table built from them."""
    del typ, seed
    af = importlib.import_module("gen_alias_float")
    ints, lost = af.scaled(q[0])
    if fn == "alias_weights_from_float":
        return [lost, *ints], 0.0, "-"
    total, th, al = m.alias_build(ints.copy())
    return [total, *th, *al], 0.0, "-"


def _fixed_cholesky(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Cholesky lower factor, with route X from numpy."""
    del fn, seed
    np = importlib.import_module("numpy")
    mv = importlib.import_module("gen_multivariate_normal")
    cov, low = mv.exact_chol(typ, q[0])
    n = len(cov)
    out = [low[i][j] if j <= i else 0 for i in range(n) for j in range(n)]
    x = np.linalg.cholesky(np.array(cov, dtype=float)).flatten().tolist()
    return out, float(max(abs(v) for v in flat(cov))) ** 0.5, j(x)


def _fixed_latin(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Centered Latin hypercube: one shuffle per column."""
    del typ, fn
    n, d = q
    rng = m.SplitMix64(seed)
    out = [0] * (n * d)
    for c in range(d):
        perm = list(range(n))
        m.shuffle(perm, rng)
        for i, p in enumerate(perm):
            out[i * d + c] = mpmath.mpf(2 * p + 1) / (2 * n)
    return out, 1.0, "-"


def _fixed_jittered(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Jittered grid: one open uniform per coordinate of each cell."""
    del fn
    k, d = q
    rng = m.SplitMix64(seed)
    out = []
    for p in range(k**d):
        for c in range(d):
            digit = (p // (k ** (d - c - 1))) % k
            u = mpmath.mpf(m.uniform_open_value(rng.next(), typ.m))
            out.append((mpmath.mpf(digit) + u) / k)
    return out, 1.0, "-"


def _fixed_reservoir(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Reservoir skip start or next; None when the skip or slot differs between mp and the type."""
    rs = importlib.import_module("gen_reservoir_skip")
    mp_kind = "mp32" if typ.name == "f32" else "mp"
    hi, lo = rs.replay(q[0], seed, mp_kind), rs.replay(q[0], seed, typ.name)
    w0 = hi[0][2]
    if fn == "reservoir_skip_start":
        return [w0], abs(w0) * (2.0 + abs(float(mpmath.log(w0)))), "-"
    if hi[1][:2] != lo[1][:2]:
        return None
    w1 = hi[1][2]
    return [hi[1][0], hi[1][1], w1], abs(w1) * (4.0 + abs(float(mpmath.log(w1)))), "-"


D14_FIXED_FN = {
    "hypergeometric": _fixed_hypergeometric,
    "alias_weights_from_float": _fixed_alias, "alias_build_float": _fixed_alias,
    "cholesky_lower": _fixed_cholesky,
    "latin_hypercube_centered": _fixed_latin, "latin_hypercube_centred": _fixed_latin,
    "jittered_grid": _fixed_jittered,
    "reservoir_skip_start": _fixed_reservoir, "reservoir_skip_next": _fixed_reservoir,
}


def d14_fixed(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Return (outputs, scale, route X) of the functions with a closed or integer method."""
    f = D14_FIXED_FN.get(fn)
    return None if f is None else f(typ, fn, q, seed)


def _d14_args(typ: FloatType, fn: str, raw: list) -> list:
    """Round the parameters of one set to the type; multivariate_normal takes its factor."""
    q = [rnd(typ, x) for x in raw]
    if fn == "multivariate_normal":
        mv = importlib.import_module("gen_multivariate_normal")
        _c, low = mv.exact_chol(typ, q[1])
        q = [q[0], [typ.round(float(v)) for r in low for v in r]]
    return q


def _d14_ab(fn: str, q: list) -> tuple:
    """Return the a and b columns of one row."""
    if fn == "multinomial":
        return [q[0]], q[1]
    if fn == "multivariate_normal":
        return q[0], q[1]
    if isinstance(q[0], list):
        return flat(q[0]), "-"
    return q, "-"


def _d14_got(typ: FloatType, fn: str, q: list, seed: int) -> tuple | None:
    """Return (outputs, scale, route X) of one seed, or None."""
    if fn in D14_FIXED:
        return d14_fixed(typ, fn, q, seed)
    r = d14_random(typ, fn, q, seed)
    return None if r is None else (*r, "-")


def d14_rows(typ: FloatType) -> list:
    """Return the D1.4 rows of one type: (fn, type, seed, a, b, outputs, scale, route X)."""
    rows = []
    for fn, sets in D14.items():
        for k, raw in enumerate(sets):
            q = _d14_args(typ, fn, raw)
            # One row per parameter set: the first seed whose decisions are safe.
            for seed in range(D14_SEED0 + 10 * k, D14_SEED0 + 10 * k + 6):
                got = _d14_got(typ, fn, q, seed)
                if got is None:
                    continue
                out, scale, x = got
                a, b = _d14_ab(fn, q)
                rows.append((fn, typ.name, seed, a, b, out, scale, x))
                if typ.name == "f32" and f"{fn}_f32" in D14_F32:
                    rows.append((f"{fn}_f32", typ.name, seed, a, b, out, scale, x))
                break
    return rows


def d14_text(v: SupportsFloat) -> str:
    """Return one output as text: an integer exactly, a float with 17 digits."""
    if isinstance(v, int):
        return str(v)
    return f"{float(v):.16e}"


def write_d14(fh: TextIO, rows: list) -> None:
    """Write the D1.4 rows; a, b and o are lists joined by ';'."""
    for fn, t, seed, a, b, out, scale, x in rows:
        bt = "-" if b == "-" else j(b)
        o = ";".join(d14_text(v) for v in out)
        fh.write(f"{fn}\t{t}\t{seed}\t{j(a)}\t{bt}\t{o}\t{scale:.6e}\t{x}\t-\td14\n")


def main() -> None:
    """Write the table, or with `--law DIR` check the sample files of DIR."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ap.add_argument("--law", default=None)
    ns = ap.parse_args()
    if ns.law is not None:
        sys.exit(law_main(pathlib.Path(ns.law)))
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
        rows.extend(branch_rows(typ))
    exact = [r for typ in (m.F64, m.F32) for r in exact_rows(typ)] + int_rows()
    d14 = [r for typ in (m.F64, m.F32) for r in d14_rows(typ)]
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
        fh.write(
            "# exact rows (scale 0): o is the exact result, a list joined by ';' (alias_build: "
            "total, threshold, alias; uniform_open: the value of the first word of the seed); "
            "type int: integer arguments only; branch: ziggurat branch of the first word\n"
        )
        fh.write(
            "# D1.4 rows (branch d14): a, b and o are lists joined by ';'; integer outputs are "
            "exact, float outputs within 16 eps scale; upstream: numpy route X (cholesky_lower)\n"
        )
        fh.write("function\ttype\tseed\ta\tb\to\tscale\tupstream\tindex\tbranch\n")
        for fn, t, seed, args, o, scale, idx, *br in rows:
            a = repr(args[0]) if args else "-"
            b = repr(args[1]) if len(args) > 1 else "-"
            bn = br[0] if br else "-"
            fh.write(f"{fn}\t{t}\t{seed}\t{a}\t{b}\t{o:.16e}\t{scale:.6e}\t-\t{idx}\t{bn}\n")
        for fn, t, seed, args, o, idx in exact:
            a = j(args[0]) if args and isinstance(args[0], list) else (j(args[:1]) if args else "-")
            b = j(args[1:2]) if len(args) > 1 else "-"
            fh.write(f"{fn}\t{t}\t{seed}\t{a}\t{b}\t{o}\t0\t-\t{idx}\t-\n")
        write_d14(fh, d14)


if __name__ == "__main__":
    main()
