"""Given the von Mises reference means, check both functions and one invalid input."""

import math
from collections.abc import Iterator
from pathlib import Path

import pyrmathsampling as sampling
import pytest

ROOT = Path(__file__).resolve().parents[2]


def splitmix(seed: int) -> Iterator[int]:
    """Yield the SplitMix64 words of the fixtures of this repository."""
    state = seed
    mask = (1 << 64) - 1
    while True:
        state = (state + 0x9E3779B97F4A7C15) & mask
        z = state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        yield z ^ (z >> 31)


def reference() -> list[tuple[float, float]]:
    """Read (k, mean of cos) rows of tests/fixtures/von_mises.tsv in place."""
    rows = []
    for line in (ROOT / "tests/fixtures/von_mises.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        fields = line.split("\t")
        if fields[0] == "von_mises" and 0.3 <= float(fields[1]) <= 20:
            rows.append((float(fields[1]), float(fields[2])))
    return rows


@pytest.mark.parametrize("name", ["von_mises", "von_mises_f32"])
def test_mean_of_cos_matches_the_reference(name: str) -> None:
    """Given reference rows, when drawing, then the mean of cos is within 5 standard errors."""
    n = 20000
    draw = getattr(sampling, name)
    for k, want in reference():
        words = splitmix(7)
        values = [math.cos(draw(0.7, k, words) - 0.7) for _ in range(n)]
        mean = sum(values) / n
        se = math.sqrt(sum((v - mean) ** 2 for v in values) / (n - 1) / n)
        tolerance = 5 * se + (1e-4 if name.endswith("f32") else 0)
        assert abs(mean - want) <= tolerance, (k, mean, want)


def test_invalid_concentration_is_rejected() -> None:
    """Given a negative concentration, when drawing, then InvalidInputError is raised."""
    with pytest.raises(sampling.InvalidInputError):
        sampling.von_mises(0.0, -1.0, splitmix(1))


def test_an_error_in_the_source_does_not_cross_the_c_call() -> None:
    """Given a failing source, when drawing, then the error reaches the caller intact."""
    message = "source failed"

    def broken() -> int:
        raise RuntimeError(message)

    with pytest.raises(RuntimeError, match="source failed"):
        sampling.von_mises(0.0, 1.0, broken)
