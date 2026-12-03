"""Given part 2 calls, verify their public entry points before replaying native bits."""

import pytest
import ricemath_sampling as sampling


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_part2_entry_point(suffix: str) -> None:
    """When gamma is requested, then the Python package exposes its call."""
    assert callable(getattr(sampling, "gamma" + suffix))
