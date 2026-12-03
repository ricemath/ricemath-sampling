"""Build Python calls from Rust parameter names and the C prototypes."""

import ctypes as c
import logging
from inspect import Parameter, Signature
from operator import index

from ._errors import check
from ._native import CALLBACK, LIB, PROTOTYPES, Detail

FUNCTIONS = {
    "uniform_open": "bits",
    "uniform_fine": "rng",
    "uniform_below": "n rng",
    "shuffle": "items rng",
    "alias_build": "weights threshold alias work",
    "alias_sample": "threshold alias total rng",
    "alias_weights_from_float": "weights scaled",
    "alias_build_float": "weights scaled threshold alias work",
    "exponential": "rate rng",
    "weibull": "shape scale rng",
    "gumbel": "location scale rng",
    "logistic": "location scale rng",
    "cauchy": "location scale rng",
    "pareto": "shape scale rng",
    "standard_normal": "rng",
    "normal": "mean standard_deviation rng",
    "normal_tail": "a rng",
    "normal_truncated": "lower upper rng",
    "normal_between": "mean std_dev lower upper rng",
    "cholesky_lower": "covariance n lower",
    "multivariate_normal": "mean lower out rng",
    "unit_sphere": "out rng",
    "unit_ball": "out rng",
}


def factory(name: str, parameters: str, suffix: str) -> object:
    """Create one call with private buffers, callback and error detail."""
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in parameters.split()]
    )
    native = "rm_sampling_" + ("shuffle_u64" if name == "shuffle" else name)
    native += "" if name in {"uniform_below", "shuffle", "alias_build", "alias_sample"} else suffix
    prototype = next(args for symbol, args, _ in PROTOTYPES if symbol == native)

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        buffers, failures, actual = {}, [], []

        def draw(_context: object) -> int:
            try:
                source = bound["rng"]
                return source_word(source() if callable(source) else next(source))
            except Exception as error:
                logging.getLogger(__name__).exception("Random source callback failed")
                failures.append(error)
                return 1 << 63

        callback, detail, output = CALLBACK(draw), Detail(), None
        output_kind = next(
            (kind._type_ for key, kind in prototype if key == "out" and key not in bound), None
        )
        output = output_kind() if output_kind else None
        bound["_output"] = output
        state = (bound, buffers, callback, detail)
        actual = [argument(key, kind, state) for key, kind in prototype]
        code = getattr(LIB, native)(*actual)
        for key, value in buffers.items():
            if (
                key not in {"weights", "covariance", "mean"}
                and not (key == "lower" and name == "multivariate_normal")
                and name != "alias_sample"
            ):
                bound[key][:] = value[:]
        if failures:
            raise failures[0]
        check(code, detail)
        return output.value if output is not None else None

    invoke.__name__, invoke.__doc__, invoke.__signature__ = (
        name + suffix,
        f"Call core {name}; buffers mutate in place; rng is a callable or iterator.",
        signature,
    )
    return invoke


def source_word(value: object) -> int:
    """Reject random words outside the C unsigned integer range."""
    word = index(value)
    if not 0 <= word < 1 << 64:
        message = "random source words must be unsigned 64-bit integers"
        raise OverflowError(message)
    return word


def argument(key: str, kind: type, state: tuple) -> object:
    """Marshal one C argument while retaining each buffer through the call."""
    bound, buffers, callback, detail = state
    if key == "detail":
        value = c.byref(detail)
    elif key == "next_u64":
        value = callback
    elif key == "ctx":
        value = None
    elif key.endswith("_len"):
        value = len(bound[key[:-4]])
    elif key == "out" and key not in bound:
        value = c.byref(bound["_output"])
    elif hasattr(kind, "contents"):
        source = bound[key]
        value = (kind._type_ * len(source))(*source)
        buffers[key] = value
    else:
        value = bound[key]
    return value


PUBLIC = {
    name + suffix: factory(name, parameters, suffix)
    for name, parameters in FUNCTIONS.items()
    for suffix in ("", "_f32")
}
