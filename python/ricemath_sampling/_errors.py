"""Per-call exceptions decoded from C status and detail."""

from enum import IntEnum

from ._native import LIB, Detail

ErrorKind = IntEnum(
    "ErrorKind",
    "OK INVALID_INPUT NO_VALUE NO_CONVERGENCE NULL_POINTER PANIC UNKNOWN_ERROR",
    start=0,
)


class SamplingError(Exception):
    """A C failure with its argument position, text and marked numeric fields."""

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


InvalidInputError = type("InvalidInputError", (SamplingError, ValueError), {})
NoValueError = type("NoValueError", (SamplingError, ArithmeticError), {})
NoConvergenceError = type("NoConvergenceError", (SamplingError, ArithmeticError), {})
NullPointerError = type("NullPointerError", (SamplingError, ValueError), {})
PanicError = type("PanicError", (SamplingError, ArithmeticError), {})
UnknownError = type("UnknownError", (SamplingError, ArithmeticError), {})
ERRORS = (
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
