//! Exact Bernoulli trials (any float probability, or a ratio of integers) and geometric
//! samples.
//!
//! Status: planned. Row `BERNOULLI-GEOMETRIC` writes this module and its test file
//! `tests/bernoulli.rs`, and sets `status: implemented` in `spec/bernoulli.yaml`. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn bernoulli<T: Float, R: RandomSource>(p: T, rng: &mut R) -> Result<bool, Error>
//! pub fn bernoulli_ratio<R: RandomSource>(numerator: u64, denominator: u64, rng: &mut R) -> Result<bool, Error>
//! pub fn geometric<T: Float, R: RandomSource>(p: T, rng: &mut R) -> Result<u64, Error>
//! ```
//!
//! `bernoulli(p)`: `true` with the probability `p` exactly (the float value of `p`). Checks:
//! `p` finite in `[0, 1]` (`"p"`). `p >= 1`: `true`, `p <= 0`: `false`, no draw. Else
//! `(sig, e) = p.decompose()` (crate `Float`; `p = sig 2^e`, `s = -e >= 1` fraction bits). The
//! words of the caller are the binary digits of a uniform real number `U` (word `j` holds the
//! digits `64 j + 1` to `64 j + 64` after the point); the word `P_j` of `p` is
//! `floor(p 2^(64 (j + 1))) mod 2^64` (shift `sig` right by `s - 64 (j + 1)`, or left by
//! `64 (j + 1) - s`, in `u128`). For `j = 0, 1, ...`: `w = rng.next_u64()`; `w < P_j`: `true`;
//! `w > P_j`: `false`; equal and `64 (j + 1) >= s`: `false`; else the next `j`. So
//! `P(true) = p` exactly, and on average fewer than 1.1 words are drawn.
//!
//! `bernoulli_ratio(numerator, denominator)`: checks `denominator >= 1` (`"denominator"`),
//! `numerator <= denominator` (`"numerator"`); then `uniform_below(denominator, rng)? <
//! numerator` (always one call, also for 0 and for `numerator = denominator`).
//!
//! `geometric(p)`: the number of failures before the first success of trials with the success
//! probability `p`. Checks: `p` finite, `0 < p <= 1` (`"p"`). `p >= 1`: 0, no draw. Else
//! `u = uniform_fine::<T>(rng)`, `r = u.ln() / (-p).ln_1p()`, the result is
//! `r.floor_to_u64()` (`None`: `Error::NoValue`). The tail reaches `708.4 / -ln(1 - p)` in
//! `f64` (`87.3 / ...` in `f32`).
//!
//! Fixture rows: `tests/fixtures/integers.tsv` (exact; `true` is 1). Variant
//! `<type>/<case>/s<seed>/i0` for `bernoulli` and `geometric` (`<type>`: `f64` or `f32`, the
//! type of `p`; the argument is the value of `p` in that type) and `<case>/s<seed>/i0` for
//! `bernoulli_ratio`: one call with the generator `SplitMix64::new(seed)`. Some seeds are made
//! so that the first word equals the first word of `p` (the comparison goes on to word 1).
