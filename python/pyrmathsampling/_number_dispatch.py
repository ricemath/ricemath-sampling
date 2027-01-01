"""Select an existing backend using the types of real inputs, before any draw or mutation."""

import ctypes as c
import math
import sys
from collections.abc import Callable, Mapping
from fractions import Fraction
from functools import wraps
from inspect import Parameter, Signature
from typing import Any, SupportsFloat, TypeGuard

from ._errors import check
from ._native import LIB, Detail
from ._number_forms import FORMS


class _Ratio(c.Structure):
    """C signed 64-bit fraction, with a nonzero denominator."""

    _fields_ = [("num", c.c_int64), ("den", c.c_int64)]


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    """Recognize numpy's scalar only when numpy is already loaded by the caller."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and type(value) is getattr(numpy, "float32", None)


def _checked_float(value: object, *, single: bool) -> float:
    """Refuse booleans, unsupported numbers and loss of an integral input."""
    if isinstance(value, bool) or (
        not isinstance(value, (float, int, Fraction)) and not _is_float32(value)
    ):
        message = "real inputs must be float, int, Fraction or numpy.float32; bool is refused"
        raise TypeError(message)
    number = float(value)
    if (
        isinstance(value, (int, Fraction))
        and (isinstance(value, int) or value.denominator == 1)
        and number != value
    ):
        message = "integer must be represented exactly by float"
        raise ValueError(message)
    if single and math.isfinite(number) and abs(number) > float.fromhex("0x1.fffffep+127"):
        message = "value exceeds the finite range of f32"
        raise OverflowError(message)
    return number


def _ratio_call(name: str, bound: dict[str, Any]) -> object:
    """Marshal generated alias forms with private conversion scratch; C allocates nothing."""
    weights = bound["weights"]
    integers = FORMS[name]["integer"] != "-" and all(isinstance(value, int) for value in weights)
    suffix = "_i64" if integers else "_ratio"
    scalar = c.c_int64 if integers else _Ratio
    values = []
    for value in weights:
        fraction = Fraction(value)
        if not -(1 << 63) <= fraction.numerator < 1 << 63 or fraction.denominator >= 1 << 63:
            message = "ratio numerator and denominator must fit signed 64-bit integers"
            raise OverflowError(message)
        values.append(
            fraction.numerator if integers else _Ratio(fraction.numerator, fraction.denominator)
        )
    source = (scalar * len(weights))(*values)
    arguments: list[Any] = [source, len(weights)]
    types: list[Any] = [c.POINTER(scalar), c.c_size_t]
    buffers = {}
    for key in FORMS[name]["parameters"][1:]:
        kind = c.c_uint32 if key in {"alias", "work"} else c.c_uint64
        buffer = (kind * len(bound[key]))(*bound[key])
        buffers[key] = buffer
        arguments.extend((buffer, len(buffer)))
        types.extend((c.POINTER(kind), c.c_size_t))
    scratch = (c.c_double * len(weights))()
    output = (c.c_uint64 if "threshold" in buffers else c.c_uint32)()
    detail = Detail()
    arguments.extend((scratch, len(scratch), c.byref(output), c.byref(detail)))
    types.extend((c.POINTER(c.c_double), c.c_size_t, c.POINTER(type(output)), c.POINTER(Detail)))
    function = getattr(LIB, "rm_sampling_" + name + suffix)
    function.argtypes, function.restype = types, c.c_int32
    check(function(*arguments), detail)
    for key, buffer in buffers.items():
        bound[key][:] = buffer[:]
    return output.value


def _wrapper(
    name: str, plain: Callable, single_call: Callable, *, single: bool = False
) -> Callable:
    """Build a function from generated argument metadata and preserve its public signature."""
    form = FORMS[name]
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in form["parameters"]]
    )

    @wraps(single_call if single else plain)
    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        values = [
            value for key, many in form["reals"] for value in (bound[key] if many else [bound[key]])
        ]
        selected_single = single or (bool(values) and all(_is_float32(value) for value in values))
        converted = [_checked_float(value, single=selected_single) for value in values]
        ratio = (
            form["ratio"] != "-" and values and all(isinstance(v, (int, Fraction)) for v in values)
        )
        if ratio and not single:
            return _ratio_call(name, bound)
        if (
            any(isinstance(v, Fraction) for v in values)
            and not any(isinstance(v, float) for v in values)
            and form["ratio"] == "-"
        ):
            message = f"{name} has no ratio form; pass a float explicitly"
            raise TypeError(message)
        offset = 0
        for key, many in form["reals"]:
            count = len(bound[key]) if many else 1
            if many:
                # Mutable state (w, keys) must retain its caller-owned storage.
                if key in {"w", "keys"}:
                    offset += count
                    continue
                bound[key] = converted[offset : offset + count]
            else:
                bound[key] = converted[offset]
            offset += count
        return (single_call if selected_single else plain)(**bound)

    invoke.__dict__["__signature__"] = signature
    return invoke


def _install(public: Mapping[str, Callable]) -> dict[str, Callable]:
    """Generate dispatchers while keeping legacy suffix names and backend functions private."""
    result = dict(public)
    for name, form in FORMS.items():
        if form["reals"]:
            single = public.get(name + "_f32", public[name])
            result[name] = _wrapper(name, public[name], single)
            if form["f32"] != "-":
                result[name + "_f32"] = _wrapper(name, public[name], single, single=True)
    return result
