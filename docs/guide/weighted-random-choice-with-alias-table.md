# Choose a weighted random index with an alias table

Pick an index at random with probability proportional to integer weights (weighted random choice, discrete distribution sampling) using the alias method of Walker and Vose; weights and the result are counts, with no unit.
Build the table once with `alias_build`, then call `alias_sample` as often as you like. Index `i` comes with probability `weights[i] / total`, exactly, because all arithmetic is in integers. See [citations](../../README.md#citations).

## Build a table and draw weighted indices

The counter is only for repeatability, not random generation. Supply independent uniform 64-bit words. `unwrap()` stops on errors; use `Result` handling in your application. You own the three slices; the crate allocates nothing.

```rust
use ricemath_sampling::{RandomSource, alias_build, alias_sample};
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let weights = [1_u64, 3, 6]; // integer weights: 10% / 30% / 60%
let mut threshold = [0_u64; 3];
let mut alias = [0_u32; 3];
let mut work = [0_u32; 3];
let total = alias_build(&weights, &mut threshold, &mut alias, &mut work).unwrap();
let index = alias_sample(&threshold, &alias, total, &mut rng).unwrap();
assert_eq!(total, 10);
assert!(index < 3);
println!("total={total}, index={index}");
```

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `weights` | count | Not empty, fewer than 2^32 entries, sum above 0 and below 2^64 | `InvalidInput` named `weights` |
| `threshold`, `alias`, `work` | none | Same length as `weights` | `InvalidInput` named for the slice |
| `total` | count | The value `alias_build` returned | `InvalidInput` if 0 |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |

Scale fractions to integers first, for example percent times 100.

## Handle errors and edge inputs

On `InvalidInput`, correct the named argument; inputs are checked in argument order. `alias_sample` can also report a bad `alias` entry after its draws, which means the table was not made by `alias_build`. `NoConvergence` can come from `alias_sample` if a rejection loop reaches its limit. A weight of 0 is never chosen. Match errors with a wildcard arm because `Error` is non-exhaustive.

## Check accuracy

The [report](../validation-report.json) replays `alias_build` (11 rows, 3 error rows) and `alias_sample` (48 rows). Integer results match the stated method exactly. This is not a statistical quality check of your source. See the [spec](../../spec/alias.yaml).

## Related

See [random subsets and reservoir sampling](random-subsets-and-reservoir-sampling.md) for sampling without replacement, [Bernoulli and counts](bernoulli-binomial-poisson-geometric-samples.md) for two outcomes, and the [function index](../../README.md#function-index).
