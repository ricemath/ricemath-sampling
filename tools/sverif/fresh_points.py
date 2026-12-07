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


if __name__ == "__main__":
    main()
