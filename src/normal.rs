//! Normal samples: a 256-layer ziggurat with an exact exponential-rejection tail.
//!
//! [`standard_normal`] draws the layer and the sign from one word, accepts the rectangle
//! under the layer, and on a miss either calls [`normal_tail`] (layer 0) or tests the wedge.
//! [`normal`] is an affine map of a standard sample. The order of the draws is the order
//! below: a fixture replays it word for word.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::tables::{ZIGGURAT_F, ZIGGURAT_X};
use crate::uniform::{RandomSource, exact_from_u64, uniform_fine, uniform_open};

/// Rejected rounds before [`Error::NoConvergence`] in [`standard_normal`] and [`normal_tail`].
pub const ROUND_LIMIT: u32 = 1000;

fn table_at<T: Float>(table: &[u64], index: usize) -> T {
    let bits = table.get(index).copied().unwrap_or_default();
    T::from_f64(f64::from_bits(bits))
}

fn layer_uniform<T: Float>(word: u64) -> T {
    let digits = T::MANTISSA_DIGITS;
    let top = word.checked_shr(64 - digits).unwrap_or_default();
    let exp = i32::try_from(digits).unwrap_or_default();
    exact_from_u64::<T>(top).scale_pow2(-exp)
}

fn with_sign<T: Float>(x: T, negative: bool) -> T {
    if negative { -x } else { x }
}

fn check_a<T: Float>(a: T) -> Result<(), Error> {
    if !a.is_finite() {
        return Err(invalid("a", "must be finite"));
    }
    if a < T::ZERO {
        return Err(invalid("a", "must be at least 0"));
    }
    if a > T::ONE.scale_pow2(32) {
        return Err(invalid("a", "must be at most 2^32"));
    }
    Ok(())
}

fn check_normal<T: Float>(mean: T, standard_deviation: T) -> Result<(), Error> {
    if !mean.is_finite() {
        return Err(invalid("mean", "must be finite"));
    }
    if !standard_deviation.is_finite() {
        return Err(invalid("standard_deviation", "must be finite"));
    }
    if standard_deviation < T::ZERO {
        return Err(invalid("standard_deviation", "must be at least 0"));
    }
    Ok(())
}

/// Gives you a random number from the bell curve with centre 0 and spread 1. Use it as noise or as
/// a building block.
///
/// A standard normal sample (mean 0, variance 1) by the 256-layer ziggurat.
///
/// One word `w` sets the layer `i = w & 0xFF`, the sign (bit 8), and the uniform
/// `u` (the top `M` bits of `w` as a multiple of `2^-M`, `M` =
/// [`Float::MANTISSA_DIGITS`]), in `[0, 1)`. `X` and `F` are the ziggurat table rounded
/// to `T`. `x = u * X[i]`. When `x < X[i + 1]` the result is `x` with that sign. Layer 0
/// otherwise returns [`normal_tail`] at `X[1]` (the tail starts at `r`, about 3.654),
/// with the same sign. Any other layer draws `u2` from [`uniform_open`] and accepts when
/// `F[i] + u2 * (F[i + 1] - F[i]) < exp(-((1/2) * x) * x)`, written
/// `(-(HALF * x) * x)`.
///
/// The tail uses [`uniform_fine`], so a sample reaches about 41 in `f64` and about 17 in
/// `f32`.
///
/// # Usage
///
/// Use it for mean 0 and variance 1 values; for another mean or spread use [`normal`], and
/// for values beyond a point use [`normal_tail`] instead of rejecting samples yourself.
/// There are no parameters: only the random source, which must give 64 random bits.
/// Prefer `f64` for far tails (`f32` reaches about 17).
/// Common mistake: using a source that repeats one word, or gives only 32 random bits.
///
/// # Errors
///
/// [`Error::NoConvergence`] after [`ROUND_LIMIT`] rejected rounds, including a tail that
/// itself does not accept.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, standard_normal};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let z = standard_normal::<f64, _>(&mut Zero).unwrap();
/// assert_eq!(z.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`normal`] shifts and scales this value. [`normal_tail`] gives only the far end.
/// [`gamma`](fn@crate::gamma) and [`student_t`](crate::student_t) call it.
///
/// Read more about the method: [standard normal
/// distribution](https://en.wikipedia.org/wiki/Normal_distribution#Standard_normal_distribution).
///
/// # See also
///
/// - [`normal`]: the same sample with a mean and a standard deviation.
/// - [`normal_tail`]: only the values beyond a point `a >= 0`.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#standard_normal>
/// - Marsaglia, G., Tsang, W. W. (2000), The Ziggurat Method for Generating Random Variables, Journal of Statistical Software, 5(8), doi:10.18637/jss.v005.i08 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn standard_normal<T: Float, R: RandomSource>(rng: &mut R) -> Result<T, Error> {
    for _ in 0..ROUND_LIMIT {
        let word = rng.next_u64();
        let index = usize::try_from(word & 0xFF).unwrap_or_default();
        let negative = (word >> 8) & 1 == 1;
        let above = index.saturating_add(1);
        let x = layer_uniform::<T>(word) * table_at::<T>(&ZIGGURAT_X, index);
        if x < table_at::<T>(&ZIGGURAT_X, above) {
            return Ok(with_sign(x, negative));
        }
        if index == 0 {
            let tail = normal_tail(table_at::<T>(&ZIGGURAT_X, 1), rng)?;
            return Ok(with_sign(tail, negative));
        }
        let u2 = uniform_open::<T>(rng.next_u64());
        let left = table_at::<T>(&ZIGGURAT_F, index);
        let right = table_at::<T>(&ZIGGURAT_F, above);
        let y = left + u2 * (right - left);
        if y < (-(T::HALF * x) * x).exp() {
            return Ok(with_sign(x, negative));
        }
    }
    Err(Error::NoConvergence {
        reason: "standard_normal rejected every round",
    })
}

/// Gives you a random number from a bell curve with the centre and spread that you choose. Use it
/// for heights, measurement errors or noise.
///
/// A normal sample with the given mean and standard deviation.
///
/// The sample is `mean + standard_deviation * z` with `z` from [`standard_normal`].
/// `mean` must be finite. `standard_deviation` must be finite and at least 0. Both are
/// checked before any draw, `mean` first. A standard deviation of 0 still draws `z` and
/// returns `mean`.
///
/// # Usage
///
/// Use it for measurement noise and other bell-shaped values. `mean` (finite) and
/// `standard_deviation` (finite, `>= 0`) have the unit of the result. For mean 0 and
/// deviation 1 use [`standard_normal`]; for values beyond a point use [`normal_tail`].
/// Prefer `f64` for far tails (the standard factor reaches about 17 in `f32`).
/// Common mistake: passing the variance as `standard_deviation`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mean"` or `"standard_deviation"` when an input check fails
/// (no word is drawn). [`Error::NoValue`] when the affine result is not finite.
/// [`Error::NoConvergence`] from [`standard_normal`].
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, normal};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let y = normal::<f64, _>(2.0, 3.0, &mut Zero).unwrap();
/// assert_eq!(y.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// It calls [`standard_normal`]. For the far end use [`normal_tail`]. [`logistic`](crate::logistic)
/// is a similar shape with heavier tails.
///
/// Read more about the method: [normal
/// distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
///
/// - [`standard_normal`]: the value `z` that this function shifts and scales.
/// - [`normal_tail`]: a standard value conditioned to be large.
/// - [`crate::logistic`]: a similar shape with heavier tails.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#normal>
/// - Status: complete.
pub fn normal<T: Float, R: RandomSource>(
    mean: T,
    standard_deviation: T,
    rng: &mut R,
) -> Result<T, Error> {
    check_normal(mean, standard_deviation)?;
    let z = standard_normal(rng)?;
    let y = mean + standard_deviation * z;
    if y.is_finite() {
        Ok(y)
    } else {
        Err(Error::NoValue {
            reason: "normal result is not finite",
        })
    }
}

/// Gives you a random number from the bell curve that is known to be above a limit. Use it to study
/// rare, large values.
///
/// A standard normal sample conditioned on `x > a`, by exponential rejection.
///
/// `lam = (a + sqrt(a * a + 4)) * (1/2)`. Each round draws two [`uniform_fine`] values
/// and sets `e = -ln(u1)`, `x = a + e / lam`, `d = x - lam`. The round accepts when
/// `ln(u2) <= -(HALF * d) * d`. Both uniforms are [`uniform_fine`], so an accepted value
/// reaches about `lam + 37.6` in `f64` and about `lam + 13.2` in `f32`.
///
/// `a` must be finite and in `0..=2^32`. The check runs before any draw.
///
/// # Usage
///
/// Use it when you need only standard normal values above `a`, such as rare large errors.
/// `a` is in standard deviations (no unit), in `0..=2^32`. For a mean `m` and deviation `s`,
/// pass `a = (limit - m) / s` and return `m + s * x`. For all values use [`standard_normal`].
/// In `f32` an accepted value reaches less far above `lam` (see above).
/// Common mistakes: passing a limit in data units; a negative `a`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a"` when `a` is not finite, is negative, or is above `2^32`
/// (no word is drawn). [`Error::NoConvergence`] after [`ROUND_LIMIT`] rejected rounds.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, normal_tail};
/// struct Half;
/// impl RandomSource for Half {
///     fn next_u64(&mut self) -> u64 {
///         1_u64 << 63
///     }
/// }
/// let y = normal_tail::<f64, _>(0.0, &mut Half).unwrap();
/// assert!(y > 0.2 && y < 0.4);
/// ```
///
/// # How it fits
///
/// [`standard_normal`] calls it for its own tail. [`normal`] gives the whole pattern with a mean
/// and a spread.
///
/// Read more about the method: [rejection
/// sampling](https://en.wikipedia.org/wiki/Rejection_sampling).
///
/// # See also
///
/// - [`standard_normal`]: the whole distribution; it calls this for its tail.
/// - [`normal`]: samples with a mean and a standard deviation.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#normal_tail>
/// - Robert, C. P. (1995), Simulation of truncated normal variables, Statistics and Computing, 5(2), pages 121-125, doi:10.1007/bf00143942 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn normal_tail<T: Float, R: RandomSource>(a: T, rng: &mut R) -> Result<T, Error> {
    check_a(a)?;
    let lam = (a + (a * a + T::from_u32(4)).sqrt()) * T::HALF;
    for _ in 0..ROUND_LIMIT {
        let e = -uniform_fine::<T, R>(rng).ln();
        let t = e / lam;
        let x = a + t;
        let u = uniform_fine::<T, R>(rng);
        let d = x - lam;
        if u.ln() <= -(T::HALF * d) * d {
            return Ok(x);
        }
    }
    Err(Error::NoConvergence {
        reason: "normal_tail rejected every round",
    })
}

fn check_interval<T: Float>(lower: T, upper: T) -> Result<(), Error> {
    if lower.is_nan() {
        return Err(invalid("lower", "must not be NaN"));
    }
    if upper.is_nan() {
        return Err(invalid("upper", "must not be NaN"));
    }
    if lower >= upper {
        return Err(invalid("upper", "must be above lower"));
    }
    Ok(())
}

/// Accepts `z` in `[lo, lo + width]` by the uniform proposal; `log_ratio(z)` is the log of the
/// acceptance probability.
fn uniform_proposal<T: Float, R: RandomSource>(
    lo: T,
    hi: T,
    log_ratio: impl Fn(T) -> T,
    rng: &mut R,
) -> Result<T, Error> {
    let width = hi - lo;
    for _ in 0..ROUND_LIMIT {
        let u = uniform_open::<T>(rng.next_u64());
        let z = (lo + width * u).min(hi);
        if uniform_fine::<T, R>(rng).ln() <= log_ratio(z) {
            return Ok(z);
        }
    }
    Err(Error::NoConvergence {
        reason: "normal_truncated rejected every round",
    })
}

fn truncated_core<T: Float, R: RandomSource>(lo: T, hi: T, rng: &mut R) -> Result<T, Error> {
    let width = hi - lo;
    if lo >= T::ZERO {
        if width <= T::ONE / lo.max(T::ONE) {
            let lo2 = lo * lo;
            return uniform_proposal(lo, hi, |z| (lo2 - z * z) * T::HALF, rng);
        }
        for _ in 0..ROUND_LIMIT {
            let z = normal_tail(lo, rng)?;
            if z <= hi {
                return Ok(z);
            }
        }
    } else if width >= (T::TWO * T::PI).sqrt() {
        for _ in 0..ROUND_LIMIT {
            let z = standard_normal::<T, R>(rng)?;
            if z >= lo && z <= hi {
                return Ok(z);
            }
        }
    } else {
        return uniform_proposal(lo, hi, |z| -(T::HALF * z) * z, rng);
    }
    Err(Error::NoConvergence {
        reason: "normal_truncated rejected every round",
    })
}

/// A standard normal sample conditioned on `lower <= x <= upper`, by rejection.
///
/// The ends may be infinite. When `upper <= 0` the interval is mirrored to
/// `[-upper, -lower]` and the sample is negated. For `lower >= 0`: when
/// `upper - lower <= 1 / max(lower, 1)`, each round draws `z = lower + (upper - lower) u`
/// with `u` from [`uniform_open`] and accepts when `ln(v) <= (lower^2 - z^2) / 2`, `v` from
/// [`uniform_fine`]; otherwise [`normal_tail`] at `lower` is drawn until `z <= upper`.
/// For `lower < 0 < upper`: when `upper - lower >= sqrt(2 pi)`, [`standard_normal`] is
/// drawn until it is in range; otherwise the uniform proposal accepts when
/// `ln(v) <= -z^2 / 2`. The method follows Robert (1995); no text was read.
///
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: Robert (1995), Simulation of truncated normal variables (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use it for a standard normal value limited to `[lower, upper]`. An end may be infinite.
/// For a general mean and spread use [`normal_between`].
/// Common mistake: passing the ends in the scale of the data, not standardised.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"lower"` or `"upper"` for a NaN end or `lower >= upper` (no word
/// is drawn). [`Error::InvalidInput`] `"a"` from [`normal_tail`] when the mirrored lower end
/// is above `2^32`. [`Error::NoConvergence`] after [`ROUND_LIMIT`] rejected rounds.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::normal::normal_truncated;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Half;
/// impl RandomSource for Half {
///     fn next_u64(&mut self) -> u64 {
///         1_u64 << 63
///     }
/// }
/// let y = normal_truncated::<f64, _>(-0.1, 0.1, &mut Half).unwrap();
/// assert!((-0.1..=0.1).contains(&y));
/// assert!(normal_truncated::<f64, _>(1.0, 1.0, &mut Half).is_err());
/// ```
///
/// # See also
///
/// - [`normal_between`]: the same with a mean and a standard deviation.
/// - [`normal_tail`]: the one-sided tail.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#normal_truncated>
/// - Robert, C. P. (1995), Simulation of truncated normal variables, Statistics and Computing, 5(2), pages 121-125, doi:10.1007/bf00143942 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn normal_truncated<T: Float, R: RandomSource>(
    lower: T,
    upper: T,
    rng: &mut R,
) -> Result<T, Error> {
    check_interval(lower, upper)?;
    if upper <= T::ZERO {
        return Ok(-truncated_core(-upper, -lower, rng)?);
    }
    truncated_core(lower, upper, rng)
}

/// A normal sample with the given mean and standard deviation, conditioned on
/// `lower <= x <= upper`.
///
/// The ends are standardised, `(end - mean) / std_dev`, and [`normal_truncated`] is drawn;
/// the result is `mean + std_dev * z`, limited to `[lower, upper]`. `mean` must be finite and
/// `std_dev` finite and above 0; both are checked first.
///
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: Robert (1995), Simulation of truncated normal variables (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use it for a normal value with `mean` and `std_dev` that must stay in `[lower, upper]`.
/// Common mistake: passing the variance as `std_dev`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mean"`, `"std_dev"`, `"lower"` or `"upper"` (no word is drawn).
/// [`Error::NoValue`] when the result is not finite. The errors of [`normal_truncated`].
///
/// # Examples
///
/// ```
/// use ricemath_sampling::normal::normal_between;
/// use ricemath_sampling::uniform::RandomSource;
/// struct Half;
/// impl RandomSource for Half {
///     fn next_u64(&mut self) -> u64 {
///         1_u64 << 63
///     }
/// }
/// let y = normal_between::<f64, _>(10.0, 2.0, 9.0, 11.0, &mut Half).unwrap();
/// assert!((9.0..=11.0).contains(&y));
/// ```
///
/// # See also
///
/// - [`normal_truncated`]: the standardised version.
/// - [`normal`]: the untruncated draw.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#normal_between>
/// - Robert, C. P. (1995), Simulation of truncated normal variables, Statistics and Computing, 5(2), pages 121-125, doi:10.1007/bf00143942 (algorithm; not read; only the publication data were checked).
/// - Status: open gap, no source text was read; locator missing.
pub fn normal_between<T: Float, R: RandomSource>(
    mean: T,
    std_dev: T,
    lower: T,
    upper: T,
    rng: &mut R,
) -> Result<T, Error> {
    if !mean.is_finite() {
        return Err(invalid("mean", "must be finite"));
    }
    if !(std_dev.is_finite() && std_dev > T::ZERO) {
        return Err(invalid("std_dev", "must be finite and above 0"));
    }
    let z = normal_truncated((lower - mean) / std_dev, (upper - mean) / std_dev, rng)?;
    let y = (mean + std_dev * z).max(lower).min(upper);
    if y.is_finite() {
        Ok(y)
    } else {
        Err(Error::NoValue {
            reason: "normal_between result is not finite",
        })
    }
}

/// The entry `index` of a slice whose length the caller checked (an error, not a panic).
fn entry<T: Float>(items: &[T], index: usize) -> Result<T, Error> {
    items
        .get(index)
        .copied()
        .ok_or_else(|| invalid("index", "outside the matrix"))
}

/// Set the entry `index` of a slice whose length the caller checked.
fn set_entry<T: Float>(items: &mut [T], index: usize, value: T) -> Result<(), Error> {
    *items
        .get_mut(index)
        .ok_or_else(|| invalid("index", "outside the matrix"))? = value;
    Ok(())
}

/// The lower Cholesky factor `L` of a symmetric positive definite matrix, so that `L L^T`
/// equals `covariance`.
///
/// Both matrices are row-major `n` by `n`. Row `i` runs over `j <= i`:
/// `s = c_ij - sum_{k<j} L_ik L_jk` (the sum from `k = 0` up). For `j < i` the entry is
/// `L_ij = s / L_jj`; for `j = i` the pivot `s` must be above 0 and `L_ii = sqrt(s)`. The
/// part above the diagonal is set to 0.
///
/// `f32` or `f64`: the factorisation is computed in the type `T` and draws nothing; prefer `f64` for a covariance that is nearly singular.
/// Citation: Cholesky factorisation (`spec/multivariate_normal.yaml`) (`read: none`, locator `missing`).
///
/// # Usage
///
/// Use it once for a covariance matrix, then pass `lower` to [`multivariate_normal`] for
/// each sample. The unit of `lower` is the unit of the deviation (the root of `covariance`).
/// Common mistakes: a matrix that is only nearly symmetric; a column-major layout; a
/// matrix with a zero eigenvalue (a pivot of 0 is an error).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n"` when `n` is 0 or `n * n` overflows; `"covariance"` or
/// `"lower"` when a slice does not have `n * n` entries; `"covariance"` when an entry is
/// not finite, the matrix is not exactly symmetric, or a pivot is not above 0. On an
/// error `lower` may hold a partial factor.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::normal::cholesky_lower;
/// let mut lower = [0.0_f64; 4];
/// cholesky_lower(&[4.0, 2.0, 2.0, 5.0], 2, &mut lower).unwrap();
/// assert_eq!(lower, [2.0, 0.0, 1.0, 2.0]);
/// assert!(cholesky_lower(&[1.0, 2.0, 2.0, 1.0], 2, &mut lower).is_err());
/// ```
///
/// # See also
///
/// - [`multivariate_normal`]: draws a sample with this factor.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#cholesky_lower>
/// - Status: complete.
pub fn cholesky_lower<T: Float>(covariance: &[T], n: usize, lower: &mut [T]) -> Result<(), Error> {
    let nn = n
        .checked_mul(n)
        .filter(|&v| v > 0)
        .ok_or_else(|| invalid("n", "must be at least 1 and n * n must fit"))?;
    if covariance.len() != nn {
        return Err(invalid("covariance", "must have n * n entries"));
    }
    if lower.len() != nn {
        return Err(invalid("lower", "must have n * n entries"));
    }
    if covariance.iter().any(|c| !c.is_finite()) {
        return Err(invalid("covariance", "must be finite"));
    }
    for i in 0..n {
        for j in 0..i {
            if entry(covariance, i * n + j)? != entry(covariance, j * n + i)? {
                return Err(invalid("covariance", "must be exactly symmetric"));
            }
        }
    }
    lower.fill(T::ZERO);
    for i in 0..n {
        for j in 0..=i {
            let mut s = entry(covariance, i * n + j)?;
            for k in 0..j {
                s = s - entry(lower, i * n + k)? * entry(lower, j * n + k)?;
            }
            if i == j {
                if !(s > T::ZERO && s.is_finite()) {
                    return Err(invalid("covariance", "must be positive definite"));
                }
                set_entry(lower, i * n + i, s.sqrt())?;
            } else {
                set_entry(lower, i * n + j, s / entry(lower, j * n + j)?)?;
            }
        }
    }
    Ok(())
}

/// A multivariate normal sample `mean + L z` from a lower Cholesky factor `L`.
///
/// `n = mean.len()`. First `z_i = `[`standard_normal`] for `i` in index order, stored in
/// `out`. Then for `i` from `n - 1` down to 0: `out_i = mean_i + sum_{j<=i} L_ij z_j` (the
/// sum from `j = 0` up). The loop order keeps the `z_j` with `j < i` in `out` until they are
/// used, so no scratch is needed. `lower` is row-major `n` by `n`; only the part on and
/// under the diagonal is read.
///
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: Cholesky factorisation and the affine map of standard normal values (`spec/multivariate_normal.yaml`) (`read: none`, locator `missing`).
///
/// # Usage
///
/// Get `lower` from [`cholesky_lower`] of the covariance. `mean`, `out` and the entries of
/// `lower` are in the unit of the variable. Common mistakes: passing the covariance and not
/// its factor; a `lower` that is not row-major.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mean"` when it is empty or not finite; `"lower"` when it does
/// not have `n * n` entries, is not finite, or has a diagonal entry that is not above 0;
/// `"out"` when its length is not `n` (no word is drawn). [`Error::NoValue`] when a result
/// is not finite; [`standard_normal`] errors pass through. On an error `out` may be changed.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::{RandomSource, normal::multivariate_normal};
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let mut out = [0.0_f64; 2];
/// multivariate_normal(&[1.0, 2.0], &[1.0, 0.0, 0.5, 1.0], &mut out, &mut Zero).unwrap();
/// assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`cholesky_lower`]: the factor of a covariance matrix.
/// - [`normal`]: one variable.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#multivariate_normal>
/// - Status: complete.
pub fn multivariate_normal<T: Float, R: RandomSource>(
    mean: &[T],
    lower: &[T],
    out: &mut [T],
    rng: &mut R,
) -> Result<(), Error> {
    let n = mean.len();
    if n == 0 || mean.iter().any(|m| !m.is_finite()) {
        return Err(invalid("mean", "must be not empty and finite"));
    }
    if n.checked_mul(n) != Some(lower.len())
        || lower.iter().any(|l| !l.is_finite())
        || (0..n).any(|i| !lower.get(i * n + i).is_some_and(|&d| d > T::ZERO))
    {
        return Err(invalid(
            "lower",
            "must be n * n finite entries with a diagonal above 0",
        ));
    }
    if out.len() != n {
        return Err(invalid("out", "must have the length of mean"));
    }
    for z in out.iter_mut() {
        *z = standard_normal(rng)?;
    }
    for i in (0..n).rev() {
        let mut acc = T::ZERO;
        for j in 0..=i {
            acc = acc + entry(lower, i * n + j)? * entry(out, j)?;
        }
        let y = entry(mean, i)? + acc;
        if !y.is_finite() {
            return Err(Error::NoValue {
                reason: "multivariate_normal result is not finite",
            });
        }
        set_entry(out, i, y)?;
    }
    Ok(())
}

/// A uniform direction on the unit sphere in `out.len()` dimensions.
/// Draw normals in index order, compute their squared norm with compensated summation,
/// and divide by its square root. A zero norm retries the entire vector.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: Muller (1959), CACM (`read: none`, locator `missing`).
///
/// # Usage
/// Supply 1 through `u32::MAX` entries. For volume samples use [`unit_ball`].
/// # Errors
/// [`Error::InvalidInput`] `"out"` for an unsupported length, before any draw.
/// [`Error::NoConvergence`] after [`ROUND_LIMIT`] zero norms; normal errors pass through.
/// # Examples
/// ```
/// use ricemath_sampling::{RandomSource, normal::unit_sphere};
/// struct Half; impl RandomSource for Half { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let mut out = [0.0_f64; 1]; unit_sphere(&mut out, &mut Half).unwrap();
/// assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`unit_ball`] for volume samples; [`standard_normal`] for each unnormalized component.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#unit_sphere>
/// - Muller, M. E. (1959), A note on a method for generating points uniformly on n -dimensional spheres, Communications of the ACM, 2(4), pages 19-20, doi:10.1145/377939.377946 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn unit_sphere<T: Float, R: RandomSource>(out: &mut [T], rng: &mut R) -> Result<(), Error> {
    if out.is_empty() || u32::try_from(out.len()).is_err() {
        return Err(invalid("out", "length must be from 1 through u32::MAX"));
    }
    for _ in 0..ROUND_LIMIT {
        let (mut sum, mut correction) = (T::ZERO, T::ZERO);
        for v in out.iter_mut() {
            *v = standard_normal(rng)?;
            let y = *v * *v - correction;
            let t = sum + y;
            correction = (t - sum) - y;
            sum = t;
        }
        let radius = sum.sqrt();
        if radius > T::ZERO {
            for v in out.iter_mut() {
                *v = *v / radius;
            }
            return Ok(());
        }
    }
    Err(Error::NoConvergence {
        reason: "unit_sphere drew only zero norms",
    })
}
/// A uniform point in the unit ball in `out.len()` dimensions.
/// Draw [`unit_sphere`], then one word for [`uniform_open`]; scale by `exp(ln(U) / d)`.
/// `f32` or `f64`: the same method and the same order of the draws, computed in the type `T`; `f32` keeps about 7 significant digits, so prefer `f64` for far tails and for many digits.
/// Citation: Muller (1959), CACM (`read: none`, locator `missing`).
///
/// # Usage
/// Supply 1 through `u32::MAX` entries. A uniform radius would bias samples to the center.
/// # Errors
/// [`Error::InvalidInput`] `"out"` for an unsupported length, before any draw.
/// [`unit_sphere`] errors pass through; `out` may be partially changed.
/// # Examples
/// ```
/// use ricemath_sampling::{RandomSource, normal::unit_ball};
/// struct Half; impl RandomSource for Half { fn next_u64(&mut self) -> u64 { 1 << 63 } }
/// let mut out = [0.0_f64; 2]; unit_ball(&mut out, &mut Half).unwrap();
/// assert!(out.iter().map(|x| x * x).sum::<f64>() <= 1.0);
/// ```
/// # See also
/// [`unit_sphere`] for surface samples; [`uniform_open`] for the radial probability.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/normal.md#unit_ball>
/// - Muller, M. E. (1959), A note on a method for generating points uniformly on n -dimensional spheres, Communications of the ACM, 2(4), pages 19-20, doi:10.1145/377939.377946 (see-also; not read; only the publication data were checked).
/// - Status: complete.
pub fn unit_ball<T: Float, R: RandomSource>(out: &mut [T], rng: &mut R) -> Result<(), Error> {
    let d = u32::try_from(out.len()).map_err(|_| invalid("out", "length exceeds u32::MAX"))?;
    unit_sphere(out, rng)?;
    let radius = (uniform_open::<T>(rng.next_u64()).ln() / T::from_u32(d)).exp();
    for v in out {
        *v = *v * radius;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/normal.rs"]
mod forms;
pub use forms::*;
