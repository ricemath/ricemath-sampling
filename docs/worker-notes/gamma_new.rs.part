
/// Dirichlet sample into `out`: `out[i] = g_i / s`.
///
/// `g_i` is `gamma(alpha[i], 1)`, drawn in index order, and `s` is the sum of the `g_i` in
/// that order. A sample lies in `[0, 1]` and sums to 1 up to rounding. A small `alpha[i]`
/// can underflow its component to `0`.
///
/// `alpha` must not be empty, each `alpha[i]` must be finite and `> 0`, and `out` must
/// have the length of `alpha`, checked in that order before any draw.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"alpha"` or `"out"` when an input check fails (no word is
/// drawn and `out` is not changed). [`Error::NoValue`] when `s` is 0 or not finite, or a
/// gamma is not finite. [`Error::NoConvergence`] from the gamma loop or
/// [`standard_normal`]. After an error from a draw, `out` holds no sample.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let mut out = [0.0_f64; 2];
/// ricemath_sampling::gamma::dirichlet(&[2.0, 2.0], &mut out, &mut Zero).unwrap();
/// assert_eq!(out, [0.5, 0.5]);
/// ```
pub fn dirichlet<T: Float, R: RandomSource>(
    alpha: &[T],
    out: &mut [T],
    rng: &mut R,
) -> Result<(), Error> {
    if alpha.is_empty() {
        return Err(invalid("alpha", "must not be empty"));
    }
    for &a in alpha {
        positive(a, "alpha")?;
    }
    if out.len() != alpha.len() {
        return Err(invalid("out", "must have the length of alpha"));
    }
    let mut sum = T::ZERO;
    for (slot, &a) in out.iter_mut().zip(alpha) {
        *slot = gamma(a, T::ONE, rng)?;
        sum = sum + *slot;
    }
    if sum_is_zero(sum) || !sum.is_finite() {
        return Err(Error::NoValue {
            reason: "dirichlet sum is zero or not finite",
        });
    }
    for slot in out {
        *slot = *slot / sum;
    }
    Ok(())
}

/// Fisher F sample: `(chi_squared(d1) / d1) / (chi_squared(d2) / d2)`.
///
/// The chi-squared of `d1` is drawn first. `d1` and `d2` must be finite and `> 0`,
/// checked in that order before any draw. A finite sample is `>= 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d1"` or `"d2"` when an input check fails (no word is drawn).
/// [`Error::NoValue`] when a chi-squared or the quotient is not finite.
/// [`Error::NoConvergence`] from the gamma loop or [`standard_normal`].
///
/// # Examples
///
/// ```
/// use ricemath_sampling::uniform::RandomSource;
/// struct Zero;
/// impl RandomSource for Zero {
///     fn next_u64(&mut self) -> u64 {
///         0
///     }
/// }
/// let y = ricemath_sampling::gamma::fisher_f::<f64, _>(4.0, 4.0, &mut Zero).unwrap();
/// assert_eq!(y.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn fisher_f<T: Float, R: RandomSource>(d1: T, d2: T, rng: &mut R) -> Result<T, Error> {
    positive(d1, "d1")?;
    positive(d2, "d2")?;
    let x = chi_squared(d1, rng)?;
    let y = chi_squared(d2, rng)?;
    finite_value((x / d1) / (y / d2), "fisher_f result is not finite")
}
