# Draw gamma, beta, chi-squared and Student t samples

Draw gamma waiting times in the scale's unit, beta fractions, chi-squared values, and Student t
random numbers; beta, chi-squared, and Student t outputs are unitless.
Gamma uses Marsaglia and Tsang, with a shape boost below 1; beta uses two gamma samples,
chi-squared uses a gamma sample, and Student t uses normal and chi-squared factors.
See [citations](../../README.md#citations).

## Sample a waiting time, fraction and test statistics

The counter only makes this example repeatable. Replace it with a source of independent, uniform
64-bit words; it is not a random generator. `unwrap()` stops the example on an error.

```rust
use ricemath_sampling::{RandomSource, beta, chi_squared, gamma, student_t};
use std::io::Write;
struct Counter(u64); // example only: use your own generator
impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0
    }
}
let mut rng = Counter(1);
let wait: f64 = gamma(2.0, 3.0, &mut rng).unwrap(); // shape: unitless; scale: s
let fraction: f64 = beta(2.0, 5.0, &mut rng).unwrap(); // a and b: unitless
let chi: f64 = chi_squared(4.0, &mut rng).unwrap(); // degrees of freedom: unitless
let t: f64 = student_t(5.0, &mut rng).unwrap(); // degrees of freedom: unitless
assert!(wait >= 0.0 && (0.0..=1.0).contains(&fraction));
assert!(chi >= 0.0 && t.is_finite());
writeln!(std::io::stdout(), "gamma={wait} s, beta={fraction}, chi-squared={chi}, Student t={t}").unwrap();
```

## Choose inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `shape` for `gamma` | none | Finite, > 0 | `InvalidInput` |
| `scale` for `gamma` | Output unit, e.g. s | Finite, > 0 | `InvalidInput` |
| `a`, `b` for `beta` | none | Each finite, > 0 | `InvalidInput` |
| `degrees_of_freedom` for chi-squared, t | none | Finite, > 0; need not be integer | `InvalidInput` |
| `rng` | none | Independent uniform 64-bit words | Quality is not checked |

## Handle errors and edge inputs

On `InvalidInput`, correct the named argument; inputs are checked in argument order before draws.
`NoValue` means a nonfinite result, or a zero sum of beta's two gamma factors.
Reconsider extreme parameters or the float type. `NoConvergence` can come from the gamma or normal
loop after 1000 rounds; check the source before retrying. Match errors with a wildcard arm because
`Error` is non-exhaustive. `unwrap()` is only for this runnable example.
Gamma takes scale, not rate. A shape below about 0.01 can underflow to zero or a subnormal;
beta can round to 0 or 1, and small degrees of freedom can make chi-squared zero.
A small chi-squared denominator can make Student t nonfinite. `f32` has less tail reach:
the normal factor reaches about 17, versus about 41 for `f64`.

## Check accuracy

[Reported](../validation-report.json) worst route O differences, in units of `eps * scale`:

| Function | `f64` | `f32` |
|---|---|---|
| `gamma` | 3.543e-1 | 3.417e-1 |
| `beta` | 2.772e-1 | 3.856e-1 |
| `chi_squared` | 1.974e-1 | 3.220e-1 |
| `student_t` | 4.847e-1 | 1.379e-1 |

Here `scale` is the fixture error scale, not gamma's scale parameter. Route O uses mpmath
at 60 digits; X uses a numpy mirror. These measure fixture agreement, not an error bound for
every parameter or the quality of your source. See the [spec](../../spec/gamma.yaml).

## Related

See [normal sampling](normal-random-numbers-with-ziggurat.md) for the normal factor,
[inversion sampling](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md)
for exponential and Weibull alternatives, and the [function index](../../README.md#function-index).
