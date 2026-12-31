//! The random source of the caller, and the exact uniform values that every sampler uses.
//!
//! Design points G5 and G6 (`PLAN.md`). The crate has no generator of its own: the caller
//! implements [`RandomSource`] (64 uniform random bits for each call). Every function of this
//! module is exact: no value is rounded, so a result depends only on the bits, on every
//! platform.
//!
//! - [`uniform_open`]: one word to a value on the grid `(2 j + 1) 2^-M`, `M` the significand
//!   bits of the type; never 0 or 1.
//! - [`uniform_fine`]: a value with the full precision of the type also near 0. The
//!   leading zero bits of the words give the binade, a further word gives the significand:
//!   the value is a uniform real number of `(0, 1)` truncated to the type. The smallest value
//!   is [`Float::MIN_POSITIVE`]. The samplers with deep tails use it.
//! - [`uniform_below`]: an unbiased integer in `[0, n)` (multiply and reject, at most
//!   [`BELOW_ROUND_LIMIT`] words).
//! - [`shuffle`]: a uniform random permutation (Fisher and Yates, from the last item down).
//!
//! Order of the draws: [`uniform_open`] draws nothing (the caller gives the word);
//! [`uniform_fine`] draws the leading words until a nonzero word (or the limit), then one word
//! for the significand; [`uniform_below`] draws one word, then one more word for each
//! rejection; [`shuffle`] draws one [`uniform_below`] value for each index from `len - 1` down
//! to 1.

use crate::error::{Error, invalid};
use crate::float::Float;

/// A source of uniform random 64-bit words that the caller gives.
///
/// Each call of `next_u64` must give 64 independent, uniform random bits. The quality of the
/// samples is the quality of the source: the crate checks nothing of it.
pub trait RandomSource {
    /// The next 64 random bits.
    fn next_u64(&mut self) -> u64;
}

impl<R: RandomSource + ?Sized> RandomSource for &mut R {
    fn next_u64(&mut self) -> u64 {
        (**self).next_u64()
    }
}

/// The largest number of words that [`uniform_below`] draws for one value; then it gives
/// [`Error::NoConvergence`]. Each word is rejected with a probability below 1/2.
pub const BELOW_ROUND_LIMIT: u32 = 64;

/// The integer `v` as `T`, exact when `v < 2^MANTISSA_DIGITS` (the callers keep to this).
pub(crate) fn exact_from_u64<T: Float>(v: u64) -> T {
    let hi = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    T::from_u32(hi).scale_pow2(32) + T::from_u32(lo)
}

/// The number of significand bits of `T` as `i32`.
fn digits<T: Float>() -> i32 {
    i32::try_from(T::MANTISSA_DIGITS).unwrap_or(53)
}

/// Gives you one random number between 0 and 1, never 0 and never 1. Use it when you need a plain
/// random fraction.
///
/// The value `(2 j + 1) / 2^M` with `j = bits >> (65 - M)` (the top `M - 1` bits), `M` the
/// significand bits of `T` (53 or 24). Exact: no rounding.
///
/// The smallest value is `2^-M` (`f64`: `2^-53`, `f32`: `2^-24`) and the largest is
/// `1 - 2^-M`; the values are symmetric about 1/2. The low `65 - M` bits are not used.
///
/// # Usage
///
/// Use for a dimensionless value strictly between zero and one from any `u64`
/// word. Use [`uniform_fine`] when values near zero matter, such as tail sampling.
/// The grid stops at `2^-53` for `f64` and `2^-24` for `f32`; choose `f64` for
/// finer spacing. Neither endpoint is returned. Do not use scaling and rounding
/// of this value to choose an unbiased integer; use [`uniform_below`].
///
/// # Examples
///
/// ```
/// use ricemath_sampling::uniform_open;
/// assert_eq!(uniform_open::<f64>(0).to_bits(), 2f64.powi(-53).to_bits());
/// assert_eq!(uniform_open::<f32>(u64::MAX).to_bits(), (1.0 - 2f32.powi(-24)).to_bits());
/// ```
///
/// # How it fits
///
/// [`uniform_fine`] reaches much smaller values. [`uniform_below`] gives whole numbers.
/// [`stratified`](fn@crate::stratified) and [`latin_hypercube`](crate::latin_hypercube) call this
/// function.
///
/// Read more about the method: [continuous uniform
/// distribution](https://en.wikipedia.org/wiki/Continuous_uniform_distribution).
///
/// # See also
///
/// [`uniform_fine`] reaches smaller positive probabilities.
/// [`uniform_below`] returns unbiased integer indices.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#uniform_open>
/// - Status: complete.
#[must_use]
pub fn uniform_open<T: Float>(bits: u64) -> T {
    let m = T::MANTISSA_DIGITS;
    let j = bits >> (65 - m);
    exact_from_u64::<T>(2 * j + 1).scale_pow2(-digits::<T>())
}

/// Gives you one random number between 0 and 1, with fine detail near 0. Use it when very small
/// values must also occur.
///
/// A uniform value of `(0, 1)` with the full precision of the type near 0: a uniform real
/// number truncated to `T`.
///
/// Method: words are drawn until one is not 0; `z` is the number of leading zero bits of
/// all of them (64 for each zero word), at most `-MIN_EXP` (`f64`: 1021, `f32`: 125; the
/// loop also stops when a run of zero words reaches it). One more word gives the top
/// `M - 1` bits `t` (`M` the significand bits). The value is
/// `(2^(M-1) + t) 2^(1 - M) 2^-(z + 1)`, in `[2^-(z + 1), 2^-z)`, exact. So each binade
/// `[2^-(z+1), 2^-z)` has the probability `2^-(z+1)` and its `2^(M-1)` values are equally
/// likely. The smallest value is [`Float::MIN_POSITIVE`] (the binade of the cap also holds
/// the probability below it, at most `2^-1021` or `2^-125`), the largest is `1 - 2^-M`.
/// Usually two words are drawn.
///
/// # Usage
///
/// Use for dimensionless probabilities near zero, especially in tail sampling;
/// use [`uniform_open`] when one word and a bounded grid suffice.
/// The caller supplies independent uniform words through [`RandomSource`].
/// The smallest result is `f64::MIN_POSITIVE` or `f32::MIN_POSITIVE`; choose `f64`
/// for deeper tails. This does not produce subnormals, zero, or one, and
/// subtracting the result from one can round to one.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, uniform_fine};
/// struct Words([u64; 2], usize);
/// impl RandomSource for Words {
///     fn next_u64(&mut self) -> u64 {
///         self.1 += 1;
///         self.0[self.1 - 1]
///     }
/// }
/// // 3 leading zeros, then a significand word of zeros: 2^-4.
/// let v: f64 = uniform_fine(&mut Words([1 << 60, 0], 0));
/// assert_eq!(v.to_bits(), 0.0625_f64.to_bits());
/// ```
///
/// # How it fits
///
/// The inversion functions such as [`exponential`](crate::exponential) and the tail sampler
/// [`normal_tail`](crate::normal_tail) call it, so they reach far tails. For one word and a fixed
/// grid use [`uniform_open`].
///
/// Read more about the method:
/// [uniform](https://en.wikipedia.org/wiki/Continuous_uniform_distribution).
///
/// # See also
///
/// [`uniform_open`] uses a single word on a bounded grid.
/// [`crate::exponential`] transforms fine probabilities into exponential samples.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#uniform_fine>
/// - Status: complete.
pub fn uniform_fine<T: Float, R: RandomSource>(rng: &mut R) -> T {
    let m = T::MANTISSA_DIGITS;
    let cap = T::MIN_EXP.unsigned_abs();
    let mut zeros: u32 = 0;
    loop {
        let w = rng.next_u64();
        if w != 0 {
            zeros += w.leading_zeros();
            break;
        }
        zeros += 64;
        if zeros >= cap {
            break;
        }
    }
    let z = i32::try_from(zeros.min(cap)).unwrap_or(0);
    let t = rng.next_u64() >> (65 - m);
    let sig = (1_u64 << (m - 1)) | t;
    exact_from_u64::<T>(sig).scale_pow2(1 - digits::<T>() - z - 1)
}

/// The high and the low 64 bits of a 128-bit product.
fn halves(m: u128) -> (u64, u64) {
    let hi = u64::try_from(m >> 64).unwrap_or(u64::MAX);
    let lo = u64::try_from(m & u128::from(u64::MAX)).unwrap_or(0);
    (hi, lo)
}

/// Gives you a random whole number from 0 up to, but not including, n. Use it to roll a die or to
/// pick a random position in a list.
///
/// An unbiased random integer in `[0, n)`.
///
/// Method (multiply and reject): `x = rng.next_u64()`, `m = x n` (128 bits); while the low
/// 64 bits of `m` are below `2^64 mod n`, draw a new `x`. The result is the high 64 bits of
/// `m`. Each of the `n` results has the probability `1/n` exactly. At least one word is
/// drawn, also for `n = 1`.
///
/// # Usage
///
/// Use for an unbiased dimensionless index with `1 <= n <= u64::MAX`; the upper
/// bound is exclusive. Use [`shuffle`] to permute a whole slice instead.
/// The source must supply independent uniform words. Even `n = 1` draws a word;
/// `n = 0` is invalid. Avoid reducing a random word modulo `n`, which can bias
/// indices when `n` does not divide the number of possible words.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n"` for `n = 0` (no word is drawn);
/// [`Error::NoConvergence`] after [`BELOW_ROUND_LIMIT`] rejected words.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, uniform_below};
/// struct ThreeQuarters;
/// impl RandomSource for ThreeQuarters {
///     fn next_u64(&mut self) -> u64 {
///         3 << 62
///     }
/// }
/// // 10 * 3/4 = 7.5: the high part is 7.
/// assert_eq!(uniform_below(10, &mut ThreeQuarters), Ok(7));
/// ```
///
/// # How it fits
///
/// [`shuffle`], [`bernoulli_ratio`](crate::bernoulli_ratio), [`alias_sample`](crate::alias_sample),
/// [`choose_sorted`](crate::choose_sorted) and [`reservoir_offer`](crate::reservoir_offer) call it.
/// For a fraction use [`uniform_open`].
///
/// Read more about the method: [rejection
/// sampling](https://en.wikipedia.org/wiki/Rejection_sampling).
///
/// # See also
///
/// [`uniform_open`] returns a floating point value in the open unit interval.
/// [`shuffle`] applies integer draws to permute a slice.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#uniform_below>
/// - Lemire, D. (2019), Fast Random Integer Generation in an Interval, ACM Transactions on Modeling and Computer Simulation, 29(1), pages 1-12, doi:10.1145/3230636 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn uniform_below<R: RandomSource>(n: u64, rng: &mut R) -> Result<u64, Error> {
    if n == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    let (mut hi, mut lo) = halves(u128::from(rng.next_u64()) * u128::from(n));
    if lo < n {
        let t = n.wrapping_neg() % n;
        let mut rounds = 1;
        while lo < t {
            if rounds >= BELOW_ROUND_LIMIT {
                return Err(Error::NoConvergence {
                    reason: "uniform_below: every word was rejected",
                });
            }
            (hi, lo) = halves(u128::from(rng.next_u64()) * u128::from(n));
            rounds += 1;
        }
    }
    Ok(hi)
}

/// Puts the items of a list in a random order. Use it to deal cards or to mix test data.
///
/// A uniform random permutation of `items` in place (Fisher and Yates).
///
/// Method: for `i` from `len - 1` down to 1: `j = uniform_below(i + 1)`, swap items `i` and
/// `j`. So `len - 1` values are drawn (none for a length below 2). Each of the `len!` orders
/// has the same probability.
///
/// # Usage
///
/// Use to permute a caller's slice uniformly in place; values may have any units.
/// Use [`crate::choose_sorted`] to select indices without replacement instead.
/// Empty and single-item slices are valid and draw nothing; the length must fit
/// in `u64`. Preserve a copy yourself if the original order is needed.
/// The source must supply independent uniform words for an unbiased permutation.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `items` if its length cannot fit in `u64`.
/// [`Error::NoConvergence`] if [`uniform_below`] rejects [`BELOW_ROUND_LIMIT`]
/// words for any draw; the items may then be partly shuffled.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, shuffle};
/// struct Half;
/// impl RandomSource for Half {
///     fn next_u64(&mut self) -> u64 {
///         1 << 63
///     }
/// }
/// // i = 2: j = 1 (3 * 1/2 = 1.5); i = 1: j = 1 (2 * 1/2 = 1).
/// let mut v = [1, 2, 3];
/// shuffle(&mut v, &mut Half).unwrap();
/// assert_eq!(v, [1, 3, 2]);
/// ```
///
/// # How it fits
///
/// It calls [`uniform_below`]. To pick a few items and not mix the whole list use
/// [`choose_sorted`](crate::choose_sorted). [`latin_hypercube`](crate::latin_hypercube) calls it
/// for each dimension.
///
/// Read more about the method: [permutation](https://en.wikipedia.org/wiki/Permutation).
///
/// # See also
///
/// [`uniform_below`] draws one unbiased index.
/// [`crate::choose_sorted`] selects a sorted subset of population indices.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/uniform.md#shuffle>
/// - Durstenfeld, R. (1964), Algorithm 235: Random permutation, Communications of the ACM, 7(7), pages 420, doi:10.1145/364520.364540 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn shuffle<V, R: RandomSource>(items: &mut [V], rng: &mut R) -> Result<(), Error> {
    for i in (1..items.len()).rev() {
        let bound = u64::try_from(i + 1).map_err(|_| invalid("items", "too long"))?;
        let j = usize::try_from(uniform_below(bound, rng)?).unwrap_or(0);
        items.swap(i, j);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/uniform.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{Error, RandomSource, exact_from_u64, shuffle, uniform_below, uniform_fine};

    struct Const(u64);
    impl RandomSource for Const {
        fn next_u64(&mut self) -> u64 {
            self.0
        }
    }

    #[test]
    fn exact_conversion() {
        assert_eq!(
            exact_from_u64::<f64>((1 << 53) - 1).to_bits(),
            9_007_199_254_740_991_f64.to_bits()
        );
        assert_eq!(
            exact_from_u64::<f32>((1 << 24) - 1).to_bits(),
            16_777_215_f32.to_bits()
        );
    }

    #[test]
    fn a_zero_source_ends() {
        let v: f64 = uniform_fine(&mut Const(0));
        assert_eq!(v.to_bits(), f64::MIN_POSITIVE.to_bits());
        let w: f32 = uniform_fine(&mut Const(0));
        assert_eq!(w.to_bits(), f32::MIN_POSITIVE.to_bits());
        assert!(matches!(
            uniform_below(3, &mut Const(0)),
            Err(Error::NoConvergence { .. })
        ));
        assert_eq!(uniform_below(1, &mut Const(0)), Ok(0));
        let mut v = [0_u8; 1];
        assert_eq!(shuffle(&mut v, &mut Const(0)), Ok(()));
    }
}
