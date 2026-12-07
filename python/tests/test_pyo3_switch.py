"""The import switch of pyrmsampling: the pyo3 module when it is complete, else the ctypes layer.

Plain pytest (owner rule 0 of 2026-12-07: no pytest-bdd in this project). Each case imports the
package in a fresh interpreter, with a stand-in for pyrmsampling._native_pyo3 put in sys.modules
first, so no compiled module is needed.
"""

import json
import os
import subprocess
import sys
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]

# The stand-in: None blocks the import; "complete" gives every public name; "partial" gives one.
PRELUDE = """
import json, os, sys, types
case = os.environ["PYRMSAMPLING_SWITCH_CASE"]
if case == "blocked":
    sys.modules["pyrmsampling._native_pyo3"] = None
else:
    from pyrmsampling import _errors
    from pyrmsampling._functions import PUBLIC
    fake = types.ModuleType("pyrmsampling._native_pyo3")
    names = list(PUBLIC) if case == "complete" else ["normal"]
    for name in names:
        setattr(fake, name, lambda *args, **kwargs: "fake")
    if case == "complete":
        error = type("SamplingError", (Exception,), {})
        fake.SamplingError = error
        for cls in _errors.ERRORS:
            setattr(fake, cls.__name__, type(cls.__name__, (error,), {}))
    sys.modules["pyrmsampling._native_pyo3"] = fake
    for key in [key for key in sys.modules if key == "pyrmsampling"]:
        del sys.modules[key]
import pyrmsampling
print(json.dumps({
    "backend": pyrmsampling.BACKEND,
    "missing": [n for n in pyrmsampling.__all__ if not hasattr(pyrmsampling, n)],
    "normal": pyrmsampling.normal(0.0, 1.0, iter([0x9E3779B97F4A7C15] * 64)),
    "error_module": pyrmsampling.InvalidInputError.__module__,
    "count": len(pyrmsampling.__all__),
}))
"""


def run(case: str) -> dict:
    """Import the package in a fresh interpreter with the stand-in of `case`; return its report."""
    env = os.environ | {"PYTHONPATH": str(PYTHON), "PYTHONDONTWRITEBYTECODE": "1"}
    env["PYRMSAMPLING_SWITCH_CASE"] = case
    env["PYRMSAMPLING_SWITCH_CODE"] = PRELUDE
    done = subprocess.run(
        [sys.executable, "-c", "import os; exec(os.environ['PYRMSAMPLING_SWITCH_CODE'])"],
        capture_output=True,
        text=True,
        check=False,
        env=env,
        timeout=60,
    )
    assert done.returncode == 0, done.stderr
    return json.loads(done.stdout)


def test_fallback_to_the_ctypes_layer() -> None:
    """Given no importable pyo3 module, when pyrmsampling imports, then ctypes and all names."""
    report = run("blocked")
    assert report["backend"] == "ctypes"
    assert report["missing"] == []
    assert isinstance(report["normal"], float)
    assert report["error_module"] == "pyrmsampling._errors"


def test_complete_pyo3_module_is_used() -> None:
    """Given a pyo3 module with every public name, when imported, then it is the backend."""
    report = run("complete")
    assert report["backend"] == "pyo3"
    assert report["missing"] == []
    assert report["normal"] == "fake"
    assert report["error_module"] != "pyrmsampling._errors"


def test_incomplete_pyo3_module_falls_back() -> None:
    """Given a pyo3 module that lacks public names, when imported, then the ctypes layer is used."""
    report = run("partial")
    assert report["backend"] == "ctypes"
    assert report["missing"] == []
    assert isinstance(report["normal"], float)
