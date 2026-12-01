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

use crate::error::{invalid, Error};
use crate::uniform::{uniform_below, RandomSource};

/// Choose a sorted, uniform `k`-subset of `[0, n)` using Floyd's exact method.
///
/// The output length is `k`; it must not exceed `n`. The method draws exactly `k` values
/// with [`uniform_below`], then keeps the set in increasing order. Every subset has equal
/// probability. Work is `O(k^2)` and uses no allocation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `out` when `out.len() > n`, or propagates
/// [`Error::NoConvergence`] from [`uniform_below`].
///
/// # Example
///
/// ```
/// use ricemath_sampling::subset::choose_sorted;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Max;
/// impl RandomSource for Max { fn next_u64(&mut self) -> u64 { u64::MAX } }
/// let mut values = [0; 2];
/// choose_sorted(5, &mut values, &mut Max).unwrap();
/// assert_eq!(values, [3, 4]);
/// ```
pub fn choose_sorted<R: RandomSource>(n: u64, out: &mut [u64], rng: &mut R) -> Result<(), Error> {
    let k = u64::try_from(out.len()).unwrap_or(u64::MAX);
    if k > n {
        return Err(invalid("out", "length must not exceed n"));
    }
    let mut m = 0_usize;
    let mut j = n - k;
    while j < n {
        let t = uniform_below(j + 1, rng)?;
        let prefix = out.get(..m).unwrap_or(&[]);
        let v = if prefix.binary_search(&t).is_ok() {
            j
        } else {
            t
        };
        let pos = prefix.binary_search(&v).unwrap_or_else(|p| p);
        if let Some(window) = out.get_mut(pos..m + 1) {
            window.copy_within(0..m - pos, 1);
        }
        if let Some(slot) = out.get_mut(pos) {
            *slot = v;
        }
        m += 1;
        j += 1;
    }
    Ok(())
}

/// Offer one item to a plain reservoir of fixed size.
///
/// `items` must be nonempty and `seen` counts earlier offers. The first `k` offers fill
/// the reservoir without draws; each later offer draws uniformly below `seen + 1` and
/// replaces that slot when it is below `k`. Each item among `seen` offers has equal
/// probability of retention.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `items` for an empty slice, or `seen` at
/// `u64::MAX`; propagates [`Error::NoConvergence`] from [`uniform_below`].
///
/// # Example
///
/// ```
/// use ricemath_sampling::subset::reservoir_offer;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Zero;
/// impl RandomSource for Zero { fn next_u64(&mut self) -> u64 { 0 } }
/// let mut items = [0; 2];
/// let mut seen = 0;
/// reservoir_offer(&mut items, &mut seen, 10, &mut Zero).unwrap();
/// assert_eq!(items[0], 10);
/// ```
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
        let index = usize::try_from(*seen).unwrap_or(usize::MAX);
        if let Some(slot) = items.get_mut(index) {
            *slot = item;
        }
    } else {
        let j = uniform_below(*seen + 1, rng)?;
        if j < k {
            let index = usize::try_from(j).unwrap_or(usize::MAX);
            if let Some(slot) = items.get_mut(index) {
                *slot = item;
            }
        }
    }
    *seen += 1;
    Ok(())
}
