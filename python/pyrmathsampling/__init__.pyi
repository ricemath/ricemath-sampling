from collections.abc import Callable, Iterator, MutableSequence, Sequence
from fractions import Fraction
from typing import SupportsFloat, TypeAlias

from ._errors import ErrorKind as ErrorKind
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoConvergenceError as NoConvergenceError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import SamplingError as SamplingError
from ._errors import UnknownError as UnknownError
from ._native import LibraryNotFoundError as LibraryNotFoundError

_RealInput: TypeAlias = float | int | Fraction | SupportsFloat

__version__: str
# "pyo3" when the compiled module is in use, else "ctypes".
BACKEND: str

def uniform_open(bits: int) -> float: ...
def uniform_open_f32(bits: int) -> float: ...
def uniform_fine(rng: Callable[[], int] | Iterator[int]) -> float: ...
def uniform_fine_f32(rng: Callable[[], int] | Iterator[int]) -> float: ...
def uniform_below(n: int, rng: Callable[[], int] | Iterator[int]) -> int: ...
def uniform_below_f32(n: int, rng: Callable[[], int] | Iterator[int]) -> int: ...
def shuffle(items: MutableSequence[int], rng: Callable[[], int] | Iterator[int]) -> None: ...
def shuffle_f32(items: MutableSequence[int], rng: Callable[[], int] | Iterator[int]) -> None: ...
def alias_build(
    weights: Sequence[int],
    threshold: MutableSequence[int],
    alias: MutableSequence[int],
    work: MutableSequence[int],
) -> int: ...
def alias_build_f32(
    weights: Sequence[int],
    threshold: MutableSequence[int],
    alias: MutableSequence[int],
    work: MutableSequence[int],
) -> int: ...
def alias_sample(
    threshold: Sequence[int],
    alias: Sequence[int],
    total: int,
    rng: Callable[[], int] | Iterator[int],
) -> int: ...
def alias_sample_f32(
    threshold: Sequence[int],
    alias: Sequence[int],
    total: int,
    rng: Callable[[], int] | Iterator[int],
) -> int: ...
def alias_weights_from_float(
    weights: Sequence[_RealInput], scaled: MutableSequence[int]
) -> int: ...
def alias_weights_from_float_f32(
    weights: Sequence[_RealInput], scaled: MutableSequence[int]
) -> int: ...
def alias_build_float(
    weights: Sequence[_RealInput],
    scaled: MutableSequence[int],
    threshold: MutableSequence[int],
    alias: MutableSequence[int],
    work: MutableSequence[int],
) -> int: ...
def alias_build_float_f32(
    weights: Sequence[_RealInput],
    scaled: MutableSequence[int],
    threshold: MutableSequence[int],
    alias: MutableSequence[int],
    work: MutableSequence[int],
) -> int: ...
def exponential(rate: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def exponential_f32(rate: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def weibull(
    shape: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def weibull_f32(
    shape: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def gumbel(
    location: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def gumbel_f32(
    location: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def logistic(
    location: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def logistic_f32(
    location: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def cauchy(
    location: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def cauchy_f32(
    location: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def pareto(
    shape: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def pareto_f32(
    shape: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def standard_normal(rng: Callable[[], int] | Iterator[int]) -> float: ...
def standard_normal_f32(rng: Callable[[], int] | Iterator[int]) -> float: ...
def normal(
    mean: _RealInput, standard_deviation: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def normal_f32(
    mean: _RealInput, standard_deviation: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def normal_tail(a: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def normal_tail_f32(a: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def von_mises(
    location: _RealInput, concentration: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def von_mises_f32(
    location: _RealInput, concentration: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def normal_truncated(
    lower: _RealInput, upper: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def normal_truncated_f32(
    lower: _RealInput, upper: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def normal_between(
    mean: _RealInput,
    std_dev: _RealInput,
    lower: _RealInput,
    upper: _RealInput,
    rng: Callable[[], int] | Iterator[int],
) -> float: ...
def normal_between_f32(
    mean: _RealInput,
    std_dev: _RealInput,
    lower: _RealInput,
    upper: _RealInput,
    rng: Callable[[], int] | Iterator[int],
) -> float: ...
def cholesky_lower(
    covariance: Sequence[_RealInput], n: int, lower: MutableSequence[float]
) -> None: ...
def cholesky_lower_f32(
    covariance: Sequence[_RealInput], n: int, lower: MutableSequence[float]
) -> None: ...
def multivariate_normal(
    mean: Sequence[_RealInput],
    lower: Sequence[_RealInput],
    out: MutableSequence[float],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def multivariate_normal_f32(
    mean: Sequence[_RealInput],
    lower: Sequence[_RealInput],
    out: MutableSequence[float],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def unit_sphere(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None: ...
def unit_sphere_f32(
    out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]
) -> None: ...
def unit_ball(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None: ...
def unit_ball_f32(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None: ...
def gamma(
    shape: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def gamma_f32(
    shape: _RealInput, scale: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def beta(a: _RealInput, b: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def beta_f32(a: _RealInput, b: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def chi_squared(
    degrees_of_freedom: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def chi_squared_f32(
    degrees_of_freedom: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def student_t(degrees_of_freedom: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def student_t_f32(
    degrees_of_freedom: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def dirichlet(
    alpha: Sequence[_RealInput], out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]
) -> None: ...
def dirichlet_f32(
    alpha: Sequence[_RealInput], out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]
) -> None: ...
def fisher_f(d1: _RealInput, d2: _RealInput, rng: Callable[[], int] | Iterator[int]) -> float: ...
def fisher_f_f32(
    d1: _RealInput, d2: _RealInput, rng: Callable[[], int] | Iterator[int]
) -> float: ...
def poisson(mean: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def poisson_f32(mean: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def binomial(n: int, p: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def binomial_f32(n: int, p: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def bernoulli(p: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def bernoulli_f32(p: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def bernoulli_ratio(
    numerator: int, denominator: int, rng: Callable[[], int] | Iterator[int]
) -> int: ...
def bernoulli_ratio_f32(
    numerator: int, denominator: int, rng: Callable[[], int] | Iterator[int]
) -> int: ...
def geometric(p: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def geometric_f32(p: _RealInput, rng: Callable[[], int] | Iterator[int]) -> int: ...
def hypergeometric(
    population: int, successes: int, draws: int, rng: Callable[[], int] | Iterator[int]
) -> int: ...
def hypergeometric_f32(
    population: int, successes: int, draws: int, rng: Callable[[], int] | Iterator[int]
) -> int: ...
def multinomial(
    n: int,
    weights: Sequence[_RealInput],
    out: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def multinomial_f32(
    n: int,
    weights: Sequence[_RealInput],
    out: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def stratified(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None: ...
def stratified_f32(out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]) -> None: ...
def latin_hypercube(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def latin_hypercube_f32(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def latin_hypercube_centered(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def latin_hypercube_centered_f32(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...

# Deprecated alias of latin_hypercube_centered.
def latin_hypercube_centred(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...

# Deprecated alias of latin_hypercube_centered_f32.
def latin_hypercube_centred_f32(
    n: int,
    out: MutableSequence[float],
    perm: MutableSequence[int],
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def jittered_grid(
    k: int, d: int, out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]
) -> None: ...
def jittered_grid_f32(
    k: int, d: int, out: MutableSequence[float], rng: Callable[[], int] | Iterator[int]
) -> None: ...
def choose_sorted(
    n: int, out: MutableSequence[int], rng: Callable[[], int] | Iterator[int]
) -> None: ...
def choose_sorted_f32(
    n: int, out: MutableSequence[int], rng: Callable[[], int] | Iterator[int]
) -> None: ...
def reservoir_offer(
    items: MutableSequence[int],
    seen: MutableSequence[int],
    item: int,
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def reservoir_offer_f32(
    items: MutableSequence[int],
    seen: MutableSequence[int],
    item: int,
    rng: Callable[[], int] | Iterator[int],
) -> None: ...
def reservoir_skip_start(k: int, rng: Callable[[], int] | Iterator[int]) -> float: ...
def reservoir_skip_start_f32(k: int, rng: Callable[[], int] | Iterator[int]) -> float: ...
def reservoir_skip_next(
    k: int, w: MutableSequence[_RealInput], rng: Callable[[], int] | Iterator[int]
) -> tuple[int, int]: ...
def reservoir_skip_next_f32(
    k: int, w: MutableSequence[_RealInput], rng: Callable[[], int] | Iterator[int]
) -> tuple[int, int]: ...

# State length is a one-element mutable sequence, matching the runtime parameter `len`.
weighted_reservoir_offer: Callable[
    [
        MutableSequence[int],
        MutableSequence[float],
        MutableSequence[int],
        int,
        _RealInput,
        Callable[[], int] | Iterator[int],
    ],
    None,
]
weighted_reservoir_offer_f32: Callable[
    [
        MutableSequence[int],
        MutableSequence[float],
        MutableSequence[int],
        int,
        _RealInput,
        Callable[[], int] | Iterator[int],
    ],
    None,
]
