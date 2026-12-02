"""Generate conditional-binomial replay rows and independent multinomial pmf checks."""
from __future__ import annotations

import argparse
import importlib
import itertools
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
b = importlib.import_module("gen_poisson_binomial")
tables = importlib.import_module("tables")


def compensated(s: m.Sampler, weights: list[m.Num]) -> m.Num:
    """Sum with a compensated running addition, matching the specified associations."""
    total, correction = s.a.c(0), s.a.c(0)
    for weight in weights:
        adjusted = weight - correction
        updated = total + adjusted
        correction = (updated - total) - adjusted
        total = updated
    return total


def draw(s: m.Sampler, n: int, weights: list[float]) -> list[int]:
    """Draw each conditional binomial, then assign the remaining trials."""
    weights = [s.a.c(w) for w in weights]
    out = []
    for i, weight in enumerate(weights[:-1]):
        rest = compensated(s, weights[i:])
        count = b.binomial(s, n, min(weight / rest, s.a.c(1))) if n and weight > 0 else 0
        out.append(count)
        n -= count
    return [*out, n]


def check_distribution(s: m.Sampler, n: int, weights: list[float]) -> None:
    """Pool rare cells before a chi-square check against scipy's multinomial pmf."""
    probabilities = np.array(weights) / sum(weights)
    cells = [(*prefix, n - sum(prefix)) for prefix in
             itertools.product(range(n + 1), repeat=len(weights) - 1) if sum(prefix) <= n]
    pmf = stats.multinomial.pmf(cells, n, probabilities)
    counts = dict.fromkeys(cells, 0)
    for _ in range(4000):
        counts[tuple(draw(s, n, weights))] += 1
        s.decisions.clear()
    observed, expected, rare_o, rare_e = [], [], 0, 0.0
    for cell, probability in zip(cells, pmf, strict=True):
        if probability * 4000 >= 5:
            observed.append(counts[cell])
            expected.append(probability * 4000)
        else:
            rare_o += counts[cell]
            rare_e += probability * 4000
    if rare_e > 0:
        observed.append(rare_o)
        expected.append(rare_e)
    if len(expected) > 1:
        expected = np.array(expected) * (4000 / sum(expected))
        assert stats.chisquare(observed, expected).pvalue > 0.001


def main() -> None:
    """Validate independent routes before writing the generated fixture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mpmath.mp.dps = 60
    _, _, xs, fs, _ = tables.table()
    rows, dropped = [], 0
    for typ in (m.F64, m.F32):
        def sampler(kind: str, seed: int, typ: m.Typ = typ) -> m.Sampler:
            """Build the existing independent binomial sampler with typed tables."""
            return m.Sampler(m.Arith(kind), typ, m.SplitMix64(seed),
                             [typ.round(x) for x in xs], [typ.round(f) for f in fs])
        cases = [(0, [1, 2]), (1, [1]), (10, [1, 1, 1]), (20, [0.2, 0, 0.8]),
                 (100, [1, 2, 3, 4]), (1000, [1e-6, 1, 1]),
                 (10**6, [0.5, 0.25, 0.25]), (50, [1e300, 1e300])]
        cases += [(2**typ.m, []), (1, []), (1, [-1, 2]), (1, [math.nan]),
                  (1, [math.inf]), (1, [0, 0]), (1, [typ.max, typ.max])]
        for n, weights in cases + [(1, [1, 2])]:
            with np.errstate(all="ignore"):
                weights = [typ.round(w) for w in weights]
            length = 1 if (n, weights) == (1, [1, 2]) else len(weights)
            error = "n" if n >= 2**typ.m else "weights" if (
                not weights or any(not math.isfinite(w) or w < 0 for w in weights)
                or not 0 < sum(weights) <= typ.max) else "out" if length != len(weights) else "-"
            for seed in (1, 2, 3, 5):
                value, words = "-", 0
                if error == "-":
                    exact, mirror = sampler("mp", seed), sampler(typ.name, seed)
                    o, x = draw(exact, n, weights), draw(mirror, n, weights)
                    if (o != x or exact.rng.count != mirror.rng.count
                            or [v for v, _ in exact.decisions] != [v for v, _ in mirror.decisions]
                            or any(margin < 2**(-40 if typ.name == "f64" else -14)
                                   for _, margin in exact.decisions)):
                        dropped += 1
                        continue
                    value, words = ",".join(map(str, o)), exact.rng.count
                label = "-" if error == "-" else f"InvalidInput:{error}"
                rows.append(f"multinomial\t{typ.name}/s{seed}\t{n}\t"
                            + ",".join(map(str, weights))
                            + f"\t{length}\t{label}\t{value}\t{words}")
        for n, weights in cases[:4]:
            check_distribution(sampler(typ.name, 89), n, weights)
    header = [f"# gen_multinomial.py v1; date {date}; Python {platform.python_version()}",
              f"# mpmath {mpmath.__version__} (60 digits); numpy {np.__version__}; scipy {scipy.__version__}",
              f"# O: exact counts, words and decisions equal typed mirror; dropped {dropped} unstable rows.",
              "# Drop unequal decisions/counts/words or margin < 2^-40/f64, 2^-14/f32; no tolerance.",
              "# X: 4000 mirror samples per small case, scipy multinomial pmf chi-square p > 0.001.",
              "# function\tvariant\tn\tweights\tout_len\terror\tcounts\twords"]
    (HERE.parent.parent / "tests/data/multinomial.tsv").write_text(
        "\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
