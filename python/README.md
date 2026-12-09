# pyrmathsampling

pyrmathsampling draws reproducible random samples from many distributions. It is for Python users who need
the same result from the same random words. You supply the random words. The package turns them into
samples with fixed, documented methods: ziggurat, inversion, alias tables, reservoir sampling and more.

## Install

```sh
pip install pyrmathsampling
```

The package needs Python 3.11 or later. Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and
arm64) and Windows (x86_64). A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python-install.md), the
[wheel notes](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python-wheels.md) and the
[notes for Python users](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathsampling as sampling

words = iter([0x9E3779B97F4A7C15, 0xBF58476D1CE4E5B9, 0x94D049BB133111EB] * 4)
print(sampling.uniform_open(1 << 63))
print(sampling.normal(10.0, 2.0, words))
try:
    sampling.exponential(-1.0, words)
except sampling.InvalidInputError as error:
    print(type(error).__name__, error.name)
```

```text
0.5000000000000001
13.200891952472533
InvalidInputError rate
```

## What you can calculate

Each function has an `_f32` twin that uses single precision.

- Uniform: `uniform_open`, `uniform_fine`, `uniform_below`
- Choice: `shuffle`, `choose_sorted`, `alias_build`, `alias_sample`
- Continuous: `exponential`, `weibull`, `gumbel`, `logistic`, `cauchy`, `pareto`, `gamma`, `beta`,
  `chi_squared`, `student_t`, `fisher_f`
- Normal: `standard_normal`, `normal`, `normal_tail`, `normal_truncated`, `normal_between`
- Multivariate: `cholesky_lower`, `multivariate_normal`, `dirichlet`, `unit_sphere`, `unit_ball`
- Discrete: `poisson`, `binomial`, `bernoulli`, `bernoulli_ratio`, `geometric`, `hypergeometric`,
  `multinomial`
- Designs: `stratified`, `latin_hypercube`, `latin_hypercube_centered`, `jittered_grid`
- Reservoir: `reservoir_offer`, `reservoir_skip_start`, `reservoir_skip_next`, `weighted_reservoir_offer`

## Errors and number types

All errors derive from `SamplingError`. The classes are `InvalidInputError` (also a `ValueError`),
`NoValueError`, `NoConvergenceError`, `NullPointerError`, `PanicError` and `UnknownError`.
`LibraryNotFoundError` is an `OSError`. It means the native library did not load.

A random source (`rng`) is a callable or an iterator that gives unsigned 64-bit integers. The package has
no random generator of its own. Float inputs are Python `float` values. Integer inputs must fit their C
types. Output buffers are mutable sequences of the right length. The
[Python guide](https://github.com/ricemath/ricemath-sampling/blob/main/docs/python.md) lists every
argument and error.

## Accuracy

The test suite replays 2685 fixture rows against independent references: mpmath at 60 digits, Python
integers and scipy. The largest difference of a float sampler from the reference is 4.847e-1 in units of
`eps * scale`. Integer results agree exactly. This measures agreement with the stated method. It does not
measure the statistical quality of your random source. See the
[validation report](https://github.com/ricemath/ricemath-sampling/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate `ricemath-sampling`
(<https://crates.io/crates/ricemath-sampling>) through a C library in the wheel.

## Licence

`MIT OR Apache-2.0`
