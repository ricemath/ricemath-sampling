//! Normal samples: the ziggurat method with an exact tail, and the normal tail beyond a point.
//!
//! Status: planned. Row `NORMAL-ZIGGURAT` writes this module and its test file
//! `tests/normal.rs`, and sets `status: implemented` in `spec/normal.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const ROUND_LIMIT: u32 = 1000;
//! pub fn standard_normal<T: Float, R: RandomSource>(rng: &mut R) -> Result<T, Error>
//! pub fn normal<T: Float, R: RandomSource>(mean: T, standard_deviation: T, rng: &mut R) -> Result<T, Error>
//! pub fn normal_tail<T: Float, R: RandomSource>(a: T, rng: &mut R) -> Result<T, Error>
//! ```
//!
//! Input checks before any draw: `mean` finite; `standard_deviation` finite and `>= 0`;
//! `a` finite with `0 <= a <= 2^32` (`InvalidInput` with the argument name).
//!
//! The table: `crate::tables` (generated, seed). `X[i] = T::from_f64(f64::from_bits(
//! ZIGGURAT_X[i]))` and `F[i]` the same from `ZIGGURAT_F`, for `i` = 0 to 256 (rounded to `T`
//! for `f32`). `X[1] = r = 3.654...` is the start of the tail; `X[256] = 0`.
//!
//! `standard_normal`, at most `ROUND_LIMIT` rounds, then `Error::NoConvergence`:
//!
//! ```text
//! w = rng.next_u64(); i = w & 0xFF; negative = (w >> 8) & 1 == 1
//! u = (w >> (64 - M)) * 2^-M          (M = T::MANTISSA_DIGITS; exact, in [0, 1))
//! x = u * X[i]
//! x < X[i + 1]:  return x (or -x when negative)
//! i == 0:        t = normal_tail(X[1]) (the method below); return t (or -t)
//! u2 = uniform_open::<T>(rng.next_u64())
//! y = F[i] + u2 * (F[i + 1] - F[i])
//! y < (-(HALF * x) * x).exp():  return x (or -x)
//! else: next round
//! ```
//!
//! `normal(mean, standard_deviation)`: `z = standard_normal(rng)?`, then
//! `mean + standard_deviation * z`; a result that is not finite is `Error::NoValue`.
//!
//! `normal_tail(a)`: a standard normal value conditioned on `x > a` (exponential rejection):
//!
//! ```text
//! lam = (a + (a * a + 4).sqrt()) * HALF
//! at most ROUND_LIMIT rounds:
//!   e = -(uniform_fine::<T>(rng).ln()); t = e / lam; x = a + t
//!   u = uniform_fine::<T>(rng); d = x - lam
//!   u.ln() <= -(HALF * d) * d:  return x
//! ```
//!
//! Keep the order of the draws and of the operations: the rows replay them. Tails: both
//! uniform values of `normal_tail` come from `uniform_fine`, so the accepted values reach about
//! `lam + 37.6` in `f64` (`ln` of the smallest fine value is -708.4) and `lam + 13.2` in `f32`;
//! for `standard_normal` that is `|x|` up to about 41 (`f64`) and 17 (`f32`), where the normal
//! tail probability is far below the smallest positive value of the type. A Box-Muller sample
//! from a 53-bit uniform stops at 8.57, and an acceptance test with a 53-bit uniform stops the
//! tail at about 12.5.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function names as above.
//! Variant `<case>/s<seed>/i<index>`: sample number `index` (from 0) of one generator
//! `SplitMix64::new(seed)` (draw `index + 1` samples, keep the last). Some seeds are made so
//! that the first word lands in the tail layer or in a wedge.
