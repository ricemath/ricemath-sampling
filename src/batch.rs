//! Batch functions: slices in, slices out. Each lane has the bits (or the error) of the scalar
//! function. The lanes run in chunks of at most 64 on the stack; nothing is allocated.
//!
//! The scalar function is the definition. A lane never uses a fused multiply-add and never
//! reorders a sum. The words are used in order: word `i` makes lane `i`. A function checks the lengths first and writes nothing when they are wrong.

pub(crate) mod kernel;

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

/// The name of the kernel in use: `"scalar"`, or `"avx2"` with the cargo feature `simd` on an
/// `x86_64` processor with AVX2 (with `std`), unless [`force_scalar_kernel`] chose scalar.
///
/// # Usage
///
/// Call it to log which code the batch functions run. It has no argument; the name has at most
/// 6 letters.
///
/// # Examples
///
/// ```
/// let name = ricemath_sampling::batch::batch_kernel();
/// assert!(name == "scalar" || name == "avx2");
/// ```
///
/// # See also
///
/// [`uniform_open_batch`] and [`stratified_batch`] run this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::simd::x86_64::active() {
        return "avx2";
    }
    kernel::NAME
}

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`).
///
/// # Usage
///
/// A test hook: compare the two kernels. The valid range is `true` or `false`. The setting is global to the process. Both kernels
/// give the same bits, so a call from another thread changes only the speed.
///
/// # Examples
///
/// ```
/// use ricemath_sampling::batch::{batch_kernel, force_scalar_kernel};
/// force_scalar_kernel(true);
/// assert_eq!(batch_kernel(), "scalar");
/// force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// [`batch_kernel`] names the kernel in use.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
pub fn force_scalar_kernel(force: bool) {
    crate::simd::x86_64::set_force_scalar(force);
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
/// # See also
///
/// [`stratified_batch`] uses the same lanes.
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
/// # See also
///
/// [`uniform_open_batch`] gives the plain fractions.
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
