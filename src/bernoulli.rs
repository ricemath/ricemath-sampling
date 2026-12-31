//! Exact Bernoulli trials and geometric samples.
//!
//! [`bernoulli`] compares the binary digits of a uniform real number with `p`.
//! [`bernoulli_ratio`] is that trial for a ratio of integers. [`geometric`] counts
//! the failures before the first success.
//!
//! Order of the draws (a fixture replays the words in this order): [`bernoulli`] draws one
//! word for each 64 digits it compares, first digits first; [`bernoulli_ratio`] draws one
//! [`uniform_below`] value; [`geometric`] draws one `uniform_fine` value. [`poisson`] draws,
//! in each round, either `uniform_fine` values (exponential arrivals, mean at most 16) or one
//! gamma split, and after the last split one [`binomial`]. [`binomial`] draws one beta split
//! for each halving above 16 trials, then the [`bernoulli`] trials one after another.
//! [`hypergeometric`] draws one [`bernoulli_ratio`] for each item taken, until none or all of
//! the rest are marked, and [`multinomial`] one [`binomial`] for each category in index order.
//! Endpoints draw nothing.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uniform::{RandomSource, exact_from_u64, uniform_below, uniform_fine};

/// Poisson count with finite `mean` in `[0, 2^MANTISSA_DIGITS)`.
///
/// Gamma splits then exponential arrivals; zero draws nothing. Each loop allows 1000 rounds.
///
/// `f32`: `mean` must be below `2^24` (`f64`: `2^53`); the gamma splits and the arrivals are computed in `f32`, with the same order of the draws.
/// Citation: Devroye (1986), Non-Uniform Random Variate Generation (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use it to count events in a fixed interval when `mean` is the expected count.
/// `mean` is finite and at least `0`. For a fixed number of trials use [`binomial`].
/// Common mistake: passing a rate per unit time without multiplying by the interval.
///
/// # Errors
///
/// [`Error::InvalidInput`] before drawing for invalid mean;
/// [`Error::NoConvergence`] at a round limit. Split sampler errors propagate.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{bernoulli::poisson, RandomSource};
/// struct Zero;
/// impl RandomSource for Zero { fn next_u64(&mut self) -> u64 { 0 } }
/// assert_eq!(poisson(0.0_f64, &mut Zero), Ok(0));
/// ```
///
/// # See also
///
/// - [`binomial`]: the count of successes in a fixed number of trials.
/// - [`geometric`]: the number of failures before the first success.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#poisson>
/// - Status: open gap, no source named and no derivation written yet.
pub fn poisson<T: Float, R: RandomSource>(mut mean: T, rng: &mut R) -> Result<u64, Error> {
    let limit = exact_from_u64::<T>(1_u64 << T::MANTISSA_DIGITS);
    if !mean.is_finite() || mean < T::ZERO || mean >= limit {
        return Err(invalid("mean", "must be finite, nonnegative and below 2^M"));
    }
    let mut k = 0;
    for _ in 0..1000 {
        if mean <= T::from_u32(16) {
            if mean <= T::ZERO {
                return Ok(k);
            }
            let mut sum = T::ZERO;
            for _ in 0..1000 {
                sum = sum - uniform_fine::<T, R>(rng).ln();
                if sum > mean {
                    return Ok(k);
                }
                k += 1;
            }
            break;
        }
        let m = ((T::from_u32(7) * mean) / T::from_u32(8))
            .floor_to_u64()
            .unwrap_or(0); // Finite, positive, and below 2^M by the input check.
        let x = crate::gamma::gamma(exact_from_u64::<T>(m), T::ONE, rng)?;
        if x < mean {
            k += m;
            mean = mean - x;
        } else {
            return Ok(k + binomial(m - 1, mean / x, rng)?);
        }
    }
    Err(Error::NoConvergence {
        reason: "Poisson round limit reached",
    })
}

/// Binomial count of `n < 2^MANTISSA_DIGITS` trials with finite `p` in `[0, 1]`.
///
/// Beta splits above 16, then exact [`bernoulli`] trials; endpoints draw nothing.
///
/// `f32`: `n` must be below `2^24` (`f64`: `2^53`); the beta splits are computed in `f32`, and the trials compare `p` exactly in both types.
/// Citation: Devroye (1986), Non-Uniform Random Variate Generation (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use it to count successes in `n` independent trials with success probability `p`.
/// `p` is finite and in `[0, 1]`. For one trial use [`bernoulli`].
/// Common mistake: passing a percentage such as `30.0` instead of `0.3`.
///
/// # Errors
///
/// Invalid inputs give [`Error::InvalidInput`] before any draw; beta errors propagate.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{bernoulli::binomial, RandomSource};
/// struct Zero;
/// impl RandomSource for Zero { fn next_u64(&mut self) -> u64 { 0 } }
/// assert_eq!(binomial(100, 1.0_f64, &mut Zero), Ok(100));
/// ```
///
/// # See also
///
/// - [`bernoulli`]: a single trial.
/// - [`poisson`]: the count of events for a mean rate.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#binomial>
/// - Status: open gap, no source named and no derivation written yet.
pub fn binomial<T: Float, R: RandomSource>(n: u64, p: T, rng: &mut R) -> Result<u64, Error> {
    let (mut n, mut p) = (n, p);
    if n >= (1_u64 << T::MANTISSA_DIGITS) {
        return Err(invalid("n", "must be below 2^MANTISSA_DIGITS"));
    }
    if !p.is_finite() || p < T::ZERO || p > T::ONE {
        return Err(invalid("p", "must be finite and in [0, 1]"));
    }
    let mut k = 0;
    loop {
        if p <= T::ZERO || n == 0 {
            return Ok(k);
        }
        if p >= T::ONE {
            return Ok(k + n);
        }
        if n <= 16 {
            break;
        }
        let a = n / 2 + 1;
        let b = n + 1 - a;
        let x = crate::gamma::beta(exact_from_u64::<T>(a), exact_from_u64::<T>(b), rng)?;
        if x >= p {
            n = a - 1;
            p = p / x;
        } else {
            k += a;
            n = b - 1;
            p = (p - x) / (T::ONE - x);
        }
    }
    for _ in 0..n {
        k += u64::from(bernoulli(p, rng)?);
    }
    Ok(k)
}

/// The 64 digits of `sig * 2^(-frac_bits)` that start at place `64 * index`.
fn probability_word(sig: u64, frac_bits: i32, index: i32) -> u64 {
    let covered = index.saturating_add(1).saturating_mul(64);
    let left = covered >= frac_bits;
    let shift = if left {
        covered.saturating_sub(frac_bits)
    } else {
        frac_bits.saturating_sub(covered)
    };
    let places = u32::try_from(shift).unwrap_or(64);
    if places >= 64 {
        return 0;
    }
    let wide = u128::from(sig);
    let moved = if left { wide << places } else { wide >> places };
    u64::try_from(moved & u128::from(u64::MAX)).unwrap_or(0)
}

/// Gives you true or false, where true has the chance that you set. Use it for a coin flip or for a
/// yes or no event.
///
/// An exact Bernoulli trial: `true` with probability `p`.
///
/// `P(true) = p` exactly. The words of `rng` are the binary digits of a uniform
/// real `U` (word `j` holds digits `64 j + 1` to `64 j + 64` after the binary
/// point). `(sig, exp) = p.decompose()` so `p = sig * 2^exp`. Word `j` of `p` is
/// `floor(p * 2^(64 (j + 1))) mod 2^64`. The first word that differs decides the
/// trial (`word < digits` is `true`). When the words match and no digits of `p`
/// remain, the trial is `false`. On average fewer than 1.1 words are drawn.
/// `p >= 1` is `true` and `p <= 0` is `false`; neither draws a word.
///
/// # Usage
///
/// Use it for one yes/no trial with a float probability `p` in `[0, 1]` (`f32` or `f64`).
/// For a probability known as a ratio of integers use [`bernoulli_ratio`]: a float such as
/// `1.0 / 3.0` is not exactly one third. For the wait until the first success use
/// [`geometric`].
/// Common mistake: passing a percentage (`30.0`) instead of a fraction (`0.3`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"` when `p` is not finite or not in `[0, 1]`.
/// No word is drawn.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, bernoulli};
/// struct Word(u64);
/// impl RandomSource for Word { fn next_u64(&mut self) -> u64 { self.0 } }
/// struct NoDraw;
/// impl RandomSource for NoDraw { fn next_u64(&mut self) -> u64 { panic!("no word") } }
/// assert_eq!(bernoulli(0.5_f64, &mut Word(0)), Ok(true));
/// assert_eq!(bernoulli(0.0_f64, &mut NoDraw), Ok(false));
/// assert_eq!(bernoulli(1.0_f64, &mut NoDraw), Ok(true));
/// assert_eq!(bernoulli(0.3_f64, &mut Word(u64::MAX)), Ok(false));
/// ```
///
/// # How it fits
///
/// [`bernoulli_ratio`] does the same for a chance that is a fraction of whole numbers.
/// [`geometric`] counts the failures before a success.
///
/// Read more about the method: [Bernoulli trial](https://en.wikipedia.org/wiki/Bernoulli_trial).
///
/// # See also
///
/// - [`bernoulli_ratio`]: the same trial for a ratio of integers.
/// - [`geometric`]: the number of failures before the first success.
/// - [`binomial`]: the number of successes in `n` trials.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#bernoulli>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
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

/// Gives you true or false, where the chance is a fraction of two whole numbers. Use it when the
/// chance is exact, such as 3 in 7.
///
/// An exact Bernoulli trial of the ratio `numerator / denominator`.
///
/// The result is `uniform_below(denominator) < numerator`. Every integer from `0`
/// to `denominator - 1` is equally likely, so the probability is the ratio exactly.
/// One word is drawn for every accepted input, also when `numerator` is `0` or
/// equal to `denominator`.
///
/// # Usage
///
/// Use it when the probability is a ratio of counts, such as 1 in 6: the result is exact.
/// `denominator` is at least 1 and `numerator` is in `0..=denominator` (both `u64`).
/// For a float probability use [`bernoulli`]; for a choice among many weights use
/// [`crate::alias_build`] and [`crate::alias_sample`].
/// Common mistake: passing odds (successes to failures) instead of successes to all cases.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"denominator"` when `denominator` is `0`, and
/// `"numerator"` when `numerator` is above `denominator`. No word is drawn for
/// either error. [`Error::NoConvergence`] when [`uniform_below`] rejects its
/// round limit of words.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, bernoulli_ratio};
/// struct Zero;
/// impl RandomSource for Zero { fn next_u64(&mut self) -> u64 { 0 } }
/// assert_eq!(bernoulli_ratio(1, 4, &mut Zero), Ok(true));
/// assert_eq!(bernoulli_ratio(0, 4, &mut Zero), Ok(false));
/// ```
///
/// # How it fits
///
/// [`bernoulli`] takes a float chance. It calls [`uniform_below`]. For many items with unequal
/// weights use [`alias_build`](crate::alias_build).
///
/// Read more about the method: [Bernoulli trial](https://en.wikipedia.org/wiki/Bernoulli_trial).
///
/// # See also
///
/// - [`bernoulli`]: the trial for a float probability.
/// - [`crate::uniform_below`]: the integer draw that this trial compares.
/// - [`crate::alias_sample`]: an exact choice among many integer weights.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#bernoulli_ratio>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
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

/// Gives you the number of failures before the first success. Use it to count how many tries you
/// need.
///
/// Failures before the first success of trials with success probability `p`.
///
/// The mean is `(1 - p) / p`. `p >= 1` is `0` and draws no word. Otherwise `U` is
/// [`uniform_fine`] and the result is `floor(ln(U) / ln(1 - p))`, computed as
/// `u.ln() / (-p).ln_1p()` and [`Float::floor_to_u64`]. The largest finite sample
/// is about `708.4 / -ln(1 - p)` in `f64` and about `87.3 / -ln(1 - p)` in `f32`.
///
/// # Usage
///
/// Use it to count the failures before the first success (the result starts at 0, so add 1
/// for the number of trials). `p` is a probability in `(0, 1]`; `p = 0` is an error.
/// For one trial use [`bernoulli`]; for a waiting time in continuous time use
/// [`crate::exponential`]. In `f32` the largest sample is smaller than in `f64` (see above).
/// Common mistake: a very small `p`, which can give [`Error::NoValue`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"` when `p` is not finite or not in `(0, 1]`.
/// No word is drawn. [`Error::NoValue`] when the floor is not an integer below
/// `2^64` (a very small `p`).
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, geometric};
/// struct NoDraw;
/// impl RandomSource for NoDraw { fn next_u64(&mut self) -> u64 { panic!("no word") } }
/// assert_eq!(geometric(1.0_f64, &mut NoDraw), Ok(0));
/// // These words give U = 0.75, and floor(ln(0.75) / ln(0.9)) = 2.
/// struct Top;
/// impl RandomSource for Top { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// assert_eq!(geometric(0.1_f64, &mut Top), Ok(2));
/// ```
///
/// # How it fits
///
/// [`bernoulli`] is one of the trials that it counts. [`exponential`](crate::exponential) is the
/// waiting time in continuous time. It calls [`uniform_fine`].
///
/// Read more about the method: [inverse transform
/// sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling).
///
/// # See also
///
/// - [`bernoulli`]: one of the trials that this function counts.
/// - [`crate::exponential`]: the continuous waiting time.
/// - [`binomial`]: successes in a fixed number of trials.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#geometric>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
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

/// Exact marked count in `draws` items taken without replacement from `population`.
///
/// Complement draws first, then successes, when either exceeds half the population.
/// Use [`bernoulli_ratio`] with remaining counts until none or all are marked; undo
/// in reverse order. Endpoints draw no words; other trials use [`uniform_below`].
/// Time: O(min(draws, population - draws)); storage: O(1).
/// # Usage
/// Sample without replacement; counts must be at most `population < 2^32`.
/// # Errors
/// [`Error::InvalidInput`] names `"successes"`, `"draws"`, then `"population"`
/// when successes exceed population, draws exceed population, or population is
/// at least `2^32`, respectively, before any draw. [`Error::NoConvergence`]
/// propagates if an integer trial reaches its rejection limit.
/// # Examples
/// ```
/// use ricemath_sampling::{bernoulli::hypergeometric, RandomSource};
/// struct NoDraw;
/// impl RandomSource for NoDraw { fn next_u64(&mut self) -> u64 { panic!("no word") } }
/// assert_eq!(hypergeometric(10, 3, 10, &mut NoDraw), Ok(3));
/// ```
/// # See also
/// [`binomial`] counts independent trials with replacement.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#hypergeometric>
/// - Status: open gap, no source named and no derivation written yet.
pub fn hypergeometric<R: RandomSource>(
    population: u64,
    successes: u64,
    draws: u64,
    rng: &mut R,
) -> Result<u64, Error> {
    if successes > population {
        return Err(invalid("successes", "must be at most population"));
    }
    if draws > population {
        return Err(invalid("draws", "must be at most population"));
    }
    if population >= 1 << 32 {
        return Err(invalid("population", "must be below 2^32"));
    }
    let flip_draws = draws > population / 2;
    let flip_marks = successes > population / 2;
    let count = draws.min(population - draws);
    let mut marked = successes.min(population - successes);
    let (mut remaining, mut hits) = (population, 0);
    for index in 0..count {
        if marked == 0 {
            break;
        }
        if marked == remaining {
            hits += count - index;
            break;
        }
        let hit = u64::from(bernoulli_ratio(marked, remaining, rng)?);
        hits += hit;
        marked -= hit;
        remaining -= 1;
    }
    if flip_marks {
        hits = count - hits;
    }
    Ok(if flip_draws { successes - hits } else { hits })
}
/// Multinomial counts in caller storage by conditional [`binomial`] samples.
///
/// `f32`: `n` must be below `2^24` (`f64`: `2^53`); the suffix sums and the binomial splits are computed in `f32`.
/// Citation: none; the binomial chain rule, no source read (`spec/multinomial.yaml`).
///
/// # Usage
/// Recomputes compensated suffix sums without allocation (quadratic time), draws
/// binomials in order, skips zero weights/trials, then stores the remainder.
/// # Errors
/// Checks `n < 2^M`, nonempty finite nonnegative weights with finite positive sum,
/// then matching lengths before draws/writes. Binomial errors pass through and
/// can leave earlier counts written. Here `M` is `T::MANTISSA_DIGITS`.
/// # Examples
/// ```
/// use ricemath_sampling::{bernoulli::multinomial, RandomSource};
/// # struct Source;
/// # impl RandomSource for Source { fn next_u64(&mut self) -> u64 { 42 } }
/// let mut out = [0; 3];
/// multinomial(10, &[0.0_f64, 1.0, 0.0], &mut out, &mut Source)?;
/// # Ok::<(), ricemath_sampling::Error>(())
/// ```
/// # See also
/// [`binomial`] samples each conditional count with `min(weight / suffix_sum, 1)`.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/bernoulli.md#multinomial>
/// - Status: open gap, no source named and no derivation written yet.
pub fn multinomial<T: Float, R: RandomSource>(
    n: u64,
    weights: &[T],
    out: &mut [u64],
    rng: &mut R,
) -> Result<(), Error> {
    if n >= (1_u64 << T::MANTISSA_DIGITS) {
        return Err(invalid("n", "must be below 2^MANTISSA_DIGITS"));
    }
    let total = multinomial_sum(weights);
    if weights.iter().any(|&w| !w.is_finite() || w < T::ZERO)
        || !total.is_finite()
        || total <= T::ZERO
    {
        return Err(invalid(
            "weights",
            "need finite nonnegative weights and positive finite sum",
        ));
    }
    if out.len() != weights.len() {
        return Err(invalid("out", "length must match weights"));
    }
    let mut left = n;
    let mut suffix = weights;
    for slot in out {
        let Some((&weight, tail)) = suffix.split_first() else {
            break;
        };
        *slot = if tail.is_empty() {
            left
        } else if left == 0 || weight <= T::ZERO {
            0
        } else {
            binomial(left, (weight / multinomial_sum(suffix)).min(T::ONE), rng)?
        };
        left -= *slot;
        suffix = tail;
    }
    Ok(())
}
fn multinomial_sum<T: Float>(weights: &[T]) -> T {
    let (mut sum, mut correction) = (T::ZERO, T::ZERO);
    for &weight in weights {
        let adjusted = weight - correction;
        let updated = sum + adjusted;
        correction = (updated - sum) - adjusted;
        sum = updated;
    }
    sum
}

#[rustfmt::skip]
#[path = "generated/bernoulli.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::multinomial_sum;

    // `weight - correction` to `+`: 1 + 2^-53 rounds to 1 and leaves a correction of -2^-53, so
    // the second 2^-53 is added as 2^-52 and the sum is 1 + 2^-52 (exact). Bits are compared.
    #[test]
    fn multinomial_sum_keeps_the_lost_low_bits() {
        let tiny = f64::from_bits(0x3CA0_0000_0000_0000); // 2^-53
        let sum = multinomial_sum(&[1.0_f64, tiny, tiny]);
        assert_eq!(sum.to_bits(), 0x3FF0_0000_0000_0001);
    }
}
