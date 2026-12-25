"""Given tests/fixtures/von_mises.tsv, von_mises matches its mean cosine, rejects bad input and passes errors."""

import math
from pathlib import Path

import pyrmathsampling as sampling
import pytest

ROOT = Path(__file__).resolve().parents[2]
DRAWS = 200_000


class SplitMix64:
    """A small random source for the tests."""

    def __init__(self, seed: int) -> None:
        """Start at seed."""
        self.state = seed

    def __call__(self) -> int:
        """Return the next 64-bit word."""
        self.state = (self.state + 0x9E3779B97F4A7C15) % (1 << 64)
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % (1 << 64)
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % (1 << 64)
        return z ^ (z >> 31)


def reference() -> list[tuple[float, float]]:
    """Read the (k, mean cos) rows of the reference file in place."""
    rows = []
    for line in (ROOT / "tests" / "fixtures" / "von_mises.tsv").read_text().splitlines():
        if line and not line.startswith("#"):
            cols = line.split("\t")
            rows.append((float(cols[1]), float(cols[2])))
    return rows


def test_mean_cosine_matches_the_reference_file() -> None:
    """Given the reference rows, when 200000 angles are drawn, then the mean cosine is within 5 standard errors."""
    rows = reference()
    assert len(rows) >= 5
    bound = 5 * 0.71 / math.sqrt(DRAWS)
    for k, mean in rows:
        rng = SplitMix64(11)
        total = 0.0
        for _ in range(DRAWS):
            x = sampling.von_mises(0.0, k, rng)
            assert -math.pi - 1e-12 < x <= math.pi
            total += math.cos(x)
        assert abs(total / DRAWS - mean) < bound, k


def test_f32_form_is_in_range() -> None:
    """Given the f32 form, when it draws, then the angle is in range."""
    x = sampling.von_mises_f32(0.5, 2.0, SplitMix64(3))
    assert -3.1416 < x <= 3.1416


def test_invalid_input_reports_the_field() -> None:
    """Given a bad concentration or location, when called, then InvalidInputError names the field."""
    with pytest.raises(sampling.InvalidInputError) as bad:
        sampling.von_mises(0.0, -1.0, SplitMix64(3))
    assert bad.value.name == "concentration"
    with pytest.raises(sampling.InvalidInputError) as loc:
        sampling.von_mises(math.nan, 1.0, SplitMix64(3))
    assert loc.value.name == "location"


def test_callback_error_does_not_cross_the_c_call() -> None:
    """Given a source that raises, when called, then the same exception comes back and the library still works."""
    boom = RuntimeError("boom")

    def source() -> int:
        raise boom

    with pytest.raises(RuntimeError) as caught:
        sampling.von_mises(0.0, 1.0, source)
    assert caught.value is boom
    assert -math.pi < sampling.von_mises(0.0, 1.0, SplitMix64(5)) <= math.pi
