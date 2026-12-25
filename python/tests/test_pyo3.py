"""The pyo3 package python/pyo3: manifest, build and exception classes equal to _errors.py."""

import importlib.util
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathsampling import _errors
from pyrmathsampling._native import Detail

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
TARGET = ROOT / "target" / "pyo3"
NAMES = ["SamplingError"] + [cls.__name__ for cls in _errors.ERRORS]
FIELDS = [
    *("status", "kind", "kind_name", "name", "reason", "position"),
    *("expected", "found", "index", "expected_value", "found_value"),
]
# The test helpers of the module have private names; getattr keeps them out of the public API.
RAISE_STATUS = "_raise_status"
RAISE_CORE = "_raise_core"


@pytest.fixture(scope="module")
def build() -> subprocess.CompletedProcess:
    """Build the module once for this file, offline and locked, in its own target folder."""
    return subprocess.run(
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


@pytest.fixture(scope="module")
def native(build: subprocess.CompletedProcess) -> ModuleType:
    """Load the built module as pyrmathsampling._native_pyo3."""
    assert build.returncode == 0, build.stderr
    suffix = "dylib" if sys.platform == "darwin" else "so"
    path = TARGET / "debug" / f"lib_native_pyo3.{suffix}"
    spec = importlib.util.spec_from_file_location("pyrmathsampling._native_pyo3", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_pyo3_package_is_excluded_from_the_workspace() -> None:
    """Root cargo metadata has no pyo3 member; Cargo.toml only gained the exclude entry."""
    out = subprocess.run(
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import subprocess; subprocess.run(['cargo', 'metadata', '--offline', '--locked',"
                " '--no-deps', '--format-version', '1'], check=True)"
            ),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    ).stdout
    members = json.loads(out)["workspace_members"]
    assert members
    assert not [m for m in members if "python/pyo3" in m or "pyrmathsampling-pyo3" in m]
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    assert workspace["exclude"] == ["python/pyo3"]
    assert workspace["members"] == ["capi", "wasm"]


def test_pyo3_package_manifest() -> None:
    """The manifest: cdylib, path dependency, exact pyo3 pin with abi3, root lint tables."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    dependencies = manifest["dependencies"]
    assert (PACKAGE / dependencies["ricemath-sampling"]["path"]).resolve() == ROOT
    pyo3 = dependencies["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"extension-module"}
    features = manifest["features"]
    assert features["default"] == ["abi3"]
    assert features["abi3"] == ["pyo3/abi3-py311"]
    assert features["free-threaded"] == []
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert (PACKAGE / "Cargo.lock").is_file()


def test_pyo3_package_builds_clean(build: subprocess.CompletedProcess) -> None:
    """The build passes with no warning, and no source file contains unsafe."""
    assert build.returncode == 0, build.stderr
    assert "warning" not in build.stderr
    for path in (PACKAGE / "src").rglob("*.rs"):
        assert "unsafe" not in path.read_text(), path


def test_error_classes_match_errors_py(native: ModuleType) -> None:
    """Names, bases, fields and status numbers equal those of _errors.py."""
    for name in NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__ == name
        assert ours.__module__ == "pyrmathsampling._native_pyo3"
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]
    assert [cls.__name__ for cls in native.ERRORS] == NAMES[1:]
    for status, cls in enumerate(native.ERRORS, start=1):
        with pytest.raises(cls) as caught:
            getattr(native, RAISE_STATUS)(status, "rate", "must be finite")
        reference = _errors.ERRORS[status - 1](status, Detail())
        assert type(reference).__name__ == cls.__name__
        assert isinstance(caught.value, native.SamplingError)
        for field in FIELDS:
            assert hasattr(reference, field)
            ours, theirs = getattr(caught.value, field), getattr(reference, field)
            if field in {"name", "reason"}:
                continue
            assert ours == theirs, field
        assert caught.value.name == "rate"
        assert caught.value.reason == "must be finite"
        assert str(caught.value) == f"{reference.kind_name}: rate: must be finite"


def test_status_maps_to_the_same_class(native: ModuleType) -> None:
    """Each C status, with and without a position, raises the class that ctypes raises."""
    for kind in range(1, 7):
        for position in (None, 0, 2):
            status = kind if position is None else kind + 256 * (position + 1)
            reference = _errors.ERRORS[(status & 255) - 1]
            with pytest.raises(native.SamplingError) as caught:
                getattr(native, RAISE_STATUS)(status, "n", "bad")
            assert type(caught.value).__name__ == reference.__name__
            assert caught.value.status == status
            assert caught.value.position == position
    with pytest.raises(native.UnknownError):
        getattr(native, RAISE_STATUS)(0, "", "")


@pytest.mark.parametrize(
    ("kind", "argument", "status", "name"),
    [
        (1, "rate", 1 + 256 * 2, "InvalidInputError"),
        (1, "other", 1, "InvalidInputError"),
        (2, "rate", 2, "NoValueError"),
        (3, "rate", 3, "NoConvergenceError"),
    ],
)
def test_core_error_maps_like_the_c_status(
    native: ModuleType, kind: int, argument: str, status: int, name: str
) -> None:
    """A core error gets the C status (kind plus 256 times the input position) and its class."""
    with pytest.raises(native.SamplingError) as caught:
        getattr(native, RAISE_CORE)(kind, argument == "rate")
    assert type(caught.value).__name__ == name == _errors.ERRORS[(status & 255) - 1].__name__
    assert caught.value.status == status
    assert caught.value.position == (1 if status >= 256 else None)
