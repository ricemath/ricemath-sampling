# Python package

## Status

`python/pyrmathsampling` is a package over the sampling crate with two layers: the compiled pyo3
module `pyrmathsampling._native_pyo3` (abi3, CPython 3.11 and later) and a standard-library-only
ctypes layer over the C library. Its PyPI name is `pyrmathsampling`. A platform wheel, built with
maturin, holds both: the compiled module `pyrmathsampling/_native_pyo3.abi3.so` (`.pyd` on Windows)
and the C library in `pyrmathsampling/_lib/`.

The wheel uses the compiled pyo3 module. `import pyrmathsampling` imports
`pyrmathsampling._native_pyo3` when it is present and has every public name and error class; else it
uses the ctypes layer. `pyrmathsampling.BACKEND` is `"pyo3"` or `"ctypes"`. Until the pyo3 module has
every public function (so far the uniform and inversion functions), the package keeps the ctypes
layer as a whole, so that each call raises the same error classes.

## Install

```sh
pip install pyrmathsampling
```

```python
import pyrmathsampling
```

The package needs Python 3.11 or later. Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64
and arm64) and Windows (x86_64). A wheel has no runtime dependency.

To build a wheel from the checkout (cargo and `maturin` are needed), copy the C library and the
licences next to `python/pyproject.toml`, then run maturin there (as `tools/gate.sh` does):

```sh
cargo build --offline --locked --release -j 2 -p ricemath-sampling-capi
mkdir -p python/pyrmathsampling/_lib
cp target/release/libricemath_sampling_capi.so python/pyrmathsampling/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && maturin build --release --locked --offline -o ../target/wheels)
```

`python/pyproject.toml` sets the build backend to maturin with `bindings = "pyo3"`,
`module-name = "pyrmathsampling._native_pyo3"` and the pyo3 feature `abi3-py311`; its
`include` puts `pyrmathsampling/_lib/*` into the wheel. The workflow `.github/workflows/wheels.yml`
builds Linux, macOS and Windows wheels with maturin-action and, on a `py-v*` tag, publishes them
to PyPI (see `docs/python-release.md`).

### Call overhead: ctypes and pyo3

A ctypes call converts each argument, builds a C callback for the random words and decodes the
status and detail in Python; a pyo3 call does this in compiled code. One measurement on the
release wheel (x86_64 Linux, CPython 3.14, `timeit`, best of 5 runs of 200000 calls, with other
builds running on the machine, so only the ratio is meaningful):

| Call | ctypes | pyo3 | ratio |
| --- | --- | --- | --- |
| `uniform_open(bits)` | 21476 ns | 328 ns | 65 |
| `exponential(1.5, rng)` with an iterator of words | 28514 ns | 5822 ns | 4.9 |

The pyo3 gain is largest for calls without a random-word source; with a source, the Python
iterator or callable is called for each word in both layers.

## Why ctypes

`ctypes` ships with Python and loads the same shared library used by C callers.
The wrapper contains no sampling formulas and needs no extension compiler or
third-party runtime package. Python marshals arguments, buffers and callbacks;
Rust computes samples through the C ABI.

## Setup

From the repository root, build the host shared library and run the example:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-sampling-capi
PYTHONPATH=python python3 python/examples/example.py
```

Keep `PYTHONPATH=python` for repository imports. The default library is under
`target/release/`: `libricemath_sampling_capi.so` on Linux,
`libricemath_sampling_capi.dylib` on macOS, or `ricemath_sampling_capi.dll` on Windows.
Set `RICEMATH_SAMPLING_LIB` before importing to select another build:

```sh
PYTHONPATH=python RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" python3 python/examples/example.py
```

An explicit path overrides the default. Without it, the package loads
`pyrmathsampling/_lib/` of an installed wheel when it holds the library, else `target/release/`.
Failure raises `LibraryNotFoundError` with all three locations in its message. Match the shared library architecture to
the Python process.

## API

Import as `import pyrmathsampling as sampling`. Each paired function below has
the same Python arguments. Base calls use f64; `_f32` calls round float inputs to
f32 and return f32 values promoted to Python `float`. Integer-only pairs share
the same C function. `shuffle` maps to C `shuffle_u64`.

`rng` is a callable returning an unsigned 64-bit integer, or an iterator yielding
such integers. Each draw must provide uniform random bits. Callback exceptions
are re-raised after C returns; invalid words raise `OverflowError`. The package
supplies no random generator.

Pass mutable sequences for output and work buffers, sized before the call.
The wrapper copies buffers into private C arrays and copies updates back.
`seen`, `len` and `w` are one-element mutable sequences. Integers must fit their
C types; see [the C API](c-api.md) for ranges and required buffer lengths.
Wrong call signatures raise `TypeError`; a mutable scalar sequence of the wrong
length raises `ValueError`.

| Python functions | Arguments | C functions | Result / updates |
|---|---|---|---|
| `uniform_open`, `uniform_open_f32` | `bits` | `rm_sampling_uniform_open`, `rm_sampling_uniform_open_f32` | `float` |
| `uniform_fine`, `uniform_fine_f32` | `rng` | `rm_sampling_uniform_fine`, `rm_sampling_uniform_fine_f32` | `float` |
| `uniform_below`, `uniform_below_f32` | `n, rng` | `rm_sampling_uniform_below` | `int` |
| `shuffle`, `shuffle_f32` | `items, rng` | `rm_sampling_shuffle_u64` | `None`; updates items |
| `alias_build`, `alias_build_f32` | `weights, threshold, alias, work` | `rm_sampling_alias_build` | `int`; updates threshold, alias, work |
| `alias_sample`, `alias_sample_f32` | `threshold, alias, total, rng` | `rm_sampling_alias_sample` | `int` |
| `alias_weights_from_float`, `alias_weights_from_float_f32` | `weights, scaled` | `rm_sampling_alias_weights_from_float`, `rm_sampling_alias_weights_from_float_f32` | `int`; updates scaled |
| `alias_build_float`, `alias_build_float_f32` | `weights, scaled, threshold, alias, work` | `rm_sampling_alias_build_float`, `rm_sampling_alias_build_float_f32` | `int`; updates scaled, threshold, alias, work |
| `exponential`, `exponential_f32` | `rate, rng` | `rm_sampling_exponential`, `rm_sampling_exponential_f32` | `float` |
| `weibull`, `weibull_f32` | `shape, scale, rng` | `rm_sampling_weibull`, `rm_sampling_weibull_f32` | `float` |
| `gumbel`, `gumbel_f32` | `location, scale, rng` | `rm_sampling_gumbel`, `rm_sampling_gumbel_f32` | `float` |
| `logistic`, `logistic_f32` | `location, scale, rng` | `rm_sampling_logistic`, `rm_sampling_logistic_f32` | `float` |
| `cauchy`, `cauchy_f32` | `location, scale, rng` | `rm_sampling_cauchy`, `rm_sampling_cauchy_f32` | `float` |
| `pareto`, `pareto_f32` | `shape, scale, rng` | `rm_sampling_pareto`, `rm_sampling_pareto_f32` | `float` |
| `standard_normal`, `standard_normal_f32` | `rng` | `rm_sampling_standard_normal`, `rm_sampling_standard_normal_f32` | `float` |
| `normal`, `normal_f32` | `mean, standard_deviation, rng` | `rm_sampling_normal`, `rm_sampling_normal_f32` | `float` |
| `normal_tail`, `normal_tail_f32` | `a, rng` | `rm_sampling_normal_tail`, `rm_sampling_normal_tail_f32` | `float` |
| `von_mises`, `von_mises_f32` | `location, concentration, rng` | `rm_sampling_von_mises`, `rm_sampling_von_mises_f32` | `float` |
| `normal_truncated`, `normal_truncated_f32` | `lower, upper, rng` | `rm_sampling_normal_truncated`, `rm_sampling_normal_truncated_f32` | `float` |
| `normal_between`, `normal_between_f32` | `mean, std_dev, lower, upper, rng` | `rm_sampling_normal_between`, `rm_sampling_normal_between_f32` | `float` |
| `cholesky_lower`, `cholesky_lower_f32` | `covariance, n, lower` | `rm_sampling_cholesky_lower`, `rm_sampling_cholesky_lower_f32` | `None`; updates lower |
| `multivariate_normal`, `multivariate_normal_f32` | `mean, lower, out, rng` | `rm_sampling_multivariate_normal`, `rm_sampling_multivariate_normal_f32` | `None`; updates out |
| `unit_sphere`, `unit_sphere_f32` | `out, rng` | `rm_sampling_unit_sphere`, `rm_sampling_unit_sphere_f32` | `None`; updates out |
| `unit_ball`, `unit_ball_f32` | `out, rng` | `rm_sampling_unit_ball`, `rm_sampling_unit_ball_f32` | `None`; updates out |
| `gamma`, `gamma_f32` | `shape, scale, rng` | `rm_sampling_gamma`, `rm_sampling_gamma_f32` | `float` |
| `beta`, `beta_f32` | `a, b, rng` | `rm_sampling_beta`, `rm_sampling_beta_f32` | `float` |
| `chi_squared`, `chi_squared_f32` | `degrees_of_freedom, rng` | `rm_sampling_chi_squared`, `rm_sampling_chi_squared_f32` | `float` |
| `student_t`, `student_t_f32` | `degrees_of_freedom, rng` | `rm_sampling_student_t`, `rm_sampling_student_t_f32` | `float` |
| `dirichlet`, `dirichlet_f32` | `alpha, out, rng` | `rm_sampling_dirichlet`, `rm_sampling_dirichlet_f32` | `None`; updates out |
| `fisher_f`, `fisher_f_f32` | `d1, d2, rng` | `rm_sampling_fisher_f`, `rm_sampling_fisher_f_f32` | `float` |
| `poisson`, `poisson_f32` | `mean, rng` | `rm_sampling_poisson`, `rm_sampling_poisson_f32` | `int` |
| `binomial`, `binomial_f32` | `n, p, rng` | `rm_sampling_binomial`, `rm_sampling_binomial_f32` | `int` |
| `bernoulli`, `bernoulli_f32` | `p, rng` | `rm_sampling_bernoulli`, `rm_sampling_bernoulli_f32` | `int` |
| `bernoulli_ratio`, `bernoulli_ratio_f32` | `numerator, denominator, rng` | `rm_sampling_bernoulli_ratio` | `int` |
| `geometric`, `geometric_f32` | `p, rng` | `rm_sampling_geometric`, `rm_sampling_geometric_f32` | `int` |
| `hypergeometric`, `hypergeometric_f32` | `population, successes, draws, rng` | `rm_sampling_hypergeometric` | `int` |
| `multinomial`, `multinomial_f32` | `n, weights, out, rng` | `rm_sampling_multinomial`, `rm_sampling_multinomial_f32` | `None`; updates out |
| `stratified`, `stratified_f32` | `out, rng` | `rm_sampling_stratified`, `rm_sampling_stratified_f32` | `None`; updates out |
| `latin_hypercube`, `latin_hypercube_f32` | `n, out, perm, rng` | `rm_sampling_latin_hypercube`, `rm_sampling_latin_hypercube_f32` | `None`; updates out, perm |
| `latin_hypercube_centered`, `latin_hypercube_centered_f32` | `n, out, perm, rng` | `rm_sampling_latin_hypercube_centered`, `rm_sampling_latin_hypercube_centered_f32` | `None`; updates out, perm |
| `jittered_grid`, `jittered_grid_f32` | `k, d, out, rng` | `rm_sampling_jittered_grid`, `rm_sampling_jittered_grid_f32` | `None`; updates out |
| `choose_sorted`, `choose_sorted_f32` | `n, out, rng` | `rm_sampling_choose_sorted` | `None`; updates out |
| `reservoir_offer`, `reservoir_offer_f32` | `items, seen, item, rng` | `rm_sampling_reservoir_offer` | `None`; updates items, seen |
| `reservoir_skip_start`, `reservoir_skip_start_f32` | `k, rng` | `rm_sampling_reservoir_skip_start`, `rm_sampling_reservoir_skip_start_f32` | `float` |
| `reservoir_skip_next`, `reservoir_skip_next_f32` | `k, w, rng` | `rm_sampling_reservoir_skip_next`, `rm_sampling_reservoir_skip_next_f32` | `tuple[int, int]`; updates w |
| `weighted_reservoir_offer`, `weighted_reservoir_offer_f32` | `items, keys, len, item, weight, rng` | `rm_sampling_weighted_reservoir_offer`, `rm_sampling_weighted_reservoir_offer_f32` | `None`; updates items, keys, len |

Bernoulli calls return Python `int` (0 or 1). `reservoir_skip_next` returns
`(skip, slot)` while updating `w`. Other buffer-only calls return `None`.
Each call passes a private error detail struct automatically.

| Other public name | Meaning / C counterpart |
|---|---|
| `__version__` | `str` from `rm_sampling_version` |
| `ErrorKind` | `IntEnum`: OK=0, INVALID_INPUT=1, NO_VALUE=2, NO_CONVERGENCE=3, NULL_POINTER=4, PANIC=5, UNKNOWN_ERROR=6; `rm_sampling_error_kind` decodes the low byte |
| `SamplingError` | Base exception for a nonzero C status |
| `InvalidInputError` | Kind 1; also `ValueError` |
| `NoValueError` | Kind 2; also `ArithmeticError` |
| `NoConvergenceError` | Kind 3; also `ArithmeticError` |
| `NullPointerError` | Kind 4; also `ValueError` |
| `PanicError` | Kind 5; also `ArithmeticError` |
| `UnknownError` | Kind 6; also `ArithmeticError` |
| `LibraryNotFoundError` | Import/load failure; subclass of `OSError`, no C status |

Every `SamplingError` copies these fields so later calls cannot change it:

| Field | Type and meaning |
|---|---|
| `status` | `int`, complete C return code |
| `kind` | `ErrorKind`, low byte of status |
| `kind_name` | `str` from `rm_sampling_error_kind_name` |
| `position` | Zero-based C argument position, or `None` for a non-argument error |
| `name` | `str`, core name from C detail.field; empty when no field applies |
| `reason` | `str`, copied C error reason |
| `expected`, `found`, `index` | `int` when marked by detail.set, otherwise `None` |
| `expected_value`, `found_value` | `float` when marked, otherwise `None` |

The current C library sets no numeric detail bits, so those five numeric fields
are `None`. Core field names and C argument positions can differ because C buffers
have explicit length arguments. Input checks happen before draws, except checks
that depend on a sampled index. Rejection limits can produce `NoConvergenceError`;
nonfinite sampled values produce `NoValueError`.

| Canonical Python function | Deprecated forwarding alias | Arguments |
|---|---|---|
| `latin_hypercube_centered` | `latin_hypercube_centred` | `n, out, perm, rng` |
| `latin_hypercube_centered_f32` | `latin_hypercube_centred_f32` | `n, out, perm, rng` |

## Threads

The C library stores no state between calls. Each Python call creates its own
callback, C buffers and error detail struct. `ctypes.CDLL` releases the GIL
(the Python interpreter lock) during a C call; Python callbacks acquire it again.
Concurrent calls need separate random sources and mutable buffers. Sharing a
source changes draw order; sharing output buffers can overwrite results.
No parallel speedup is promised, especially for callback-heavy calls.

`python/tests/test_threads.py::test_threads_equal_serial` uses eight workers and
runs every R line of `RICEMATH_SAMPLING_RESULTS` four times, including both
precisions, successful calls and errors. It compares all result bits and error
class, status and name with a serial run, and requires completion within 20 s.

## Equal bits

Given the same input precision and sequence of 64-bit source words, Python calls
the same C/Rust methods and gets the same result bits. All transcendental math
remains in the Rust core through libm. Python does not recompute sampled values.
Use `_f32` to request the f32 path; rounding inputs can change branches and draw
counts. Matching seeds alone is insufficient: match the source algorithm,
arguments, buffers, precision and draw order too.

`python/tests/test_replay.py` compares native fixture results and error details
with Python calls. The gate generates this stream through the native Rust
executable and supplies its path as `RICEMATH_SAMPLING_RESULTS`. Thread tests
reuse its argument decoders with fresh buffers for each call.

## Example

Run [python/examples/example.py](../python/examples/example.py) with the Setup
command. It uses the same caller-owned SplitMix64 source, seeds and consecutive
draw order as [the C example](../capi/examples/example.c). It prints f64 values
with 17 significant digits and f32 values with 9, then shows a Pareto overflow.
The source is illustrative; the package has no built-in generator.

`python/tests/test_example.py::test_example_matches_documents` runs the example
in a subprocess, compares stdout with the nonempty block below, and compares
that block with the C document. `test_document_covers_public_api` checks the
required sections and every name in `__all__` against the API tables.

<!-- expected output of python/examples/example.py -->
```text
uniform_open 0.50000000000000011
standard_normal 1.0340455945312268
normal 8.9381167203282974
gamma 1.0804774217617457
alias total 10 3 3 2 1 2
choose_sorted 0 1 4
stratified_f32 0.0233568996 0.422236621 0.739331305 0.768263459
pareto 2 no_value 0.1.2 inversion result is not finite
```

Use `latin_hypercube_centered(n, out, perm, rng)` for double precision and
`latin_hypercube_centered_f32(n, out, perm, rng)` for single precision.
`latin_hypercube_centred` and `latin_hypercube_centred_f32` are deprecated
forwarding aliases that emit `DeprecationWarning` at the caller's location.
Both spellings have identical arguments, buffer updates, errors, and sample bits.
