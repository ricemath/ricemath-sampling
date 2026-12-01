# ricemath-sampling

Exact random sampling in Rust for `f32` and `f64`, from a random source that the caller gives: exact
uniform values (also with the full precision of the type near 0), unbiased integers and shuffles;
inversion samplers with two deep tails (exponential, Weibull, Gumbel, logistic, Cauchy, Pareto); normal
samples by a ziggurat with an exact tail; gamma, beta, chi-squared and Student t samples; exact Bernoulli
trials of any float probability and geometric samples; an exact alias table from integer weights; uniform
subsets, reservoirs and weighted reservoirs; stratified and Latin hypercube samples. `no_std`, no
allocation, no unsafe code, samples bit-identical on every platform (all transcendental math through
`libm`).

## Status: release 0.1 ready for the owner

Release 0.1.0 implements all 27 functions below, with specs, fixtures, tests and a
[validation report](docs/validation-report.json). Nothing is on crates.io yet;
the crate keeps `publish = false`. The owner follows the
[release checklist](docs/release-checklist-0.1.md) for the first publish.

Every sample replays bit for bit, or within a bound stated in its row, from a SplitMix64 seed against an
mpmath oracle at 60 digits (with an independent check of each method), against scipy or a numpy float64
mirror, and by properties. The fixtures include tail probabilities near `2^-64` on both sides, so a sampler
with a 53-bit uniform value or a `1 - u` form fails them.

```rust
use ricemath_sampling::{RandomSource, uniform_below, uniform_open};

/// The caller's generator (here a plain counter, for the example only).
struct Counter(u64);
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}

let mut rng = Counter(1);
let die = uniform_below(6, &mut rng).unwrap() + 1; // 1 to 6, unbiased
let u: f64 = uniform_open(rng.next_u64()); // in (0, 1), exact
assert!((1..=6).contains(&die) && u > 0.0 && u < 1.0);
```


Draw normal samples and one index from integer weights with caller-owned storage:

```rust
use ricemath_sampling::{RandomSource, alias_build, alias_sample, normal};

// A small deterministic source for this example only, not a production generator.
struct Counter(u64);
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}

let mut rng = Counter(1);
let samples: [f64; 2] = [
    normal(0.0, 1.0, &mut rng).unwrap(),
    normal(10.0, 2.0, &mut rng).unwrap(),
];
assert!(samples.iter().all(|x| x.is_finite()));

let weights = [1_u64, 2, 3];
let (mut threshold, mut alias, mut work) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
let total = alias_build(&weights, &mut threshold, &mut alias, &mut work).unwrap();
let index = alias_sample(&threshold, &alias, total, &mut rng).unwrap();
assert!(index < weights.len()); // P(index = i) = weights[i] / total exactly
```

Units: the crate is unit-neutral. A location, a scale and a sample have the unit of the quantity; a rate
has its inverse unit.

The crate overlaps the Rust crate `rand_distr`; `PLAN.md` states the gap that this crate fills (stated
tails and error, exact discrete methods, no allocation, fixtures, bindings). It does not depend on another
ricemath crate.

## Functions

Summaries and ranges follow `spec/`. Agreement is the largest route O error
across f64 and f32 in `docs/validation-report.json`, in units of `eps * scale`
(the fixture bound is `k * eps * scale`), not a relative-error guarantee.
Integer and Boolean outputs, including weighted-reservoir item lists, replay exactly.
Inversion rows use a side bit and `p = uniform_fine / 2`: both tails reach
`p = 2^-1023` (f64) or `2^-127` (f32). Invalid parameters give `InvalidInput`;
rejection limits give `NoConvergence`.

| Function | What it gives | Stated range and tails | Measured agreement |
|---|---|---|---|
| `uniform_open` | Exact uniform value on the grid `(2 j + 1) 2^-M` | Any word; `(0, 1)`, endpoints `2^-M`, `1 - 2^-M` | 0.000e+00 |
| `uniform_fine` | Exact uniform value with full precision near 0 | `[MIN_POSITIVE, 1)`; 2–18 words (f64), 2–4 (f32) | 0.000e+00 |
| `uniform_below` | Unbiased integer by multiply and reject | `[0, n)`, `n >= 1`; at most 64 rejected words | exact |
| `shuffle` | Uniform random permutation (Fisher and Yates) | Caller slice; each integer draw has the 64-word limit | exact |
| `exponential` | Exponential by two-sided inversion | Finite rate > 0; deep tails; nonfinite result: `NoValue` | 3.746e-01 |
| `weibull` | Weibull by two-sided inversion | Finite shape, scale > 0; deep tails; nonfinite: `NoValue` | 4.183e-01 |
| `gumbel` | Gumbel by two-sided inversion | Finite location, scale > 0; deep tails; nonfinite: `NoValue` | 3.681e-01 |
| `logistic` | Logistic by two-sided inversion | Finite location, scale > 0; deep tails; nonfinite: `NoValue` | 3.632e-01 |
| `cauchy` | Cauchy by two-sided inversion | Finite location, scale > 0; deep tails; nonfinite: `NoValue` | 3.899e-01 |
| `pareto` | Pareto by two-sided inversion | Finite shape, scale > 0; deep tails; nonfinite: `NoValue` | 4.768e-01 |
| `standard_normal` | Standard normal by 256-layer ziggurat with exponential-rejection tail | Tails about 41 (f64), 17 (f32); 1000-round limit | 2.097e-01 |
| `normal` | Normal with mean and standard deviation | Finite mean, finite standard deviation >= 0; nonfinite: `NoValue`; 1000-round limit | 2.288e-01 |
| `normal_tail` | Normal tail beyond `a` by exponential rejection | `0 <= a <= 2^32`; 1000-round limit | 3.321e-01 |
| `gamma` | Gamma by Marsaglia and Tsang; power boost below shape 1 | Finite shape, scale > 0; shape < ~0.01 can underflow to 0; nonfinite: `NoValue`; 1000 rounds | 3.543e-01 |
| `beta` | Beta as `X / (X + Y)` from gamma samples | Finite a, b > 0; gamma underflow/nonfinite and round limits apply | 3.856e-01 |
| `chi_squared` | Chi-squared as `2 G(k / 2)` | Finite degrees of freedom > 0; gamma underflow/nonfinite and round limits apply | 3.220e-01 |
| `student_t` | Student t as `Z / sqrt(chi-squared / nu)` | Finite degrees of freedom > 0; nonfinite: `NoValue`; gamma/normal round limits apply | 4.847e-01 |
| `bernoulli` | Exact float-probability trial by word comparison | Finite `p` in `[0, 1]`, including subnormals | exact |
| `bernoulli_ratio` | Exact trial of an integer ratio | Denominator >= 1; numerator <= denominator | exact |
| `geometric` | Geometric sample by fine-uniform inversion | Finite `p` in `(0, 1]`; result >= `2^64`: `NoValue` | exact |
| `alias_build` | Exact integer-weight alias table, linear setup in caller slices | Nonempty weights; n < `2^32`; sum in `[1, 2^64)`; slices of length n | exact |
| `alias_sample` | Alias-table index with two `uniform_below` calls | Nonempty table, equal slice lengths, total >= 1; valid aliases | exact |
| `choose_sorted` | Sorted uniform k-subset of `[0, n)` with k draws (Floyd) | k <= n | exact |
| `reservoir_offer` | One step of a plain stream reservoir (Algorithm R) | Nonempty items; seen < `u64::MAX` | exact |
| `weighted_reservoir_offer` | Weighted reservoir step with keys `ln(U) / w` in caller slices | Nonempty items; equal key length; len <= k; finite weight >= 0; zero draws nothing | exact |
| `stratified` | One sample in each of n strata of `[0, 1)` | `1 <= n < 2^32`; nonempty output | 3.398e-01 |
| `latin_hypercube` | Samples of `[0, 1)^d`, each coordinate once per stratum | `1 <= n < 2^32`; nonempty output length multiple of n; perm length n | 4.327e-01 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
