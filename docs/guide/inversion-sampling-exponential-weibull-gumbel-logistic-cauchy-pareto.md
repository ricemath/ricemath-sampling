# Draw exponential, Weibull, Gumbel, logistic, Cauchy and Pareto samples

Draw exponential waiting times, Weibull lifetimes, Gumbel extremes, logistic, Cauchy, and Pareto
random numbers by two-sided inversion, with output units set by your rate, location, or scale.
The crate cites Devroye for inversion; see [citations](../../README.md#citations).

## Sample lifetimes and heavy tails

The counter only makes this example repeatable. Replace it with a source of independent, uniform
64-bit words; it is not a random generator. `unwrap()` stops the example on an error.

```rust
use ricemath_sampling::{RandomSource, cauchy, exponential, gumbel, logistic, pareto, weibull};
use std::io::Write;
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let wait: f64 = exponential(2.0, &mut rng).unwrap(); // rate: 2/s; result: s
let life: f64 = weibull(1.5, 3.0, &mut rng).unwrap(); // shape: unitless; scale: s
let extreme: f64 = gumbel(10.0, 2.0, &mut rng).unwrap(); // location and scale: Pa
let logit: f64 = logistic(10.0, 2.0, &mut rng).unwrap(); // location and scale: Pa
let heavy: f64 = cauchy(10.0, 2.0, &mut rng).unwrap(); // location and scale: Pa
let size: f64 = pareto(3.0, 1.0, &mut rng).unwrap(); // shape: unitless; scale: m
assert!(wait >= 0.0 && life >= 0.0 && size >= 1.0);
assert!(extreme.is_finite() && logit.is_finite() && heavy.is_finite());
writeln!(std::io::stdout(), "wait={wait} s, life={life} s, Gumbel={extreme} Pa, logistic={logit} Pa, Cauchy={heavy} Pa, Pareto={size} m").unwrap();
```

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `rate`: exponential | Inverse output unit, e.g. 1/s | Finite, > 0 | `InvalidInput` |
| `shape`: Weibull, Pareto | none | Finite, > 0 | `InvalidInput` |
| `scale`: all except exponential | Output unit | Finite, > 0 | `InvalidInput` |
| `location`: Gumbel, logistic, Cauchy | Same as scale | Any finite value | `InvalidInput` |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |

## Handle errors and tail limits

Inputs are checked in argument order before any draw. Match `Error::InvalidInput { name, .. }`
to correct the named parameter. `Error::NoValue` means a nonfinite result: reconsider the units,
parameters, or float type instead of using infinity as a sample. The example uses `f64`;
`f32` has less tail reach. Rate is inverse time, while scale is time; do not interchange them.
Small Pareto shapes can overflow. Underflow to a finite zero or subnormal is returned.
The side bit and `uniform_fine / 2` reach tail probabilities `2^-1023` (`f64`) and `2^-127`
(`f32`). Avoid rebuilding an upper tail with `1 - u`; it loses small probabilities.

## Check accuracy

[Reported](../validation-report.json) worst route O differences, in units of `eps * scale`:

| Function | `f64` | `f32` |
|---|---|---|
| `exponential` | 3.746e-1 | 2.397e-1 |
| `weibull` | 4.183e-1 | 3.041e-1 |
| `gumbel` | 3.681e-1 | 2.067e-1 |
| `logistic` | 3.632e-1 | 2.278e-1 |
| `cauchy` | 3.899e-1 | 3.354e-1 |
| `pareto` | 4.768e-1 | 3.695e-1 |

Here `scale` is the fixture error scale, not the distribution parameter. Route O uses mpmath
at 60 digits; X uses scipy quantiles. These are fixture comparisons, not relative-error promises
for every input or checks of your source. See the [spec](../../spec/inversion.yaml).

## Related

Use [uniform values](uniform-random-numbers-integers-and-shuffle.md) for bounded draws,
[normal samples](normal-random-numbers-with-ziggurat.md) for Gaussian values, or
[gamma samples](gamma-beta-chi-squared-student-t-samples.md) for another positive distribution.
