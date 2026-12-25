"""Given native Rust replay rows, prove ctypes returns identical bits and errors."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pyrmathsampling as sampling
import pytest
from pyrmathsampling._functions import FUNCTIONS


def number(bits: str) -> float:
    """Decode the hex bit patterns emitted by one native Rust core run."""
    return struct.unpack("<d", bytes.fromhex(bits)[::-1])[0]


def cases() -> list:
    """Use two successful native calls per function and precision, without oracle edits."""
    counts, rows, seen = {}, [], set()
    source = Path(os.environ["RICEMATH_SAMPLING_RESULTS"])
    for line in source.read_text().splitlines():
        fields = line.split()
        if fields[0] != "R":
            continue
        _, precision, name, _, arguments, expected, status, _ = fields
        key = (precision, name)
        if (
            name in FUNCTIONS
            and status == "0"
            and counts.get(key, 0) < 2
            and (key, arguments) not in seen
        ):
            seen.add((key, arguments))
            counts[key] = counts.get(key, 0) + 1
            rows.append((precision, name, arguments, expected))
            if name in {"uniform_below", "shuffle", "alias_build", "alias_sample"}:
                rows.append(("f32", name, arguments, expected))
    # von_mises has no native replay rows: its test is tests/test_von_mises.py.
    assert len(counts) == (len(FUNCTIONS) - 1) * 2 - 4
    assert all(count == 2 for count in counts.values())
    return rows


def parameters(name: str, raw: list, values: list) -> dict:
    """Translate the Rust replay protocol to caller buffers and parameter names."""
    params, cursor = {}, 0
    build = name in {"alias_build", "alias_build_float", "alias_weights_from_float"}
    for param in FUNCTIONS[name].split():
        if param == "rng":
            params[param] = iter(raw[cursor:])
        elif build:
            params[param] = (
                (raw if name == "alias_build" else values)[:]
                if param == "weights"
                else [0] * len(values)
            )
        elif param == "lower" and name == "cholesky_lower":
            params[param] = [0] * params["n"] ** 2
        elif param == "out":
            params[param] = [0] * int(values[cursor])
            cursor += 1
        elif param in {"threshold", "alias", "covariance", "mean", "lower", "items"} and name in {
            "alias_sample",
            "multivariate_normal",
            "cholesky_lower",
            "shuffle",
        }:
            count = int(values[cursor])
            cursor += 1
            integer = name == "shuffle" or param == "threshold"
            params[param] = (raw if integer else values)[cursor : cursor + count]
            if param == "alias":
                params[param] = [int(v) for v in params[param]]
            cursor += count
        else:
            params[param] = (
                raw[cursor]
                if param in {"bits", "total"} or name == "uniform_below"
                else values[cursor]
            )
            if param == "n":
                params[param] = int(params[param])
            cursor += 1
    return params


@pytest.mark.parametrize(("precision", "name", "arguments", "expected"), cases())
def test_native_bits(precision: str, name: str, arguments: str, expected: str) -> None:
    """When replaying Rust words, then outputs preserve every f32 or f64 bit."""
    raw = [int(v, 16) for v in arguments.split(",")] if arguments != "-" else []
    values = [number(v) for v in arguments.split(",")] if arguments != "-" else []
    suffix = "_f32" if precision == "f32" else ""
    params, outputs = parameters(name, raw, values), []
    result = getattr(sampling, name + suffix)(**params)
    if result is not None:
        outputs.append(result)
    for key in {
        "alias_build": ("threshold", "alias", "work"),
        "alias_weights_from_float": ("scaled",),
        "alias_build_float": ("scaled", "threshold", "alias", "work"),
        "shuffle": ("items",),
        "cholesky_lower": ("lower",),
        "multivariate_normal": ("out",),
        "unit_sphere": ("out",),
        "unit_ball": ("out",),
    }.get(name, ()):
        outputs.extend(params[key])
    expected_bits = [int(v, 16) for v in expected.split(",")] if expected != "-" else []
    integer_positions = name in {"uniform_below", "shuffle", "alias_build", "alias_build_float"}
    for index, (actual, bits) in enumerate(zip(outputs, expected_bits, strict=True)):
        if (
            integer_positions
            and (
                name in {"shuffle", "uniform_below"}
                or index <= len(params["weights"]) * (2 if name == "alias_build_float" else 1)
            )
        ) or (name == "alias_weights_from_float" and index > 0):
            assert actual == bits
        else:
            format_code = "<f" if precision == "f32" else "<d"
            assert struct.pack(format_code, actual) == struct.pack(
                format_code, number(f"{bits:016x}")
            )


@pytest.mark.parametrize(
    ("name", "args", "field", "position"),
    [
        ("uniform_below", (0, iter(())), "n", 0),
        ("exponential", (-1, iter(())), "rate", 0),
        ("normal", (float("nan"), 1, iter(())), "mean", 0),
        ("alias_build", ([], [], [], []), "weights", 0),
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(name: str, args: tuple, field: str, position: int, suffix: str) -> None:
    """Given invalid input, when called, then C status and per-call detail survive."""
    with pytest.raises(sampling.InvalidInputError) as caught:
        getattr(sampling, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.position) == (257, field, position)
    assert error.reason
    assert error.kind_name == "invalid_input"
    assert error.expected is None


def test_metadata() -> None:
    """Given all exports, when inspected, then stubs and native version agree."""
    stub = Path(sampling.__file__).with_suffix(".pyi")
    tree = ast.parse(stub.read_text())
    signatures = {
        node.name: [arg.arg for arg in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in FUNCTIONS:
        for suffix in ("", "_f32"):
            assert signatures[name + suffix] == list(
                inspect.signature(getattr(sampling, name + suffix)).parameters
            )
    assert all(name in stub.read_text() for name in vars(sampling)["__all__"])
    assert 'version = "' + sampling.__version__ + '"' in Path("Cargo.toml").read_text()


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit path, when importing, then both locations are named."""
    missing = tmp_path / "missing.so"
    env = os.environ | {"RICEMATH_SAMPLING_LIB": str(missing)}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathsampling"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert "target/release" in result.stderr


@pytest.mark.parametrize("word", [-1, 1 << 64])
def test_callback_range(word: int) -> None:
    """Given an invalid source word, when called, then conversion cannot silently wrap."""
    with pytest.raises(OverflowError):
        sampling.uniform_fine(lambda: word)


# D5.15: a copy of EDGE_KINDS of tests/sverif.rs (that test proves Rust gives it).
EDGE_KINDS = [
    ("exponential", ["rate", "rate", "rate", "ok"]),
    ("geometric", ["p", "p", "p", "p"]),
    ("bernoulli", ["p", "ok", "p", "p"]),
    ("chi_squared", ["degrees_of_freedom"] * 3 + ["ok"]),
    ("student_t", ["degrees_of_freedom"] * 3 + ["ok"]),
]
F32_MAX = struct.unpack("<f", struct.pack("<I", 0x7F7FFFFF))[0]


def splitmix(seed: int, count: int) -> list:
    """Return the first words of the SplitMix64 test source."""
    mask, state, words = (1 << 64) - 1, seed, []
    for _ in range(count):
        state = (state + 0x9E3779B97F4A7C15) & mask
        z = state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        words.append(z ^ (z >> 31))
    return words


@pytest.mark.parametrize(("name", "want"), EDGE_KINDS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_edge_inputs_give_the_rust_error_kind(name: str, want: list, suffix: str) -> None:
    """Given NaN, 0, -1 and the largest finite value, then the kind equals the Rust kind."""
    largest = F32_MAX if suffix else sys.float_info.max
    for k, x in enumerate([float("nan"), 0.0, -1.0, largest]):
        try:
            getattr(sampling, name + suffix)(x, iter(splitmix(1, 64)))
            got = "ok"
        except sampling.InvalidInputError as error:
            got = error.name
        assert got == want[k], (name, suffix, k)


def test_short_buffer_gives_an_error_and_keeps_the_caller_list() -> None:
    """Given a threshold buffer one element short, then an error and no list is changed."""
    threshold, alias, work = [7, 7], [7, 7, 7], [7, 7, 7]
    with pytest.raises(sampling.InvalidInputError) as caught:
        sampling.alias_build([3, 0, 1], threshold, alias, work)
    assert caught.value.name == "threshold"
    assert (threshold, alias, work) == ([7, 7], [7, 7, 7], [7, 7, 7])
