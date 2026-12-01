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

/// Exponential sample: `e / rate`, with `e = -ln_1p(-p)` or `-ln(p)`.
///
/// `rate` must be finite and positive. The unit-rate tail reaches about 709.1
/// for `f64`, 88.0 for `f32`; the lower tail reaches the smallest `p`.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid parameters before drawing;
/// [`Error::NoValue`] if the result is not finite. Finite underflow is returned.
/// # Example
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let x: f64 = ricemath_sampling::inversion::exponential(1.0, &mut Bits).unwrap();
/// assert!(x.is_finite());
/// ```
pub fn exponential<T: Float, R: RandomSource>(rate: T, rng: &mut R) -> Result<T, Error> {
    positive(rate, "rate")?;
    let (upper, p) = tail::<T, _>(rng);
    finite(energy(upper, p) / rate)
}

/// Weibull sample: `scale * e.powf(1 / shape)` for exponential energy `e`.
///
/// `shape` and `scale` must be finite and positive. Both tails use `p` down
/// to `2^-1023` (`f64`) or `2^-127` (`f32`), transformed by the power.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid parameters before drawing;
/// [`Error::NoValue`] if the result is not finite. Finite underflow is returned.
/// # Example
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let x: f64 = ricemath_sampling::inversion::weibull(2.0, 1.0, &mut Bits).unwrap();
/// assert!(x.is_finite());
/// ```
pub fn weibull<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error> {
    positive(shape, "shape")?;
    positive(scale, "scale")?;
    let (upper, p) = tail::<T, _>(rng);
    finite(scale * energy(upper, p).powf(T::ONE / shape))
}

/// Gumbel sample: `location - scale * ln(g)`, using the opposite-tail energy.
///
/// `location` must be finite; `scale` finite and positive. Both tails use `p`
/// down to `2^-1023` (`f64`) or `2^-127` (`f32`) through nested logarithms.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid parameters before drawing;
/// [`Error::NoValue`] if the result is not finite. Finite underflow is returned.
/// # Example
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let x: f64 = ricemath_sampling::inversion::gumbel(0.0, 1.0, &mut Bits).unwrap();
/// assert!(x.is_finite());
/// ```
pub fn gumbel<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error> {
    location_scale(location, scale)?;
    let (upper, p) = tail::<T, _>(rng);
    let g = energy(!upper, p);
    finite(location - scale * g.ln())
}

/// Logistic sample: `location +/- scale * (ln(p) - ln_1p(-p))`.
///
/// `location` must be finite; `scale` finite and positive. Each unit-scale
/// tail reaches about 709.1 (`f64`) or 88.0 (`f32`) from the location.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid parameters before drawing;
/// [`Error::NoValue`] if the result is not finite. Finite underflow is returned.
/// # Example
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let x: f64 = ricemath_sampling::inversion::logistic(0.0, 1.0, &mut Bits).unwrap();
/// assert!(x.is_finite());
/// ```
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

/// Cauchy sample: `location +/- scale / tan(PI * p)`.
///
/// `location` must be finite; `scale` finite and positive. Both tails use `p`
/// down to `2^-1023` (`f64`) or `2^-127` (`f32`) through the cotangent.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid parameters before drawing;
/// [`Error::NoValue`] if the result is not finite. Finite underflow is returned.
/// # Example
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let x: f64 = ricemath_sampling::inversion::cauchy(0.0, 1.0, &mut Bits).unwrap();
/// assert!(x.is_finite());
/// ```
pub fn cauchy<T: Float, R: RandomSource>(location: T, scale: T, rng: &mut R) -> Result<T, Error> {
    location_scale(location, scale)?;
    let (upper, p) = tail::<T, _>(rng);
    let c = scale / (T::PI * p).tan();
    finite(if upper { location + c } else { location - c })
}

/// Pareto sample: `scale * exp(e / shape)` for exponential energy `e`.
///
/// `shape` and `scale` must be finite and positive. The upper-tail exponent
/// reaches about `709.1 / shape` (`f64`) or `88.0 / shape` (`f32`).
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid parameters before drawing;
/// [`Error::NoValue`] if the result is not finite. Finite underflow is returned.
/// # Example
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let x: f64 = ricemath_sampling::inversion::pareto(2.0, 1.0, &mut Bits).unwrap();
/// assert!(x.is_finite());
/// ```
pub fn pareto<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error> {
    positive(shape, "shape")?;
    positive(scale, "scale")?;
    let (upper, p) = tail::<T, _>(rng);
    finite(scale * (energy(upper, p) / shape).exp())
}
