"""Per-call exceptions decoded from C status and detail."""

from enum import IntEnum
from typing import Final

from ._native import LIB, Detail


class ErrorKind(IntEnum):
    """The status kinds of the C library; the value is the low byte of the status."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NO_CONVERGENCE = 3
    NULL_POINTER = 4
    PANIC = 5
    UNKNOWN_ERROR = 6


class SamplingError(Exception):
    """A C failure with its argument position, text and marked numeric fields."""

    status: int
    kind: ErrorKind
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | float | None
    found: int | float | None
    index: int | None
    expected_value: int | float | None
    found_value: int | float | None

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy all details so later calls cannot change this exception."""
        self.status = status
        self.kind = ErrorKind(status & 255)
        self.kind_name = LIB.rm_sampling_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            setattr(self, name, getattr(detail, name) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(SamplingError, ValueError):
    """The C library rejected an input value (status kind INVALID_INPUT)."""


class NoValueError(SamplingError, ArithmeticError):
    """The C library found no value (status kind NO_VALUE)."""


class NoConvergenceError(SamplingError, ArithmeticError):
    """The C library did not converge (status kind NO_CONVERGENCE)."""


class NullPointerError(SamplingError, ValueError):
    """A null pointer reached the C library (status kind NULL_POINTER)."""


class PanicError(SamplingError, ArithmeticError):
    """The C library panicked (status kind PANIC)."""


class UnknownError(SamplingError, ArithmeticError):
    """The C library returned an unknown status (status kind UNKNOWN_ERROR)."""


ERRORS: Final = (
    InvalidInputError,
    NoValueError,
    NoConvergenceError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: Detail) -> None:
    """Raise the matching exception for a nonzero status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
