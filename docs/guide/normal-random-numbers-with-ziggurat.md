# Draw normal (Gaussian) random numbers with a ziggurat

Draw normal (Gaussian) random numbers with a mean and standard deviation in your chosen unit,
or draw unitless standard normal values and a standard normal tail beyond a threshold.
`standard_normal` uses the 256-layer Marsaglia and Tsang ziggurat; `normal_tail` uses
Robert's exponential rejection method. See [citations](../../README.md#citations).

## Sample a measurement and a normal tail

The counter only makes this example repeatable. Replace it with a source of independent, uniform
64-bit words; it is not a random generator. `unwrap()` stops the example on an error.

```rust
use ricemath_sampling::{RandomSource, normal, normal_tail, standard_normal};
use std::io::Write;
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let z: f64 = standard_normal(&mut rng).unwrap(); // unitless
let length: f64 = normal(10.0, 2.0, &mut rng).unwrap(); // mean: 10 m; SD: 2 m
let tail: f64 = normal_tail(3.0, &mut rng).unwrap(); // threshold: 3 standard deviations
assert!(z.is_finite() && length.is_finite() && tail >= 3.0);
writeln!(std::io::stdout(), "standard={z}, length={length} m, tail={tail}").unwrap();
```

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `mean` for `normal` | Output unit, e.g. m | Any finite value | `InvalidInput` |
| `standard_deviation` for `normal` | Same as mean | Finite, >= 0 | `InvalidInput` |
| `a` for `normal_tail` | none; standard deviations | Finite, 0 through `2^32` | `InvalidInput` |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |

`standard_normal` has mean 0 and variance 1, with no distribution parameters.

## Handle errors and edge inputs

Correct the named argument on `InvalidInput`; inputs are checked before draws.
`NoValue` means the scaled normal result is nonfinite; reconsider the parameters or float type.
`NoConvergence` means a rejection loop reached 1000 rounds; check the source before retrying.
Pass standard deviation, not variance. A zero deviation is valid but still draws a standard sample
and can report `NoConvergence`. `normal_tail(a)` is conditioned on the standard normal tail;
it does not take a mean or a standard deviation. Large `a` can round the result to `a`.

## Check accuracy and float limits

[Reported](../validation-report.json) worst route O differences, in units of `eps * scale`:

| Function | `f64` | `f32` |
|---|---|---|
| `standard_normal` | 0 | 2.097e-1 |
| `normal` | 1.913e-1 | 2.288e-1 |
| `normal_tail` | 3.321e-1 | 2.399e-1 |

`scale` is the fixture error scale. Route O uses mpmath at 60 digits; X uses a numpy mirror.
These results measure fixture agreement, not your source's statistical quality or an error bound
for every input. Standard normal tails reach about 41 in `f64`, 17 in `f32`;
`normal_tail` accepts thresholds through `2^32`. See the [spec](../../spec/normal.yaml).

## Related

Use [gamma and Student t samples](gamma-beta-chi-squared-student-t-samples.md) for the gamma family,
[inversion sampling](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md)
for other tails, and [uniform sampling](uniform-random-numbers-integers-and-shuffle.md) for bounded draws.
