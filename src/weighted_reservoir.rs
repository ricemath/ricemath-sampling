//! A weighted reservoir stores a sample without replacement in caller-provided slices.
//!
//! The offer method uses keys `ln(U) / weight`; larger keys have higher priority. It draws
//! one `uniform_fine` value for each positive weight, fills unused slots, then scans for the
//! smallest stored key and replaces it only when the new key is larger.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::uniform::{RandomSource, uniform_fine};

/// Offers one item to a weighted reservoir held in caller-provided slices.
///
/// The key is `ln(U) / weight`, where `U` comes from [`crate::uniform::uniform_fine`].
/// The reservoir fills until `items.len()` entries exist. Later offers replace the first
/// entry with the smallest key only when the new key is larger. The method uses no allocation
/// and draws no word for zero weight. The fine uniform reaches the smallest normal value of
/// `T`; sufficiently small weights can produce a negative infinite key, which is retained
/// only while the reservoir has free space.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `items` when empty, `keys` when lengths differ,
/// `len` when greater than the capacity, or `weight` when negative, NaN, or infinite.
/// Checks occur in that order before any draw or output change.
///
/// # Example
///
/// ```
/// use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Fixed;
/// impl RandomSource for Fixed { fn next_u64(&mut self) -> u64 { 1 } }
/// let mut items = [0_u64; 2];
/// let mut keys = [0.0_f64; 2];
/// let mut len = 0;
/// weighted_reservoir_offer(&mut items, &mut keys, &mut len, 7, 1.0, &mut Fixed).unwrap();
/// assert_eq!(len, 1);
/// assert_eq!(items[0], 7);
/// ```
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
