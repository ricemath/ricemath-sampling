//! A weighted reservoir stores a sample without replacement in caller-provided slices.
//!
//! The offer method uses keys `ln(U) / weight`; larger keys have higher priority. It draws
//! one `uniform_fine` value for each positive weight, fills unused slots, then scans for the
//! smallest stored key and replaces it only when the new key is larger.
//!
//! Order of the draws: each offer draws one `uniform_fine` value (after the input checks, and
//! only for a positive weight); nothing else draws a word.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uniform::{RandomSource, uniform_fine};

/// Keeps a random sample of a stream where some items count more than others. Call it once for each
/// item with its weight.
///
/// Offers one item to a weighted reservoir held in caller-provided slices.
///
/// The key is `ln(U) / weight`, where `U` comes from [`crate::uniform::uniform_fine`].
/// The reservoir fills until `items.len()` entries exist. Later offers replace the first
/// entry with the smallest key only when the new key is larger. The method uses no allocation
/// and draws no word for zero weight. The fine uniform reaches the smallest normal value of
/// `T`; sufficiently small weights can produce a negative infinite key, which is retained
/// only while the reservoir has free space.
///
/// `f32`: the keys are `f32` and the fine uniform stops at `f32::MIN_POSITIVE`, so a key overflows to negative infinity at larger weights than in `f64`.
/// Citation: Efraimidis and Spirakis (2006), Weighted random sampling with a reservoir (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use for a stream sample without replacement with unequal relative weights;
/// use [`crate::reservoir_offer`] for equal weights. `items` must be nonempty,
/// `keys.len() == items.len()`, and `len <= items.len()`; start `len` at zero.
/// `item` is a `u64` value or identifier; `weight` must be finite and nonnegative,
/// with all weights on a common relative scale. Zero weight is ignored.
/// Keep items, keys, and len together between calls; do not reset stored keys.
/// Very small positive weights can overflow the key to negative infinity.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `items` when empty, `keys` when lengths differ,
/// `len` when greater than the capacity, or `weight` when negative, NaN, or infinite.
/// Checks occur in that order before any draw or output change.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::weighted_reservoir_offer;
/// use ricemath_sampling::RandomSource;
/// struct Fixed;
/// impl RandomSource for Fixed { fn next_u64(&mut self) -> u64 { 1 } }
/// let mut items = [0_u64; 2];
/// let mut keys = [0.0_f64; 2];
/// let mut len = 0;
/// weighted_reservoir_offer(&mut items, &mut keys, &mut len, 7, 1.0, &mut Fixed).unwrap();
/// assert_eq!(len, 1);
/// assert_eq!(items[0], 7);
/// ```
///
/// # How it fits
///
/// [`reservoir_offer`](crate::reservoir_offer) is the version with equal weights.
/// [`alias_sample`](crate::alias_sample) picks from a known list with weights.
///
/// Read more about the method: [weighted reservoir
/// sampling](https://en.wikipedia.org/wiki/Reservoir_sampling#Weighted_random_sampling).
///
/// # See also
///
/// [`crate::reservoir_offer`] keeps a uniform sample without key storage.
/// [`crate::choose_sorted`] selects uniform indices from a known population.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/weighted_reservoir.md#weighted_reservoir_offer>
/// - Efraimidis, P. S., Spirakis, P. G. (2006), Weighted random sampling with a reservoir, Information Processing Letters, 97(5), pages 181-185, doi:10.1016/j.ipl.2005.11.003 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn weighted_reservoir_offer<T: Float, R: RandomSource>(
    items: &mut [u64],
    keys: &mut [T],
    len: &mut usize,
    item: u64,
    weight: T,
    rng: &mut R,
) -> Result<(), Error> {
    let k = items.len();
    if k == 0 {
        return Err(invalid("items", "must not be empty"));
    }
    if keys.len() != k {
        return Err(invalid("keys", "length must equal items"));
    }
    if *len > k {
        return Err(invalid("len", "must not exceed reservoir capacity"));
    }
    if !weight.is_finite() || weight < T::ZERO {
        return Err(invalid("weight", "must be finite and nonnegative"));
    }
    if weight <= T::ZERO {
        return Ok(());
    }
    let key = uniform_fine::<T, R>(rng).ln() / weight;
    if *len < k {
        if let (Some(item_slot), Some(key_slot)) = (items.get_mut(*len), keys.get_mut(*len)) {
            *item_slot = item;
            *key_slot = key;
            *len += 1;
        }
        return Ok(());
    }
    let mut smallest = 0;
    let mut smallest_key = keys.first().copied().unwrap_or(T::ZERO);
    for (j, candidate) in keys.iter().enumerate().skip(1) {
        if *candidate < smallest_key {
            smallest = j;
            smallest_key = *candidate;
        }
    }
    if smallest_key < key {
        if let (Some(item_slot), Some(key_slot)) = (items.get_mut(smallest), keys.get_mut(smallest))
        {
            *item_slot = item;
            *key_slot = key;
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/weighted_reservoir.rs"]
mod forms;
pub use forms::*;
