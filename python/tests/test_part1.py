"""Given native Rust replay rows, prove ctypes returns identical bits and errors."""
import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest

import ricemath_sampling as sampling
from ricemath_sampling._functions import FUNCTIONS


def number(bits: str) -> float:
    """Decode the hex bit patterns emitted by one native Rust core run."""
    return struct.unpack("<d", bytes.fromhex(bits)[::-1])[0]


def cases() -> list:
    """Use two successful native calls per function and precision, without oracle edits."""
    counts, rows = {}, []
    source = Path(os.environ["RICEMATH_SAMPLING_RESULTS"])
    for line in source.read_text().splitlines():
        fields = line.split()
        if fields[0] != "R":
            continue
        _, precision, name, _, arguments, expected, status, _ = fields
        key = (precision, name)
        if name in FUNCTIONS and status == "0" and counts.get(key, 0) < 2:
            counts[key] = counts.get(key, 0) + 1
            rows.append((precision, name, arguments, expected))
    assert len(counts) == len(FUNCTIONS) * 2 - 4
    assert all(count == 2 for count in counts.values())
    return rows


@pytest.mark.parametrize(("precision", "name", "arguments", "expected"), cases())
def test_native_bits(precision: str, name: str, arguments: str, expected: str):
    """When replaying Rust words, then outputs preserve every f32 or f64 bit."""
    raw = [int(v, 16) for v in arguments.split(",")] if arguments != "-" else []
    values = [number(v) for v in arguments.split(",")] if arguments != "-" else []
    suffix = "_f32" if precision == "f32" else ""
    params, cursor, outputs = {}, 0, []
    for param in FUNCTIONS[name].split():
        if param == "rng":
            params[param] = iter(raw[cursor:])
        elif param in {"weights", "threshold", "alias", "covariance", "mean", "lower", "items"} and name not in {"normal", "normal_between", "normal_truncated"}:
            count = len(values) if param == "weights" else int(values[cursor])
            if param != "weights":
                cursor += 1
            integer = name in {"alias_build", "alias_sample", "shuffle"}
            params[param] = (raw if integer and param != "alias" else values)[cursor:cursor + count]
            cursor += count
        elif param in {"scaled", "work", "alias", "threshold", "out", "lower"}:
            count = len(params["weights"]) if "weights" in params else int(values[cursor]) if param == "out" else params["n"] ** 2
            if param == "out":
                cursor += 1
            params[param] = [0] * count
        else:
            params[param] = raw[cursor] if param in {"bits", "total"} or name == "uniform_below" else values[cursor]
            if param == "n":
                params[param] = int(params[param])
            cursor += 1
    result = getattr(sampling, name + suffix)(**params)
    if result is not None:
        outputs.append(result)
    for key in {"alias_build": ("threshold", "alias", "work"), "alias_weights_from_float": ("scaled",), "alias_build_float": ("scaled", "threshold", "alias", "work"), "shuffle": ("items",), "cholesky_lower": ("lower",), "multivariate_normal": ("out",), "unit_sphere": ("out",), "unit_ball": ("out",)}.get(name, ()):
        outputs.extend(params[key])
    expected_bits = [int(v, 16) for v in expected.split(",")]
    integer_positions = name in {"uniform_below", "shuffle", "alias_build", "alias_build_float"}
    for index, (actual, bits) in enumerate(zip(outputs, expected_bits, strict=True)):
        if integer_positions and (name in {"shuffle", "uniform_below"} or index <= len(params["weights"]) * (2 if name == "alias_build_float" else 1)) or name == "alias_weights_from_float" and index > 0:
            assert actual == bits
        else:
            format_code = "<f" if precision == "f32" else "<d"
            assert struct.pack(format_code, actual) == struct.pack(format_code, number(f"{bits:016x}"))


@pytest.mark.parametrize(("name", "args", "field", "position"), [("uniform_below", (0, iter(())), "n", 0), ("exponential", (-1, iter(())), "rate", 0), ("normal", (float("nan"), 1, iter(())), "mean", 0), ("alias_build", ([], [], [], []), "weights", 0)])
def test_errors(name: str, args: tuple, field: str, position: int):
    """Given invalid input, when called, then C status and per-call detail survive."""
    with pytest.raises(sampling.InvalidInputError) as caught:
        getattr(sampling, name)(*args)
    error = caught.value
    assert (error.status, error.name, error.position) == (257, field, position)
    assert error.reason
    assert error.kind_name == "invalid_input"
    assert error.expected is None


def test_metadata():
    """Given all exports, when inspected, then stubs and native version agree."""
    stub = Path(sampling.__file__).with_suffix(".pyi")
    tree = ast.parse(stub.read_text())
    signatures = {node.name: [arg.arg for arg in node.args.args] for node in tree.body if isinstance(node, ast.FunctionDef)}
    for name in FUNCTIONS:
        for suffix in ("", "_f32"):
            assert signatures[name + suffix] == list(inspect.signature(getattr(sampling, name + suffix)).parameters)
    assert all(name in stub.read_text() for name in sampling.__all__)
    assert "version = \"" + sampling.__version__ + "\"" in Path("Cargo.toml").read_text()



def test_missing_library(tmp_path: Path):
    """Given a missing explicit path, when importing, then both locations are named."""
    missing = tmp_path / "missing.so"
    env = {**os.environ, "RICEMATH_SAMPLING_LIB": str(missing)}
    result = subprocess.run([sys.executable, "-c", "import ricemath_sampling"], env=env, capture_output=True, text=True, check=False)
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert "target/release" in result.stderr
