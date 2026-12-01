# Draw Bernoulli trials, geometric, Poisson and binomial counts

Draw a true/false coin flip with probability `p` (Bernoulli trial), an exact integer-ratio trial, or a geometric count of failures before the first success; counts have no unit.
`bernoulli` compares random bits with `p` exactly, `geometric` uses inversion, and Poisson and binomial counts use splitting. See [citations](../../README.md#citations).

## Flip a biased coin and count failures

The counter is only for repeatability, not random generation. Supply independent uniform 64-bit words. `unwrap()` stops on errors; use `Result` handling in your application.

```rust
use ricemath_sampling::{RandomSource, bernoulli, bernoulli_ratio, geometric};
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let hit: bool = bernoulli(0.25_f64, &mut rng).unwrap(); // p: unitless
let one_in_three: bool = bernoulli_ratio(1, 3, &mut rng).unwrap(); // counts
let failures: u64 = geometric(0.5_f64, &mut rng).unwrap(); // p: unitless
assert!(failures < u64::MAX);
println!("hit={hit}, one_in_three={one_in_three}, failures={failures}");
```

`poisson` and `binomial` are public in the module `ricemath_sampling::bernoulli`, not at the crate root. `poisson(mean, rng)` returns a `u64` count; `binomial(n, p, rng)` returns the number of successes in `n` trials.

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `p` for `bernoulli` | none | Finite, 0 to 1 | `InvalidInput` |
| `numerator`, `denominator` | counts | `denominator` at least 1, `numerator` not above it | `InvalidInput` |
| `p` for `geometric` | none | Finite, above 0, at most 1 | `InvalidInput` |
| `mean` for `poisson` | count | Finite, 0 or more, below 2^M (M is 53 for `f64`, 24 for `f32`) | `InvalidInput` |
| `n` for `binomial` | count | Below 2^M | `InvalidInput` |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |

## Handle errors and edge inputs

On `InvalidInput`, correct the named argument; inputs are checked in argument order before draws. `geometric` returns `NoValue` when the count is not below 2^64. `bernoulli_ratio` can return `NoConvergence` when a rejection loop reaches its limit. Match errors with a wildcard arm because `Error` is non-exhaustive. `p` of 1 gives true, and `p` of 0 gives false, without a draw.

## Check accuracy

The [report](../validation-report.json) replays `bernoulli` (63 rows each for `f64` and `f32`), `bernoulli_ratio` (20 rows) and `geometric` (53 rows for `f64`, 45 for `f32`). These results match the stated method exactly or by property tests; this is not a statistical quality check of your source. `poisson` and `binomial` are not in the report; their tests are in `tests/poisson_binomial.rs`. See the [spec](../../spec/bernoulli.yaml).

## Related

See [inversion sampling](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md) for continuous waiting times, [weighted choice](weighted-random-choice-with-alias-table.md) for more than two outcomes, and the [function index](../../README.md#function-index).
