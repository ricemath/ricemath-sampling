"""Given the native fixture stream, replay every call with identical bits and errors."""

import importlib
import os
import struct
from dataclasses import dataclass, replace
from pathlib import Path
from types import ModuleType
from unittest.mock import patch

import pyrmathsampling as sampling
import pytest

# Input tags: b = integer bits, n = numeric integer, f = float, r = random words;
# uppercase tags are length-prefixed lists. Output b preserves raw integer bits;
# all other outputs are encoded as f64, including promoted f32 and numeric indices.
# Each entry maps the stream name to its package call, argument positions and outputs.
FUNCTIONS = {
    "standard_normal": (sampling.standard_normal, "rng:r", "result:f"),
    "normal": (sampling.normal, "mean:f standard_deviation:f rng:r", "result:f"),
    "normal_tail": (sampling.normal_tail, "a:f rng:r", "result:f"),
    "exponential": (sampling.exponential, "rate:f rng:r", "result:f"),
    "weibull": (sampling.weibull, "shape:f scale:f rng:r", "result:f"),
    "gumbel": (sampling.gumbel, "location:f scale:f rng:r", "result:f"),
    "logistic": (sampling.logistic, "location:f scale:f rng:r", "result:f"),
    "cauchy": (sampling.cauchy, "location:f scale:f rng:r", "result:f"),
    "pareto": (sampling.pareto, "shape:f scale:f rng:r", "result:f"),
    "gamma": (sampling.gamma, "shape:f scale:f rng:r", "result:f"),
    "beta": (sampling.beta, "a:f b:f rng:r", "result:f"),
    "chi_squared": (sampling.chi_squared, "degrees_of_freedom:f rng:r", "result:f"),
    "student_t": (sampling.student_t, "degrees_of_freedom:f rng:r", "result:f"),
    "uniform_fine": (sampling.uniform_fine, "rng:r", "result:f"),
    "uniform_open": (sampling.uniform_open, "bits:b", "result:f"),
    "bernoulli": (sampling.bernoulli, "p:f rng:r", "result:n"),
    "geometric": (sampling.geometric, "p:f rng:r", "result:b"),
    "bernoulli_ratio": (sampling.bernoulli_ratio, "numerator:b denominator:b rng:r", "result:n"),
    "uniform_below": (sampling.uniform_below, "n:b rng:r", "result:b"),
    "shuffle": (sampling.shuffle, "items:B rng:r", "items:b"),
    "choose_sorted": (sampling.choose_sorted, "n:b out:O rng:r", "out:b"),
    "reservoir_offer": (sampling.reservoir_offer, "items:B seen:b item:b rng:r", "items:b seen:b"),
    "weighted_reservoir_offer": (
        sampling.weighted_reservoir_offer,
        "items:B keys:F len:n item:b weight:f rng:r",
        "items:b keys:f len:n",
    ),
    "alias_build": (sampling.alias_build, "", "result:b threshold:b alias:n work:n"),
    "alias_sample": (sampling.alias_sample, "threshold:B alias:N total:b rng:r", "result:n"),
    "stratified": (sampling.stratified, "out:O rng:r", "out:f"),
    "latin_hypercube": (sampling.latin_hypercube, "n:n out:O rng:r", "out:f"),
    "alias_weights_from_float": (sampling.alias_weights_from_float, "", "result:n scaled:b"),
    "alias_build_float": (
        sampling.alias_build_float,
        "",
        "result:b scaled:b threshold:b alias:n work:n",
    ),
    "poisson": (sampling.poisson, "mean:f rng:r", "result:b"),
    "binomial": (sampling.binomial, "n:b p:f rng:r", "result:b"),
    "hypergeometric": (
        sampling.hypergeometric,
        "population:b successes:b draws:b rng:r",
        "result:b",
    ),
    "multinomial": (sampling.multinomial, "n:b weights:F out:O rng:r", "out:b"),
    "dirichlet": (sampling.dirichlet, "alpha:F rng:r", "out:f"),
    "fisher_f": (sampling.fisher_f, "d1:f d2:f rng:r", "result:f"),
    "normal_truncated": (sampling.normal_truncated, "lower:f upper:f rng:r", "result:f"),
    "normal_between": (
        sampling.normal_between,
        "mean:f std_dev:f lower:f upper:f rng:r",
        "result:f",
    ),
    "cholesky_lower": (sampling.cholesky_lower, "covariance:F n:n", "lower:f"),
    "multivariate_normal": (sampling.multivariate_normal, "mean:F lower:F out:O rng:r", "out:f"),
    "unit_sphere": (sampling.unit_sphere, "out:O rng:r", "out:f"),
    "unit_ball": (sampling.unit_ball, "out:O rng:r", "out:f"),
    "latin_hypercube_centered": (sampling.latin_hypercube_centered, "n:n out:O rng:r", "out:f"),
    "jittered_grid": (sampling.jittered_grid, "k:n d:n rng:r", "out:f"),
    "reservoir_skip_start": (sampling.reservoir_skip_start, "k:b rng:r", "result:f"),
    "reservoir_skip_next": (sampling.reservoir_skip_next, "k:b w:f rng:r", "w:f result:b"),
}


@dataclass(frozen=True)
class Row:
    """One independently generated call, with expected status and result bit patterns."""

    precision: str
    name: str
    case: str
    arguments: tuple[int, ...]
    results: tuple[int, ...]
    status: int
    field: str


def bit_list(text: str) -> tuple[int, ...]:
    """Decode raw slots without routing integer or NaN patterns through floats."""
    return () if text == "-" else tuple(int(item, 16) for item in text.split(","))


def decode_line(line: str) -> Row:
    """Decode an R line for replay, including use by the thread tests."""
    tag, precision, name, case, arguments, results, status, field = line.split()
    assert tag == "R", f"not an R line: {line}"
    assert precision in {"f32", "f64"}, f"unknown precision: {precision}"
    return Row(
        precision,
        name,
        case,
        bit_list(arguments),
        bit_list(results),
        int(status),
        "" if field == "-" else field,
    )


def fixture_rows() -> tuple[list[Row], int]:
    """Require the gate's reference stream and its terminal count; never skip."""
    source = os.environ.get("RICEMATH_SAMPLING_RESULTS")
    assert source, "RICEMATH_SAMPLING_RESULTS must name the native fixture_results.tsv"
    lines = Path(source).read_text(encoding="utf-8").splitlines()
    assert lines, "empty fixture stream"
    assert lines[-1].startswith("END "), "missing END count"
    tag, count = lines[-1].split()
    assert tag == "END"
    # The Python binding of von_mises is a later row of SAMPLING-VON-MISES-C-BINDINGS.
    rows = [row for row in map(decode_line, lines[:-1]) if row.name != "von_mises"]
    return rows, int(count) - (len(lines) - 1 - len(rows))


def number(bits: int) -> float:
    """Interpret a slot as a binary64 value; f32 arguments are converted by the package."""
    return struct.unpack("<d", struct.pack("<Q", bits))[0]


def parameters(row: Row) -> dict:
    """Translate the table's positional layout to fresh Python arguments and buffers."""
    _, layout, _ = FUNCTIONS[row.name]
    raw, cursor, params = row.arguments, 0, {}
    for token in layout.split():
        key, kind = token.split(":")
        if kind == "r":
            params[key] = iter(raw[cursor:])
        elif kind in {"B", "F", "N", "O"}:
            count = int(number(raw[cursor]))
            cursor += 1
            params[key] = (
                [0] * count
                if kind == "O"
                else [
                    value if kind == "B" else int(number(value)) if kind == "N" else number(value)
                    for value in raw[cursor : cursor + count]
                ]
            )
            if kind != "O":
                cursor += count
        else:
            value = raw[cursor]
            params[key] = (
                value if kind == "b" else int(number(value)) if kind == "n" else number(value)
            )
            if key in {"seen", "len", "w"}:
                params[key] = [params[key]]
            cursor += 1
    add_buffers(row, params, cursor)
    return params


def add_buffers(row: Row, params: dict, cursor: int) -> None:
    """Supply work buffers whose sizes are implied by other arguments."""
    raw = row.arguments
    if row.name.startswith("alias_") and row.name != "alias_sample":
        params["weights"] = list(raw) if row.name == "alias_build" else [number(v) for v in raw]
        for key in ("scaled", "threshold", "alias", "work"):
            if key in FUNCTIONS[row.name][2]:
                params[key] = [0] * len(raw)
    if row.name == "cholesky_lower":
        size = int(number(raw[cursor])) if cursor < len(raw) else params["n"] ** 2
        params["lower"] = [0] * size
    if row.name == "dirichlet":
        params["out"] = [0] * len(params["alpha"])
    if row.name == "jittered_grid":
        params["out"] = [0] * (params["k"] ** params["d"] * params["d"])
    if row.name in {"latin_hypercube", "latin_hypercube_centered"}:
        params["perm"] = [0] * params["n"]


def result_bits(row: Row, params: dict, result: object) -> tuple[int, ...]:
    """Encode all observable outputs using the native stream's mixed slot convention."""
    outputs = []
    for token in FUNCTIONS[row.name][2].split():
        key, kind = token.split(":")
        value = result if key == "result" else params[key]
        values = value if isinstance(value, (list, tuple)) else [value]
        for item in values:
            assert isinstance(item, (int, float)), f"non-numeric output for {row.name}: {item!r}"
            outputs.append(
                int(item) if kind == "b" else struct.unpack("<Q", struct.pack("<d", item))[0]
            )
    return tuple(outputs)


def expected_status(row: Row) -> int:
    """Return the C status of the reference row: it already holds the documented C position."""
    return row.status


def function_name(row: Row) -> str:
    """Return the public name of the row's call: the base name, plus _f32 for an f32 row."""
    return row.name + ("_f32" if row.precision == "f32" else "")


def compare_row(row: Row, module: ModuleType = sampling) -> str | None:
    """Replay one call with private buffers through `module`; return a diagnostic on mismatch."""
    function = getattr(module, function_name(row))
    params = parameters(row)
    try:
        result = function(**params)
    except module.SamplingError as error:
        actual = error.status, (), error.name
    else:
        actual = 0, result_bits(row, params, result), ""
    expected = expected_status(row), row.results, row.field
    if actual != expected:
        return f"{row.precision} {row.name} {row.case}: got {actual!r}; expected {expected!r}"
    return None


def test_fixture_rows_replay() -> None:
    """Given all R lines, when replayed, then status, result bits and detail fields agree."""
    rows, _ = fixture_rows()
    differences = [difference for row in rows if (difference := compare_row(row)) is not None]
    assert not differences, f"{len(differences)} differences (first ten):\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given the stream, when counted, then every function is mapped and END agrees."""
    rows, count = fixture_rows()
    assert len(rows) == count
    assert rows, "fixture stream has no R lines"
    assert {row.name for row in rows} == FUNCTIONS.keys()


def test_replay_rejects_changed_bits_and_error_details() -> None:
    """Given altered expectations, when replayed, then bits, kind, position and name fail."""
    rows, _ = fixture_rows()
    for precision in ("f64", "f32"):
        success = next(
            row for row in rows if row.precision == precision and not row.status and row.results
        )
        error = next(row for row in rows if row.precision == precision and row.status and row.field)
        assert compare_row(success) is None
        assert compare_row(error) is None
        assert (
            compare_row(replace(success, results=(success.results[0] ^ 1, *success.results[1:])))
            is not None
        )
        assert compare_row(replace(error, status=error.status ^ 1)) is not None
        assert compare_row(replace(error, status=error.status - 256)) is not None
        assert compare_row(replace(error, field=error.field + "_changed")) is not None


def test_results_environment_required() -> None:
    """Given no reference variable, when loading rows, then fail with its name."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_SAMPLING_RESULTS", None)
        message = ""
        try:
            fixture_rows()
        except AssertionError as error:
            message = str(error)
        assert "RICEMATH_SAMPLING_RESULTS" in message


def native_pyo3() -> ModuleType:
    """Import pyrmathsampling._native_pyo3; skip without it unless RICEMATH_SAMPLING_PYO3=1."""
    try:
        return importlib.import_module("pyrmathsampling._native_pyo3")
    except ImportError:
        if os.environ.get("RICEMATH_SAMPLING_PYO3") == "1":
            raise
        pytest.skip(
            "pyrmathsampling._native_pyo3 is not built (the wheel step sets RICEMATH_SAMPLING_PYO3)"
        )


def test_fixture_rows_replay_through_pyo3() -> None:
    """Given the pyo3 module, when the rows of its functions replay, then f64 and f32 bits agree."""
    module = native_pyo3()
    rows, _ = fixture_rows()
    covered = [row for row in rows if hasattr(module, function_name(row))]
    assert {row.precision for row in covered} == {"f64", "f32"}, "pyo3 module replays no rows"
    differences = [
        difference for row in covered if (difference := compare_row(row, module)) is not None
    ]
    assert not differences, f"{len(differences)} differences (first ten):\n" + "\n".join(
        differences[:10]
    )
    if sampling.BACKEND == "pyo3":
        assert len(covered) == len(rows), "the package uses pyo3, so every row goes through it"


def test_pyo3_replay_rejects_changed_bits() -> None:
    """Given the pyo3 module, when an expected bit or status changes, then the replay fails."""
    module = native_pyo3()
    rows, _ = fixture_rows()
    for precision in ("f64", "f32"):
        covered = [
            row
            for row in rows
            if row.precision == precision and hasattr(module, function_name(row))
        ]
        success = next(row for row in covered if not row.status and row.results)
        changed = replace(success, results=(success.results[0] ^ 1, *success.results[1:]))
        assert compare_row(success, module) is None
        assert compare_row(changed, module) is not None
        error = next(row for row in covered if row.status)
        assert compare_row(error, module) is None
        assert compare_row(replace(error, status=error.status ^ 1), module) is not None
