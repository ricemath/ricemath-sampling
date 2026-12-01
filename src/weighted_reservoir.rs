//! A weighted reservoir: a sample without replacement from a stream of weighted items, in
//! caller slices (keys `ln(U) / w`, Efraimidis and Spirakis).
//!
//! Status: planned. Row `WEIGHTED-RESERVOIR` writes this module and its test file
//! `tests/weighted_reservoir.rs`, and sets `status: implemented` in
//! `spec/weighted_reservoir.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn weighted_reservoir_offer<T: Float, R: RandomSource>(items: &mut [u64], keys: &mut [T], len: &mut usize, item: u64, weight: T, rng: &mut R) -> Result<(), Error>
//! ```
//!
//! The reservoir holds at most `k = items.len()` items; `items[..*len]` and `keys[..*len]` are
//! filled (the caller starts `*len` at 0). Checks, in this order: `k >= 1` (`"items"`),
//! `keys.len() == k` (`"keys"`), `*len <= k` (`"len"`), `weight` finite and `>= 0`
//! (`"weight"`). A weight of 0: nothing happens, no draw. Else:
//!
//! ```text
//! key = uniform_fine::<T>(rng).ln() / weight        (a key <= 0; larger is better)
//! *len < k:  items[*len] = item; keys[*len] = key; *len += 1
//! else:      m = the index of the smallest key (the first one when two are equal:
//!            scan j = 1 .. k - 1, take j when keys[j] < keys[m])
//!            keys[m] < key:  items[m] = item; keys[m] = key
//! ```
//!
//! After the stream, `items[..*len]` is a sample without replacement where each next item is
//! chosen with a probability proportional to its weight (the order of the slice is the
//! storage order, not the order of choice). `uniform_fine` makes the keys of small weights
//! exact far into the tail. A weight below about `ln(MIN_POSITIVE) / -MAX` gives the key
//! `-inf`; such an item is kept only while the reservoir is not full.
//!
//! Fixture rows: `tests/fixtures/integers.tsv` (exact). Variant `<type>/<case>/k<k>/s<seed>`
//! (`<type>`: `f64` or `f32`): offer the items `0, 1, ...` with the weights of the arguments
//! (values of that type), in order, with one generator `SplitMix64::new(seed)` and a reservoir
//! of size `k`; the value is `items[..*len]` in storage order.
