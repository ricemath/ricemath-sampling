//! An exact alias table (Walker; the linear set-up of Vose) from integer weights, in caller
//! slices.
//!
//! Status: planned. Row `ALIAS-TABLE` writes this module and its test file `tests/alias.rs`,
//! and sets `status: implemented` in `spec/alias.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn alias_build(weights: &[u64], threshold: &mut [u64], alias: &mut [u32], work: &mut [u32]) -> Result<u64, Error>
//! pub fn alias_sample<R: RandomSource>(threshold: &[u64], alias: &[u32], total: u64, rng: &mut R) -> Result<usize, Error>
//! ```
//!
//! All arithmetic is in integers (`u128` for `w n`), so index `i` comes with the probability
//! `weights[i] / total` exactly. `alias_build` returns `total` (the sum of the weights).
//!
//! `alias_build` checks, in this order (`InvalidInput`): `weights` not empty, length below
//! `2^32`, the sum below `2^64` (no overflow) and above 0 (`"weights"`); `threshold`, `alias`
//! and `work` of the length `n` of `weights` (`"threshold"`, `"alias"`, `"work"`). Then, with
//! `W = total` and `s_i = weights[i] n` (`u128`):
//!
//! ```text
//! ns = 0; nl = 0
//! for i in 0..n:  s_i < W:  work[ns] = i; threshold[i] = s_i; ns += 1      (small)
//!                 else:     work[n - 1 - nl] = i; nl += 1                   (large)
//! cur = none
//! while ns > 0 and nl > 0:
//!     ns -= 1; l = work[ns]; g = work[n - nl]          (g: the top of the large stack)
//!     cur = none: cur = weights[g] n
//!     alias[l] = g; cur = cur - (W - threshold[l])
//!     cur < W:  threshold[g] = cur; nl -= 1; work[ns] = g; ns += 1; cur = none
//! for each index g left in work[n - nl .. n] and in work[0 .. ns]: threshold[g] = W; alias[g] = g
//! ```
//!
//! `alias_sample` checks `threshold` not empty (`"threshold"`), `alias` of the same length
//! (`"alias"`), `total >= 1` (`"total"`); then `i = uniform_below(n, rng)?`,
//! `r = uniform_below(total, rng)?` (always both, in this order); the result is `i` when
//! `r < threshold[i]`, else `alias[i]` (an alias that is not below `n` is `InvalidInput`
//! `"alias"`).
//!
//! Fixture rows: `tests/fixtures/integers.tsv` (exact). `alias_build`: variant `<case>`, the
//! arguments are the weights, the value is `total`, then the `n` thresholds, then the `n`
//! aliases. `alias_sample`: variant `<case>/s<seed>/i<index>`, the arguments are the weights
//! (build the table first); the value is sample number `index` of one generator
//! `SplitMix64::new(seed)`.
