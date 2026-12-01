//! Exact Bernoulli trials and geometric samples.
//!
//! [`bernoulli`] decides `U < p` by comparing the binary digits of a uniform real number
//! `U` with the binary digits of `p`, one 64-bit word at a time, so the probability is the
//! float `p` exactly. [`bernoulli_ratio`] is the same trial for a ratio of integers.
//! [`geometric`] is the number of failures before the first success, by inversion.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uniform::{RandomSource, uniform_below, uniform_fine};

/// Word `index` of `sig * 2^(-frac_bits)`: the 64 digits that start at place `64 * index`.
///
/// The shift is done in `u128`. A shift of 64 or more leaves this word as 0 (every bit of
/// `sig` has moved past it).
fn probability_word(sig: u64, frac_bits: i32, index: i32) -> u64 {
    let covered = index.saturating_add(1).saturating_mul(64);
    let shift_left = covered >= frac_bits;
    let shift = if shift_left {
        covered.saturating_sub(frac_bits)
    } else {
        frac_bits.saturating_sub(covered)
    };
    let places = u32::try_from(shift).unwrap_or(64);
    if places >= 64 {
        return 0;
    }
    let wide = u128::from(sig);
    let moved = if shift_left {
        wide << places
    } else {
        wide >> places
    };
    u64::try_from(moved & u128::from(u64::MAX)).unwrap_or(0)
}

/// An exact Bernoulli trial: `true` with probability `p`.
///
/// The words of `rng` are the binary digits of a uniform real number `U` (word `j` holds
/// digits `64 j + 1` to `64 j + 64` after the binary point). `(sig, exp) = p.decompose()`
/// gives `p = sig * 2^exp`. Word `j` of `p` is `floor(p * 2^(64 (j + 1))) mod 2^64`, a
/// shift of `sig` in `u128`. The first word that differs decides the trial (`word < digits`
/// is `true`). When the words match and every remaining digit of `p` is 0, the trial is
/// `false` (`U` is not below `p`). So `P(true) = p` exactly. On average fewer than 1.1
/// words are drawn.
///
/// `p >= 1` is `true` and `p <= 0` is `false`. Neither draws a word.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"` when `p` is not finite or not in `[0, 1]`. No word is drawn.
///
/// # Example
///
/// ```
/// use ricemath_sampling::bernoulli::bernoulli;
/// use ricemath_sampling::uniform::RandomSource;
///
/// struct Word(u64);
/// impl RandomSource for Word {
///     fn next_u64(&mut self) -> u64 {
///         self.0
///     }
/// }
/// struct NoDraw;
/// impl RandomSource for NoDraw {
///     fn next_u64(&mut self) -> u64 {
///         panic!("no word is drawn");
///     }
/// }
/// // 0.5 is the bit `2^-1`, so its first word is `1 << 63`.
/// assert_eq!(bernoulli(0.5_f64, &mut Word(0)), Ok(true));
/// assert_eq!(bernoulli(0.0_f64, &mut NoDraw), Ok(false));
/// assert_eq!(bernoulli(1.0_f64, &mut NoDraw), Ok(true));
/// ```
pub fn bernoulli<T: Float, R: RandomSource>(p: T, rng: &mut R) -> Result<bool, Error> {
    if !p.is_finite() || p < T::ZERO || p > T::ONE {
        return Err(invalid("p", "must be finite and in [0, 1]"));
    }
    if p >= T::ONE {
        return Ok(true);
    }
    if p <= T::ZERO {
        return Ok(false);
    }
    let (sig, exp) = p.decompose();
    let frac_bits = exp.checked_neg().unwrap_or(0);
    let mut index = 0_i32;
    loop {
        let word = rng.next_u64();
        let digits = probability_word(sig, frac_bits, index);
        if word != digits {
            return Ok(word < digits);
        }
        let covered = index.saturating_add(1).saturating_mul(64);
        if covered >= frac_bits {
            return Ok(false);
        }
        index = index.saturating_add(1);
    }
}

/// An exact Bernoulli trial of the ratio `numerator / denominator`.
///
/// The result is `uniform_below(denominator) < numerator`. Every integer from `0` to
/// `denominator - 1` is equally likely, so the probability is the ratio exactly. One word
/// is drawn for every accepted input, also when `numerator` is `0` or `denominator`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"denominator"` when `denominator` is `0`, and `"numerator"` when
/// `numerator` is above `denominator`. No word is drawn for either error.
/// [`Error::NoConvergence`] when [`uniform_below`] rejects its round limit of words.
///
/// # Example
///
/// ```
/// use ricemath_sampling::bernoulli::bernoulli_ratio;
/// use ricemath_sampling::uniform::RandomSource;
///
/// struct Once(u32);
/// impl RandomSource for Once {
///     fn next_u64(&mut self) -> u64 {
///         self.0 += 1;
///         0
///     }
/// }
/// let mut rng = Once(0);
/// assert_eq!(bernoulli_ratio(4, 4, &mut rng), Ok(true));
/// assert_eq!(rng.0, 1);
/// assert_eq!(bernoulli_ratio(0, 4, &mut rng), Ok(false));
/// assert_eq!(rng.0, 2);
/// ```
pub fn bernoulli_ratio<R: RandomSource>(
    numerator: u64,
    denominator: u64,
    rng: &mut R,
) -> Result<bool, Error> {
    if denominator == 0 {
        return Err(invalid("denominator", "must be at least 1"));
    }
    if numerator > denominator {
        return Err(invalid("numerator", "must be at most the denominator"));
    }
    Ok(uniform_below(denominator, rng)? < numerator)
}

/// The number of failures before the first success of trials with success probability `p`.
///
/// `p >= 1` is `0` and draws no word. Otherwise `U` is [`uniform_fine`] and the result is
/// `floor(ln(U) / ln(1 - p))`, computed as `u.ln() / (-p).ln_1p()` and
/// [`Float::floor_to_u64`]. The mean is `(1 - p) / p`. The largest finite sample is about
/// `708.4 / -ln(1 - p)` in `f64` and about `87.3 / -ln(1 - p)` in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"` when `p` is not finite or not in `(0, 1]`. No word is drawn.
/// [`Error::NoValue`] when the floor is not an integer below `2^64` (a very small `p`).
///
/// # Example
///
/// ```
/// use ricemath_sampling::bernoulli::geometric;
/// use ricemath_sampling::uniform::RandomSource;
///
/// struct NoDraw;
/// impl RandomSource for NoDraw {
///     fn next_u64(&mut self) -> u64 {
///         panic!("geometric(1) draws no word");
///     }
/// }
/// assert_eq!(geometric(1.0_f64, &mut NoDraw), Ok(0));
/// ```
pub fn geometric<T: Float, R: RandomSource>(p: T, rng: &mut R) -> Result<u64, Error> {
    if !p.is_finite() || p <= T::ZERO || p > T::ONE {
        return Err(invalid("p", "must be finite and in (0, 1]"));
    }
    if p >= T::ONE {
        return Ok(0);
    }
    let u = uniform_fine::<T, R>(rng);
    let failures = u.ln() / (-p).ln_1p();
    failures.floor_to_u64().ok_or(Error::NoValue {
        reason: "geometric: the value is not below 2^64",
    })
}
