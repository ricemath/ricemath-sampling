# Draw uniform random numbers, unbiased integers and a shuffle

Draw unitless uniform random numbers in (0, 1), unbiased integer indices, and random permutations
with `uniform_open`, `uniform_fine`, `uniform_below`, and `shuffle`.
The methods are Downey's fine uniform idea, Lemire's multiply-and-reject integer method,
and the Fisher and Yates shuffle in Durstenfeld's form; see [citations](../../README.md#citations).

## Draw values and shuffle a slice

The counter only makes this example repeatable. Replace it with a source of independent, uniform
64-bit words; it is not a random generator. `unwrap()` stops the example on an error.

```rust
use ricemath_sampling::{RandomSource, shuffle, uniform_below, uniform_fine, uniform_open};
use std::io::Write;
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let grid: f64 = uniform_open(rng.next_u64());
let fine: f64 = uniform_fine(&mut rng);
let index = uniform_below(6, &mut rng).unwrap(); // count: 0 through 5
let mut items = [1, 2, 3];
shuffle(&mut items, &mut rng).unwrap();
assert!(grid > 0.0 && grid < 1.0 && fine > 0.0 && fine < 1.0);
assert!(index < 6);
let mut sorted = items;
sorted.sort_unstable();
assert_eq!(sorted, [1, 2, 3]);
writeln!(std::io::stdout(), "grid={grid}, fine={fine}, index={index}, items={items:?}").unwrap();
```

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `bits` for `uniform_open` | none | Any `u64` | All words accepted |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |
| `n` for `uniform_below` | count | 1 through `u64::MAX` | `InvalidInput` for 0 |
| `items` for `shuffle` | any | Mutable slice; empty is valid | Length conversion can give `InvalidInput` |

## Handle errors and edge inputs

The float functions return values directly. `uniform_below` and `shuffle` return `Result`.
Handle `InvalidInput` by correcting `n` or the slice length; handle `NoConvergence` by checking
your source: integer rejection stops after 64 rejected words. A failed shuffle may be partly done.
Do not replace `uniform_below(n)` with a remainder of random bits: use its unbiased mapping.

## Check accuracy and float limits

The [validation report](../validation-report.json) records zero route O difference for both float
functions in both types: 12 rows per type for `uniform_open`, 29 for `uniform_fine`.
Integer replays are exact: 101 rows for `uniform_below` (one error), 18 for `shuffle`.
`uniform_open` spans `2^-53` to `1 - 2^-53` in `f64`, `2^-24` to `1 - 2^-24` in `f32`.
`uniform_fine` reaches `MIN_POSITIVE`; neither float function returns 0 or 1.
Use `uniform_fine` for deep tails; converting a coarse grid to `f64` cannot add tail resolution.
These checks do not measure the quality of your source. See the [float spec](../../spec/uniform.yaml)
and [integer spec](../../spec/uniform_integers.yaml).

## Related

Use [inversion sampling](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md)
for lifetimes, or [normal sampling](normal-random-numbers-with-ziggurat.md) for Gaussian values.
See the [function index](../../README.md#function-index) for `choose_sorted` and `reservoir_offer`.
