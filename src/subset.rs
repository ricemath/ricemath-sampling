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
use crate::uniform::{RandomSource, uniform_below};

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
/// # See also
///
/// [`reservoir_offer`] samples a stream of unknown length.
/// [`crate::shuffle`] permutes a complete slice in place.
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
/// # See also
///
/// [`choose_sorted`] returns sorted indices for a known population size.
/// [`crate::weighted_reservoir_offer`] uses unequal relative weights.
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
