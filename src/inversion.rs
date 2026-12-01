//! Inversion samplers with deep two-sided tails: exponential, Weibull, Gumbel, logistic,
//! Cauchy and Pareto.
//!
//! Status: planned. Row `INVERSION-SAMPLERS` writes this module and its test file
//! `tests/inversion.rs`, and sets `status: implemented` in `spec/inversion.yaml`. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn exponential<T: Float, R: RandomSource>(rate: T, rng: &mut R) -> Result<T, Error>
//! pub fn weibull<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error>
//! pub fn gumbel<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error>
//! pub fn logistic<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error>
//! pub fn cauchy<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error>
//! pub fn pareto<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error>
//! ```
//!
//! Input checks, in the order of the arguments, before any draw (`InvalidInput` with the
//! argument name): `rate`, `shape` and `scale` finite and `> 0`; `location` finite.
//!
//! The tail probability (design point G7, `PLAN.md`): one word `w = rng.next_u64()` gives the
//! side `side = w >> 63` (0: the lower tail, 1: the upper tail); then
//! `v = uniform_fine::<T>(rng)` (crate `uniform`) and `p = T::HALF * v` (rounded in `T`;
//! exact except in the lowest binade). So `p` is in `(0, 1/2)` with the full precision of the
//! type near 0, and both tails are deep. Write a private helper for these two steps.
//!
//! With `l1 = (-p).ln_1p()` and `lp = p.ln()` (all math through `Float`, so through `libm`):
//!
//! ```text
//! exponential:  e = -l1 (side 0) or -lp (side 1);     x = e / rate
//! weibull:      e as above;                           x = scale * e.powf(ONE / shape)
//! pareto:       e as above;                           x = scale * (e / shape).exp()
//! gumbel:       g = -lp (side 0) or -l1 (side 1);     x = location - scale * g.ln()
//! logistic:     d = lp - l1;                          x = location + scale * d (side 0)
//!                                                     x = location - scale * d (side 1)
//! cauchy:       c = scale / (T::PI * p).tan();        x = location - c (side 0)
//!                                                     x = location + c (side 1)
//! ```
//!
//! Keep the operation order: the fixture rows replay these forms. A result that is not finite
//! (`pareto` with a small shape) is `Error::NoValue`. Do not use `1 - u` or a 53-bit uniform:
//! the rows with a tail probability near `2^-64` fail then.
//!
//! Tails (state them in each doc): the largest value of `-ln(p)` is about 709.1 for `f64`
//! (`p` down to `2^-1023`) and 88.0 for `f32` (`2^-127`); the smallest `-ln_1p(-p)` is the
//! smallest `p`. So an exponential value covers `(2^-1023, 709.1) / rate` in `f64`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function names as above.
//! Variant `<case>/s<seed>/i<index>`: the value is sample number `index` (from 0) of one
//! generator `SplitMix64::new(seed)` of `tests/common/rng.rs` (draw `index + 1` samples, keep
//! the last). Arguments: the parameters in the order of the signature. Route X: scipy.stats.
