//! Inversion samplers with deep two-sided tails: exponential, Weibull, Gumbel, logistic,
//! Cauchy and Pareto.
//!
//! Replay tests are in `tests/inversion.rs`; the spec is `spec/inversion.yaml`.
//!
//! Signatures (the spec holds input rules, citations and validation routes):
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

use crate::error::invalid;
use crate::uniform::{RandomSource, uniform_fine};
use crate::{Error, Float};

fn positive<T: Float>(value: T, name: &'static str) -> Result<(), Error> {
    if !value.is_finite() || value <= T::ZERO {
        return Err(invalid(name, "must be finite and positive"));
    }
    Ok(())
}

fn location_scale<T: Float>(location: T, scale: T) -> Result<(), Error> {
    if !location.is_finite() {
        return Err(invalid("location", "must be finite"));
    }
    positive(scale, "scale")
}

fn tail<T: Float, R: RandomSource>(rng: &mut R) -> (bool, T) {
    let upper = rng.next_u64() >> 63 != 0;
    (upper, T::HALF * uniform_fine::<T, _>(rng))
}

fn energy<T: Float>(upper: bool, p: T) -> T {
    if upper { -p.ln() } else { -(-p).ln_1p() }
}

fn finite<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NoValue {
            reason: "inversion result is not finite",
        })
    }
}

/// Gives you a random waiting time between events that arrive at a steady average rate. Use it for
/// the time until the next phone call or the next failure.
///
/// Exponential sample: `e / rate`, with `e = -ln_1p(-p)` or `-ln(p)`.
///
/// `rate` must be finite and positive. The unit-rate tail reaches about 709.1
/// for `f64`, 88.0 for `f32`; the lower tail reaches the smallest `p`.
///
/// # Usage
///
/// Use it for the waiting time between events that happen at a constant rate. `rate` is in
/// events per unit of time, finite and `> 0`; the result is in that unit of time. For a rate
/// that changes with age use [`weibull`]; for a whole count of failed trials use
/// [`crate::geometric`]. Prefer `f64` for far tails (`f32` stops at `88.0 / rate`).
/// Common mistake: passing the mean waiting time as `rate` (the mean is `1 / rate`).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] `"rate"` when `rate` is not finite and positive, before
/// drawing; [`Error::NoValue`] if the result is not finite. Finite underflow is returned.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, exponential};
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// // These words pick the upper tail with p = 3/8: x = -ln(p) / rate.
/// let x: f64 = exponential(2.0, &mut Bits).unwrap();
/// assert!((x - -(0.375_f64.ln()) / 2.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`weibull`] with shape 1 is the same pattern. [`gamma`](fn@crate::gamma) with shape 1 is the
/// same pattern too. [`geometric`](crate::geometric) counts whole tries and not continuous time. It
/// draws from [`uniform_fine`].
///
/// Read more about the method: [Poisson
/// process](https://en.wikipedia.org/wiki/Poisson_point_process).
///
/// # See also
///
/// - [`weibull`]: a power of this energy; shape 1 gives the exponential.
/// - [`pareto`]: the exponential of this energy.
/// - [`crate::gamma::gamma`]: the sum of several waiting times.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#exponential>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn exponential<T: Float, R: RandomSource>(rate: T, rng: &mut R) -> Result<T, Error> {
    positive(rate, "rate")?;
    let (upper, p) = tail::<T, _>(rng);
    finite(energy(upper, p) / rate)
}

/// Gives you a random lifetime of a part that wears out or fails early. Use it to model how long a
/// machine part lasts.
///
/// Weibull sample: `scale * e.powf(1 / shape)` for exponential energy `e`.
///
/// `shape` and `scale` must be finite and positive. Both tails use `p` down
/// to `2^-1023` (`f64`) or `2^-127` (`f32`), transformed by the power.
///
/// # Usage
///
/// Use it for a lifetime whose failure rate rises (`shape > 1`) or falls (`shape < 1`) with
/// age. `shape` has no unit; `scale` has the unit of the result; both are finite and `> 0`.
/// For a constant rate use [`exponential`]; for the largest of many values see [`gumbel`].
/// Prefer `f64` for far tails or a small `shape`.
/// Common mistakes: swapping `shape` and `scale`; passing a rate as `scale`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] `"shape"` or `"scale"` when that input is not finite and
/// positive, before drawing; [`Error::NoValue`] if the result is not finite.
/// Finite underflow is returned.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, weibull};
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// // The upper tail with p = 3/8: x = scale * (-ln(p))^(1 / shape).
/// let x: f64 = weibull(2.0, 3.0, &mut Bits).unwrap();
/// assert!((x - 3.0 * (-(0.375_f64.ln())).sqrt()).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`exponential`] is the case of shape 1. [`gumbel`] is the mirrored pattern of the logarithm.
/// [`pareto`] is a positive pattern with a heavier tail.
///
/// Read more about the method: [inverse transform
/// sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling).
///
/// # See also
///
/// - [`exponential`]: the case `shape = 1`, given by a rate.
/// - [`gumbel`]: the distribution of the logarithm, mirrored.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#weibull>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn weibull<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error> {
    positive(shape, "shape")?;
    positive(scale, "scale")?;
    let (upper, p) = tail::<T, _>(rng);
    finite(scale * energy(upper, p).powf(T::ONE / shape))
}

/// Gives you a random value for the largest of many things, such as the highest flood in a year.
/// Use it to model extremes.
///
/// Gumbel sample: `location - scale * ln(g)`, using the opposite-tail energy.
///
/// `location` must be finite; `scale` finite and positive. Both tails use `p`
/// down to `2^-1023` (`f64`) or `2^-127` (`f32`) through nested logarithms.
///
/// # Usage
///
/// Use it for the largest value of many (a yearly flood peak); for a smallest value, negate
/// the location and the result. `location` (the mode) and `scale` have the unit of the
/// result; `location` is finite, `scale` finite and `> 0`. For symmetric tails use
/// [`logistic`]. Prefer `f64` for far tails (see the `f32` limit above).
/// Common mistake: passing the mean and standard deviation as `location` and `scale`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] `"location"` when it is not finite, or `"scale"` when it
/// is not finite and positive, before drawing; [`Error::NoValue`] if the result is not
/// finite. Finite underflow is returned.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, gumbel};
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// // The upper tail with p = 3/8: x = location - scale * ln(-ln(1 - p)).
/// let x: f64 = gumbel(10.0, 2.0, &mut Bits).unwrap();
/// assert!((x - (10.0 - 2.0 * (-(0.625_f64.ln())).ln())).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`weibull`] is the lifetime form. [`logistic`] has the same two inputs but symmetric tails.
///
/// Read more about the method: [extreme value
/// theory](https://en.wikipedia.org/wiki/Extreme_value_theory).
///
/// # See also
///
/// - [`weibull`]: the lifetime form; its logarithm is a mirrored Gumbel.
/// - [`logistic`]: symmetric, with the same two parameters.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#gumbel>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn gumbel<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error> {
    location_scale(location, scale)?;
    let (upper, p) = tail::<T, _>(rng);
    let g = energy(!upper, p);
    finite(location - scale * g.ln())
}

/// Gives you a random value with a bell shape that has longer tails than the normal bell. Use it
/// for noise with some far values.
///
/// Logistic sample: `location +/- scale * (ln(p) - ln_1p(-p))`.
///
/// `location` must be finite; `scale` finite and positive. Each unit-scale
/// tail reaches about 709.1 (`f64`) or 88.0 (`f32`) from the location.
///
/// # Usage
///
/// Use it for a symmetric bell shape with heavier tails than [`crate::normal()`].
/// `location` (the median) and `scale` have the unit of the result; `location` is finite,
/// `scale` finite and `> 0`. For much heavier tails use [`cauchy`]. Prefer `f64` for far
/// tails (an `f32` tail stops at 88.0 scales).
/// Common mistake: passing a standard deviation as `scale`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] `"location"` when it is not finite, or `"scale"` when it
/// is not finite and positive, before drawing; [`Error::NoValue`] if the result is not
/// finite. Finite underflow is returned.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, logistic};
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// // The upper tail with p = 3/8: x = location - scale * ln(p / (1 - p)).
/// let x: f64 = logistic(10.0, 2.0, &mut Bits).unwrap();
/// assert!((x - (10.0 - 2.0 * 0.6_f64.ln())).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`normal`](fn@crate::normal) has lighter tails. [`cauchy`] has much heavier tails. [`gumbel`]
/// leans to one side.
///
/// Read more about the method: [inverse transform
/// sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling).
///
/// # See also
///
/// - [`crate::normal()`]: lighter tails, set by mean and standard deviation.
/// - [`cauchy`]: heavier tails, with no mean.
/// - [`gumbel`]: one-sided skew, for largest values.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#logistic>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn logistic<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error> {
    location_scale(location, scale)?;
    let (upper, p) = tail::<T, _>(rng);
    let d = p.ln() - (-p).ln_1p();
    finite(if upper {
        location - scale * d
    } else {
        location + scale * d
    })
}

/// Gives you random values that are often near the centre but sometimes very far from it. Use it to
/// test code against wild outliers.
///
/// Cauchy sample: `location +/- scale / tan(PI * p)`.
///
/// `location` must be finite; `scale` finite and positive. Both tails use `p`
/// down to `2^-1023` (`f64`) or `2^-127` (`f32`) through the cotangent.
///
/// # Usage
///
/// Use it for very heavy tails, such as the ratio of two independent normal values or a
/// resonance line shape. `location` is the median and `scale` the half width at half height,
/// in the unit of the result; `location` is finite, `scale` finite and `> 0`. For tails with
/// a mean use [`logistic`] or [`crate::student_t`]. Prefer `f64` for far tails.
/// Common mistakes: averaging samples (there is no mean); passing the full width as `scale`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] `"location"` when it is not finite, or `"scale"` when it
/// is not finite and positive, before drawing; [`Error::NoValue`] if the result is not
/// finite. Finite underflow is returned.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, cauchy};
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// // The upper tail with p = 3/8: 1 / tan(3 PI / 8) = sqrt(2) - 1.
/// let x: f64 = cauchy(0.0, 1.0, &mut Bits).unwrap();
/// assert!((x - (2.0_f64.sqrt() - 1.0)).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`student_t`](crate::student_t) with 1 degree of freedom has the same shape. [`logistic`] has
/// much lighter tails with the same two inputs.
///
/// Read more about the method: [inverse transform
/// sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling).
///
/// # See also
///
/// - [`crate::student_t`]: heavy tails with a chosen number of degrees of freedom.
/// - [`logistic`]: much lighter tails, with the same two parameters.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#cauchy>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn cauchy<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error> {
    location_scale(location, scale)?;
    let (upper, p) = tail::<T, _>(rng);
    let c = scale / (T::PI * p).tan();
    finite(if upper { location + c } else { location - c })
}

/// Gives you a random size where small sizes are common and huge sizes are rare. Use it for income,
/// city size or file size.
///
/// Pareto sample: `scale * exp(e / shape)` for exponential energy `e`.
///
/// `shape` and `scale` must be finite and positive. The upper-tail exponent
/// reaches about `709.1 / shape` (`f64`) or `88.0 / shape` (`f32`).
///
/// # Usage
///
/// Use it for sizes with a power-law tail above a minimum (file sizes, claim amounts).
/// `scale` is that minimum, in the unit of the result; `shape` is the tail index without
/// unit; both are finite and `> 0`. For a lighter tail use [`exponential`] or [`weibull`].
/// Prefer `f64`: a small `shape` overflows sooner in `f32`.
/// Common mistakes: expecting values from 0 (they start at `scale`); a tiny `shape`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] `"shape"` or `"scale"` when that input is not finite and
/// positive, before drawing; [`Error::NoValue`] if the result is not finite (a small
/// `shape`). Finite underflow is returned.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, pareto};
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// // The upper tail with p = 3/8: x = scale * p^(-1 / shape).
/// let x: f64 = pareto(2.0, 3.0, &mut Bits).unwrap();
/// assert!((x - 3.0 / 0.375_f64.sqrt()).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// The logarithm of a Pareto value over `scale` is an [`exponential`] value divided by shape.
/// [`weibull`] is another positive pattern, with a lighter tail.
///
/// Read more about the method: [inverse transform
/// sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling).
///
/// # See also
///
/// - [`exponential`]: `ln(x / scale)` of a Pareto sample has this form.
/// - [`weibull`]: another positive family, with a lighter tail.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/inversion.md#pareto>
/// - Devroye, L. (1986), Non-Uniform Random Variate Generation, Springer New York, doi:10.1007/978-1-4613-8643-8 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn pareto<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error> {
    positive(shape, "shape")?;
    positive(scale, "scale")?;
    let (upper, p) = tail::<T, _>(rng);
    finite(scale * (energy(upper, p) / shape).exp())
}

#[rustfmt::skip]
#[path = "generated/inversion.rs"]
mod forms;
pub use forms::*;
