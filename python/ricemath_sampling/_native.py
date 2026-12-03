"""Load and describe the stateless C ABI."""
import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the explicit library nor the repository build could be loaded."""


class Detail(c.Structure):
    """Caller-owned C error detail, including optional numeric fields."""

    _fields_ = [("code", c.c_int32), ("set", c.c_uint32)] + [
        (name, c.c_uint64) for name in ("expected", "found", "index")
    ] + [(name, c.c_double) for name in ("expected_value", "found_value")] + [
        ("field", c.c_char * 32), ("reason", c.c_char * 128)
    ]


CALLBACK = c.CFUNCTYPE(c.c_uint64, c.c_void_p)

PROTOTYPES = (
    ('rm_sampling_standard_normal', (('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_standard_normal_f32', (('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_normal', (('mean', c.c_double), ('standard_deviation', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_normal_f32', (('mean', c.c_float), ('standard_deviation', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_normal_tail', (('a', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_normal_tail_f32', (('a', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_exponential', (('rate', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_exponential_f32', (('rate', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_weibull', (('shape', c.c_double), ('scale', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_weibull_f32', (('shape', c.c_float), ('scale', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_gumbel', (('location', c.c_double), ('scale', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_gumbel_f32', (('location', c.c_float), ('scale', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_logistic', (('location', c.c_double), ('scale', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_logistic_f32', (('location', c.c_float), ('scale', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_cauchy', (('location', c.c_double), ('scale', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_cauchy_f32', (('location', c.c_float), ('scale', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_pareto', (('shape', c.c_double), ('scale', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_pareto_f32', (('shape', c.c_float), ('scale', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_gamma', (('shape', c.c_double), ('scale', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_gamma_f32', (('shape', c.c_float), ('scale', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_beta', (('a', c.c_double), ('b', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_beta_f32', (('a', c.c_float), ('b', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_chi_squared', (('degrees_of_freedom', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_chi_squared_f32', (('degrees_of_freedom', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_student_t', (('degrees_of_freedom', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_student_t_f32', (('degrees_of_freedom', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_uniform_fine', (('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_uniform_fine_f32', (('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_uniform_open', (('bits', c.c_uint64), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_uniform_open_f32', (('bits', c.c_uint64), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_bernoulli', (('p', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_int32)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_geometric', (('p', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_uint64)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_bernoulli_f32', (('p', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_int32)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_geometric_f32', (('p', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_uint64)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_bernoulli_ratio', (('numerator', c.c_uint64), ('denominator', c.c_uint64), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_int32)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_uniform_below', (('n', c.c_uint64), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_uint64)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_shuffle_u64', (('items', c.POINTER(c.c_uint64)), ('items_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_choose_sorted', (('n', c.c_uint64), ('out', c.POINTER(c.c_uint64)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_reservoir_offer', (('items', c.POINTER(c.c_uint64)), ('items_len', c.c_size_t), ('seen', c.POINTER(c.c_uint64)), ('item', c.c_uint64), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_weighted_reservoir_offer', (('items', c.POINTER(c.c_uint64)), ('items_len', c.c_size_t), ('keys', c.POINTER(c.c_double)), ('keys_len', c.c_size_t), ('len', c.POINTER(c.c_size_t)), ('item', c.c_uint64), ('weight', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_weighted_reservoir_offer_f32', (('items', c.POINTER(c.c_uint64)), ('items_len', c.c_size_t), ('keys', c.POINTER(c.c_float)), ('keys_len', c.c_size_t), ('len', c.POINTER(c.c_size_t)), ('item', c.c_uint64), ('weight', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_alias_build', (('weights', c.POINTER(c.c_uint64)), ('weights_len', c.c_size_t), ('threshold', c.POINTER(c.c_uint64)), ('threshold_len', c.c_size_t), ('alias', c.POINTER(c.c_uint32)), ('alias_len', c.c_size_t), ('work', c.POINTER(c.c_uint32)), ('work_len', c.c_size_t), ('out', c.POINTER(c.c_uint64)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_alias_sample', (('threshold', c.POINTER(c.c_uint64)), ('threshold_len', c.c_size_t), ('alias', c.POINTER(c.c_uint32)), ('alias_len', c.c_size_t), ('total', c.c_uint64), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_size_t)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_stratified', (('out', c.POINTER(c.c_double)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_latin_hypercube', (('n', c.c_size_t), ('out', c.POINTER(c.c_double)), ('out_len', c.c_size_t), ('perm', c.POINTER(c.c_uint32)), ('perm_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_stratified_f32', (('out', c.POINTER(c.c_float)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_latin_hypercube_f32', (('n', c.c_size_t), ('out', c.POINTER(c.c_float)), ('out_len', c.c_size_t), ('perm', c.POINTER(c.c_uint32)), ('perm_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_error_kind', (('code', c.c_int32),), c.c_int32),
    ('rm_sampling_error_kind_name', (('code', c.c_int32),), c.c_char_p),
    ('rm_sampling_version', (), c.c_char_p),
    ('rm_sampling_normal_truncated', (('lower', c.c_double), ('upper', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_normal_truncated_f32', (('lower', c.c_float), ('upper', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_normal_between', (('mean', c.c_double), ('std_dev', c.c_double), ('lower', c.c_double), ('upper', c.c_double), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_double)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_normal_between_f32', (('mean', c.c_float), ('std_dev', c.c_float), ('lower', c.c_float), ('upper', c.c_float), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('out', c.POINTER(c.c_float)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_alias_weights_from_float', (('weights', c.POINTER(c.c_double)), ('weights_len', c.c_size_t), ('scaled', c.POINTER(c.c_uint64)), ('scaled_len', c.c_size_t), ('out', c.POINTER(c.c_uint32)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_alias_build_float', (('weights', c.POINTER(c.c_double)), ('weights_len', c.c_size_t), ('scaled', c.POINTER(c.c_uint64)), ('scaled_len', c.c_size_t), ('threshold', c.POINTER(c.c_uint64)), ('threshold_len', c.c_size_t), ('alias', c.POINTER(c.c_uint32)), ('alias_len', c.c_size_t), ('work', c.POINTER(c.c_uint32)), ('work_len', c.c_size_t), ('out', c.POINTER(c.c_uint64)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_cholesky_lower', (('covariance', c.POINTER(c.c_double)), ('covariance_len', c.c_size_t), ('n', c.c_size_t), ('lower', c.POINTER(c.c_double)), ('lower_len', c.c_size_t), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_multivariate_normal', (('mean', c.POINTER(c.c_double)), ('mean_len', c.c_size_t), ('lower', c.POINTER(c.c_double)), ('lower_len', c.c_size_t), ('out', c.POINTER(c.c_double)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_unit_sphere', (('out', c.POINTER(c.c_double)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_unit_ball', (('out', c.POINTER(c.c_double)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_alias_weights_from_float_f32', (('weights', c.POINTER(c.c_float)), ('weights_len', c.c_size_t), ('scaled', c.POINTER(c.c_uint64)), ('scaled_len', c.c_size_t), ('out', c.POINTER(c.c_uint32)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_alias_build_float_f32', (('weights', c.POINTER(c.c_float)), ('weights_len', c.c_size_t), ('scaled', c.POINTER(c.c_uint64)), ('scaled_len', c.c_size_t), ('threshold', c.POINTER(c.c_uint64)), ('threshold_len', c.c_size_t), ('alias', c.POINTER(c.c_uint32)), ('alias_len', c.c_size_t), ('work', c.POINTER(c.c_uint32)), ('work_len', c.c_size_t), ('out', c.POINTER(c.c_uint64)), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_cholesky_lower_f32', (('covariance', c.POINTER(c.c_float)), ('covariance_len', c.c_size_t), ('n', c.c_size_t), ('lower', c.POINTER(c.c_float)), ('lower_len', c.c_size_t), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_multivariate_normal_f32', (('mean', c.POINTER(c.c_float)), ('mean_len', c.c_size_t), ('lower', c.POINTER(c.c_float)), ('lower_len', c.c_size_t), ('out', c.POINTER(c.c_float)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_unit_sphere_f32', (('out', c.POINTER(c.c_float)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
    ('rm_sampling_unit_ball_f32', (('out', c.POINTER(c.c_float)), ('out_len', c.c_size_t), ('next_u64', CALLBACK), ('ctx', c.c_void_p), ('detail', c.POINTER(Detail))), c.c_int32),
)


def load() -> c.CDLL:
    """Load an explicit path, otherwise the repository release build."""
    filename = "ricemath_sampling_capi.dll" if sys.platform == "win32" else (
        "libricemath_sampling_capi.dylib" if sys.platform == "darwin" else
        "libricemath_sampling_capi.so"
    )
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_SAMPLING_LIB")
    try:
        library = c.CDLL(str(Path(explicit).resolve()) if explicit else str(fallback))
    except OSError as error:
        message = f"RICEMATH_SAMPLING_LIB={explicit!r}; repository library: {fallback}: {error}"
        raise LibraryNotFoundError(message) from error
    for name, parameters, result in PROTOTYPES:
        function = getattr(library, name)
        function.argtypes = [kind for _, kind in parameters]
        function.restype = result
    return library


LIB = load()
