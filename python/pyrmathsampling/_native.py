"""Load and describe the stateless C ABI."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the explicit library, the wheel library nor the repository build loaded."""


class Detail(c.Structure):
    """Caller-owned C error detail, including optional numeric fields."""

    _fields_ = (
        [("code", c.c_int32), ("set", c.c_uint32)]
        + [(name, c.c_uint64) for name in ("expected", "found", "index")]
        + [(name, c.c_double) for name in ("expected_value", "found_value")]
        + [("field", c.c_char * 32), ("reason", c.c_char * 128)]
    )


CALLBACK = c.CFUNCTYPE(c.c_uint64, c.c_void_p)

KINDS = {
    "i": c.c_int32,
    "u": c.c_uint32,
    "q": c.c_uint64,
    "z": c.c_size_t,
    "d": c.c_double,
    "f": c.c_float,
    "v": c.c_void_p,
    "s": c.c_char_p,
    "r": CALLBACK,
    "e": c.POINTER(Detail),
}
KINDS.update({key.upper(): c.POINTER(KINDS[key]) for key in "iuqzdf"})
PROTOTYPES = (
    ("standard_normal", "next_u64:r ctx:v out:D detail:e", "i"),
    ("standard_normal_f32", "next_u64:r ctx:v out:F detail:e", "i"),
    ("normal", "mean:d standard_deviation:d next_u64:r ctx:v out:D detail:e", "i"),
    ("normal_f32", "mean:f standard_deviation:f next_u64:r ctx:v out:F detail:e", "i"),
    ("normal_tail", "a:d next_u64:r ctx:v out:D detail:e", "i"),
    ("normal_tail_f32", "a:f next_u64:r ctx:v out:F detail:e", "i"),
    ("exponential", "rate:d next_u64:r ctx:v out:D detail:e", "i"),
    ("exponential_f32", "rate:f next_u64:r ctx:v out:F detail:e", "i"),
    ("weibull", "shape:d scale:d next_u64:r ctx:v out:D detail:e", "i"),
    ("weibull_f32", "shape:f scale:f next_u64:r ctx:v out:F detail:e", "i"),
    ("gumbel", "location:d scale:d next_u64:r ctx:v out:D detail:e", "i"),
    ("gumbel_f32", "location:f scale:f next_u64:r ctx:v out:F detail:e", "i"),
    ("logistic", "location:d scale:d next_u64:r ctx:v out:D detail:e", "i"),
    ("logistic_f32", "location:f scale:f next_u64:r ctx:v out:F detail:e", "i"),
    ("cauchy", "location:d scale:d next_u64:r ctx:v out:D detail:e", "i"),
    ("cauchy_f32", "location:f scale:f next_u64:r ctx:v out:F detail:e", "i"),
    ("von_mises", "location:d concentration:d next_u64:r ctx:v out:D detail:e", "i"),
    ("von_mises_f32", "location:f concentration:f next_u64:r ctx:v out:F detail:e", "i"),
    ("pareto", "shape:d scale:d next_u64:r ctx:v out:D detail:e", "i"),
    ("pareto_f32", "shape:f scale:f next_u64:r ctx:v out:F detail:e", "i"),
    ("gamma", "shape:d scale:d next_u64:r ctx:v out:D detail:e", "i"),
    ("gamma_f32", "shape:f scale:f next_u64:r ctx:v out:F detail:e", "i"),
    ("beta", "a:d b:d next_u64:r ctx:v out:D detail:e", "i"),
    ("beta_f32", "a:f b:f next_u64:r ctx:v out:F detail:e", "i"),
    ("chi_squared", "degrees_of_freedom:d next_u64:r ctx:v out:D detail:e", "i"),
    ("chi_squared_f32", "degrees_of_freedom:f next_u64:r ctx:v out:F detail:e", "i"),
    ("student_t", "degrees_of_freedom:d next_u64:r ctx:v out:D detail:e", "i"),
    ("student_t_f32", "degrees_of_freedom:f next_u64:r ctx:v out:F detail:e", "i"),
    ("uniform_fine", "next_u64:r ctx:v out:D detail:e", "i"),
    ("uniform_fine_f32", "next_u64:r ctx:v out:F detail:e", "i"),
    ("uniform_open", "bits:z out:D detail:e", "i"),
    ("uniform_open_f32", "bits:z out:F detail:e", "i"),
    ("bernoulli", "p:d next_u64:r ctx:v out:I detail:e", "i"),
    ("geometric", "p:d next_u64:r ctx:v out:Z detail:e", "i"),
    ("bernoulli_f32", "p:f next_u64:r ctx:v out:I detail:e", "i"),
    ("geometric_f32", "p:f next_u64:r ctx:v out:Z detail:e", "i"),
    ("bernoulli_ratio", "numerator:z denominator:z next_u64:r ctx:v out:I detail:e", "i"),
    ("uniform_below", "n:z next_u64:r ctx:v out:Z detail:e", "i"),
    ("shuffle_u64", "items:Z items_len:z next_u64:r ctx:v detail:e", "i"),
    ("choose_sorted", "n:z out:Z out_len:z next_u64:r ctx:v detail:e", "i"),
    ("reservoir_offer", "items:Z items_len:z seen:Z item:z next_u64:r ctx:v detail:e", "i"),
    (
        "weighted_reservoir_offer",
        "items:Z items_len:z keys:D keys_len:z len:Z item:z weight:d next_u64:r ctx:v detail:e",
        "i",
    ),
    (
        "weighted_reservoir_offer_f32",
        "items:Z items_len:z keys:F keys_len:z len:Z item:z weight:f next_u64:r ctx:v detail:e",
        "i",
    ),
    (
        "alias_build",
        (
            "weights:Z weights_len:z threshold:Z threshold_len:z alias:U alias_len:z work:U "
            "work_len:z out:Z detail:e"
        ),
        "i",
    ),
    (
        "alias_sample",
        "threshold:Z threshold_len:z alias:U alias_len:z total:z next_u64:r ctx:v out:Z detail:e",
        "i",
    ),
    ("stratified", "out:D out_len:z next_u64:r ctx:v detail:e", "i"),
    ("latin_hypercube", "n:z out:D out_len:z perm:U perm_len:z next_u64:r ctx:v detail:e", "i"),
    ("stratified_f32", "out:F out_len:z next_u64:r ctx:v detail:e", "i"),
    ("latin_hypercube_f32", "n:z out:F out_len:z perm:U perm_len:z next_u64:r ctx:v detail:e", "i"),
    ("error_kind", "code:i", "i"),
    ("error_kind_name", "code:i", "s"),
    ("version", "", "s"),
    ("normal_truncated", "lower:d upper:d next_u64:r ctx:v out:D detail:e", "i"),
    ("normal_truncated_f32", "lower:f upper:f next_u64:r ctx:v out:F detail:e", "i"),
    ("normal_between", "mean:d std_dev:d lower:d upper:d next_u64:r ctx:v out:D detail:e", "i"),
    ("normal_between_f32", "mean:f std_dev:f lower:f upper:f next_u64:r ctx:v out:F detail:e", "i"),
    (
        "alias_weights_from_float",
        "weights:D weights_len:z scaled:Z scaled_len:z out:U detail:e",
        "i",
    ),
    (
        "alias_build_float",
        (
            "weights:D weights_len:z scaled:Z scaled_len:z threshold:Z threshold_len:z "
            "alias:U alias_len:z work:U work_len:z out:Z detail:e"
        ),
        "i",
    ),
    ("cholesky_lower", "covariance:D covariance_len:z n:z lower:D lower_len:z detail:e", "i"),
    (
        "multivariate_normal",
        "mean:D mean_len:z lower:D lower_len:z out:D out_len:z next_u64:r ctx:v detail:e",
        "i",
    ),
    ("unit_sphere", "out:D out_len:z next_u64:r ctx:v detail:e", "i"),
    ("unit_ball", "out:D out_len:z next_u64:r ctx:v detail:e", "i"),
    (
        "alias_weights_from_float_f32",
        "weights:F weights_len:z scaled:Z scaled_len:z out:U detail:e",
        "i",
    ),
    (
        "alias_build_float_f32",
        (
            "weights:F weights_len:z scaled:Z scaled_len:z threshold:Z threshold_len:z "
            "alias:U alias_len:z work:U work_len:z out:Z detail:e"
        ),
        "i",
    ),
    ("cholesky_lower_f32", "covariance:F covariance_len:z n:z lower:F lower_len:z detail:e", "i"),
    (
        "multivariate_normal_f32",
        "mean:F mean_len:z lower:F lower_len:z out:F out_len:z next_u64:r ctx:v detail:e",
        "i",
    ),
    ("unit_sphere_f32", "out:F out_len:z next_u64:r ctx:v detail:e", "i"),
    ("unit_ball_f32", "out:F out_len:z next_u64:r ctx:v detail:e", "i"),
)
PROTOTYPES = tuple(
    (
        "rm_sampling_" + name,
        tuple((key, KINDS[kind]) for item in args.split() for key, kind in (item.split(":"),)),
        KINDS[result],
    )
    for name, args, result in PROTOTYPES
)


def module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin).resolve() if spec is not None and spec.origin else None


def load() -> c.CDLL:
    """Load an explicit path, the wheel library, the repository build, then the pyo3 module file."""
    filename = (
        "ricemath_sampling_capi.dll"
        if sys.platform == "win32"
        else (
            "libricemath_sampling_capi.dylib"
            if sys.platform == "darwin"
            else "libricemath_sampling_capi.so"
        )
    )
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    module = module_file()
    explicit = os.environ.get("RICEMATH_SAMPLING_LIB")
    if explicit:
        path = str(Path(explicit).resolve())
    elif bundled.is_file():
        path = str(bundled)
    elif fallback.is_file() or module is None:
        path = str(fallback)
    else:
        path = str(module)
    try:
        library = c.CDLL(path)
    except OSError as error:
        message = (
            f"RICEMATH_SAMPLING_LIB={explicit!r}; wheel library: {bundled}; "
            f"repository library: {fallback}; pyo3 module file: {module}: {error}"
        )
        raise LibraryNotFoundError(message) from error
    for name, parameters, result in PROTOTYPES:
        function = getattr(library, name)
        function.argtypes = [kind for _, kind in parameters]
        function.restype = result
    return library


LIB = load()
