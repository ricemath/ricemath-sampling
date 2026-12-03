"""Given the native fixture stream, replay every call with identical bits and errors."""

import os
import struct
from dataclasses import dataclass, replace
from pathlib import Path
from unittest.mock import patch

import ricemath_sampling as sampling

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
    "latin_hypercube_centred": (sampling.latin_hypercube_centred, "n:n out:O rng:r", "out:f"),
    "jittered_grid": (sampling.jittered_grid, "k:n d:n rng:r", "out:f"),
    "reservoir_skip_start": (sampling.reservoir_skip_start, "k:b rng:r", "result:f"),
    "reservoir_skip_next": (sampling.reservoir_skip_next, "k:b w:f rng:r", "w:f result:b"),
}

# Most native stream calls already use C positions. These calls instead list
# logical buffers without their lengths (wasm/src/lib.rs); the C header inserts
# one length after each buffer. Entries give zero-based C positions in logical
# order, including functions whose current fixture errors only name argument 0.
C_ARGUMENT_POSITIONS = {
    "alias_weights_from_float": (0, 2),
    "alias_build_float": (0, 2, 4, 6, 8),
    "cholesky_lower": (0, 2, 3),
    "multivariate_normal": (0, 2, 4),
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
    return [decode_line(line) for line in lines[:-1]], int(count)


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
    if row.name in {"latin_hypercube", "latin_hypercube_centred"}:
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
    """Translate the stream's logical position to the documented C parameter position."""
    positions = C_ARGUMENT_POSITIONS.get(row.name)
    position = (row.status >> 8) - 1
    if positions is None or position < 0:
        return row.status
    return ((positions[position] + 1) << 8) | (row.status & 255)


def compare_row(row: Row) -> str | None:
    """Replay one call with private buffers; return a diagnostic on any mismatch."""
    function = FUNCTIONS[row.name][0]
    if row.precision == "f32":
        function = getattr(sampling, function.__name__ + "_f32")
    params = parameters(row)
    try:
        result = function(**params)
    except sampling.SamplingError as error:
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
        error = next(
            row
            for row in rows
            if row.precision == precision and expected_status(row) != row.status
        )
        assert compare_row(success) is None
        assert compare_row(error) is None
        assert compare_row(
            replace(success, results=(success.results[0] ^ 1, *success.results[1:]))
        ) is not None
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
