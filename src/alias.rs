//! An exact alias table (Walker; the linear set-up of Vose) from integer weights, in caller
//! slices.
//!
//! Status: implemented. Row `ALIAS-TABLE` writes this module and its test file `tests/alias.rs`,
//! and sets `status: implemented` in `spec/alias.yaml`.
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

use crate::error::{Error, invalid};
use crate::uniform::{RandomSource, uniform_below};

/// How many indices sit on the small stack and on the large stack inside `work`.
struct Counts {
    small: usize,
    large: usize,
}

fn read_u32(slice: &[u32], index: usize) -> u32 {
    slice.get(index).copied().unwrap_or(0)
}

fn read_u64(slice: &[u64], index: usize) -> u64 {
    slice.get(index).copied().unwrap_or(0)
}

fn write_u32(slice: &mut [u32], index: usize, value: u32) {
    if let Some(slot) = slice.get_mut(index) {
        *slot = value;
    }
}

fn write_u64(slice: &mut [u64], index: usize, value: u64) {
    if let Some(slot) = slice.get_mut(index) {
        *slot = value;
    }
}

fn as_u32(index: usize) -> u32 {
    u32::try_from(index).unwrap_or(0)
}

fn as_usize(index: u32) -> usize {
    usize::try_from(index).unwrap_or(0)
}

/// `s_i` fits in `u64` when it is stored: a small column is below `total`.
fn u64_from(v: u128) -> u64 {
    u64::try_from(v).unwrap_or(0)
}

fn weights_total(weights: &[u64]) -> Result<(u64, u32), Error> {
    if weights.is_empty() {
        return Err(invalid("weights", "must not be empty"));
    }
    let n = u32::try_from(weights.len())
        .map_err(|_| invalid("weights", "length must be below 2^32"))?;
    let mut total = 0_u64;
    for &w in weights {
        total = total
            .checked_add(w)
            .ok_or_else(|| invalid("weights", "sum must be below 2^64"))?;
    }
    if total == 0 {
        return Err(invalid("weights", "sum must be at least 1"));
    }
    Ok((total, n))
}

fn split(
    weights: &[u64],
    threshold: &mut [u64],
    work: &mut [u32],
    total: u64,
    n_wide: u128,
) -> Counts {
    let width = u128::from(total);
    let mut counts = Counts { small: 0, large: 0 };
    let n = weights.len();
    for (i, &w) in weights.iter().enumerate() {
        let area = u128::from(w) * n_wide;
        let index = as_u32(i);
        if area < width {
            write_u32(work, counts.small, index);
            write_u64(threshold, i, u64_from(area));
            counts.small += 1;
        } else {
            write_u32(work, n - 1 - counts.large, index);
            counts.large += 1;
        }
    }
    counts
}

fn pair(
    weights: &[u64],
    threshold: &mut [u64],
    alias: &mut [u32],
    work: &mut [u32],
    total: u64,
    n_wide: u128,
    counts: &mut Counts,
) {
    let n = weights.len();
    let width = u128::from(total);
    let mut rest: Option<u128> = None;
    while counts.small > 0 && counts.large > 0 {
        counts.small -= 1;
        let small = as_usize(read_u32(work, counts.small));
        let large = as_usize(read_u32(work, n - counts.large));
        let mut mass = rest.unwrap_or_else(|| u128::from(read_u64(weights, large)) * n_wide);
        write_u32(alias, small, as_u32(large));
        let deficit = u128::from(total - read_u64(threshold, small));
        mass -= deficit;
        if mass < width {
            write_u64(threshold, large, u64_from(mass));
            counts.large -= 1;
            write_u32(work, counts.small, as_u32(large));
            counts.small += 1;
            rest = None;
        } else {
            rest = Some(mass);
        }
    }
}

fn seal(threshold: &mut [u64], alias: &mut [u32], index: usize, total: u64) {
    write_u64(threshold, index, total);
    write_u32(alias, index, as_u32(index));
}

fn seal_rest(threshold: &mut [u64], alias: &mut [u32], work: &[u32], total: u64, counts: &Counts) {
    let n = work.len();
    for k in 0..counts.large {
        let index = as_usize(read_u32(work, n - counts.large + k));
        seal(threshold, alias, index, total);
    }
    for k in 0..counts.small {
        let index = as_usize(read_u32(work, k));
        seal(threshold, alias, index, total);
    }
}

/// Builds an exact alias table for integer `weights` into caller slices.
///
/// With `n` weights and `W` their sum, `s_i = w_i n` (a `u128` product). Indices with
/// `s_i < W` are small and the rest are large; both stacks share `work`. Each step pops a
/// small index `l` and pairs it with the large index `g` on top of the large stack:
/// `alias[l] = g` and the large column gives away `W - threshold[l]`. When that large column
/// then holds less than `W`, it becomes small. Columns still on either stack are full
/// (`threshold = W`, and `alias` is the index itself). The probability of index `i` is
/// `w_i / W` exactly. There is no tail: the support is those `n` indices, and a weight of 0
/// is never drawn.
///
/// `weights` must be non-empty, shorter than `2^32`, and have a sum in `1..2^64`.
/// `threshold`, `alias` and `work` must each have length `n`. The set-up allocates nothing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `weights` when `weights` is empty, has length
/// `2^32` or more, sums to 0, or sums to `2^64` or more. Named `threshold`, `alias` or `work`
/// when that slice's length is not `n`. Nothing is written when a check fails.
///
/// # Example
///
/// ```
/// use ricemath_sampling::alias::alias_build;
/// let mut threshold = [0_u64; 2];
/// let mut alias = [0_u32; 2];
/// let mut work = [0_u32; 2];
/// let total = alias_build(&[1, 3], &mut threshold, &mut alias, &mut work).unwrap();
/// assert_eq!(total, 4);
/// assert_eq!((threshold, alias), ([2, 4], [1, 1]));
/// ```
pub fn alias_build(
    weights: &[u64],
    threshold: &mut [u64],
    alias: &mut [u32],
    work: &mut [u32],
) -> Result<u64, Error> {
    let (total, n_u32) = weights_total(weights)?;
    let n = weights.len();
    if threshold.len() != n {
        return Err(invalid(
            "threshold",
            "length must equal the number of weights",
        ));
    }
    if alias.len() != n {
        return Err(invalid("alias", "length must equal the number of weights"));
    }
    if work.len() != n {
        return Err(invalid("work", "length must equal the number of weights"));
    }
    let n_wide = u128::from(n_u32);
    let mut counts = split(weights, threshold, work, total, n_wide);
    pair(weights, threshold, alias, work, total, n_wide, &mut counts);
    seal_rest(threshold, alias, work, total, &counts);
    Ok(total)
}

/// Draws one index from an alias table.
///
/// The draw is two calls of [`uniform_below`], in this order: `i` uniform in `0..n`
/// (`n` is `threshold.len()`), then `r` uniform in `0..total`. The result is `i` when
/// `r < threshold[i]`, and `alias[i]` otherwise. On success both words are drawn, even when
/// the threshold accepts `i`. When the table came from [`alias_build`], index `i` has
/// probability `w_i / total` exactly. The support is finite (no tail).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `threshold` when it is empty, `alias` when its
/// length differs, and `total` when `total` is 0. Those checks run before either draw.
/// After both draws, an alias that is not an index below `n` is [`Error::InvalidInput`]
/// named `alias` (only when that alias is the result). Also returns [`Error::NoConvergence`]
/// from [`uniform_below`].
///
/// # Example
///
/// ```
/// use ricemath_sampling::alias::alias_sample;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 { 0 }
/// }
/// // n = 1 and total = 4 are exact: both draws are 0, and 0 < 4, so the index is 0.
/// assert_eq!(alias_sample(&[4_u64], &[0_u32], 4, &mut Zero).unwrap(), 0);
/// ```
pub fn alias_sample<R: RandomSource>(
    threshold: &[u64],
    alias: &[u32],
    total: u64,
    rng: &mut R,
) -> Result<usize, Error> {
    if threshold.is_empty() {
        return Err(invalid("threshold", "must not be empty"));
    }
    if alias.len() != threshold.len() {
        return Err(invalid(
            "alias",
            "length must equal the number of thresholds",
        ));
    }
    if total == 0 {
        return Err(invalid("total", "must be at least 1"));
    }
    let n = u64::try_from(threshold.len())
        .map_err(|_| invalid("threshold", "length must fit in u64"))?;
    let i = uniform_below(n, rng)?;
    let r = uniform_below(total, rng)?;
    let index = usize::try_from(i).map_err(|_| invalid("threshold", "index does not fit"))?;
    if r < read_u64(threshold, index) {
        return Ok(index);
    }
    let choice = as_usize(read_u32(alias, index));
    if choice >= threshold.len() {
        return Err(invalid(
            "alias",
            "must name an index below the table length",
        ));
    }
    Ok(choice)
}
