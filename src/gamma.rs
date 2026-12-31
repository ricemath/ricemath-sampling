//! Gamma samples (Marsaglia and Tsang) and the samplers built on them: beta, chi-squared,
//! Student t, Dirichlet and Fisher F.
//!
//! [`gamma`] is `scale * G(shape)`. [`beta`] is `X / (X + Y)` with `X` drawn first.
//! [`chi_squared`] is `2 G(k / 2)`. [`student_t`] draws a normal `Z` first, then
//! `Z / sqrt(2 G(nu / 2) / nu)`. The order of the draws is the order in [`gamma`]: a
//! fixture replays it word for word. [`dirichlet`] draws `G(alpha_i)` in index order and
//! divides by the sum. [`fisher_f`] draws the chi-squared of `d1` first.

use crate::error::invalid;
use crate::normal::{ROUND_LIMIT, standard_normal};
use crate::uniform::{RandomSource, uniform_fine};
use crate::{Error, Float};

fn positive<T: Float>(value: T, name: &'static str) -> Result<(), Error> {
    if !value.is_finite() || value <= T::ZERO {
        return Err(invalid(name, "must be finite and positive"));
    }
    Ok(())
}

fn finite_value<T: Float>(value: T, reason: &'static str) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NoValue { reason })
    }
}

/// True for `+0` and `-0` (also for NaN, which is not a finite sample either).
fn sum_is_zero<T: Float>(value: T) -> bool {
    matches!(
        value.partial_cmp(&T::ZERO),
        Some(core::cmp::Ordering::Equal) | None
    )
}

/// `G(alpha)`: gamma with shape `alpha` and scale 1.
///
/// `alpha < 1`: `G(alpha + 1)` first, then `uniform_fine`, then
/// `g * exp(ln(u) / alpha)`. Otherwise Marsaglia and Tsang, at most [`ROUND_LIMIT`]
/// rounds. Associations match the fixture replay.
fn unit_gamma<T: Float, R: RandomSource>(alpha: T, rng: &mut R) -> Result<T, Error> {
    if alpha < T::ONE {
        let g = unit_gamma(alpha + T::ONE, rng)?;
        let lu = uniform_fine::<T, R>(rng).ln();
        return Ok(g * (lu / alpha).exp());
    }
    let d = alpha - T::ONE / T::from_u32(3);
    let c = T::ONE / (T::from_u32(9) * d).sqrt();
    for _ in 0..ROUND_LIMIT {
        let z = standard_normal::<T, R>(rng)?;
        let w = T::ONE + c * z;
        if w > T::ZERO {
            let v = (w * w) * w;
            let u = uniform_fine::<T, R>(rng);
            let rhs = (((T::HALF * z) * z + d) - d * v) + d * v.ln();
            if u.ln() < rhs {
                return Ok(d * v);
            }
        }
    }
    Err(Error::NoConvergence {
        reason: "gamma rejected every round",
    })
}

/// Gives you a random waiting time until several events have happened. Use it for the total time of
/// a few steps.
///
/// Gamma sample of `shape` and `scale`: `scale * G(shape)`.
///
/// `G` is Marsaglia and Tsang. For `shape >= 1`, `d = shape - 1/3` (`1/3` is
/// [`Float::ONE`]` / `[`Float::from_u32`]`(3)`) and `c = 1 / sqrt(9 d)`. Each round
/// draws `z` from [`standard_normal`] and sets `v = 1 + c z`. When `0 < v` is false
/// the round draws nothing more. Otherwise `v` becomes `(v * v) * v`, `u` comes from
/// [`uniform_fine`], and the round returns `d * v` when
/// `ln(u) < (((1/2) * z) * z + d - d * v) + d * ln(v)`. For `shape < 1`, `G(shape + 1)`
/// is drawn first and multiplied by `exp(ln(u) / shape)` with a new [`uniform_fine`].
/// At most [`ROUND_LIMIT`] rounds.
///
/// `shape` and `scale` must be finite and `> 0`, checked in that order before any draw.
/// A shape below about `0.01` can underflow to `0` or a subnormal, because
/// `exp(ln(u) / shape)` underflows; that finite value is returned. The normal factor
/// reaches about 41 in `f64` and about 17 in `f32`. Overflow is not a sample.
///
/// # Usage
///
/// Use it for a positive quantity with a `shape` and a `scale`, both finite and `> 0`.
/// `scale` has the unit of the result; the mean is `shape * scale`. For `shape = 1` with a
/// rate, use [`crate::exponential`]; for degrees of freedom use [`chi_squared`]. Prefer
/// `f64` for far tails (the normal factor stops at about 17 in `f32`).
/// Common mistakes: passing a rate (`1 / scale`) as `scale`; a shape below about 0.01 can give 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"shape"` or `"scale"` when an input check fails (no word
/// is drawn). [`Error::NoConvergence`] after [`ROUND_LIMIT`] rejected rounds, or from
/// [`standard_normal`]. [`Error::NoValue`] when `scale * G(shape)` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, gamma};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let y = gamma::<f64, _>(1.0, 1.0, &mut Zero).unwrap();
/// assert_eq!(y.to_bits(), (1.0_f64 - 1.0 / 3.0).to_bits());
/// ```
///
/// # How it fits
///
/// [`exponential`](crate::exponential) is the case of shape 1. [`beta`], [`chi_squared`] and
/// [`student_t`] are built on it. It calls [`standard_normal`].
///
/// Read more about the method: [rejection
/// sampling](https://en.wikipedia.org/wiki/Rejection_sampling).
///
/// # See also
///
/// - [`chi_squared`]: the gamma with shape `k / 2` and scale 2.
/// - [`beta`]: a ratio built from two gamma samples.
/// - [`crate::exponential`]: shape 1, given by a rate.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#gamma>
/// - Marsaglia, G., Tsang, W. W. (2000), A simple method for generating gamma variables, ACM Transactions on Mathematical Software, 26(3), pages 363-372, doi:10.1145/358407.358414 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn gamma<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error> {
    positive(shape, "shape")?;
    positive(scale, "scale")?;
    let g = unit_gamma(shape, rng)?;
    finite_value(scale * g, "gamma result is not finite")
}

/// Gives you a random fraction between 0 and 1. Use it to model a unknown rate, such as a click
/// rate, with a prior belief.
///
/// Beta sample: `X / (X + Y)` with independent standard gammas `X = G(a)` and `Y = G(b)`.
///
/// `X` is drawn first, then `Y`. `a` and `b` must be finite and `> 0`, checked in that
/// order before any draw. A finite sample lies in `[0, 1]`. A shape below about `0.01`
/// can underflow that gamma to `0`, so the ratio can be `0` or `1`. The factors reach
/// the gamma tails (a normal of about 41 in `f64` and about 17 in `f32`).
///
/// # Usage
///
/// Use it for an unknown fraction or probability: the result is in `[0, 1]`, with mean
/// `a / (a + b)`. `a` and `b` are shapes without unit, finite and `> 0`. For an unbounded
/// positive quantity use [`gamma`]. Prefer `f64` for far tails.
/// Common mistakes: swapping `a` and `b` (the result mirrors to `1 - x`), or expecting
/// values strictly inside `(0, 1)` for shapes below about 0.01.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a"` or `"b"` when an input check fails (no word is drawn).
/// [`Error::NoValue`] when `X + Y` is 0 or the ratio is not finite.
/// [`Error::NoConvergence`] from the gamma loop or [`standard_normal`].
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, beta};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let y = beta::<f64, _>(2.0, 5.0, &mut Zero).unwrap();
/// let x = 2.0_f64 - 1.0 / 3.0;
/// let z = 5.0 - 1.0 / 3.0;
/// assert_eq!(y.to_bits(), (x / (x + z)).to_bits());
/// ```
///
/// # How it fits
///
/// It calls [`gamma`] twice. [`bernoulli`](fn@crate::bernoulli) can use the result as the chance of
/// a yes.
///
/// Read more about the method: [beta
/// distribution](https://en.wikipedia.org/wiki/Beta_distribution).
///
/// # See also
///
/// - [`gamma`]: the two samples that make the ratio.
/// - [`crate::bernoulli::binomial`]: counts of successes; it uses beta splits.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#beta>
/// - Status: complete.
pub fn beta<T: Float, R: RandomSource>(a: T, b: T, rng: &mut R) -> Result<T, Error> {
    positive(a, "a")?;
    positive(b, "b")?;
    let x = unit_gamma(a, rng)?;
    let y = unit_gamma(b, rng)?;
    let sum = x + y;
    if sum_is_zero(sum) {
        return Err(Error::NoValue {
            reason: "beta sum is zero",
        });
    }
    finite_value(x / sum, "beta result is not finite")
}

/// Gives you a random number that behaves like a sum of squared bell-curve numbers. Use it to test
/// how large a spread is.
///
/// Chi-squared sample with `k` degrees of freedom: `2 G(k / 2)`.
///
/// `k` must be finite and `> 0`, checked before any draw. A finite sample is `>= 0`.
/// A very small `k` can underflow to `0`. The tail is the gamma tail: the normal
/// factor reaches about 41 in `f64` and about 17 in `f32`, and overflow is not a
/// sample.
///
/// # Usage
///
/// Use it for a sum of squares of standard normal values, such as a scaled sample variance.
/// `degrees_of_freedom` is finite and `> 0` and need not be an integer; it is the mean of
/// the result. For another scale use [`gamma`]; for a mean divided by
/// an estimated spread use [`student_t`]. Prefer `f64` for far tails.
/// Common mistake: passing the sample size `n` where `n - 1` degrees of freedom are meant.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"degrees_of_freedom"` when `k` is not finite and `> 0`
/// (no word is drawn). [`Error::NoConvergence`] from the gamma loop or
/// [`standard_normal`]. [`Error::NoValue`] when `2 G(k / 2)` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, chi_squared};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let y = chi_squared::<f64, _>(2.0, &mut Zero).unwrap();
/// assert_eq!(y.to_bits(), (2.0_f64 * (1.0 - 1.0 / 3.0)).to_bits());
/// ```
///
/// # How it fits
///
/// It is a special case of [`gamma`]. [`student_t`] uses it. The values to square come from
/// [`standard_normal`].
///
/// Read more about the method: [chi-squared
/// distribution](https://en.wikipedia.org/wiki/Chi-squared_distribution).
///
/// # See also
///
/// - [`gamma`]: the general form with any scale.
/// - [`student_t`]: uses this quantity in its denominator.
/// - [`crate::standard_normal`]: the values whose squares add up to it.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#chi_squared>
/// - Status: complete.
pub fn chi_squared<T: Float, R: RandomSource>(
    degrees_of_freedom: T,
    rng: &mut R,
) -> Result<T, Error> {
    positive(degrees_of_freedom, "degrees_of_freedom")?;
    let g = unit_gamma(T::HALF * degrees_of_freedom, rng)?;
    finite_value(T::TWO * g, "chi_squared result is not finite")
}

/// Gives you a random number from the t shape, a bell curve with heavy tails. Use it for small
/// samples or for noise with outliers.
///
/// Student t sample with `nu` degrees of freedom: `Z / sqrt(V / nu)`, `V = 2 G(nu / 2)`.
///
/// `Z` is drawn from [`standard_normal`] first, then `V`. `nu` must be finite and
/// `> 0`, checked before any draw. For `nu > 1` the mean is 0. `Z` reaches about 41
/// in `f64` and about 17 in `f32`; a small `V` makes a heavier tail. The quotient is
/// the returned sample when it is finite.
///
/// # Usage
///
/// Use it for a standardized mean with an estimated spread, or for noise with heavier tails
/// than the normal. `degrees_of_freedom` is finite and `> 0`. The result is centered at 0 with
/// no unit: shift and scale it yourself. For a known spread use [`crate::normal()`]; for the
/// heaviest form (1 degree of freedom) see [`crate::cauchy`]. Prefer `f64` for far tails.
/// Common mistake: expecting a mean when `degrees_of_freedom <= 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"degrees_of_freedom"` when `nu` is not finite and `> 0`
/// (no word is drawn). [`Error::NoConvergence`] from [`standard_normal`] or the gamma
/// loop. [`Error::NoValue`] when the quotient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, student_t};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let y = student_t::<f64, _>(5.0, &mut Zero).unwrap();
/// assert_eq!(y.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// It calls [`standard_normal`] and the same gamma draw as [`chi_squared`].
/// [`cauchy`](crate::cauchy) gives the 1-degree case by inversion.
///
/// Read more about the method: [Student's
/// t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution).
///
/// # See also
///
/// - [`crate::standard_normal`]: the numerator, and the limit for large degrees of freedom.
/// - [`chi_squared`]: the quantity in the denominator.
/// - [`crate::cauchy`]: the 1-degree-of-freedom shape, by inversion.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#student_t>
/// - Status: complete.
pub fn student_t<T: Float, R: RandomSource>(
    degrees_of_freedom: T,
    rng: &mut R,
) -> Result<T, Error> {
    positive(degrees_of_freedom, "degrees_of_freedom")?;
    let z = standard_normal::<T, R>(rng)?;
    let v = T::TWO * unit_gamma(T::HALF * degrees_of_freedom, rng)?;
    finite_value(
        z / (v / degrees_of_freedom).sqrt(),
        "student_t result is not finite",
    )
}

/// Dirichlet sample: draw `g_i = gamma(alpha[i], 1)` in index order and divide by their sum.
/// Components lie in `[0, 1]`, sum to 1 up to rounding, and can underflow to zero.
/// Check nonempty `alpha`, finite positive components, then matching `out` length before draws.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: gamma-ratio construction (`spec/dirichlet.yaml`) (`read: none`, locator `missing`).
///
/// # Usage
/// Use it to draw a random split into proportions, one per entry of `alpha`.
/// `out` has the same length as `alpha`. For two parts use [`beta`].
/// Common mistake: a zero entry in `alpha`; every entry must be above zero.
/// # Errors
/// [`Error::InvalidInput`] names `alpha` or `out`; no draw or output change occurs.
/// [`Error::NoValue`] for a zero/nonfinite sum or nonfinite gamma; [`Error::NoConvergence`]
/// from gamma or normal rejection. After a draw error, `out` holds no sample.
/// # Examples
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Zero;
/// impl RandomSource for Zero { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut out = [0.0_f64; 2];
/// ricemath_sampling::gamma::dirichlet(&[2.0, 2.0], &mut out, &mut Zero).unwrap();
/// assert_eq!(out, [0.5, 0.5]);
/// ```
/// # See also
/// - [`beta`]: the two-part case.
/// - [`gamma`]: the draw behind each component.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#dirichlet>
/// - Status: complete.
pub fn dirichlet<T: Float, R: RandomSource>(
    alpha: &[T],
    out: &mut [T],
    rng: &mut R,
) -> Result<(), Error> {
    if alpha.is_empty() {
        return Err(invalid("alpha", "must not be empty"));
    }
    for &a in alpha {
        positive(a, "alpha")?;
    }
    if out.len() != alpha.len() {
        return Err(invalid("out", "must have the length of alpha"));
    }
    let mut sum = T::ZERO;
    for (slot, &a) in out.iter_mut().zip(alpha) {
        *slot = gamma(a, T::ONE, rng)?;
        sum = sum + *slot;
    }
    if sum_is_zero(sum) || !sum.is_finite() {
        return Err(Error::NoValue {
            reason: "dirichlet sum is zero or not finite",
        });
    }
    for slot in out {
        *slot = *slot / sum;
    }
    Ok(())
}
/// Fisher F sample: `(chi_squared(d1) / d1) / (chi_squared(d2) / d2)`.
/// The chi-squared of `d1` is drawn first. `d1` and `d2` must be finite and `> 0`,
/// checked in that order before any draw. A finite sample is `>= 0`.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: gamma-ratio construction (`spec/dirichlet.yaml`) (`read: none`, locator `missing`).
///
/// # Usage
/// Use it to draw a ratio of two scaled variances; `d1` and `d2` are the degrees of freedom.
/// Common mistake: swapping `d1` and `d2`, which inverts the shape.
/// # Errors
/// [`Error::InvalidInput`] `"d1"` or `"d2"` when an input check fails (no word is drawn).
/// [`Error::NoValue`] when a chi-squared or the quotient is not finite.
/// [`Error::NoConvergence`] from the gamma loop or [`standard_normal`].
/// # Examples
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Zero;
/// impl RandomSource for Zero { fn next_u64(&mut self) -> u64 { 0 } }
/// let y = ricemath_sampling::gamma::fisher_f::<f64, _>(4.0, 4.0, &mut Zero).unwrap();
/// assert_eq!(y.to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// - [`chi_squared`]: the draw behind each part.
/// - [`beta`]: a related ratio of gamma draws.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/gamma.md#fisher_f>
/// - Status: complete.
pub fn fisher_f<T: Float, R: RandomSource>(d1: T, d2: T, rng: &mut R) -> Result<T, Error> {
    positive(d1, "d1")?;
    positive(d2, "d2")?;
    let x = chi_squared(d1, rng)?;
    let y = chi_squared(d2, rng)?;
    finite_value((x / d1) / (y / d2), "fisher_f result is not finite")
}

#[rustfmt::skip]
#[path = "generated/gamma.rs"]
mod forms;
pub use forms::*;
