//! AVX2 lane kernels (4 lanes of `f64`, 8 of `f32`). Each lane does the operations of the scalar
//! kernel in the same order: no fused multiply-add, no reordered sum. Every step is exact or
//! one correctly rounded operation, so a lane has the bits of the scalar function.
//!
//! A kernel fills the whole vectors of a chunk and returns how many lanes it wrote; the
//! scalar kernel does the rest. The kernels use only values of `T` through `f64`, exact in
//! both directions for `f32`.

use crate::Float;
use crate::batch::CHUNK;
use core::arch::x86_64::{
    __m128i, __m256, __m256d, __m256i, _mm_add_epi32, _mm_cvtpd_ps, _mm_cvtss_f32,
    _mm_set_sd, _mm_set1_epi32, _mm_setr_epi32, _mm256_add_epi32, _mm256_add_epi64,
    _mm256_add_pd, _mm256_add_ps, _mm256_castsi256_pd,
    _mm256_castsi256_si128, _mm256_cvtepi32_pd, _mm256_cvtepi32_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_loadu_si256, _mm256_mul_pd, _mm256_mul_ps, _mm256_or_si256,
    _mm256_permutevar8x32_epi32, _mm256_set_m128i, _mm256_set1_epi32, _mm256_set1_epi64x,
    _mm256_set1_pd, _mm256_set1_ps, _mm256_setr_epi32, _mm256_slli_epi64, _mm256_srli_epi64,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd,
};
use core::sync::atomic::{AtomicBool, Ordering};

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// The bits of `2^52` as `f64`: an integer below `2^52` in the low bits makes `2^52 + j`.
const MAGIC_BITS: i64 = 0x4330_0000_0000_0000;

pub(crate) fn set_force_scalar(force: bool) {
    FORCE_SCALAR.store(force, Ordering::Relaxed);
}

/// True when the AVX2 kernels run: the processor has AVX2 and the hook does not force scalar.
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && is_x86_feature_detected!("avx2")
}

/// Four lanes `(2 j + 1) 2^-53` with `j` the top 52 bits of each word. All steps are exact.
#[target_feature(enable = "avx2")]
fn open4(v: __m256i) -> __m256d {
    let j = _mm256_srli_epi64::<12>(v);
    let as_f64 = _mm256_sub_pd(
        _mm256_castsi256_pd(_mm256_or_si256(j, _mm256_set1_epi64x(MAGIC_BITS))),
        _mm256_castsi256_pd(_mm256_set1_epi64x(MAGIC_BITS)),
    );
    let odd = _mm256_add_pd(_mm256_mul_pd(as_f64, _mm256_set1_pd(2.0)), _mm256_set1_pd(1.0));
    _mm256_mul_pd(odd, _mm256_set1_pd(f64::from_bits(0x3CA0_0000_0000_0000)))
}

/// The low 32 bits of `(2 j + 1)` for four words, `j` the top 23 bits.
#[target_feature(enable = "avx2")]
fn odd4(v: __m256i) -> __m128i {
    let j = _mm256_srli_epi64::<41>(v);
    let odd = _mm256_add_epi64(_mm256_slli_epi64::<1>(j), _mm256_set1_epi64x(1));
    let pick = _mm256_setr_epi32(0, 2, 4, 6, 0, 0, 0, 0);
    _mm256_castsi256_si128(_mm256_permutevar8x32_epi32(odd, pick))
}

/// Eight lanes `(2 j + 1) 2^-24`: the integer is below `2^24`, so the conversion is exact.
#[target_feature(enable = "avx2")]
fn open8(a: __m256i, b: __m256i) -> __m256 {
    let odd = _mm256_set_m128i(odd4(b), odd4(a));
    _mm256_mul_ps(_mm256_cvtepi32_ps(odd), _mm256_set1_ps(f32::from_bits(0x3380_0000)))
}

#[target_feature(enable = "avx2")]
fn denominator_f32(d: f64) -> f32 {
    _mm_cvtss_f32(_mm_cvtpd_ps(_mm_set_sd(d)))
}

/// Lanes written to `buf` for `uniform_open::<f64>`.
///
/// # Safety
///
/// The processor must have AVX2.
#[target_feature(enable = "avx2")]
unsafe fn open_f64(words: &[u64], buf: &mut [f64; CHUNK]) -> usize {
    for (w, o) in words.chunks_exact(4).zip(buf.chunks_exact_mut(4)) {
        // SAFETY: `w` has 4 words (32 bytes); the load has no alignment need.
        let v = unsafe { _mm256_loadu_si256(w.as_ptr().cast()) };
        // SAFETY: `o` has 4 `f64` (32 bytes); the store has no alignment need.
        unsafe { _mm256_storeu_pd(o.as_mut_ptr(), open4(v)) };
    }
    words.len() & !3
}

/// Lanes written to `buf` for `uniform_open::<f32>`.
///
/// # Safety
///
/// The processor must have AVX2.
#[target_feature(enable = "avx2")]
unsafe fn open_f32(words: &[u64], buf: &mut [f32; CHUNK]) -> usize {
    for (w, o) in words.chunks_exact(8).zip(buf.chunks_exact_mut(8)) {
        let (lo, hi) = w.split_at(4);
        // SAFETY: `lo` has 4 words (32 bytes); the load has no alignment need.
        let a = unsafe { _mm256_loadu_si256(lo.as_ptr().cast()) };
        // SAFETY: `hi` has 4 words (32 bytes); the load has no alignment need.
        let b = unsafe { _mm256_loadu_si256(hi.as_ptr().cast()) };
        // SAFETY: `o` has 8 `f32` (32 bytes); the store has no alignment need.
        unsafe { _mm256_storeu_ps(o.as_mut_ptr(), open8(a, b)) };
    }
    words.len() & !7
}

/// Lanes written to `buf` for `(first + i + uniform_open(w)) / den` in `f64`.
///
/// # Safety
///
/// The processor must have AVX2. `first + 64` must not overflow `i32`.
#[target_feature(enable = "avx2")]
unsafe fn strat_f64(words: &[u64], buf: &mut [f64; CHUNK], first: i32, den: f64) -> usize {
    let mut index = _mm_setr_epi32(first, first + 1, first + 2, first + 3);
    let step = core::arch::x86_64::_mm_set1_epi32(4);
    let den = _mm256_set1_pd(den);
    for (w, o) in words.chunks_exact(4).zip(buf.chunks_exact_mut(4)) {
        // SAFETY: `w` has 4 words (32 bytes); the load has no alignment need.
        let v = unsafe { _mm256_loadu_si256(w.as_ptr().cast()) };
        let sum = _mm256_add_pd(_mm_cvtepi32_pd_wide(index), open4(v));
        // SAFETY: `o` has 4 `f64` (32 bytes); the store has no alignment need.
        unsafe { _mm256_storeu_pd(o.as_mut_ptr(), _mm256_div_pd(sum, den)) };
        index = core::arch::x86_64::_mm_add_epi32(index, step);
    }
    words.len() & !3
}

#[target_feature(enable = "avx2")]
fn _mm_cvtepi32_pd_wide(i: core::arch::x86_64::__m128i) -> __m256d {
    core::arch::x86_64::_mm256_cvtepi32_pd(i)
}

/// Lanes written to `buf` for `(first + i + uniform_open(w)) / den` in `f32`.
///
/// # Safety
///
/// The processor must have AVX2. `first + 64` must not overflow `i32`.
#[target_feature(enable = "avx2")]
unsafe fn strat_f32(words: &[u64], buf: &mut [f32; CHUNK], first: i32, den: f64) -> usize {
    let mut index = _mm256_add_epi32(
        _mm256_set1_epi32(first),
        _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7),
    );
    let step = _mm256_set1_epi32(8);
    let den = _mm256_set1_ps(denominator_f32(den));
    for (w, o) in words.chunks_exact(8).zip(buf.chunks_exact_mut(8)) {
        let (lo, hi) = w.split_at(4);
        // SAFETY: `lo` has 4 words (32 bytes); the load has no alignment need.
        let a = unsafe { _mm256_loadu_si256(lo.as_ptr().cast()) };
        // SAFETY: `hi` has 4 words (32 bytes); the load has no alignment need.
        let b = unsafe { _mm256_loadu_si256(hi.as_ptr().cast()) };
        let sum = _mm256_add_ps(_mm256_cvtepi32_ps(index), open8(a, b));
        // SAFETY: `o` has 8 `f32` (32 bytes); the store has no alignment need.
        unsafe { _mm256_storeu_ps(o.as_mut_ptr(), _mm256_div_ps(sum, den)) };
        index = _mm256_add_epi32(index, step);
    }
    words.len() & !7
}

/// Writes the first lanes of `uniform_open` with AVX2; returns how many (0 when inactive).
pub(crate) fn open_prefix<T: Float>(words: &[u64], out: &mut [T]) -> usize {
    if !active() {
        return 0;
    }
    if T::MANTISSA_DIGITS == 53 {
        let mut buf = [0.0_f64; CHUNK];
        // SAFETY: `active` found AVX2.
        let done = unsafe { open_f64(words, &mut buf) };
        copy(&buf, out, done)
    } else {
        let mut buf = [0.0_f32; CHUNK];
        // SAFETY: `active` found AVX2.
        let done = unsafe { open_f32(words, &mut buf) };
        copy_f32(&buf, out, done)
    }
}

/// Writes the first lanes of the stratified chunk with AVX2; returns how many (0 when
/// inactive or when the indices are too large for the kernel).
pub(crate) fn stratified_prefix<T: Float>(
    words: &[u64],
    out: &mut [T],
    first: u32,
    denominator: T,
) -> usize {
    let limit = i32::MAX - 64;
    let Ok(first) = i32::try_from(first) else {
        return 0;
    };
    if first > limit || !active() {
        return 0;
    }
    let den = denominator.to_f64();
    if T::MANTISSA_DIGITS == 53 {
        let mut buf = [0.0_f64; CHUNK];
        // SAFETY: `active` found AVX2; `first <= i32::MAX - 64`.
        let done = unsafe { strat_f64(words, &mut buf, first, den) };
        copy(&buf, out, done)
    } else {
        let mut buf = [0.0_f32; CHUNK];
        // SAFETY: `active` found AVX2; `first <= i32::MAX - 64`.
        let done = unsafe { strat_f32(words, &mut buf, first, den) };
        copy_f32(&buf, out, done)
    }
}

fn copy<T: Float>(buf: &[f64], out: &mut [T], done: usize) -> usize {
    for (o, &b) in out.iter_mut().zip(buf).take(done) {
        *o = T::from_f64(b);
    }
    done
}

fn copy_f32<T: Float>(buf: &[f32], out: &mut [T], done: usize) -> usize {
    for (o, &b) in out.iter_mut().zip(buf).take(done) {
        *o = T::from_f64(f64::from(b));
    }
    done
}
