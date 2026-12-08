# ricemath-sampling: random sampling in Rust

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 21:09:52 UTC
Development branch: `dev-001`
Commits main..dev-001: 110
Commits to the 500 close: 390

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 112 | 3 | 2 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `SAMPLING-PYTHON-PYO3-PYRMATHSAMPLING-2`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Generate random numbers from the normal (Gaussian), exponential, gamma, beta, Weibull and other
distributions, and draw random subsets, weighted choices and Latin hypercube samples, in `f32` and `f64`,
for engineers and scientists who need reproducible samples (inversion, Marsaglia and Tsang ziggurat and
gamma, Walker and Vose alias table, reservoir sampling).

You give the random bits: the crate has no random number generator of its own. A sample is fixed bit for
bit by the 64-bit words of your source, on every platform. `no_std`, no allocation, no unsafe code, one
dependency (`libm`).

## What you can compute

- [Uniform random numbers, unbiased integers and a shuffle](docs/guide/uniform-random-numbers-integers-and-shuffle.md)
- [Exponential, Weibull, Gumbel, logistic, Cauchy and Pareto samples by inversion](docs/guide/inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md)
- [Normal (Gaussian) random numbers and the normal tail, by ziggurat](docs/guide/normal-random-numbers-with-ziggurat.md)
- [Gamma, beta, chi-squared and Student t samples](docs/guide/gamma-beta-chi-squared-student-t-samples.md)
- [Bernoulli trials, geometric, Poisson and binomial counts](docs/guide/bernoulli-binomial-poisson-geometric-samples.md)
- [Weighted random choice with an alias table](docs/guide/weighted-random-choice-with-alias-table.md)
- [Random subsets, reservoir sampling and weighted reservoir sampling](docs/guide/random-subsets-and-reservoir-sampling.md)
- [Latin hypercube and stratified sampling](docs/guide/latin-hypercube-and-stratified-sampling.md)

## Install and draw a normal random number in Rust

The package `ricemath-sampling` is not on crates.io yet (`publish = false`). Use a local copy of the
repository:

```toml
[dependencies]
ricemath-sampling = { path = "../ricemath-sampling" }
```

The most common task is a normal sample with a given mean and standard deviation. The counter below only
makes the example repeatable. It is not a good random generator: use your own.

```rust
use ricemath_sampling::{RandomSource, normal};
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let x: f64 = normal(10.0, 2.0, &mut rng).unwrap(); // mean 10, standard deviation 2
assert!(x.is_finite());
```

## Function index

These are all the public functions at the crate root. `rng` is your `&mut` [`RandomSource`]. `T` is
`f32` or `f64`. The crate is unit-neutral: "unit of x" means any unit you choose (m, s, Pa, ...), and
"no unit" means a pure number. All functions except `uniform_open` and `uniform_fine` return a `Result`.

[`RandomSource`]: src/uniform.rs

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `uniform_open` | `T` in (0, 1), no unit | `bits`: one 64-bit word | Exact value on a grid; takes no `rng` |
| `uniform_fine` | `T` in (0, 1), no unit | `rng` | Full precision of the type near 0 |
| `uniform_below` | `u64` in [0, n), no unit | `n` (count, at least 1), `rng` | Unbiased integer, multiply and reject (Lemire) |
| `shuffle` | permutes your slice in place | `items` (any type), `rng` | Fisher and Yates shuffle (Durstenfeld) |
| `exponential` | `T`, inverse unit of `rate` | `rate` (> 0, for example 1/s), `rng` | Two-sided inversion |
| `weibull` | `T`, unit of `scale` | `shape` (> 0, no unit), `scale` (> 0), `rng` | Two-sided inversion |
| `gumbel` | `T`, unit of `location` | `location`, `scale` (> 0, same unit), `rng` | Two-sided inversion |
| `logistic` | `T`, unit of `location` | `location`, `scale` (> 0, same unit), `rng` | Two-sided inversion |
| `cauchy` | `T`, unit of `location` | `location`, `scale` (> 0, same unit), `rng` | Two-sided inversion |
| `pareto` | `T`, unit of `scale` | `shape` (> 0, no unit), `scale` (> 0), `rng` | Two-sided inversion |
| `standard_normal` | `T`, no unit (mean 0, variance 1) | `rng` | 256-layer ziggurat; tails reach about 41 (`f64`), 17 (`f32`) |
| `normal` | `T`, unit of `mean` | `mean`, `standard_deviation` (>= 0, same unit), `rng` | Scaled `standard_normal` |
| `normal_tail` | `T` from the standard normal tail beyond `a`, no unit | `a` (0 to 2^32, no unit), `rng` | Exponential rejection (Robert) |
| `gamma` | `T`, unit of `scale` | `shape` (> 0, no unit), `scale` (> 0), `rng` | Marsaglia and Tsang; a shape below about 0.01 can underflow to 0 |
| `beta` | `T` in [0, 1], no unit | `a`, `b` (> 0, no unit), `rng` | `X / (X + Y)` from two gamma samples |
| `chi_squared` | `T` >= 0, no unit | `degrees_of_freedom` (> 0), `rng` | Twice a gamma sample |
| `student_t` | `T`, no unit | `degrees_of_freedom` (> 0), `rng` | Normal over root chi-squared |
| `bernoulli` | `bool`, true with probability `p` | `p` (0 to 1, no unit), `rng` | Exact for any float `p` |
| `bernoulli_ratio` | `bool`, true with probability numerator / denominator | `numerator`, `denominator` (counts), `rng` | Exact integer ratio |
| `geometric` | `u64`, failures before the first success (count) | `p` (above 0, at most 1), `rng` | Inversion |
| `alias_build` | `u64` total weight; fills the table | `weights` (integers), `threshold`, `alias`, `work` (your slices of equal length) | Alias method (Walker; Vose) |
| `alias_sample` | `usize` index, probability weight / total | `threshold`, `alias`, `total`, `rng` | Weighted random choice |
| `choose_sorted` | fills `out` with sorted distinct integers in [0, n) | `n` (count), `out` (its length is k), `rng` | Random k-subset, without replacement (Floyd) |
| `reservoir_offer` | updates your reservoir | `items`, `seen` (start at 0), `item`, `rng` | Reservoir sampling, Algorithm R |
| `weighted_reservoir_offer` | updates your reservoir | `items`, `keys`, `len`, `item`, `weight` (>= 0, any unit), `rng` | Weighted reservoir (Efraimidis and Spirakis) |
| `stratified` | fills `out` with one value per stratum of [0, 1), no unit | `out` (its length is n), `rng` | Stratified sampling |
| `latin_hypercube` | fills `out` with n points of [0, 1)^d, point by point, no unit | `n` (points), `out` (n × d), `perm` (length n), `rng` | Latin hypercube (McKay, Beckman and Conover) |

Poisson and binomial counts are public as `poisson` and `binomial` in the module
`ricemath_sampling::bernoulli`. They are not at the crate root.

## Handle errors and input rules

Functions return `ricemath_sampling::Error`, a `#[non_exhaustive]` enum:

- `InvalidInput { name, reason }`: an input is NaN, infinite, outside its domain, or a slice has the wrong
  length. `name` is the argument name. Inputs are checked in argument order, before any draw.
  (`alias_sample` can also report a bad `alias` entry after its draws.)
- `NoValue { reason }`: the result is not a value of the type. This can come from `exponential`, `weibull`,
  `gumbel`, `logistic`, `cauchy`, `pareto`, `normal`, `gamma`, `beta`, `chi_squared`, `student_t` (not
  finite) and `geometric` (not below 2^64).
- `NoConvergence { reason }`: a rejection loop reached its limit (64 words for `uniform_below`, 1000 rounds
  for the normal and gamma loops). This can come from `uniform_below`, `shuffle`, `bernoulli_ratio`,
  `alias_sample`, `choose_sorted`, `reservoir_offer`, `latin_hypercube`, `standard_normal`, `normal`,
  `normal_tail`, `gamma`, `beta`, `chi_squared` and `student_t`.

```rust
use ricemath_sampling::{Error, RandomSource, exponential};
struct Zero;
impl RandomSource for Zero {
    fn next_u64(&mut self) -> u64 {
        0
    }
}
let result = exponential(-1.0_f64, &mut Zero);
assert!(matches!(
    result,
    Err(Error::InvalidInput { name: "rate", .. })
));
```

**`f32` and `f64`:** float functions are generic over the sealed trait `Float`, which only `f32` and `f64`
implement. The type of your parameters or your output variable selects it.

**`no_std`:** turn off the default feature `std`. The crate allocates nothing; you pass the slices.

```toml
[dependencies]
ricemath-sampling = { path = "../ricemath-sampling", default-features = false }
```

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) replays 2685 fixture rows (100 of them error
rows) for the 27 root functions. Route O is the same method in mpmath at 60 digits or in Python integers;
route X is scipy or a numpy mirror (2095 values); route P is property tests. The largest route O difference
of a float sampler is 4.847e-1 in units of `eps * scale` (the fixture bound is `k * eps * scale`); integer
results match exactly. This measures agreement with the stated method, not statistical quality of your
random source. `poisson` and `binomial` are not in this report; their tests are in
`tests/poisson_binomial.rs`.

## Citations

The crate records every source below as `read: none` (no source text was read) with the locator `missing`.
The methods were written from the mathematics; see `PROVENANCE.md` and `NOTICE`.

| Method | Source |
|---|---|
| Inversion; geometric; Bernoulli bit comparison; Poisson and binomial splitting | Devroye, L. (1986), Non-Uniform Random Variate Generation |
| Normal ziggurat | Marsaglia, G. and Tsang, W. W. (2000), The ziggurat method for generating random variables |
| Normal tail | Robert, C. P. (1995), Simulation of truncated normal variables |
| Gamma | Marsaglia, G. and Tsang, W. W. (2000), A simple method for generating gamma variables |
| Fine uniform value | Downey, A. B. (2007), Generating pseudo-random floating-point values |
| Unbiased integer | Lemire, D. (2019), Fast random integer generation in an interval |
| Shuffle | Fisher, R. A. and Yates, F. (1938); Durstenfeld, R. (1964), Algorithm 235 |
| Alias table | Walker, A. J. (1977), An efficient method for generating discrete random variables with general distributions; Vose, M. D. (1991), A linear algorithm for generating random numbers with a given distribution |
| Random subset | Bentley, J. and Floyd, R. (1987), Programming pearls: a sample of brilliance |
| Reservoir sampling | Vitter, J. S. (1985), Random sampling with a reservoir |
| Weighted reservoir | Efraimidis, P. S. and Spirakis, P. G. (2006), Weighted random sampling with a reservoir |
| Latin hypercube | McKay, M. D., Beckman, R. J. and Conover, W. J. (1979), A comparison of three methods for selecting values of input variables in the analysis of output from a computer code |

## C library

The C library `capi/` gives every sampler to C with the bits of the Rust result; the caller
supplies the random source as a function pointer. It uses `unsafe` only at the C boundary,
while the Rust crate has no unsafe code, and it is not published.
See [docs/c-api.md](docs/c-api.md) for build commands, the interface and a runnable example.

A pure Go port of every function is in `go/` (package `sampling`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The directory `wasm/` builds the samplers as a WebAssembly module, and `wasm/js/sampling.js` is a small
ES module that calls it from Node or a browser with the bits of the Rust result. It is not published.
See [docs/wasm.md](docs/wasm.md) for the build command, the rules and a runnable example.

## Python

The package `python/pyrmathsampling` uses standard-library `ctypes` to call the C library.
Its PyPI package is `pyrmathsampling` (`pip install pyrmathsampling`). See [docs/python.md](docs/python.md) for setup,
the API, thread rules and a checked example.

A Perl binding through FFI::Platypus is in `perl/`; see [docs/perl.md](docs/perl.md).

MATLAB/Octave functions are in `matlab/`; see [docs/matlab.md](docs/matlab.md).

The Excel add-in is in `excel/`; see [docs/excel.md](docs/excel.md).

The Excel XLL is in `excel-xll/`; see [docs/excel-xll.md](docs/excel-xll.md).

## Licence

MIT OR Apache-2.0.
