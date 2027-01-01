"""Type-selected number forms retain the binding's existing names and bits."""

import csv
import ctypes as c
import inspect
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathsampling as sampling
import pytest
from pyrmathsampling import _number_dispatch
from pyrmathsampling._functions import PUBLIC
from pyrmathsampling._number_forms import FORMS
from test_replay import fixture_rows, parameters, result_bits

ROOT = Path(__file__).resolve().parents[2]
ROWS = list(
    csv.DictReader((ROOT / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t")
)


def test_integer_is_checked_before_rounding() -> None:
    """Given 2^53+1, when a rounded form receives it, then it fails before changing buffers."""
    for name in ("alias_weights_from_float", "alias_build_float"):
        outputs = [[0, 0] for _ in range(4 if name == "alias_build_float" else 1)]
        for value in (2**53 + 1, Fraction(2**53 + 1), True):
            with pytest.raises((TypeError, ValueError, OverflowError)):
                getattr(sampling, name)([value, 3], *outputs)
            assert all(out == [0, 0] for out in outputs)


def test_ratio_examples_and_mixed_float() -> None:
    """Given alias examples, when selected by input type, then ratios and plain outputs agree."""
    for row in ROWS:
        if row["ratio"] == "-":
            continue
        name = row["function"]
        assert row["example"].startswith("&[1.0, 3.0]")
        for weights in ([1, 3], [Fraction(1, 2), Fraction(3, 2)], [1.0, 3]):
            out = [[0, 0] for _ in range(4 if name == "alias_build_float" else 1)]
            plain = [[0, 0] for _ in out]
            got = getattr(sampling, name)(weights, *out)
            expected = PUBLIC[name]([float(v) for v in weights], *plain)
            assert got == expected
            assert out == plain
        with pytest.raises((ValueError, OverflowError)):
            getattr(sampling, name)([1.0, 2**53 + 1], *out)
        with pytest.raises(ZeroDivisionError):
            getattr(sampling, name)([Fraction(1, 0), 3], *out)


def test_no_eager_numpy_import() -> None:
    """Given no numpy import, when the package loads, then numpy stays unloaded."""
    result = subprocess.run(
        [sys.executable, "-c", "import sys, pyrmathsampling; assert 'numpy' not in sys.modules"],
        capture_output=True,
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


def test_numpy_dispatch_and_float32_range() -> None:
    """Given float32 arguments, when called, then the f32 backend runs and overflow is refused."""
    np = pytest.importorskip("numpy")
    args = (np.float32(0), np.float32(1))
    got = sampling.normal(*args, iter([2**63] * 100))
    expected = sampling.normal_f32(*args, iter([2**63] * 100))
    assert struct.pack("d", got) == struct.pack("d", expected)
    with pytest.raises((ValueError, OverflowError)):
        sampling.normal_f32(1e40, 1.0, iter([2**63] * 100))
    with pytest.raises(TypeError):
        sampling.normal(mean=True, standard_deviation=1.0, rng=iter([2**63] * 100))


def test_generated_coverage() -> None:
    """Given each table form, when checked, then dispatch or the page explains its absence."""
    page = (ROOT / "python/README.md").read_text()
    for row in ROWS:
        name = row["function"]
        assert name in FORMS or f"`{name}`" in page
        if name in FORMS:
            assert FORMS[name]["ratio"] == row["ratio"]
            assert FORMS[name]["integer"] == row["integer"]
            if row["f32"] != "-":
                assert callable(getattr(sampling, name + "_f32"))
    assert inspect.signature(sampling.normal) == inspect.signature(PUBLIC["normal"])


def test_each_float32_form_dispatches() -> None:
    """Given every native f32 form, when replayed by type or suffix, then its bits agree."""
    np = pytest.importorskip("numpy")
    rows, _ = fixture_rows()
    seen = set()
    for row in rows:
        if row.precision != "f32" or row.status or row.name in seen:
            continue
        form = FORMS[row.name]
        params = parameters(row)
        by_type = bool(form["reals"])
        for key, many in form["reals"]:
            params[key] = [np.float32(v) for v in params[key]] if many else np.float32(params[key])
        function = getattr(sampling, row.name + ("" if by_type else "_f32"))
        got = function(**params)
        assert result_bits(row, params, got) == row.results, row.name
        seen.add(row.name)
    required = {name for name, form in FORMS.items() if form["f32"] != "-"}
    for name in required - seen:
        # Directional fixtures are replayed by test_von_mises rather than the shared stream.
        assert name == "von_mises"
        args = [np.float32(1), np.float32(1)]
        got = getattr(sampling, name)(*args, iter([2**63] * 100))
        expected = PUBLIC[name + "_f32"](*args, iter([2**63] * 100))
        assert struct.pack("d", got) == struct.pack("d", expected)
        seen.add(name)
    assert seen == required


def test_plain_form_bits_are_unchanged() -> None:
    """Given every plain successful fixture, when called, then all observable bits stay equal."""
    rows, _ = fixture_rows()
    for row in rows:
        if row.precision == "f64" and not row.status:
            params = parameters(row)
            got = getattr(sampling, row.name)(**params)
            assert result_bits(row, params, got) == row.results, row.name


def test_ratio_backend_receives_the_exact_input(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given Fraction weights, when dispatched, then the C ratio export receives both integers."""
    calls = []
    original = _number_dispatch.LIB.rm_sampling_alias_weights_from_float_ratio

    def capture(source: c.Array[_number_dispatch._Ratio], *args: object) -> int:
        calls.append((source[0].num, source[0].den))
        return original(source, *args)

    monkeypatch.setattr(_number_dispatch.LIB, "rm_sampling_alias_weights_from_float_ratio", capture)
    sampling.alias_weights_from_float([Fraction(1, 3), Fraction(2, 3)], [0, 0])
    assert calls == [(1, 3)]


def test_boundary_errors_and_legacy_names() -> None:
    """Given invalid inputs, when called by either name, then errors precede mutation or draws."""
    for weights in ([Fraction(-1, 3), 1], [2**63, 1], [Fraction(1, 2**63), 1]):
        out = [0, 0]
        with pytest.raises((sampling.SamplingError, OverflowError)):
            sampling.alias_weights_from_float(weights, out)
        assert out == [0, 0]
    with pytest.raises(sampling.InvalidInputError):
        sampling.bernoulli_ratio(1, 0, iter([]))
    assert not any(name.endswith("_i64") for name in getattr(sampling, "__all__"))
    assert [name for name in getattr(sampling, "__all__") if name.endswith("_ratio")] == ["bernoulli_ratio"]
