"""Build Python calls from Rust parameter names and the C prototypes."""

import ctypes as c
import logging
from collections.abc import Callable
from inspect import Parameter, Signature
from operator import index
from typing import Any, SupportsIndex

from ._errors import check
from ._native import CALLBACK, KINDS, LIB, PROTOTYPES, Detail

EXTRA_PROTOTYPES = (
    ("fisher_f", "d1:d d2:d out:D next_u64:r ctx:v detail:e", "i"),
    ("dirichlet", "alpha:D alpha_len:z out:D out_len:z next_u64:r ctx:v detail:e", "i"),
    ("poisson", "mean:d out:Q next_u64:r ctx:v detail:e", "i"),
    ("binomial", "n:q p:d out:Q next_u64:r ctx:v detail:e", "i"),
    ("multinomial", "n:q weights:D weights_len:z out:Q out_len:z next_u64:r ctx:v detail:e", "i"),
    (
        "latin_hypercube_centered",
        "n:z out:D out_len:z perm:U perm_len:z next_u64:r ctx:v detail:e",
        "i",
    ),
    ("jittered_grid", "k:u d:z out:D out_len:z next_u64:r ctx:v detail:e", "i"),
    ("reservoir_skip_start", "k:q out:D next_u64:r ctx:v detail:e", "i"),
    ("reservoir_skip_next", "k:q w:D out:Q slot:Q next_u64:r ctx:v detail:e", "i"),
    ("fisher_f_f32", "d1:f d2:f out:F next_u64:r ctx:v detail:e", "i"),
    ("dirichlet_f32", "alpha:F alpha_len:z out:F out_len:z next_u64:r ctx:v detail:e", "i"),
    ("poisson_f32", "mean:f out:Q next_u64:r ctx:v detail:e", "i"),
    ("binomial_f32", "n:q p:f out:Q next_u64:r ctx:v detail:e", "i"),
    (
        "multinomial_f32",
        "n:q weights:F weights_len:z out:Q out_len:z next_u64:r ctx:v detail:e",
        "i",
    ),
    (
        "latin_hypercube_centered_f32",
        "n:z out:F out_len:z perm:U perm_len:z next_u64:r ctx:v detail:e",
        "i",
    ),
    ("jittered_grid_f32", "k:u d:z out:F out_len:z next_u64:r ctx:v detail:e", "i"),
    ("reservoir_skip_start_f32", "k:q out:F next_u64:r ctx:v detail:e", "i"),
    ("reservoir_skip_next_f32", "k:q w:F out:Q slot:Q next_u64:r ctx:v detail:e", "i"),
    ("hypergeometric", "population:q successes:q draws:q out:Q next_u64:r ctx:v detail:e", "i"),
)
PROTOTYPES += tuple(
    (
        "rm_sampling_" + name,
        tuple((key, KINDS[kind]) for item in args.split() for key, kind in (item.split(":"),)),
        c.c_int32,
    )
    for name, args, _ in EXTRA_PROTOTYPES
)
for symbol, parameters, result in PROTOTYPES:
    native_call = getattr(LIB, symbol)
    native_call.argtypes = [kind for _, kind in parameters]
    native_call.restype = result

PART2_FUNCTIONS = {
    "gamma": "shape scale rng",
    "beta": "a b rng",
    "chi_squared": "degrees_of_freedom rng",
    "student_t": "degrees_of_freedom rng",
    "dirichlet": "alpha out rng",
    "fisher_f": "d1 d2 rng",
    "poisson": "mean rng",
    "binomial": "n p rng",
    "bernoulli": "p rng",
    "bernoulli_ratio": "numerator denominator rng",
    "geometric": "p rng",
    "hypergeometric": "population successes draws rng",
    "multinomial": "n weights out rng",
    "stratified": "out rng",
    "latin_hypercube": "n out perm rng",
    "latin_hypercube_centered": "n out perm rng",
    "jittered_grid": "k d out rng",
    "choose_sorted": "n out rng",
    "reservoir_offer": "items seen item rng",
    "reservoir_skip_start": "k rng",
    "reservoir_skip_next": "k w rng",
    "weighted_reservoir_offer": "items keys len item weight rng",
}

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


# Functions with no rows in the shared replay files; tests/fixtures/von_mises.tsv covers them.
DIRECTIONAL_FUNCTIONS = {
    "von_mises": "location concentration rng",
}


def factory(name: str, parameters: str, suffix: str) -> Callable[..., object]:
    """Create one call with private buffers, callback and error detail."""
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in parameters.split()]
    )
    native = "rm_sampling_" + ("shuffle_u64" if name == "shuffle" else name)
    native += (
        ""
        if name
        in {
            "uniform_below",
            "shuffle",
            "alias_build",
            "alias_sample",
            "bernoulli_ratio",
            "hypergeometric",
            "choose_sorted",
            "reservoir_offer",
        }
        else suffix
    )
    prototype = next(args for symbol, args, _ in PROTOTYPES if symbol == native)

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        buffers, failures, actual = {}, [], []

        def draw(_context: object) -> int:
            try:
                source: Any = bound["rng"]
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
        slot = c.c_uint64()
        bound["_slot"] = slot
        bound["_output"] = output
        state = (bound, buffers, callback, detail)
        actual = [argument(key, kind, state) for key, kind in prototype]
        code = getattr(LIB, native)(*actual)
        for key, value in buffers.items():
            if (
                key not in {"weights", "covariance", "mean", "alpha"}
                and not (key == "lower" and name == "multivariate_normal")
                and name != "alias_sample"
            ):
                bound[key][:] = value[:]
        if failures:
            raise failures[0]
        check(code, detail)
        value = output.value if output is not None else None
        if name == "reservoir_skip_next":
            return value, slot.value
        return value

    invoke.__name__, invoke.__doc__, invoke.__signature__ = (
        name + suffix,
        f"Call core {name}; buffers mutate in place; rng is a callable or iterator.",
        signature,
    )
    return invoke


def source_word(value: SupportsIndex) -> int:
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
    elif key == "slot":
        value = c.byref(bound["_slot"])
    elif key.endswith("_len"):
        value = len(bound[key[:-4]])
    elif key == "out" and key not in bound:
        value = c.byref(bound["_output"])
    elif hasattr(kind, "contents"):
        source = bound[key]
        if key in {"seen", "len", "w"} and len(source) != 1:
            message = f"{key} must contain exactly one element"
            raise ValueError(message)
        value = (kind._type_ * len(source))(*source)
        buffers[key] = value
    else:
        value = bound[key]
    return value


PUBLIC = {
    name + suffix: factory(name, parameters, suffix)
    for name, parameters in (FUNCTIONS | PART2_FUNCTIONS | DIRECTIONAL_FUNCTIONS).items()
    for suffix in ("", "_f32")
}
