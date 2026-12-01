//! Uniform subsets: a sorted random subset of `[0, n)` (Floyd), and a plain reservoir of a
//! stream (every item equally likely).
//!
//! Status: planned. Row `SUBSETS-AND-RESERVOIR` writes this module and its test file
//! `tests/subset.rs`, and sets `status: implemented` in `spec/subset.yaml`. Nothing else is in
//! this file yet.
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
