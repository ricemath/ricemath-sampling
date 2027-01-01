//! An exact alias table (Walker; the linear set-up of Vose) from integer weights, in caller
//! slices.
//!
//! Items (the spec file holds the formula, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn alias_build(weights: &[u64], threshold: &mut [u64], alias: &mut [u32], work: &mut [u32]) -> Result<u64, Error>
//! pub fn alias_weights_from_float<T: Float>(weights: &[T], scaled: &mut [u64]) -> Result<u32, Error>
//! pub fn alias_build_float<T: Float>(weights: &[T], scaled: &mut [u64], threshold: &mut [u64], alias: &mut [u32], work: &mut [u32]) -> Result<u64, Error>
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

use crate::error::{Error, invalid};
use crate::uniform::{RandomSource, uniform_below};

/// How many indices sit on the small stack and on the large stack inside `work`.
struct Counts {
    small: usize,
    large: usize,
}

fn read<T: Copy + Default>(slice: &[T], index: usize) -> T {
    slice.get(index).copied().unwrap_or_default()
}

fn write<T>(slice: &mut [T], index: usize, value: T) {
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
            write(work, counts.small, index);
            write(threshold, i, u64_from(area));
            counts.small += 1;
        } else {
            write(work, n - 1 - counts.large, index);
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
        let small = as_usize(read(work, counts.small));
        let large = as_usize(read(work, n - counts.large));
        let mut mass = rest.unwrap_or_else(|| u128::from(read(weights, large)) * n_wide);
        write(alias, small, as_u32(large));
        let deficit = u128::from(total - read(threshold, small));
        mass -= deficit;
        if mass < width {
            write(threshold, large, u64_from(mass));
            counts.large -= 1;
            write(work, counts.small, as_u32(large));
            counts.small += 1;
            rest = None;
        } else {
            rest = Some(mass);
        }
    }
}

fn seal_rest(threshold: &mut [u64], alias: &mut [u32], work: &[u32], total: u64, counts: &Counts) {
    let n = work.len();
    let large = (0..counts.large).map(|k| n - counts.large + k);
    for k in large.chain(0..counts.small) {
        let index = as_usize(read(work, k));
        write(threshold, index, total);
        write(alias, index, as_u32(index));
    }
}

/// Prepares a table so that you can pick items with unequal chances very fast. Use it once, then
/// pick many times.
///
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
/// # Usage
///
/// Use it to draw many indices from the same weights: build once, then call [`alias_sample`].
/// `weights` are integer counts (no unit): length in `1..2^32`, sum in `1..2^64`. Scale float
/// weights to integers yourself. For a single yes/no trial use [`crate::bernoulli_ratio`].
/// Common mistakes: work slices that are not as long as `weights`, or dropping the returned
/// sum, which [`alias_sample`] needs as `total`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `weights` when `weights` is empty, has length
/// `2^32` or more, sums to 0, or sums to `2^64` or more. Named `threshold`, `alias` or `work`
/// when that slice's length is not `n`. Nothing is written when a check fails.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::alias_build;
/// let mut threshold = [0_u64; 2];
/// let mut alias = [0_u32; 2];
/// let mut work = [0_u32; 2];
/// let total = alias_build(&[1, 3], &mut threshold, &mut alias, &mut work).unwrap();
/// assert_eq!(total, 4);
/// assert_eq!((threshold, alias), ([2, 4], [1, 1]));
/// ```
///
/// # How it fits
///
/// Call it once, then call [`alias_sample`] as often as you want. For a single trial of one fixed
/// ratio use [`bernoulli_ratio`](crate::bernoulli_ratio).
///
/// Read more about the method: [alias table](https://en.wikipedia.org/wiki/Alias_method).
///
/// # See also
///
/// - [`alias_sample`]: draws an index from the table built here.
/// - [`crate::bernoulli_ratio`]: one exact trial of an integer ratio, with no table.
/// - [`crate::weighted_reservoir_offer`]: weighted choice from a stream.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/alias.md#alias_build>
/// - Walker, A. J. (1977), An Efficient Method for Generating Discrete Random Variables with General Distributions, ACM Transactions on Mathematical Software, 3(3), pages 253-256, doi:10.1145/355744.355749 (algorithm; not read; only the publication data were checked).
/// - Vose, M. D. (1991), A linear algorithm for generating random numbers with a given distribution, IEEE Transactions on Software Engineering, 17(9), pages 972-975, doi:10.1109/32.92917 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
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

/// Picks one item from a prepared table. An item with a higher weight comes more often. Use it for
/// a loaded die or a lottery.
///
/// Draws one index from an alias table.
///
/// The draw is two calls of [`uniform_below`], in this order: `i` uniform in `0..n`
/// (`n` is `threshold.len()`), then `r` uniform in `0..total`. The result is `i` when
/// `r < threshold[i]`, and `alias[i]` otherwise. On success both words are drawn, even when
/// the threshold accepts `i`. When the table came from [`alias_build`], index `i` has
/// probability `w_i / total` exactly. The support is finite (no tail).
///
/// # Usage
///
/// Use it after [`alias_build`], once for each index. Pass the `threshold` and `alias` slices
/// of that call and its returned sum as `total` (at least 1). Indices start at 0. For one
/// uniform index with no weights use [`crate::uniform_below`].
/// Common mistakes: passing the number of weights as `total`, or mixing slices of two tables.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `threshold` when it is empty, `alias` when its
/// length differs, and `total` when `total` is 0. Those checks run before either draw.
/// After both draws, an alias that is not an index below `n` is [`Error::InvalidInput`]
/// named `alias` (only when that alias is the result). Also returns [`Error::NoConvergence`]
/// from [`uniform_below`].
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, alias_sample};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 { 0 }
/// }
/// // n = 1 and total = 4 are exact: both draws are 0, and 0 < 4, so the index is 0.
/// assert_eq!(alias_sample(&[4_u64], &[0_u32], 4, &mut Zero).unwrap(), 0);
/// // The table of the weights [1, 3]: i = 0 and r = 0 < 2, so the index is 0.
/// assert_eq!(alias_sample(&[2_u64, 4], &[1_u32, 1], 4, &mut Zero).unwrap(), 0);
/// ```
///
/// # How it fits
///
/// Call [`alias_build`] first. For equal chances [`uniform_below`] is enough.
///
/// Read more about the method: [alias method](https://en.wikipedia.org/wiki/Alias_method).
///
/// # See also
///
/// - [`alias_build`]: makes the table that this function reads.
/// - [`crate::uniform_below`]: one unweighted index; each sample calls it twice.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/alias.md#alias_sample>
/// - Walker, A. J. (1977), An Efficient Method for Generating Discrete Random Variables with General Distributions, ACM Transactions on Mathematical Software, 3(3), pages 253-256, doi:10.1145/355744.355749 (algorithm; not read; only the publication data were checked).
/// - Vose, M. D. (1991), A linear algorithm for generating random numbers with a given distribution, IEEE Transactions on Software Engineering, 17(9), pages 972-975, doi:10.1109/32.92917 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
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
    if r < read(threshold, index) {
        return Ok(index);
    }
    let choice = as_usize(read(alias, index));
    if choice >= threshold.len() {
        return Err(invalid(
            "alias",
            "must name an index below the table length",
        ));
    }
    Ok(choice)
}

/// Converts finite nonnegative float weights to exact integer weights with a shared binary shift.
///
/// The largest shift whose floored weights sum below `2^64` is used. The result is exact up to
/// discarded low bits; the return value counts weights whose fractional bits were discarded.
///
/// # Errors
///
/// Returns `InvalidInput` named `weights` for an empty slice, invalid value, or all-zero input;
/// returns `InvalidInput` named `scaled` when output length differs.
///
/// `f32` or `f64`: each weight is converted exactly, so an `f32` and an `f64` slice of the same values give the same integer weights.
/// Citation: none; the conversion was derived for this crate (`spec/alias_float.yaml`).
///
/// # Usage
///
/// Use the returned integer weights with [`alias_build`]. Caller provides `scaled` with the
/// same length as `weights`; no allocation occurs.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::alias::alias_weights_from_float;
/// let mut scaled = [0; 2];
/// assert_eq!(alias_weights_from_float(&[0.5_f64, 0.25], &mut scaled), Ok(0));
/// assert_eq!(scaled, [1_u64 << 63, 1_u64 << 62]);
/// ```
///
/// # See also
///
/// - [`alias_build_float`]: converts weights and builds the table in one call.
/// - [`alias_build`]: builds a table from integer weights.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/alias.md#alias_weights_from_float>
/// - Status: open gap, no source named and no derivation written yet.
pub fn alias_weights_from_float<T: crate::float::Float>(
    weights: &[T],
    scaled: &mut [u64],
) -> Result<u32, Error> {
    if weights.is_empty() {
        return Err(invalid("weights", "must not be empty"));
    }
    if scaled.len() != weights.len() {
        return Err(invalid("scaled", "length must equal the number of weights"));
    }
    for &weight in weights {
        if !weight.is_finite() || weight < T::ZERO {
            return Err(invalid("weights", "must be finite and nonnegative"));
        }
    }
    if !weights.iter().any(|weight| *weight > T::ZERO) {
        return Err(invalid("weights", "sum must be positive"));
    }
    let mut shift = -2200_i32;
    loop {
        let mut sum = 0_u128;
        for &weight in weights {
            let (sig, exp) = weight.decompose();
            let power = exp.saturating_add(shift);
            let term = if sig == 0 || power < 0 {
                0
            } else if power >= 128 {
                u128::MAX
            } else {
                u128::from(sig) << u32::try_from(power).unwrap_or(0)
            };
            sum = sum.saturating_add(term);
            if sum >= (1_u128 << 64) {
                break;
            }
        }
        if sum >= (1_u128 << 64) {
            shift -= 1;
            break;
        }
        shift += 1;
    }
    let mut lost = 0_u32;
    for (index, &weight) in weights.iter().enumerate() {
        let (sig, exp) = weight.decompose();
        let power = exp.saturating_add(shift);
        let (value, discarded) = if sig == 0 {
            (0, false)
        } else if power >= 0 {
            (u128::from(sig) << u32::try_from(power).unwrap_or(0), false)
        } else {
            let bits = u32::try_from(power.saturating_neg()).unwrap_or(u32::MAX);
            (
                u128::from(if bits >= 64 { 0 } else { sig >> bits }),
                bits >= 64 || (bits > 0 && (sig & ((1_u64 << bits) - 1)) != 0),
            )
        };
        if let Some(slot) = scaled.get_mut(index) {
            *slot =
                u64::try_from(value).map_err(|_| invalid("weights", "scaled sum exceeds range"))?;
        }
        if discarded {
            lost = lost.saturating_add(1);
        }
    }
    Ok(lost)
}

/// Converts float weights and builds their alias table in caller-provided slices.
///
/// # Errors
///
/// Returns input errors from [`alias_weights_from_float`] or [`alias_build`].
///
/// `f32` or `f64`: each weight is converted exactly and the table is integer, so an `f32` and an `f64` slice of the same values give the same table.
/// Citation: none; the conversion was derived for this crate (`spec/alias_float.yaml`).
///
/// # Usage
///
/// Provide four output slices with the same length as `weights`. The `scaled` slice receives
/// the integer weights, and the other slices hold the alias table and work area.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::alias::alias_build_float;
/// let (mut scaled, mut threshold, mut alias, mut work) = ([0; 1], [0; 1], [0; 1], [0; 1]);
/// assert_eq!(alias_build_float(&[1.0_f64], &mut scaled, &mut threshold, &mut alias, &mut work), Ok(1_u64 << 63));
/// ```
///
/// # See also
///
/// - [`alias_weights_from_float`]: scales weights without building a table.
/// - [`alias_sample`]: draws an index from the built table.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/alias.md#alias_build_float>
/// - Status: open gap, no source named and no derivation written yet.
pub fn alias_build_float<T: crate::float::Float>(
    weights: &[T],
    scaled: &mut [u64],
    threshold: &mut [u64],
    alias: &mut [u32],
    work: &mut [u32],
) -> Result<u64, Error> {
    alias_weights_from_float(weights, scaled)?;
    alias_build(scaled, threshold, alias, work)
}

#[rustfmt::skip]
#[path = "generated/alias.rs"]
mod forms;
pub use forms::*;
