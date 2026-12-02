"""Generate exact hypergeometric replays and check their law against scipy."""
from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from methods import SplitMix64

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
# Loaded by name: only the oracle environment needs these optional packages.
mpmath = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
stats = importlib.import_module("scipy.stats")
m = importlib.import_module("methods")
CASES = [(1, 1, 1), (10, 3, 4), (10, 7, 8), (50, 25, 25), (1000, 1, 999),
         (10**5, 400, 300), (10**6, 5 * 10**5, 10), (2**31, 2**30, 1000)]


def sample(population: int, successes: int, draws: int, source: SplitMix64) -> int:
    """Use exact integer trials after draw and success complementation, in that order."""
    remaining, hits = population, 0
    count = min(draws, population - draws)
    marked = min(successes, population - successes)
    flip_draws, flip_marks = draws > population // 2, successes > population // 2
    for index in range(count):
        if marked == 0:
            break
        if marked == remaining:
            hits += count - index
            break
        hit = int(m.below(remaining, source) < marked)
        hits, marked, remaining = hits + hit, marked - hit, remaining - 1
    if flip_marks:
        hits = count - hits
    return successes - hits if flip_draws else hits


def check_law(args: tuple[int, int, int]) -> None:
    """Route S/X: pool scipy pmf bins and compare 4000 mirror samples by chi-square."""
    population, successes, draws = args
    low, high = max(0, draws + successes - population), min(draws, successes)
    support = np.arange(low, high + 1)
    probabilities = stats.hypergeom.pmf(support, population, successes, draws)
    edges = np.unique(support[np.searchsorted(np.cumsum(probabilities), np.arange(1, 10) / 10)])
    edges = support[:-1] if high - low < 10 else edges
    bins = np.r_[-np.inf, edges + 0.5, np.inf]
    expected = np.histogram(support, bins, weights=probabilities)[0]
    source = m.SplitMix64(89)
    values = [sample(*args, source) for _ in range(4000)]
    observed = np.histogram(values, bins)[0]
    mask = expected > 0
    assert np.all(observed[~mask] == 0)
    expected = expected[mask] / expected.sum() * 4000
    assert stats.chisquare(observed[mask], expected).pvalue > 0.001, args


def main() -> None:
    """Write replay data only after the independent probability checks pass."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    cases = [*CASES, (0, 0, 0), (10, 0, 4), (10, 10, 4), (10, 3, 0),
             (10, 3, 10), (2**32 - 1, 2**32 - 1, 1), (10, 7, 4), (10, 3, 8)]
    cases += [(10, 11, 4), (10, 3, 11), (2**32, 1, 1), (0, 1, 1)]
    rows = []
    for case, args in enumerate(cases):
        population, successes, draws = args
        error = ("successes" if successes > population else "draws" if draws > population
                 else "population" if population >= 2**32 else "-")
        for seed in (1, 2, 3, 5, 8, 13):
            source = m.SplitMix64(seed)
            for index in range(3):
                value = str(sample(*args, source)) if error == "-" else "-"
                label = "-" if error == "-" else f"InvalidInput:{error}"
                rows.append(f"hypergeometric\tcase{case}/s{seed}/i{index}\t"
                            + ",".join(map(str, args)) + f"\t{label}\t{value}")
    for args in CASES[1:]:
        check_law(args)
    header = [f"# gen_hypergeometric.py v1; date {date}; Python {sys.version.split()[0]}",
              f"# mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
              "# Precision: exact Python integers; O replay tolerance is zero, no dropped rows.",
              "# Rule: complement draws then successes; below(n_left) < s_left; undo in reverse.",
              "# Route S/X: scipy hypergeom pmf chi-square p > 0.001, 4000 samples per case.",
              "# function\tvariant\targs\terror\to"]
    (HERE.parent.parent / "tests/data/hypergeometric.tsv").write_text(
        "\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
