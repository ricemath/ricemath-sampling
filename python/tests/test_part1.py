"""Checks for the ctypes package and native metadata."""
import inspect

import ricemath_sampling as sampling


def test_public_signatures():
    """Given the package, when inspecting it, then Rust parameter names remain visible."""
    assert str(inspect.signature(sampling.normal)) == "(mean, standard_deviation, rng)"
