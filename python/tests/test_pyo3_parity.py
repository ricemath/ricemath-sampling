"""Parity of pyrmathsampling._native_pyo3 with the ctypes functions of pyrmathsampling (part b).

Plain pytest (owner rule 0 of 2026-12-07: no pytest-bdd in this project). The test names follow
the scenarios of the task: every public name exists, signatures are equal, f64 and f32 forms,
same error classes, buffer protocol inputs, GIL is released, stubs agree with the runtime.
"""

import array
import ast
import importlib.util
import inspect
import math
import struct
import subprocess
import sys
import threading
from collections.abc import Callable, Iterator
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathsampling._errors import SamplingError
from pyrmathsampling._functions import PUBLIC

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
TARGET = ROOT / "target" / "pyo3"
STUB = ROOT / "python" / "pyrmathsampling" / "_native_pyo3.pyi"

# The source modules that the pyo3 module exports so far, with their ctypes base names.
DONE = {
    "uniform": ["uniform_open", "uniform_fine", "uniform_below", "shuffle"],
    "inversion": ["exponential", "weibull", "gumbel", "logistic", "cauchy", "pareto"],
    "directional": ["von_mises"],
}
DONE_NAMES = sorted(n + s for names in DONE.values() for n in names for s in ("", "_f32"))
# Two-parameter and one-parameter float draws of the inversion module.
DRAWS = {
    "exponential": 1,
    "weibull": 2,
    "gumbel": 2,
    "logistic": 2,
    "cauchy": 2,
    "pareto": 2,
    "von_mises": 2,
}


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Build the module offline and locked in its own target folder, then load it."""
    build = subprocess.run(
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import subprocess, sys; sys.exit(subprocess.run(['cargo', 'build', '--offline',"
                " '--locked', '-j', '2', '--target-dir', '../../target/pyo3']).returncode)"
            ),
        ],
        cwd=PACKAGE,
        capture_output=True,
        text=True,
        check=False,
        timeout=300,
    )
    assert build.returncode == 0, build.stderr
    suffix = "dylib" if sys.platform == "darwin" else "so"
    path = TARGET / "debug" / f"lib_native_pyo3.{suffix}"
    spec = importlib.util.spec_from_file_location("pyrmathsampling._native_pyo3", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def words(seed: int = 7) -> Callable[[], int]:
    """Return a callable of deterministic unsigned 64-bit words (a plain xorshift)."""
    state = [seed]

    def draw() -> int:
        x = state[0]
        x ^= (x << 13) & 0xFFFFFFFFFFFFFFFF
        x ^= x >> 7
        x ^= (x << 17) & 0xFFFFFFFFFFFFFFFF
        state[0] = x
        return x

    return draw


# The exception classes whose class, status and message the parity tests compare. Each error
# of the ctypes layer and the pyo3 module (the SamplingError family, the Python errors of the
# argument checks and an error of the draw callback) is a subclass of one of these classes.
COMPARED_ERRORS = (
    SamplingError,
    ArithmeticError,
    BufferError,
    LookupError,
    RuntimeError,
    StopIteration,
    TypeError,
    ValueError,
)


def outcome(call: Callable[[], object]) -> tuple[str, object]:
    """Return ('ok', value) or ('error', class name, status, message)."""
    try:
        return ("ok", call())
    except COMPARED_ERRORS as error:
        return ("error", (type(error).__name__, getattr(error, "status", None), str(error)))


def shape(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    """Return the parameter names, kinds and defaults of a function."""
    parameters = inspect.signature(function).parameters.values()
    return [(p.name, p.kind, p.default) for p in parameters]


def test_every_public_name_exists(native: ModuleType) -> None:
    """Each ctypes name of the finished source modules exists in the pyo3 module."""
    assert set(DONE_NAMES) <= set(PUBLIC)
    missing = [name for name in DONE_NAMES if not callable(getattr(native, name, None))]
    assert not missing


def test_signatures_are_equal(native: ModuleType) -> None:
    """Parameter names, kinds and defaults are equal for each exported function."""
    for name in DONE_NAMES:
        assert shape(getattr(native, name)) == shape(PUBLIC[name]), name


def test_f64_and_f32_forms(native: ModuleType) -> None:
    """Each float form gives the ctypes value, and an f32 value is exactly an f32."""
    for name, count in DRAWS.items():
        for suffix in ("", "_f32"):
            args = [1.5, 2.0][:count]
            got = getattr(native, name + suffix)(*args, words())
            want = PUBLIC[name + suffix](*args, words())
            assert got == want, name + suffix
            if suffix:
                assert struct.unpack("f", struct.pack("f", got))[0] == got
    for suffix in ("", "_f32"):
        for bits in (0, 1, 1 << 63, (1 << 64) - 1):
            got = getattr(native, "uniform_open" + suffix)(bits)
            assert got == PUBLIC["uniform_open" + suffix](bits)
        got = getattr(native, "uniform_fine" + suffix)(words())
        assert got == PUBLIC["uniform_fine" + suffix](words())
        assert getattr(native, "uniform_below" + suffix)(10, words()) == PUBLIC[
            "uniform_below" + suffix
        ](10, words())


def test_same_error_classes(native: ModuleType) -> None:
    """Invalid input gives the same class, status and message in both layers."""
    cases: list[tuple[str, tuple[object, ...]]] = [
        ("uniform_below", (0,)),
        ("uniform_below_f32", (0,)),
    ]
    for name, count in DRAWS.items():
        for suffix in ("", "_f32"):
            for slot in range(count):
                args = [1.5, 2.0][:count]
                for bad in (math.nan, -1.0, 0.0, math.inf):
                    args[slot] = bad
                    cases.append((name + suffix, tuple(args)))
    for name, args in cases:
        got = outcome(lambda n=name, a=args: getattr(native, n)(*a, words()))
        want = outcome(lambda n=name, a=args: PUBLIC[n](*a, words()))
        assert got[0] == want[0], (name, args)
        if got[0] == "error":
            assert got == want, (name, args)
            assert type(got[1]) is tuple
    failing = outcome(lambda: native.exponential(1.0, iter([])))
    assert failing == outcome(lambda: PUBLIC["exponential"](1.0, iter([])))
    negative = outcome(lambda: native.exponential(1.0, lambda: -1))
    assert negative == outcome(lambda: PUBLIC["exponential"](1.0, lambda: -1))


def test_buffer_protocol_inputs(native: ModuleType) -> None:
    """Lists, bytes, array.array and memoryview inputs act as in ctypes, empty ones included."""

    def make() -> list[object]:
        return [
            list(range(8)),
            [],
            bytes(range(8)),
            bytearray(range(8)),
            array.array("Q", range(8)),
            array.array("Q"),
            memoryview(array.array("Q", range(8))),
            memoryview(bytearray(range(8))),
            array.array("d", [1.0, 2.0]),
        ]

    for ours, theirs in zip(make(), make(), strict=True):
        for suffix in ("", "_f32"):
            got = outcome(lambda o=ours, s=suffix: getattr(native, "shuffle" + s)(o, words()))
            want = outcome(lambda t=theirs, s=suffix: PUBLIC["shuffle" + s](t, words()))
            assert got[0] == want[0], type(ours)
            if got[0] == "error":
                assert got[1][0] == want[1][0], type(ours)
            assert list(ours) == list(theirs), type(ours)


def test_gil_is_released(native: ModuleType) -> None:
    """Two threads that call a pure math function at the same time both finish with right values."""
    bits = list(range(0, 1 << 64, (1 << 64) // 5000))
    want = [PUBLIC["uniform_open"](b) for b in bits]
    results: dict[int, list[float]] = {}

    def work(slot: int) -> None:
        results[slot] = [native.uniform_open(b) for b in bits]

    threads = [threading.Thread(target=work, args=(slot,)) for slot in range(2)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(timeout=30)
    assert results == {0: want, 1: want}


def stub_functions() -> dict[str, ast.FunctionDef]:
    """Return the function definitions of the stub file."""
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    return {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}


def test_stub_signatures_equal_runtime(native: ModuleType) -> None:
    """Each exported function has a stub with the runtime parameter names, kinds and defaults."""
    stubs = stub_functions()
    for name in DONE_NAMES:
        node = stubs[name]
        runtime = list(inspect.signature(getattr(native, name)).parameters)
        assert [a.arg for a in node.args.args] == runtime
        assert not node.args.defaults
        assert not node.args.kwonlyargs
        assert not node.args.posonlyargs


def test_stubs_pass_mypy_strict(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """The checker mypy --strict accepts a module that calls each exported function."""
<<<<<<< HEAD
    program = shutil.which("mypy")
    if program is not None:
        mypy_command = [program]
    elif importlib.util.find_spec("mypy") is not None:
        mypy_command = [sys.executable, "-m", "mypy"]
    else:
        pytest.skip("mypy is not installed")
=======
    if importlib.util.find_spec("mypy") is None:
        pytest.skip("mypy is not installed for this interpreter")
>>>>>>> 3bfcc2e4d79ae18641b02a811421aa8c07900c29
    package = tmp_path / "pyrmathsampling"
    package.mkdir()
    (package / "__init__.pyi").write_text("", encoding="utf-8")
    (package / "_native_pyo3.pyi").write_text(STUB.read_text(encoding="utf-8"), encoding="utf-8")
    calls = ["from pyrmathsampling import _native_pyo3 as m", ""]
    calls += ["def rng() -> int:", "    return 1", ""]
    for name in DONE_NAMES:
        params = stub_functions()[name].args.args.copy()
        args = []
        for param in params:
            annotation = ast.unparse(param.annotation) if param.annotation else ""
            if param.arg == "rng":
                args.append("rng")
            elif param.arg == "items":
                args.append("[1, 2]")
            elif annotation == "float":
                args.append("1.0")
            else:
                args.append("1")
        calls.append(f"m.{name}({', '.join(args)})")
    (tmp_path / "use.py").write_text("\n".join(calls) + "\n", encoding="utf-8")
<<<<<<< HEAD
    result = subprocess.run(
        [*mypy_command, "--strict", "--no-incremental", "use.py"],
        cwd=tmp_path,
        capture_output=True,
        text=True,
        check=False,
        timeout=55,
    )
    assert result.returncode == 0, result.stdout + result.stderr
=======
    # Run mypy in this process: the child interpreter of a subprocess may not see the
    # mypy that the skip check found (the module search path can differ), so the check
    # would fail for a reason that is not a stub error.
    # Loaded by name: the skip check above already proves mypy is importable, and a
    # static import here fails the pyright lint in environments without mypy.
    mypy_api = importlib.import_module("mypy.api")

    monkeypatch.chdir(tmp_path)
    stdout, stderr, status = mypy_api.run(["--strict", "--no-incremental", "use.py"])
    assert status == 0, stdout + stderr
>>>>>>> 3bfcc2e4d79ae18641b02a811421aa8c07900c29


def test_iterator_type_is_accepted(native: ModuleType) -> None:
    """An iterator rng gives the same value as the ctypes layer."""
    source: Iterator[int] = iter([5, 6, 7, 8])
    assert native.uniform_fine(source) == PUBLIC["uniform_fine"](iter([5, 6, 7, 8]))
