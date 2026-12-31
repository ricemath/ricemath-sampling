//! Random directions on a circle from the von Mises distribution.
//!
//! Tests are in `tests/directional.rs`; the spec is `spec/directional.yaml`; the new
//! signatures and the measured accuracy are in `docs/expansion/von-mises.md`.
//!
//! Signature:
//!
//! ```text
//! pub fn von_mises<T: Float, R: RandomSource>(location: T, concentration: T, rng: &mut R) -> Result<T, Error>
//! ```
//!
//! Density of the output `x` in `(-pi, pi]`, with `k = concentration` and `m = location`:
//! `exp(k cos(x - m)) / (2 pi I0(k))`, `I0` the modified Bessel function of order 0.
//!
//! Input checks, in the order of the arguments, before any draw (`InvalidInput` with the
//! argument name): `location` finite; `concentration` finite, `>= 0` and at most
//! [`MAX_CONCENTRATION`] (`1e15`; above it `2k` and the proposal lose their meaning).
//!
//! Method (the steps were derived for this crate from the equations given for this function; they
//! are rejection from a wrapped Cauchy curve). Each try draws exactly two words: `a` for the
//! proposal and `b` for the acceptance, both through `uniform_open` (crate `uniform`), so the
//! word stream is the same on every platform.
//!
//! Large `k` (`k >= SMALL_CONCENTRATION`): with `q = 1/(4 k^2)` and `r1 = sqrt(1 + q)`,
//! `s - 1 = 1/(2k) + q/(r1 + 1)` (no cancellation) and `s = 1 + (s - 1)`. The proposal
//! `x = 2 atan(sqrt((s-1)/(s+1)) tan(pi u))` with `u = a - 1/2` in `(-1/2, 1/2)` has density
//! proportional to `1/(s - cos x)`. With `y = k ((s - 1) + 2 sin(x/2)^2)` (that is `k (s - cos x)`)
//! the try accepts `x` when `b < y exp(1 - y)`; this is never above 1.
//!
//! Small `k` (`k < SMALL_CONCENTRATION`, including 0): the proposal is uniform on `(-pi, pi)`,
//! `x = pi (2a - 1)`, and it is accepted when `b < exp(k (cos x - 1))`. The acceptance is at
//! least `exp(-2 SMALL_CONCENTRATION)`, so the uniform proposal is never the slow case.
//!
//! The angle `m + x` is brought back into `(-pi, pi]` with a floor (libm). A try limit of
//! `MAX_TRIES` (10 000) ends a broken source with `Error::NoConvergence`.

use crate::error::invalid;
use crate::uniform::{RandomSource, uniform_open};
use crate::{Error, Float};

/// Concentrations below this use the uniform proposal (see the module doc). Stated limit.
pub const SMALL_CONCENTRATION: f64 = 1e-3;

/// The largest concentration accepted (stated limit; see the module doc).
pub const MAX_CONCENTRATION: f64 = 1e15;

/// The number of tries after which a rejection loop stops with `Error::NoConvergence`.
/// The acceptance rate is above 0.5 in every case, so a good source needs far fewer.
const MAX_TRIES: u32 = 10_000;

/// `atan` through `libm` (the `Float` trait has no `atan`; the result is rounded to `T`).
fn atan<T: Float>(v: T) -> T {
    T::from_f64(libm::atan(v.to_f64()))
}

/// Brings an angle into `(-pi, pi]` (libm floor; exact for angles already in range).
fn wrap<T: Float>(w: T) -> T {
    if w > -T::PI && w <= T::PI {
        return w;
    }
    let two_pi = T::TWO * T::PI;
    let t = T::PI - w;
    let r = t - two_pi * (t / two_pi).floor();
    T::PI - r
}

/// One try of the uniform proposal (small concentration).
fn small_concentration<T: Float, R: RandomSource>(k: T, rng: &mut R) -> Result<T, Error> {
    for _ in 0..MAX_TRIES {
        let a = uniform_open::<T>(rng.next_u64());
        let b = uniform_open::<T>(rng.next_u64());
        let x = T::PI * (T::TWO * a - T::ONE);
        if b < (k * (x.cos() - T::ONE)).exp() {
            return Ok(x);
        }
    }
    Err(Error::NoConvergence {
        reason: "von_mises: uniform proposal did not accept",
    })
}

/// The rejection from the wrapped Cauchy proposal (large concentration).
fn large_concentration<T: Float, R: RandomSource>(k: T, rng: &mut R) -> Result<T, Error> {
    let q = T::HALF * T::HALF / (k * k);
    let r1 = (T::ONE + q).sqrt();
    let s_minus_1 = T::HALF / k + q / (r1 + T::ONE);
    let ratio = (s_minus_1 / (s_minus_1 + T::TWO)).sqrt();
    for _ in 0..MAX_TRIES {
        let a = uniform_open::<T>(rng.next_u64());
        let b = uniform_open::<T>(rng.next_u64());
        let u = a - T::HALF;
        let x = T::TWO * atan(ratio * (T::PI * u).tan());
        let half = (x * T::HALF).sin();
        let y = k * (s_minus_1 + T::TWO * half * half);
        if b < y * (T::ONE - y).exp() {
            return Ok(x);
        }
    }
    Err(Error::NoConvergence {
        reason: "von_mises: wrapped Cauchy proposal did not accept",
    })
}

/// Gives one random direction from the von Mises distribution with the given location and
/// concentration: an angle in radians in `(-pi, pi]`.
///
/// The density is `exp(k cos(x - location)) / (2 pi I0(k))`. Concentration 0 gives a uniform
/// direction; a large concentration gives angles near `location` with variance near `1/k`.
///
/// # Usage
///
/// Use it for a direction with a preferred angle `location` (radians) and a spread set by the
/// concentration `concentration` (no unit). The result is an angle in `(-pi, pi]`; add it to a
/// reference angle and wrap again if needed. Concentration 0 gives a uniform direction.
///
/// Generic over `f32` and `f64`: the same steps in the type, with the range of the type (the
/// `f32` result is not a rounded `f64` result).
///
/// # Errors
///
/// `InvalidInput` (names `location` or `concentration`) when `location` is not finite, or when
/// `concentration` is not finite, is negative, or is above [`MAX_CONCENTRATION`]. `NoConvergence`
/// if a rejection loop does not accept within its try limit (not expected for a good source).
///
/// # Examples
///
/// ```text
/// let angle = von_mises(0.0_f64, 2.0, &mut rng)?; // a direction with mean near 0
/// ```
///
/// # See also
///
/// - [`crate::directional`] module doc: the method and the limits.
/// - `docs/expansion/von-mises.md`: the measured acceptance and accuracy.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/directional.md#von_mises>
/// - Best, D. J., Fisher, N. I. (1979), Efficient Simulation of the von Mises Distribution, Applied Statistics, 28(2), pages 152, doi:10.2307/2346732 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn von_mises<T: Float, R: RandomSource>(
    location: T,
    concentration: T,
    rng: &mut R,
) -> Result<T, Error> {
    if !location.is_finite() {
        return Err(invalid("location", "must be finite"));
    }
    if !concentration.is_finite()
        || concentration < T::ZERO
        || concentration.to_f64() > MAX_CONCENTRATION
    {
        return Err(invalid(
            "concentration",
            "must be finite, at least 0 and at most 1e15",
        ));
    }
    let x = if concentration.to_f64() < SMALL_CONCENTRATION {
        small_concentration(concentration, rng)?
    } else {
        large_concentration(concentration, rng)?
    };
    Ok(wrap(location + x))
}

#[rustfmt::skip]
#[path = "generated/directional.rs"]
mod forms;
pub use forms::*;
