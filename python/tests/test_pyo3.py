"""The pyo3 package python/pyo3: manifest, build and exception classes equal to _errors.py."""

import importlib.util
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

from pyrmsampling import _errors
from pyrmsampling._native import Detail

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
TARGET = ROOT / "target" / "pyo3"
NAMES = ["SamplingError"] + [cls.__name__ for cls in _errors.ERRORS]
FIELDS = (
    "status kind kind_name name reason position expected found index expected_value found_value"
).split()


def cargo(*args: str) -> subprocess.CompletedProcess:
    """Run cargo offline and locked for the pyo3 package, with its own target folder."""
    command = ["cargo", *args, "--offline", "--locked", "-j", "2"]
    command += ["--manifest-path", str(PACKAGE / "Cargo.toml"), "--target-dir", str(TARGET)]
    return subprocess.run(command, capture_output=True, text=True, check=False, timeout=300)


@pytest.fixture(scope="module")
def build() -> subprocess.CompletedProcess:
    """Build the module once for this file."""
    return cargo("build")


@pytest.fixture(scope="module")
def native(build: subprocess.CompletedProcess):
    """Load the built module as pyrmsampling._native_pyo3."""
    assert build.returncode == 0, build.stderr
    suffix = "dylib" if sys.platform == "darwin" else "so"
    path = TARGET / "debug" / f"lib_native_pyo3.{suffix}"
    spec = importlib.util.spec_from_file_location("pyrmsampling._native_pyo3", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_pyo3_package_is_excluded_from_the_workspace() -> None:
    """Root cargo metadata has no pyo3 member; Cargo.toml only gained the exclude entry."""
    out = subprocess.run(
        ["cargo", "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    ).stdout
    members = json.loads(out)["workspace_members"]
    assert members
    assert not [m for m in members if "python/pyo3" in m or "pyrmsampling-pyo3" in m]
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
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert (PACKAGE / "Cargo.lock").is_file()


def test_pyo3_package_builds_clean(build: subprocess.CompletedProcess) -> None:
    """The build passes with no warning, and no source file contains unsafe."""
    assert build.returncode == 0, build.stderr
    assert "warning" not in build.stderr
    for path in (PACKAGE / "src").rglob("*.rs"):
        assert "unsafe" not in path.read_text(), path


def test_error_classes_match_errors_py(native) -> None:
    """Names, bases, fields and status numbers equal those of _errors.py."""
    for name in NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__ == name
        assert ours.__module__ == "pyrmsampling._native_pyo3"
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]
    assert [cls.__name__ for cls in native.ERRORS] == NAMES[1:]
    for status, cls in enumerate(native.ERRORS, start=1):
        with pytest.raises(cls) as caught:
            native._raise_status(status, "rate", "must be finite")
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


def test_status_maps_to_the_same_class(native) -> None:
    """Each C status, with and without a position, raises the class that ctypes raises."""
    for kind in range(1, 7):
        for position in (None, 0, 2):
            status = kind if position is None else kind + 256 * (position + 1)
            reference = _errors.ERRORS[(status & 255) - 1]
            with pytest.raises(native.SamplingError) as caught:
                native._raise_status(status, "n", "bad")
            assert type(caught.value).__name__ == reference.__name__
            assert caught.value.status == status
            assert caught.value.position == position
    with pytest.raises(native.UnknownError):
        native._raise_status(0, "", "")


@pytest.mark.parametrize(
    ("kind", "named", "status", "name"),
    [
        (1, True, 1 + 256 * 2, "InvalidInputError"),
        (1, False, 1, "InvalidInputError"),
        (2, True, 2, "NoValueError"),
        (3, True, 3, "NoConvergenceError"),
    ],
)
def test_core_error_maps_like_the_c_status(native, kind, named, status, name) -> None:
    """A core error gets the C status (kind plus 256 times the input position) and its class."""
    with pytest.raises(native.SamplingError) as caught:
        native._raise_core(kind, named)
    assert type(caught.value).__name__ == name == _errors.ERRORS[(status & 255) - 1].__name__
    assert caught.value.status == status
    assert caught.value.position == (1 if status >= 256 else None)
