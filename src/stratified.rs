//! Stratified and Latin hypercube samples. `stratified` checks `1 <= out.len() < 2^32`,
//! then draws one `uniform_open` per index and writes `(i + U) / n`.
//! `latin_hypercube` checks `1 <= n < 2^32`, `out.len() >= n` and divisible by `n`, then
//! `perm.len() == n`, in that order. For each coordinate it resets `perm` to `0..n`, calls
//! `shuffle`, then draws one `uniform_open` per point and writes `(perm[i] + U) / n` at
//! point-major index `i*d+j`. Fixture variants select `out[index]` from one seeded call.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uniform::{RandomSource, shuffle, uniform_open};

/// Splits the range 0 to 1 into equal parts and puts one random point in each part. Use it to cover
/// a range evenly.
///
/// Fills `out` with one sample in each of `out.len()` equal strata of `[0, 1)`.
///
/// For index `i`, the method is `(i + U) / n`, with `U = uniform_open` and `n = out.len()`.
/// Values lie in their respective strata (subject to floating point rounding); the tails
/// are bounded by the open uniform grid, so there is no tail beyond the strata.
///
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: `McKay`, Beckman and Conover (1979) (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use for ordered, dimensionless samples covering the unit interval; use
/// [`latin_hypercube`] for several coordinates. `out.len()` must be in `1..2^32`.
/// An empty output is invalid. Stratum boundaries can round, so do not assume strict
/// interior values after floating point arithmetic.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `out` when its length is zero or at least `2^32`.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::stratified;
/// use ricemath_sampling::RandomSource;
/// struct Fixed;
/// impl RandomSource for Fixed { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut values = [0.0_f64; 2];
/// stratified(&mut values, &mut Fixed).unwrap();
/// assert!(values[0] < 0.5 && values[1] >= 0.5);
/// ```
///
/// # How it fits
///
/// [`latin_hypercube`] does this in several dimensions. [`uniform_open`] gives a single point. It
/// calls [`uniform_open`] once for each part.
///
/// Read more about the method: [stratified
/// sampling](https://en.wikipedia.org/wiki/Stratified_sampling).
///
/// # See also
///
/// [`latin_hypercube`] stratifies every coordinate of multidimensional points.
/// [`uniform_open`] supplies a single value without stratification.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/stratified.md#stratified>
/// - `McKay`, M. D., Beckman, R. J., Conover, W. J. (1979), A Comparison of Three Methods for Selecting Values of Input Variables in the Analysis of Output from a Computer Code, Technometrics, 21(2), pages 239, doi:10.2307/1268522 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn stratified<T: Float, R: RandomSource>(out: &mut [T], rng: &mut R) -> Result<(), Error> {
    let n = out.len();
    if n == 0 || u32::try_from(n).is_err() {
        return Err(invalid("out", "length must be in 1..2^32"));
    }
    let n32 = u32::try_from(n).map_err(|_| invalid("out", "length must be below 2^32"))?;
    let denominator = T::from_u32(n32);
    for (i, value) in out.iter_mut().enumerate() {
        let index = u32::try_from(i).map_err(|_| invalid("out", "length must be below 2^32"))?;
        let u = uniform_open::<T>(rng.next_u64());
        *value = (T::from_u32(index) + u) / denominator;
    }
    Ok(())
}

/// Makes random points in several dimensions so that each dimension is covered evenly. Use it to
/// plan computer experiments.
///
/// Fills a point-major output slice with a Latin hypercube sample of `[0, 1)^d`.
///
/// For each coordinate, `perm` is reset to `0..n`, shuffled, then row `i` receives
/// `(perm[i] + U) / n` with `U = uniform_open`. This gives one value in each stratum per
/// coordinate, subject to floating point rounding. The tails are bounded within the strata.
///
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: `McKay`, Beckman and Conover (1979) (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use for `n` dimensionless points with stratification in every coordinate; use
/// [`stratified`] for one ordered coordinate. Require `1 <= n < 2^32`,
/// `out.len() >= n`, `out.len()` divisible by `n`, and `perm.len() == n`.
/// The dimension is `out.len() / n`; output is point-major, not coordinate-major.
/// Keep room for the permutation scratch slice; stratum boundaries can round.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `n` unless `1 <= n < 2^32`, named `out` unless its
/// length is at least `n` and a multiple of `n`, or named `perm` unless its length is `n`.
/// Propagates [`Error::NoConvergence`] from [`shuffle`] if any index draw rejects
/// [`crate::BELOW_ROUND_LIMIT`] consecutive words.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::latin_hypercube;
/// use ricemath_sampling::RandomSource;
/// struct Fixed;
/// impl RandomSource for Fixed { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut points = [0.0_f64; 4];
/// let mut perm = [0_u32; 2];
/// latin_hypercube(2, &mut points, &mut perm, &mut Fixed).unwrap();
/// assert!((points[0] < 0.5 && points[2] >= 0.5) || (points[0] >= 0.5 && points[2] < 0.5));
/// ```
///
/// # How it fits
///
/// [`stratified`] is the one-dimension case. It calls [`shuffle`] for each dimension and
/// [`uniform_open`] for each point.
///
/// Read more about the method: [Latin
/// hypercube](https://en.wikipedia.org/wiki/Latin_hypercube_sampling).
///
/// # See also
///
/// [`stratified`] fills one ordered coordinate without a permutation scratch slice.
/// [`shuffle`] permutes an existing slice without adding within-stratum jitter.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/stratified.md#latin_hypercube>
/// - `McKay`, M. D., Beckman, R. J., Conover, W. J. (1979), A Comparison of Three Methods for Selecting Values of Input Variables in the Analysis of Output from a Computer Code, Technometrics, 21(2), pages 239, doi:10.2307/1268522 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn latin_hypercube<T: Float, R: RandomSource>(
    n: usize,
    out: &mut [T],
    perm: &mut [u32],
    rng: &mut R,
) -> Result<(), Error> {
    if n == 0 || u32::try_from(n).is_err() {
        return Err(invalid("n", "must be in 1..2^32"));
    }
    if out.len() < n || out.len() % n != 0 {
        return Err(invalid(
            "out",
            "length must be at least n and a multiple of n",
        ));
    }
    if perm.len() != n {
        return Err(invalid("perm", "length must equal n"));
    }
    let n32 = u32::try_from(n).map_err(|_| invalid("n", "must be below 2^32"))?;
    let denominator = T::from_u32(n32);
    let d = out.len() / n;
    for j in 0..d {
        for (i, p) in perm.iter_mut().enumerate() {
            *p = u32::try_from(i).map_err(|_| invalid("n", "must be below 2^32"))?;
        }
        shuffle(perm, rng)?;
        for (i, &stratum) in perm.iter().enumerate() {
            let index = i * d + j;
            let u = uniform_open::<T>(rng.next_u64());
            if let Some(value) = out.get_mut(index) {
                *value = (T::from_u32(stratum) + u) / denominator;
            }
        }
    }
    Ok(())
}

/// Fills a point-major output with a centered Latin hypercube sample of `[0, 1)^d`.
///
/// Each coordinate uses a shuffled stratum and its midpoint `(2 * stratum + 1) / (2 * n)`.
/// One shuffle is performed per coordinate; this method draws no uniform values.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: `McKay`, Beckman and Conover (1979) (`read: none`, locator `missing`).
///
/// # Usage
/// Use it for a space-filling design where each point sits at the middle of its stratum.
/// `out` holds `n * d` values and `perm` holds `n` entries (scratch space).
/// Common mistake: expecting random offsets inside a stratum; use [`latin_hypercube`] for those.
/// # Errors
/// Returns [`Error::InvalidInput`] named `n`, `out` or `perm` for invalid lengths.
/// # Examples
/// ```
/// use ricemath_sampling::stratified::latin_hypercube_centered;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut x = [0.0_f64; 4];
/// latin_hypercube_centered(2, &mut x, &mut [0; 2], &mut Bits).unwrap();
/// ```
/// # See also
/// - [`latin_hypercube`]: the jittered version.
/// - [`jittered_grid`]: a grid design.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/stratified.md#latin_hypercube_centered>
/// - `McKay`, M. D., Beckman, R. J., Conover, W. J. (1979), A Comparison of Three Methods for Selecting Values of Input Variables in the Analysis of Output from a Computer Code, Technometrics, 21(2), pages 239, doi:10.2307/1268522 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn latin_hypercube_centered<T: Float, R: RandomSource>(
    n: usize,
    out: &mut [T],
    perm: &mut [u32],
    rng: &mut R,
) -> Result<(), Error> {
    if n == 0 || u32::try_from(n).is_err() {
        return Err(invalid("n", "must be in 1..2^32"));
    }
    if out.len() < n || out.len() % n != 0 {
        return Err(invalid(
            "out",
            "length must be at least n and a multiple of n",
        ));
    }
    if perm.len() != n {
        return Err(invalid("perm", "length must equal n"));
    }
    let n32 = u32::try_from(n).map_err(|_| invalid("n", "must be below 2^32"))?;
    let denominator = T::from_u32(n32) * T::TWO;
    let d = out.len() / n;
    for j in 0..d {
        for (i, p) in perm.iter_mut().enumerate() {
            *p = u32::try_from(i).map_err(|_| invalid("n", "must be below 2^32"))?;
        }
        shuffle(perm, rng)?;
        for (i, &stratum) in perm.iter().enumerate() {
            if let Some(value) = out.get_mut(i * d + j) {
                *value = (T::from_u32(stratum) * T::TWO + T::ONE) / denominator;
            }
        }
    }
    Ok(())
}

/// Single-precision form of [`latin_hypercube_centered`].
/// # Usage
/// Use it when the output buffer holds `f32` values; the draws are the same.
/// # Errors
/// Returns [`Error::InvalidInput`] named `n`, `out` or `perm` for invalid lengths.
/// # Examples
/// ```
/// use ricemath_sampling::stratified::latin_hypercube_centered_f32;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut x = [0.0_f32; 4];
/// latin_hypercube_centered_f32(2, &mut x, &mut [0; 2], &mut Bits).unwrap();
/// ```
/// # See also
/// - [`latin_hypercube_centered`]: the generic form.
///
/// # References
///
/// - Same method as [`latin_hypercube_centered`].
/// - Status: complete.
pub fn latin_hypercube_centered_f32<R: RandomSource>(
    n: usize,
    out: &mut [f32],
    perm: &mut [u32],
    rng: &mut R,
) -> Result<(), Error> {
    latin_hypercube_centered(n, out, perm, rng)
}

/// Deprecated spelling of [`latin_hypercube_centered`].
/// `f32` or `f64`: as [`latin_hypercube_centered`].
/// Citation: `McKay`, Beckman and Conover (1979) (`read: none`, locator `missing`).
///
/// # Usage
/// Call [`latin_hypercube_centered`] instead; this forwards to it.
/// # Errors
/// Same as [`latin_hypercube_centered`].
/// # Examples
/// ```text
/// latin_hypercube_centred(2, &mut x, &mut [0; 2], &mut rng)  // same as latin_hypercube_centered
/// ```
/// # See also
/// - [`latin_hypercube_centered`]: the canonical name.
///
/// # References
///
/// - Same method as [`latin_hypercube_centered`].
/// - Status: complete.
#[deprecated(note = "use `latin_hypercube_centered`")]
pub fn latin_hypercube_centred<T: Float, R: RandomSource>(
    n: usize,
    out: &mut [T],
    perm: &mut [u32],
    rng: &mut R,
) -> Result<(), Error> {
    latin_hypercube_centered(n, out, perm, rng)
}

/// Deprecated spelling of [`latin_hypercube_centered_f32`].
/// # Usage
/// Call [`latin_hypercube_centered_f32`] instead; this forwards to it.
/// # Errors
/// Same as [`latin_hypercube_centered_f32`].
/// # Examples
/// ```text
/// latin_hypercube_centred_f32(2, &mut x, &mut [0; 2], &mut rng)  // same as latin_hypercube_centered_f32
/// ```
/// # See also
/// - [`latin_hypercube_centered_f32`]: the canonical name.
///
/// # References
///
/// - Same method as [`latin_hypercube_centered_f32`].
/// - Status: complete.
#[deprecated(note = "use `latin_hypercube_centered_f32`")]
pub fn latin_hypercube_centred_f32<R: RandomSource>(
    n: usize,
    out: &mut [f32],
    perm: &mut [u32],
    rng: &mut R,
) -> Result<(), Error> {
    latin_hypercube_centered_f32(n, out, perm, rng)
}

/// Fills `out` with a jittered grid in `[0, 1)^d`, in lexicographic cell order.
///
/// The last coordinate changes fastest. Each coordinate is `(cell + uniform_open) / k`.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: none (`spec/stratified_grid.yaml`).
///
/// # Usage
/// Use it for one random point in each cell of a `k^d` grid; `out` holds `k^d * d` values.
/// Common mistake: the point count is `k^d`, which grows fast with `d`; use
/// [`latin_hypercube`] for many dimensions.
/// # Errors
/// Returns [`Error::InvalidInput`] named `k`, `d` or `out` for invalid dimensions or length.
/// # Examples
/// ```
/// use ricemath_sampling::stratified::jittered_grid;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Bits;
/// impl RandomSource for Bits { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut x = [0.0_f64; 8];
/// jittered_grid(2, 2, &mut x, &mut Bits).unwrap();
/// ```
/// # See also
/// - [`stratified`]: one dimension.
/// - [`latin_hypercube`]: a design whose size does not grow with `d`.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/stratified.md#jittered_grid>
/// - Status: complete.
pub fn jittered_grid<T: Float, R: RandomSource>(
    k: u32,
    d: usize,
    out: &mut [T],
    rng: &mut R,
) -> Result<(), Error> {
    if k == 0 {
        return Err(invalid("k", "must be positive"));
    }
    if d == 0 {
        return Err(invalid("d", "must be positive"));
    }
    let mut cells = 1_u64;
    // With k = 1 the grid has one cell for any d; no loop over d, which can be huge.
    for _ in 0..(if k == 1 { 0 } else { d }) {
        cells = cells
            .checked_mul(u64::from(k))
            .filter(|&v| v < (1_u64 << 32))
            .ok_or_else(|| invalid("d", "k^d must be below 2^32"))?;
    }
    let expected = usize::try_from(cells)
        .ok()
        .and_then(|v| v.checked_mul(d))
        .ok_or_else(|| invalid("out", "length overflow"))?;
    if out.len() != expected {
        return Err(invalid("out", "length must equal k^d * d"));
    }
    let denominator = T::from_u32(k);
    for p in 0..cells {
        for j in 0..d {
            let divisor = u64::from(k).pow(u32::try_from(d - j - 1).unwrap_or(0));
            let digit = (p / divisor) % u64::from(k);
            let index = usize::try_from(p).unwrap_or(0) * d + j;
            if let Some(value) = out.get_mut(index) {
                let u = uniform_open::<T>(rng.next_u64());
                *value = (T::from_u32(u32::try_from(digit).unwrap_or(0)) + u) / denominator;
            }
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/stratified.rs"]
mod forms;
pub use forms::*;
