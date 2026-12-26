//! Batch functions: slices in, slices out. Each lane has the bits (or the error) of the scalar
//! function. The lanes run in chunks of at most 64 on the stack; nothing is allocated.
//!
//! The scalar function is the definition. A lane never uses a fused multiply-add and never
//! reorders a sum. The words are used in order: word `i` makes lane `i`. A function checks the lengths first and writes nothing when they are wrong.

mod kernel;

use crate::Float;
use crate::error::{Error, invalid};
use core::fmt;

/// Why a batch function gave no output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The input and output slices have different lengths.
    LengthMismatch {
        /// The length of the input slice.
        input: usize,
        /// The length of the output slice.
        output: usize,
    },
    /// The scalar function rejects the call (the same error as the scalar function).
    Scalar(Error),
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { input, output } => {
                write!(
                    f,
                    "input length {input} differs from output length {output}"
                )
            }
            Self::Scalar(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for BatchError {}

/// Tells you which code the batch functions use. Today the answer is the text "scalar".
///
/// The name of the selected kernel: `"scalar"`, `"avx2"`, or `"neon"`.
/// The return range contains only these three kernel names.
///
/// # Usage
///
/// Call it to log which code the batch functions run.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_sampling::batch::batch_kernel()));
/// ```
///
/// # How it fits
///
/// [`uniform_open_batch`] and [`stratified_batch`] run this kernel.
///
/// # See also
///
/// [`uniform_open_batch`] and [`stratified_batch`] run this kernel.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/batch.md#batch_kernel>
/// - Status: complete.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    kernel::NAME
}

fn check_len<W, T>(words: &[W], out: &[T]) -> Result<(), BatchError> {
    if words.len() == out.len() {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            input: words.len(),
            output: out.len(),
        })
    }
}

/// Turns a list of random 64-bit words into a list of random numbers between 0 and 1, never 0 and
/// never 1. Use it when you need many plain random fractions at once.
///
/// [`uniform_open`](crate::uniform_open) for each word of `words`.
///
/// Lane `i` of `out` has the bits of `uniform_open::<T>(words[i])`. Zero lanes are valid.
///
/// `f32` or `f64`: the same method as the scalar function, computed in the type `T`.
///
/// # Usage
///
/// Use for many fractions at once. Any word is valid; the length of `words` must equal the
/// length of `out` (at least 0).
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] unless `words.len() == out.len()`; `out` is not changed.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::batch::uniform_open_batch;
/// use ricemath_sampling::uniform_open;
/// let words = [0_u64, u64::MAX];
/// let mut out = [0.0_f64; 2];
/// uniform_open_batch(&words, &mut out).unwrap();
/// assert_eq!(out[1].to_bits(), uniform_open::<f64>(u64::MAX).to_bits());
/// assert!(uniform_open_batch(&words, &mut [0.0_f64; 3]).is_err());
/// ```
///
/// # How it fits
///
/// You get the words from your own random source. [`stratified_batch`] uses the same chunks.
///
/// # See also
///
/// [`stratified_batch`] uses the same lanes.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/batch.md#uniform_open_batch>
/// - Status: complete.
pub fn uniform_open_batch<T: Float>(words: &[u64], out: &mut [T]) -> Result<(), BatchError> {
    check_len(words, out)?;
    for (w, o) in words
        .chunks(kernel::CHUNK)
        .zip(out.chunks_mut(kernel::CHUNK))
    {
        kernel::open_chunk(w, o);
    }
    Ok(())
}

/// Fills a list with stratified numbers from a list of random 64-bit words. Use it when you have
/// the words and want one number in each of n equal parts of 0 to 1.
///
/// [`stratified`](fn@crate::stratified) with the words given: lane `i` is
/// `(i + uniform_open(words[i])) / n` with `n = out.len()`.
///
/// The result equals that of `stratified` with a source that returns `words` in order.
///
/// `f32` or `f64`: the same method as the scalar function, computed in the type `T`.
///
/// # Usage
///
/// Use when you hold the words yourself. The length of `out` must be at least 1 and below
/// 2^32, and equal to the length of `words`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] unless `words.len() == out.len()`. [`BatchError::Scalar`] with
/// the error of `stratified` (`InvalidInput` named `out`) unless `1 <= out.len() < 2^32`.
/// `out` is not changed.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::batch::stratified_batch;
/// let mut out = [0.0_f64; 2];
/// stratified_batch(&[0, 0], &mut out).unwrap();
/// assert!(out[0] < 0.5 && out[1] >= 0.5);
/// ```
///
/// # How it fits
///
/// [`uniform_open_batch`] gives plain fractions from the same kind of words.
/// [`stratified`](fn@crate::stratified) draws the words itself.
///
/// # See also
///
/// [`uniform_open_batch`] gives the plain fractions.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/batch.md#stratified_batch>
/// - Status: complete.
pub fn stratified_batch<T: Float>(words: &[u64], out: &mut [T]) -> Result<(), BatchError> {
    check_len(words, out)?;
    let n = out.len();
    let bad = || BatchError::Scalar(invalid("out", "length must be in 1..2^32"));
    if n == 0 {
        return Err(bad());
    }
    let n32 = u32::try_from(n).map_err(|_| bad())?;
    let denominator = T::from_u32(n32);
    let mut first = 0_u32;
    for (w, o) in words
        .chunks(kernel::CHUNK)
        .zip(out.chunks_mut(kernel::CHUNK))
    {
        kernel::stratified_chunk(w, o, first, denominator);
        first += u32::try_from(o.len()).unwrap_or(0);
    }
    Ok(())
}

#[cfg(all(feature = "simd", feature = "std"))]
/// Run a closure with scalar batch kernels on this thread. Nesting is supported.
///
/// # Usage
///
/// Use this hook to check the reference path on the current thread.
/// The closure can call batch functions with any valid slice length.
/// Dispatch is restored when the closure returns or unwinds.
///
/// # Examples
///
/// ```
/// # #[cfg(all(feature = "simd", feature = "std"))]
/// ricemath_sampling::batch::with_scalar_kernel(|| {
///     assert_eq!(ricemath_sampling::batch::batch_kernel(), "scalar");
/// });
/// ```
///
/// # See also
///
/// [`batch_kernel`] reports the current selection.
///
/// # References
///
/// - Method note: <https://github.com/ricemath/ricemath-sampling/blob/main/docs/methods/batch.md#with_scalar_kernel>
/// - Status: complete.
pub fn with_scalar_kernel<R>(f: impl FnOnce() -> R) -> R {
    crate::simd::with_scalar(f)
}
