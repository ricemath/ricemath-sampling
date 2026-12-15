//! NEON lanes. Products and sums remain separate.
use crate::{Float, uniform_open};
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vcvtq_f32_u32, vcvtq_f64_u64,
    vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vld1q_u32,
    vld1q_u64, vmulq_f32, vmulq_f64, vshrq_n_u64, vst1q_f32, vst1q_f64,
};

#[target_feature(enable = "neon")]
unsafe fn open64(words: &[u64; 2]) -> float64x2_t {
    // SAFETY: words contains two u64 values; unaligned loads are permitted.
    let raw = unsafe { vld1q_u64(words.as_ptr()) };
    let j = vcvtq_f64_u64(vshrq_n_u64::<12>(raw));
    let odd = vaddq_f64(vmulq_f64(j, vdupq_n_f64(2.0)), vdupq_n_f64(1.0));
    vmulq_f64(odd, vdupq_n_f64(1.0 / 9_007_199_254_740_992.0))
}

#[target_feature(enable = "neon")]
unsafe fn open32(words: &[u64; 4]) -> float32x4_t {
    let integers = words.map(|w| u32::try_from(w >> 41).unwrap_or(0));
    // SAFETY: integers contains four u32 values; unaligned loads are permitted.
    let raw = unsafe { vld1q_u32(integers.as_ptr()) };
    let j = vcvtq_f32_u32(raw);
    let odd = vaddq_f32(vmulq_f32(j, vdupq_n_f32(2.0)), vdupq_n_f32(1.0));
    vmulq_f32(odd, vdupq_n_f32(1.0 / 16_777_216.0))
}

macro_rules! lanes {
    ($words:ident, $out:ident, $strata:ident, $n:literal, $ty:ty, $open:ident, $load:ident, $add:ident, $div:ident, $set:ident, $store:ident) => {{
        let mut input = $words.chunks_exact($n);
        let mut output = $out.chunks_exact_mut($n);
        let mut first = $strata.map_or(0, |(i, _)| i);
        for (w, o) in input.by_ref().zip(output.by_ref()) {
            let mut block = [0_u64; $n];
            block.copy_from_slice(w);
            // SAFETY: this function has NEON enabled; block has the required lane count.
            let mut values = unsafe { $open(&block) };
            if let Some((_, denominator)) = $strata {
                let indices = core::array::from_fn::<_, $n, _>(|i| {
                    <$ty as Float>::from_u32(first + u32::try_from(i).unwrap_or(0))
                });
                // SAFETY: indices contains the required lane count; unaligned loads are permitted.
                let index = unsafe { $load(indices.as_ptr()) };
                values = $div(
                    $add(index, values),
                    $set(<$ty as Float>::from_f64(denominator.to_f64())),
                );
            }
            let mut result = [0.0; $n];
            // SAFETY: result has space for all lanes; unaligned stores are permitted.
            unsafe {
                $store(result.as_mut_ptr(), values);
            }
            for (slot, value) in o.iter_mut().zip(result) {
                *slot = T::from_f64(f64::from(value));
            }
            first += $n;
        }
        for (offset, (slot, &word)) in
            (0_u32..).zip(output.into_remainder().iter_mut().zip(input.remainder()))
        {
            let value = uniform_open::<T>(word);
            *slot = $strata.map_or(value, |(_, d)| (T::from_u32(first + offset) + value) / d);
        }
    }};
}

#[target_feature(enable = "neon")]
pub(super) unsafe fn run<T: Float>(words: &[u64], out: &mut [T], strata: Option<(u32, T)>) {
    if T::MANTISSA_DIGITS == 53 {
        lanes!(
            words,
            out,
            strata,
            2,
            f64,
            open64,
            vld1q_f64,
            vaddq_f64,
            vdivq_f64,
            vdupq_n_f64,
            vst1q_f64
        );
    } else {
        lanes!(
            words,
            out,
            strata,
            4,
            f32,
            open32,
            vld1q_f32,
            vaddq_f32,
            vdivq_f32,
            vdupq_n_f32,
            vst1q_f32
        );
    }
}
