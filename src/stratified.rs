//! Stratified samples of `[0, 1)` and Latin hypercube samples of `[0, 1)^d`.
//!
//! Status: planned. Row `STRATIFIED-LATIN-HYPERCUBE` writes this module and its test file
//! `tests/stratified.rs`, and sets `status: implemented` in `spec/stratified.yaml`. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn stratified<T: Float, R: RandomSource>(out: &mut [T], rng: &mut R) -> Result<(), Error>
//! pub fn latin_hypercube<T: Float, R: RandomSource>(n: usize, out: &mut [T], perm: &mut [u32], rng: &mut R) -> Result<(), Error>
//! ```
//!
//! `stratified(out)`: `n = out.len()`, checks `1 <= n < 2^32` (`"out"`); for `i` in `0..n`:
//! `u = uniform_open::<T>(rng.next_u64())`, `out[i] = (T::from_u32(i) + u) / T::from_u32(n)`.
//! So value `i` is in stratum `[i / n, (i + 1) / n)` (up to the rounding of `T`).
//!
//! `latin_hypercube(n, out, perm)`: `n` points in dimension `d = out.len() / n`, point-major
//! (`out[i d + j]` is coordinate `j` of point `i`). Checks, in this order: `1 <= n < 2^32`
//! (`"n"`); `out.len() >= n` and a multiple of `n` (`"out"`); `perm.len() == n` (`"perm"`).
//! For each coordinate `j` in `0..d`: `perm[i] = i` for all `i`; `shuffle(perm, rng)?`
//! (crate `uniform`); then for `i` in `0..n`: `u = uniform_open::<T>(rng.next_u64())`,
//! `out[i d + j] = (T::from_u32(perm[i]) + u) / T::from_u32(n)`. So each coordinate has
//! exactly one point in each of the `n` strata. Keep the order of the draws.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`. Variant
//! `<case>/s<seed>/i<index>`: one call with `SplitMix64::new(seed)`; the value is
//! `out[index]`. Arguments: `n` (`stratified`), `n, d` (`latin_hypercube`).

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uniform::{RandomSource, shuffle, uniform_open};

/// Fills `out` with one sample in each of `out.len()` equal strata of `[0, 1)`.
///
/// For index `i`, the method is `(i + U) / n`, with `U = uniform_open` and `n = out.len()`.
/// Values lie in their respective strata (subject to floating point rounding); the tails
/// are bounded by the open uniform grid, so there is no tail beyond the strata.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `out` when its length is zero or at least `2^32`.
///
/// # Example
///
/// ```
/// use ricemath_sampling::stratified::stratified;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Fixed;
/// impl RandomSource for Fixed { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut values = [0.0_f64; 2];
/// stratified(&mut values, &mut Fixed).unwrap();
/// assert!(values[0] < 0.5 && values[1] >= 0.5);
/// ```
pub fn stratified<T: Float, R: RandomSource>(out: &mut [T], rng: &mut R) -> Result<(), Error> {
    let n = out.len();
    if n == 0 || n >= 2_usize.pow(32) {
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

/// Fills a point-major output slice with a Latin hypercube sample of `[0, 1)^d`.
///
/// For each coordinate, `perm` is reset to `0..n`, shuffled, then row `i` receives
/// `(perm[i] + U) / n` with `U = uniform_open`. This gives one value in each stratum per
/// coordinate, subject to floating point rounding. The tails are bounded within the strata.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `n` unless `1 <= n < 2^32`, named `out` unless its
/// length is at least `n` and a multiple of `n`, or named `perm` unless its length is `n`.
/// Propagates [`Error::NoConvergence`] from [`crate::uniform::shuffle`].
///
/// # Example
///
/// ```
/// use ricemath_sampling::stratified::latin_hypercube;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Fixed;
/// impl RandomSource for Fixed { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut points = [0.0_f64; 4];
/// let mut perm = [0_u32; 2];
/// latin_hypercube(2, &mut points, &mut perm, &mut Fixed).unwrap();
/// assert!((points[0] < 0.5 && points[2] >= 0.5) || (points[0] >= 0.5 && points[2] < 0.5));
/// ```
pub fn latin_hypercube<T: Float, R: RandomSource>(
    n: usize,
    out: &mut [T],
    perm: &mut [u32],
    rng: &mut R,
) -> Result<(), Error> {
    if n == 0 || n >= 2_usize.pow(32) {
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
