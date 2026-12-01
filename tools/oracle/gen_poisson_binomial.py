"""Generate independent splitting replay data and check mirror distributions."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath
import numpy as np
import scipy
from scipy import stats

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
m = importlib.import_module("methods")
tables = importlib.import_module("tables")


def trial(s: m.Sampler, p: m.Num) -> int:
    """Compare the binary expansion of p with successive random words."""
    if s.a.kind != "mp":
        result = m.bernoulli_words(float(p), s.typ, s.rng)
        s.decisions.append((result, 1.0))
        return int(result)
    while 0 < p < 1:
        target = p * (1 << 64)
        digits = int(mpmath.floor(target))
        word = s.rng.next()
        if word != digits:
            return int(s.decide(mpmath.mpf(word), target, "<"))
        p = target - digits
    result = bool(p >= 1)
    s.decisions.append((result, 1.0))
    return int(result)


def binomial(s: m.Sampler, n: int, p: m.Num) -> int:
    """Split with beta order statistics, then perform exact trials."""
    k, a = 0, s.a
    while n > 16 and 0 < p < 1:
        left = n // 2 + 1
        right = n + 1 - left
        x, _ = s.beta(a.c(left), a.c(right))
        if s.decide(p, x, "<="):
            n, p = left - 1, p / x
        else:
            k += left
            n, p = right - 1, (p - x) / (a.c(1) - x)
    if p <= 0:
        return k
    if p >= 1:
        return k + n
    return k + sum(trial(s, p) for _ in range(n))


def poisson(s: m.Sampler, mean: m.Num) -> int:
    """Split with gamma arrivals, then count exponential arrivals."""
    k, a = 0, s.a
    while mean > 16:
        shape = int(a.c(7) * mean / a.c(8))
        x, _ = s.gamma(a.c(shape), a.c(1))
        if not s.decide(x, mean, "<"):
            return k + binomial(s, shape - 1, mean / x)
        k, mean = k + shape, mean - x
    if mean <= 0:
        return k
    total = a.c(0)
    for _ in range(1000):
        total = total - a.fn("ln", s.fine())
        if not s.decide(total, mean, "<="):
            return k
        k += 1
    raise m.RejectedError


def draw(s: m.Sampler, name: str, args: list[float]) -> int:
    """Run one of the two specified sampling methods."""
    if name == "poisson":
        return poisson(s, s.a.c(args[0]))
    return binomial(s, int(args[0]), s.a.c(args[1]))


def main() -> None:
    """Write replay rows only after exact-decision and distribution checks pass."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mpmath.mp.dps = 60
    _, _, xs, fs, _ = tables.table()
    rows, dropped = [], 0
    for typ in (m.F64, m.F32):
        def sampler(kind: str, seed: int, typ: m.Typ = typ) -> m.Sampler:
            """Build a sampler using type-rounded table entries."""
            return m.Sampler(m.Arith(kind), typ, m.SplitMix64(seed),
                             [typ.round(x) for x in xs], [typ.round(f) for f in fs])

        cases = [("poisson", [v]) for v in (0, 0.5, 3, 16, 16.5, 100, 1e4, 1e6, 2**30)]
        cases += [("binomial", [n, p]) for n in (0, 1, 16, 17, 100, 10**6)
                  for p in (0, 2**-60, 0.3, 0.5, 1)]
        bad = [("poisson", [v], "mean") for v in (-1, math.nan, math.inf, 2**typ.m)]
        bad += [("binomial", [2**typ.m, 0.5], "n")]
        bad += [("binomial", [0, v], "p") for v in (-1, 2, math.nan, math.inf)]
        for name, args in cases:
            rounded = [typ.round(v) for v in args]
            error = "mean" if name == "poisson" and rounded[0] >= 2**typ.m else "-"
            for seed in (1, 2, 3, 5, 8, 13):
                value = "-"
                if error == "-":
                    exact, mirror = sampler("mp", seed), sampler(typ.name, seed)
                    o, x = draw(exact, name, rounded), draw(mirror, name, rounded)
                    threshold = 2**(-40 if typ.name == "f64" else -14)
                    if (o != x or exact.rng.count != mirror.rng.count
                            or [v for v, _ in exact.decisions] != [v for v, _ in mirror.decisions]
                            or any(margin < threshold for _, margin in exact.decisions)):
                        dropped += 1
                        continue
                    value = str(o)
                if name == "binomial":
                    rounded[0] = int(rounded[0])
                label = "-" if error == "-" else f"InvalidInput:{error}"
                rows.append(f"{name}\t{typ.name}/s{seed}\t"
                            + ",".join(map(str, rounded)) + f"\t{label}\t{value}")
        for name, args, error in bad:
            rows.append(f"{name}\t{typ.name}/bad/s1\t"
                        + ",".join(map(str, args)) + f"\tInvalidInput:{error}\t-")
        for name, args in (("poisson", [3]), ("poisson", [100]),
                           ("binomial", [16, 0.3]), ("binomial", [100, 0.3])):
            source = sampler(typ.name, 89)
            values = np.array([draw(source, name, args) for _ in range(4000)])
            dist = stats.poisson(*args) if name == "poisson" else stats.binom(*args)
            edges = np.unique(dist.ppf(np.linspace(0.1, 0.9, 9)))
            observed = np.histogram(values, np.r_[-np.inf, edges + 0.5, np.inf])[0]
            expected = 4000 * np.diff(np.r_[0, dist.cdf(edges), 1])
            assert stats.chisquare(observed, expected).pvalue > 0.001
    header = [f"# gen_poisson_binomial.py v1; date {date}; Python {platform.python_version()}",
              (f"# mpmath {mpmath.__version__} (60 digits); numpy {np.__version__}; "
               f"scipy {scipy.__version__}"),
              "# Exact integer rule: same result, words and decisions in O and typed mirror.",
              "# G10: drop unequal decisions/results or relative margin < 2^-40/f64, 2^-14/f32.",
              f"# Dropped {dropped} rows; route S: scipy pmf chi-square p > 0.001, 4000 samples.",
              "# function\tvariant\targs\terror\to"]
    path = HERE.parent.parent / "tests/data/poisson_binomial.tsv"
    path.write_text("\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
