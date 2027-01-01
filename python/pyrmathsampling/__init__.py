"""Sampling through the compiled pyo3 module, else the ctypes layer over the C library."""

import importlib
import warnings
from collections.abc import Callable, Iterator, MutableSequence
from types import ModuleType

from . import _errors
from ._errors import (
    ErrorKind,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    SamplingError,
    UnknownError,
)
from ._functions import PUBLIC as CTYPES_PUBLIC
from ._number_dispatch import _install
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

# The exception classes that the backend module must give, as _errors.py does.
ERROR_NAMES = ("SamplingError", *(cls.__name__ for cls in _errors.ERRORS))


def load_pyo3() -> ModuleType | None:
    """Return pyrmathsampling._native_pyo3 when it imports and has every public name, else None."""
    try:
        module = importlib.import_module(__name__ + "._native_pyo3")
    except ImportError:
        return None
    names = (*CTYPES_PUBLIC, *ERROR_NAMES)
    return module if all(hasattr(module, name) for name in names) else None


NATIVE_PYO3 = load_pyo3()
# "pyo3" when the compiled module is in use, else "ctypes".
BACKEND = "ctypes" if NATIVE_PYO3 is None else "pyo3"
ERROR_SOURCE = _errors if NATIVE_PYO3 is None else NATIVE_PYO3
PUBLIC = (
    CTYPES_PUBLIC
    if NATIVE_PYO3 is None
    else {name: getattr(NATIVE_PYO3, name) for name in CTYPES_PUBLIC}
)

__version__ = LIB.rm_sampling_version().decode()
__all__ = [
    "ErrorKind",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "SamplingError",
    "UnknownError",
    "__version__",
    "latin_hypercube_centred",
    "latin_hypercube_centred_f32",
]
# The generated function names are added at run time; pyright cannot follow this operation.
__all__ += list(PUBLIC)  # pyright: ignore[reportUnsupportedDunderAll]
globals().update(_install(PUBLIC))
globals().update({name: getattr(_errors, name) for name in __all__ if hasattr(_errors, name)})
globals().update({name: getattr(ERROR_SOURCE, name) for name in ERROR_NAMES})


def latin_hypercube_centred(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None:
    """Forward to latin_hypercube_centered (deprecated alias)."""
    warnings.warn("use latin_hypercube_centered", DeprecationWarning, stacklevel=2)
    PUBLIC["latin_hypercube_centered"](n, out, perm, rng)


def latin_hypercube_centred_f32(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None:
    """Forward to latin_hypercube_centered_f32 (deprecated alias)."""
    warnings.warn("use latin_hypercube_centered_f32", DeprecationWarning, stacklevel=2)
    PUBLIC["latin_hypercube_centered_f32"](n, out, perm, rng)
