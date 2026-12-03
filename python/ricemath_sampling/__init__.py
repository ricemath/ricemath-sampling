"""Sampling through the stateless native C library; standard library only."""

from . import _errors
from ._functions import PUBLIC
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_sampling_version().decode()
__all__ = list(PUBLIC)
__all__.extend(
    [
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
    ]
)
globals().update(PUBLIC)
globals().update({name: getattr(_errors, name) for name in __all__ if hasattr(_errors, name)})
