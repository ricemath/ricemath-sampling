"""Given Rust core replay words, prove part 2 preserves result bits and C errors."""

import ast
import inspect
import os
import struct
from pathlib import Path

import pyrmathsampling as sampling
import pytest
from pyrmathsampling._functions import PART2_FUNCTIONS


def number(bits: int) -> float:
    """Decode a hex-pattern value emitted by one run of the native Rust core."""
    return struct.unpack("<d", bits.to_bytes(8, "little"))[0]


def cases() -> list:
    """Select two distinct successful inputs per function and precision."""
    rows, counts, seen = [], {}, set()
    for line in Path(os.environ["RICEMATH_SAMPLING_RESULTS"]).read_text().splitlines():
        fields = line.split()
        if fields[0] != "R":
            continue
        _, precision, name, _, arguments, expected, status, _ = fields
        key = precision, name
        if (
            name in PART2_FUNCTIONS
            and status == "0"
            and counts.get(key, 0) < 2
            and (key, arguments) not in seen
        ):
            rows.append((precision, name, arguments, expected))
            if name in {"bernoulli_ratio", "hypergeometric", "choose_sorted", "reservoir_offer"}:
                rows.append(("f32", name, arguments, expected))
            counts[key] = counts.get(key, 0) + 1
            seen.add((key, arguments))
    assert len(counts) == len(PART2_FUNCTIONS) * 2 - 4
    assert set(counts.values()) == {2}
    return rows


def parameters(name: str, raw: list[int]) -> dict:
    """Translate the native replay prefix to Python buffers and mutable references."""
    values = [number(v) for v in raw]
    params, cursor = {}, 0
    for key in PART2_FUNCTIONS[name].split():
        if key == "rng":
            params[key] = iter(raw[cursor:])
        elif key in {"alpha", "weights", "items", "keys"}:
            count = int(values[cursor])
            cursor += 1
            params[key] = (raw if key == "items" else values)[cursor : cursor + count]
            cursor += count
        elif key == "out":
            count = (
                len(params["alpha"])
                if name == "dirichlet"
                else int(values[0]) ** int(values[1]) * int(values[1])
                if name == "jittered_grid"
                else int(values[cursor])
            )
            params[key] = [0] * count
            cursor += name not in {"jittered_grid", "dirichlet"}
        elif key == "perm":
            params[key] = [0] * params["n"]
        elif key in {"w", "seen", "len"}:
            params[key] = [raw[cursor] if key == "seen" else values[cursor]]
            if key == "len":
                params[key] = [int(values[cursor])]
            cursor += 1
        else:
            integer = (
                key in {"population", "successes", "draws", "numerator", "denominator", "item"}
                or (key == "n" and name in {"binomial", "multinomial", "choose_sorted"})
                or (key == "k" and name.startswith("reservoir_skip"))
            )
            params[key] = raw[cursor] if integer else values[cursor]
            if key in {"k", "d", "n"}:
                params[key] = int(params[key])
            cursor += 1
    return params


@pytest.mark.parametrize(("precision", "name", "arguments", "expected"), cases())
def test_native_bits(precision: str, name: str, arguments: str, expected: str) -> None:
    """When Python replays core words, then scalar and buffer results have the core bits."""
    # Expected hex patterns come from the gate's native Rust core run, not Python sampling.
    raw = [int(v, 16) for v in arguments.split(",")]
    params = parameters(name, raw)
    result = getattr(sampling, name + ("_f32" if precision == "f32" else ""))(**params)
    outputs = []
    if name == "reservoir_skip_next":
        outputs = [*params["w"], *result]
    elif result is not None:
        outputs = [result]
    for key in {
        "dirichlet": ("out",),
        "multinomial": ("out",),
        "stratified": ("out",),
        "latin_hypercube": ("out",),
        "latin_hypercube_centered": ("out",),
        "jittered_grid": ("out",),
        "choose_sorted": ("out",),
        "reservoir_offer": ("items", "seen"),
        "weighted_reservoir_offer": ("items", "keys", "len"),
    }.get(name, ()):
        outputs.extend(params[key])
    expected_bits = [int(v, 16) for v in expected.split(",")] if expected != "-" else []
    for index, (actual, bits) in enumerate(zip(outputs, expected_bits, strict=True)):
        integer = (
            name
            in {
                "poisson",
                "binomial",
                "geometric",
                "hypergeometric",
                "multinomial",
                "choose_sorted",
                "reservoir_offer",
            }
            or (name == "reservoir_skip_next" and index > 0)
            or (name == "weighted_reservoir_offer" and index < len(params["items"]))
        )
        if integer:
            assert actual == bits
        else:
            fmt = "<f" if precision == "f32" else "<d"
            assert struct.pack(fmt, actual) == struct.pack(fmt, number(bits))


@pytest.mark.parametrize(
    ("name", "args", "detail"),
    [
        ("gamma", (0, 1), ("shape", 0, "must be finite and positive")),
        ("binomial", (5, -1), ("p", 1, "must be finite and in [0, 1]")),
        ("jittered_grid", (2, 0, []), ("d", 1, "must be positive")),
        ("reservoir_skip_next", (2, [1]), ("w", 1, "must be finite and in (0, 1)")),
        (
            "weighted_reservoir_offer",
            ([0], [0], [0], 1, -1),
            ("weight", 6, "must be finite and nonnegative"),
        ),
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(name: str, args: tuple, detail: tuple, suffix: str) -> None:
    """Given invalid inputs, when called, then status and detail identify this C argument."""
    field, position, reason = detail
    with pytest.raises(sampling.InvalidInputError) as caught:
        getattr(sampling, name + suffix)(*args, iter(()))
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        1 + 256 * (position + 1),
        field,
        reason,
        position,
    )
    assert error.kind_name == "invalid_input"
    assert all(
        getattr(error, key) is None
        for key in ("expected", "found", "index", "expected_value", "found_value")
    )
    sampling.gamma(2, 1, lambda: 1 << 63)
    assert error.reason == reason


def test_signatures() -> None:
    """Given part 2 exports, when inspected, then stubs and keyword signatures agree."""
    tree = ast.parse(Path(sampling.__file__).with_suffix(".pyi").read_text())
    stubs = {
        node.name: [arg.arg for arg in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name, parameters_ in PART2_FUNCTIONS.items():
        for suffix in ("", "_f32"):
            symbol = name + suffix
            assert symbol in vars(sampling)["__all__"]
            if symbol.startswith("weighted_reservoir_offer"):
                assert any(
                    isinstance(node, ast.AnnAssign) and node.target.id == symbol
                    for node in tree.body
                )
                continue
            assert stubs[symbol] == parameters_.split()
            assert list(inspect.signature(getattr(sampling, symbol)).parameters) == stubs[symbol]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("state", [[], [0, 0]])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("reservoir_offer", ([0],)),
        ("reservoir_skip_next", (2,)),
        ("weighted_reservoir_offer", ([0], [0])),
    ],
)
def test_scalar_state_length(name: str, args: tuple, state: list, suffix: str) -> None:
    """Given invalid scalar storage, when called, then reject it before crossing the ABI."""
    tail = () if name == "reservoir_skip_next" else (1,)
    if name == "weighted_reservoir_offer":
        tail = (1, 1)
    with pytest.raises(ValueError, match="one element"):
        getattr(sampling, name + suffix)(*args, state, *tail, iter(()))
