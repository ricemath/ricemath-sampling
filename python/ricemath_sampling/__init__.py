"""Sampling through the stateless native C library; standard library only."""

import warnings
from collections.abc import Callable, Iterator, MutableSequence

from . import _errors
from ._functions import PUBLIC
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_sampling_version().decode()
__all__ = list(PUBLIC)
__all__ += [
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
globals().update(PUBLIC)
globals().update({name: getattr(_errors, name) for name in __all__ if hasattr(_errors, name)})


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


__all__ += ["latin_hypercube_centred", "latin_hypercube_centred_f32"]
