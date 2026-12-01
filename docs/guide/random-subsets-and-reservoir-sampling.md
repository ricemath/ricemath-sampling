# Draw a random subset or a reservoir sample from a stream

Pick k distinct random integers from 0 to n-1 (random subset without replacement), or keep a uniform or weighted random sample of a stream of unknown length (reservoir sampling); values are counts or your own `u64` identifiers.
`choose_sorted` uses Floyd's method, `reservoir_offer` uses Algorithm R (Vitter), and `weighted_reservoir_offer` uses Efraimidis and Spirakis. See [citations](../../README.md#citations).

## Pick k of n, and sample a stream

The counter is only for repeatability, not random generation. Supply independent uniform 64-bit words. `unwrap()` stops on errors; use `Result` handling in your application.

```rust
use ricemath_sampling::{
    RandomSource, choose_sorted, reservoir_offer, weighted_reservoir_offer,
};
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let mut subset = [0_u64; 3]; // k = 3
choose_sorted(10, &mut subset, &mut rng).unwrap(); // n = 10
let mut reservoir = [0_u64; 2];
let mut seen = 0_u64; // start at 0
for id in 100..110_u64 {
    reservoir_offer(&mut reservoir, &mut seen, id, &mut rng).unwrap();
}
let mut items = [0_u64; 2];
let mut keys = [0.0_f64; 2];
let mut len = 0_usize; // start at 0
for (id, weight) in [(1_u64, 1.0_f64), (2, 5.0), (3, 2.0)] {
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, id, weight, &mut rng).unwrap();
}
assert!(subset[0] < subset[1] && subset[1] < subset[2] && subset[2] < 10);
assert_eq!(seen, 10);
assert!(reservoir.iter().all(|v| (100..110).contains(v)));
assert_eq!(len, 2);
println!("subset={subset:?}, reservoir={reservoir:?}, weighted={items:?}");
```

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` for `choose_sorted` | count | Any `u64` at least the length of `out` | `InvalidInput` named `out` |
| `out` | count | Its length is k, at most n; k of 0 draws nothing | `InvalidInput` |
| `items` for the reservoirs | your ids | Not empty; its length is the sample size | `InvalidInput` named `items` |
| `seen` | count | Start at 0, keep between calls | `InvalidInput` named `seen` at the maximum |
| `keys` | none | Same length as `items`; keep between calls | `InvalidInput` named `keys` |
| `len` | count | Start at 0, at most the length of `items` | `InvalidInput` named `len` |
| `weight` | any, one scale for all | Finite, 0 or more; 0 is ignored | `InvalidInput` named `weight` |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |

## Handle errors and edge inputs

On `InvalidInput`, correct the named argument; inputs are checked in argument order, before any draw. `NoConvergence` can come from `choose_sorted` and `reservoir_offer` if an integer draw reaches its limit. Do not reset `seen`, `keys` or `len` between calls. A very small positive weight can overflow its key to negative infinity. `choose_sorted` returns values in increasing order; use [`shuffle`](uniform-random-numbers-integers-and-shuffle.md) if you need a random order. Match errors with a wildcard arm because `Error` is non-exhaustive.

## Check accuracy

The [report](../validation-report.json) replays `choose_sorted` (15 rows), `reservoir_offer` (11 rows) and `weighted_reservoir_offer` (21 rows for each float type). Integer results match the stated method exactly. This is not a statistical quality check of your source. See the [subset spec](../../spec/subset.yaml) and the [weighted reservoir spec](../../spec/weighted_reservoir.yaml).

## Related

See [weighted choice with an alias table](weighted-random-choice-with-alias-table.md) for sampling with replacement, [Latin hypercube sampling](latin-hypercube-and-stratified-sampling.md) for space-filling designs, and the [function index](../../README.md#function-index).
