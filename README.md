# ricemath-sampling

This crate makes random samples from the normal (Gaussian), exponential, gamma, beta, Weibull and other
distributions. It also draws random subsets, weighted choices and Latin hypercube samples. It is for
engineers and scientists who need reproducible samples. The methods are inversion, the Marsaglia and
Tsang ziggurat and gamma methods, the Walker and Vose alias table, and reservoir sampling.

You give the random bits: the crate has no random number generator of its own.

- `f32` and `f64`.
- The same bits on every platform: the 64-bit words of your source fix each sample.
- `no_std`.
- No allocation: you give the slices.
- No unsafe code.
- One dependency (`libm`).

## Install

```sh
cargo add ricemath-sampling
```

Or add this line to the `[dependencies]` table of your Cargo.toml:

```toml
ricemath-sampling = "0.1"
```

For `no_std`, turn off the default feature `std`:

```toml
ricemath-sampling = { version = "0.1", default-features = false }
```

## Example

This example draws a normal sample with a given mean and standard deviation. The counter only makes the
example repeatable. It is not a good random generator: use your own.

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

## What you can calculate

- [Uniform random numbers, unbiased integers and a shuffle](docs/guide/uniform-random-numbers-integers-and-shuffle.md)
- [Exponential, Weibull, Gumbel, logistic, Cauchy and Pareto samples by inversion](docs/guide/inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md)
- [Normal (Gaussian) random numbers and the normal tail, by ziggurat](docs/guide/normal-random-numbers-with-ziggurat.md)
- [Gamma, beta, chi-squared and Student t samples](docs/guide/gamma-beta-chi-squared-student-t-samples.md)
- [Bernoulli trials, geometric, Poisson and binomial counts](docs/guide/bernoulli-binomial-poisson-geometric-samples.md)
- [Weighted random choice with an alias table](docs/guide/weighted-random-choice-with-alias-table.md)
- [Random subsets, reservoir sampling and weighted reservoir sampling](docs/guide/random-subsets-and-reservoir-sampling.md)
- [Latin hypercube and stratified sampling](docs/guide/latin-hypercube-and-stratified-sampling.md)

## Functions

The table shows all the public functions at the crate root. `rng` is your `&mut` [`RandomSource`]. `T` is
`f32` or `f64`. The crate is unit-neutral: "unit of x" means any unit you choose (m, s, Pa, ...). "No
unit" means a pure number. All functions except `uniform_open` and `uniform_fine` return a `Result`.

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

The module `ricemath_sampling::bernoulli` has the public functions `poisson` and `binomial` for Poisson
and binomial counts. They are not at the crate root.

## Errors and input rules

Functions return `ricemath_sampling::Error`, a `#[non_exhaustive]` enum:

- `InvalidInput { name, reason }`: an input is NaN, infinite or outside its domain, or a slice has the
  wrong length. `name` is the argument name. The crate checks the inputs in argument order, before any
  draw. (`alias_sample` can also report a bad `alias` entry after its draws.)
- `NoValue { reason }`: the result is not a value of the type. `exponential`, `weibull`, `gumbel`,
  `logistic`, `cauchy`, `pareto`, `normal`, `gamma`, `beta`, `chi_squared` and `student_t` give it when
  the result is not finite. `geometric` gives it when the result is not below 2^64.
- `NoConvergence { reason }`: a rejection loop reached its limit. The limit is 64 words for
  `uniform_below`, and 1000 rounds for the normal and gamma loops. These functions can give it:
  `uniform_below`, `shuffle`, `bernoulli_ratio`, `alias_sample`, `choose_sorted`, `reservoir_offer`,
  `latin_hypercube`, `standard_normal`, `normal`, `normal_tail`, `gamma`, `beta`, `chi_squared` and
  `student_t`.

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

## Number types and no_std

**`f32` and `f64`:** the float functions are generic over the sealed trait `Float`. Only `f32` and `f64`
implement it. The type of your parameters or of your output variable selects it.

**`no_std`:** turn off the default feature `std` (see [Install](#install)). The crate allocates nothing.
You give the slices.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) replays 2685 fixture rows (100 of them are
error rows) for the 27 root functions. There are three validation routes:

- Route O is the same method in mpmath at 60 digits or in Python integers.
- Route X is scipy or a numpy mirror (2095 values).
- Route P is property tests.

The largest route O difference of a float sampler is 4.847e-1 in units of `eps * scale`. The fixture
bound is `k * eps * scale`. Integer results agree exactly. This measures agreement with the stated
method. It does not measure the statistical quality of your random source. The report does not include
`poisson` and `binomial`; their tests are in `tests/poisson_binomial.rs`.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package
`pyrmathsampling`). Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate (`capi/`). Status: complete, not
yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper over this crate
(`wasm/`). Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

JavaScript: `npm install @ricemath/sampling` (Node 22 or later). See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`). Status: complete, not yet
published. See [docs/go.md](docs/go.md).

Install: `go get ricemath.com/sampling@latest`. Documentation: https://pkg.go.dev/ricemath.com/sampling

### Perl

The repository of this crate also contains a binding over the C library for Perl (`perl/`). Status:
complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in over the WebAssembly module for Excel
(`excel/`). Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as an XLL add-in
(`excel-xll/`). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave
(`matlab/`). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The crate records every source below as `read: none` (no source text was read) with the locator
`missing`. The methods were written from the mathematics. See `PROVENANCE.md` and `NOTICE`.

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

Licence: MIT OR Apache-2.0.
