//! Uniform subsets: a sorted random subset of `[0, n)` (Floyd), and a plain reservoir of a
//! stream (every item equally likely).
//!
//! Status: implemented. Row `SUBSETS-AND-RESERVOIR` writes this module and its test file
//! `tests/subset.rs`, and sets `status: implemented` in `spec/subset.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn choose_sorted<R: RandomSource>(n: u64, out: &mut [u64], rng: &mut R) -> Result<(), Error>
//! pub fn reservoir_offer<R: RandomSource>(items: &mut [u64], seen: &mut u64, item: u64, rng: &mut R) -> Result<(), Error>
//! ```
//!
//! `choose_sorted(n, out)`: `k = out.len()` distinct values of `[0, n)`, each `k`-subset with
//! the same probability, in increasing order. Check: `k <= n` (`"out"`). Method (Floyd, exact,
//! `k` draws, `O(k^2)` work, no allocation): `m = 0`; for `j` from `n - k` to `n - 1`:
//! `t = uniform_below(j + 1, rng)?`; `v = j` when `t` is in `out[..m]` (binary search), else
//! `v = t`; insert `v` into `out[..=m]` at its sorted place (shift the larger values up);
//! `m += 1`. `k = 0`: no draw.
//!
//! `reservoir_offer(items, seen, item)`: one step of a plain reservoir of size
//! `k = items.len()` (Algorithm R). `*seen` is the number of items offered before (the caller
//! starts it at 0). Checks: `k >= 1` (`"items"`), `*seen < u64::MAX` (`"seen"`). `*seen < k`:
//! `items[*seen] = item` (no draw); else `j = uniform_below(*seen + 1, rng)?` and, when
//! `j < k`, `items[j] = item`. Then `*seen += 1`. After any number of offers, the first
//! `min(*seen, k)` items are a uniform random subset of the items offered.
//!
//! Fixture rows: `tests/fixtures/integers.tsv` (exact). `choose_sorted`: variant
//! `n<n>/k<k>/s<seed>`, arguments `n, k`, the value is `out` after one call with
//! `SplitMix64::new(seed)`. `reservoir_offer`: variant `n<n>/k<k>/s<seed>`, arguments `n, k`:
//! offer the items `0, 1, ..., n - 1` in order with one generator; the value is
//! `items[..min(n, k)]` in storage order.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uniform::{RandomSource, exact_from_u64, uniform_below, uniform_fine};

/// Picks k different numbers from 0 up to n minus 1, in increasing order. Use it to choose a random
/// sample without repeats.
///
/// Floyd method returns exact, sorted uniform subset; `k = out.len() <= n`, `O(k^2)`,
/// no allocation or tail truncation. Draws exactly `k` values through [`uniform_below`].
///
/// # Usage
///
/// Use to choose `k = out.len()` distinct indices from a known population of size
/// `n`, with `k <= n`; indices and counts are dimensionless. Use
/// [`crate::reservoir_offer`] for a stream whose final length is unknown.
/// An empty output is valid and draws nothing. Results are sorted indices, not
/// shuffled population values; use [`crate::shuffle`] to permute a slice.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `out` if `k > n`.
/// Returns [`Error::NoConvergence`] if [`uniform_below`] rejects
/// [`crate::BELOW_ROUND_LIMIT`] words for any draw.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{choose_sorted, RandomSource};
/// struct Max;
/// impl RandomSource for Max { fn next_u64(&mut self) -> u64 { u64::MAX } }
/// let mut out = [0; 2];
/// choose_sorted(5, &mut out, &mut Max).unwrap();
/// assert_eq!(out, [3, 4]);
/// ```
///
/// # How it fits
///
/// Use [`reservoir_offer`] when the population is a stream of unknown size.
/// [`shuffle`](crate::shuffle) mixes the whole list.
///
/// Read more about the method: [combination](https://en.wikipedia.org/wiki/Combination).
///
/// # See also
///
/// [`reservoir_offer`] samples a stream of unknown length.
/// [`crate::shuffle`] permutes a complete slice in place.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/subset.md#choose_sorted>
/// - Bentley, J., Floyd, B. (1987), Programming pearls: a sample of brilliance, Communications of the ACM, 30(9), pages 754-757, doi:10.1145/30401.315746 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn choose_sorted<R: RandomSource>(n: u64, out: &mut [u64], rng: &mut R) -> Result<(), Error> {
    let k = u64::try_from(out.len()).unwrap_or(u64::MAX);
    if k > n {
        return Err(invalid("out", "length must not exceed n"));
    }
    let (mut m, mut j) = (0, n - k);
    while j < n {
        let t = uniform_below(j + 1, rng)?;
        let prefix = out.get(..m).unwrap_or(&[]);
        let v = if prefix.binary_search(&t).is_ok() {
            j
        } else {
            t
        };
        let p = prefix.binary_search(&v).unwrap_or_else(|p| p);
        if let Some(w) = out.get_mut(p..m + 1) {
            w.copy_within(0..m - p, 1);
        }
        if let Some(slot) = out.get_mut(p) {
            *slot = v;
        }
        m += 1;
        j += 1;
    }
    Ok(())
}

/// Keeps a fair random sample of a stream when you do not know how long the stream is. Call it once
/// for each item.
///
/// Exact plain reservoir sampling (Algorithm R) offer; `items` nonempty, `seen` prior offers.
/// Initial slots fill without draws; later offers draw below `seen + 1`. Every item has equal
/// retention probability, with no tail truncation.
///
/// # Usage
///
/// Use for a uniform sample of stream entries with `items.len() >= 1`; use
/// [`choose_sorted`] when the population size is known, or
/// [`crate::weighted_reservoir_offer`] for unequal weights. `item` is a caller's
/// `u64` value or identifier. Start `seen` at zero, preserve it between offers, and
/// keep it below `u64::MAX`. Only `items[..min(seen, items.len())]` is filled;
/// do not read the remaining slots as samples or reset `seen` between offers.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `items` if empty or `seen` if `u64::MAX`.
/// Returns [`Error::NoConvergence`] if [`uniform_below`] rejects
/// [`crate::BELOW_ROUND_LIMIT`] words for a later offer.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{reservoir_offer, RandomSource};
/// struct Z;
/// impl RandomSource for Z { fn next_u64(&mut self) -> u64 { 0 } }
/// let (mut items, mut seen) = ([0; 1], 0);
/// reservoir_offer(&mut items, &mut seen, 8, &mut Z).unwrap();
/// assert_eq!(items, [8]);
/// assert_eq!(seen, 1);
/// ```
///
/// # How it fits
///
/// [`choose_sorted`] is for a known population size.
/// [`weighted_reservoir_offer`](crate::weighted_reservoir_offer) is the version for items with
/// weights. It calls [`uniform_below`].
///
/// Read more about the method: [reservoir](https://en.wikipedia.org/wiki/Reservoir_sampling).
///
/// # See also
///
/// [`choose_sorted`] returns sorted indices for a known population size.
/// [`crate::weighted_reservoir_offer`] uses unequal relative weights.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/subset.md#reservoir_offer>
/// - Vitter, J. S. (1985), Random sampling with a reservoir, ACM Transactions on Mathematical Software, 11(1), pages 37-57, doi:10.1145/3147.3165 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn reservoir_offer<R: RandomSource>(
    items: &mut [u64],
    seen: &mut u64,
    item: u64,
    rng: &mut R,
) -> Result<(), Error> {
    if items.is_empty() {
        return Err(invalid("items", "must not be empty"));
    }
    if *seen == u64::MAX {
        return Err(invalid("seen", "must be below u64::MAX"));
    }
    let k = u64::try_from(items.len()).unwrap_or(u64::MAX);
    if *seen < k {
        if let Ok(i) = usize::try_from(*seen) {
            if let Some(slot) = items.get_mut(i) {
                *slot = item;
            }
        }
    } else {
        let j = uniform_below(*seen + 1, rng)?;
        if j < k {
            if let Ok(i) = usize::try_from(j) {
                if let Some(slot) = items.get_mut(i) {
                    *slot = item;
                }
            }
        }
    }
    *seen += 1;
    Ok(())
}

/// Start Li's Algorithm L with `W = exp(ln(uniform_fine) / k)`.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: Li (1994), ACM TOMS, Algorithm L (`read: none`, locator `missing`).
///
/// # Usage
/// Fill a reservoir with the first `k` stream items, then retain this weight
/// between calls to [`reservoir_skip_next`]. Counts and weight are dimensionless.
/// This draws one fine uniform value and uses no allocation.
/// # Errors
/// [`Error::InvalidInput`] names `k` when zero, before any draw.
/// # Examples
/// ```
/// use ricemath_sampling::{subset::reservoir_skip_start, RandomSource};
/// struct Max;
/// impl RandomSource for Max { fn next_u64(&mut self) -> u64 { u64::MAX } }
/// let w = reservoir_skip_start::<f64, _>(1, &mut Max).unwrap();
/// assert!(w > 0.0 && w < 1.0);
/// ```
/// # See also
/// [`reservoir_skip_next`] advances the reservoir; [`reservoir_offer`] offers each item.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/subset.md#reservoir_skip_start>
/// - Li (1994), Algorithm L (reservoir sampling with skips); title and authors as named in `spec/reservoir_skip.yaml`, not checked, ACM Transactions on Mathematical Software (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn reservoir_skip_start<T: Float, R: RandomSource>(k: u64, rng: &mut R) -> Result<T, Error> {
    if k == 0 {
        return Err(invalid("k", "must be positive"));
    }
    Ok((uniform_fine::<T, R>(rng).ln() / T::from_f64(exact_from_u64::<f64>(k))).exp())
}

/// Advance Algorithm L: draw a geometric skip, a slot below `k`, then update `W`.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: Li (1994), ACM TOMS, Algorithm L (`read: none`, locator `missing`).
///
/// # Usage
/// Initialize with [`reservoir_skip_start`]. Skip the returned number of stream
/// items, then place the next item in the returned reservoir slot. Keep `k` fixed.
/// Expected draws through stream length `N` are `O(k * (1 + ln(N / k)))`.
/// Finite precision can round a starting weight to one or an updated weight to zero;
/// a later call rejects these endpoints. Very small weights can overflow the skip.
/// # Errors
/// [`Error::InvalidInput`] names `k` when zero, then `w` unless finite in `(0, 1)`.
/// Checks precede draws. [`Error::NoValue`] from [`crate::geometric`] and
/// [`Error::NoConvergence`] from [`uniform_below`] propagate; errors leave `w` unchanged.
/// # Examples
/// ```
/// use ricemath_sampling::{subset::reservoir_skip_next, RandomSource};
/// struct Max;
/// impl RandomSource for Max { fn next_u64(&mut self) -> u64 { u64::MAX } }
/// let mut w = 0.5_f64;
/// let (skip, slot) = reservoir_skip_next(5, &mut w, &mut Max).unwrap();
/// assert_eq!((skip, slot), (0, 4));
/// assert!(w > 0.0 && w <= 0.5);
/// ```
/// # See also
/// [`reservoir_skip_start`] initializes the weight; [`reservoir_offer`] uses Algorithm R.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/subset.md#reservoir_skip_next>
/// - Li (1994), Algorithm L (reservoir sampling with skips); title and authors as named in `spec/reservoir_skip.yaml`, not checked, ACM Transactions on Mathematical Software (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn reservoir_skip_next<T: Float, R: RandomSource>(
    k: u64,
    w: &mut T,
    rng: &mut R,
) -> Result<(u64, u64), Error> {
    if k == 0 {
        return Err(invalid("k", "must be positive"));
    }
    if !w.is_finite() || *w <= T::ZERO || *w >= T::ONE {
        return Err(invalid("w", "must be finite and in (0, 1)"));
    }
    let skip = crate::bernoulli::geometric(*w, rng)?;
    let slot = uniform_below(k, rng)?;
    *w = *w * (uniform_fine::<T, R>(rng).ln() / T::from_f64(exact_from_u64::<f64>(k))).exp();
    Ok((skip, slot))
}

#[rustfmt::skip]
#[path = "generated/subset.rs"]
mod forms;
pub use forms::*;
