//! AVX2 lanes. Products and sums remain separate.
use crate::{Float, uniform_open};
use core::arch::x86_64::{
    __m256, __m256d, _mm256_add_pd, _mm256_add_ps, _mm256_castsi256_pd, _mm256_cvtepi32_ps,
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_loadu_si256,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_or_si256, _mm256_set1_epi64x, _mm256_set1_pd,
    _mm256_set1_ps, _mm256_srli_epi64, _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd,
};

#[target_feature(enable = "avx2")]
unsafe fn open64(words: &[u64; 4]) -> __m256d {
    // SAFETY: words contains four u64 values; unaligned loads are permitted.
    let raw = unsafe { _mm256_loadu_si256(words.as_ptr().cast()) };
    let j = _mm256_srli_epi64::<12>(raw);
    let biased = _mm256_or_si256(j, _mm256_set1_epi64x(0x4330_0000_0000_0000));
    let value = _mm256_sub_pd(
        _mm256_castsi256_pd(biased),
        _mm256_set1_pd(4_503_599_627_370_496.0),
    );
    let odd = _mm256_add_pd(
        _mm256_mul_pd(value, _mm256_set1_pd(2.0)),
        _mm256_set1_pd(1.0),
    );
    _mm256_mul_pd(odd, _mm256_set1_pd(1.0 / 9_007_199_254_740_992.0))
}

#[target_feature(enable = "avx2")]
unsafe fn open32(words: &[u64; 8]) -> __m256 {
    let integers = words.map(|w| i32::try_from(w >> 41).unwrap_or(0));
    // SAFETY: integers contains eight i32 values; unaligned loads are permitted.
    let raw = unsafe { _mm256_loadu_si256(integers.as_ptr().cast()) };
    let j = _mm256_cvtepi32_ps(raw);
    let odd = _mm256_add_ps(_mm256_mul_ps(j, _mm256_set1_ps(2.0)), _mm256_set1_ps(1.0));
    _mm256_mul_ps(odd, _mm256_set1_ps(1.0 / 16_777_216.0))
}

macro_rules! lanes {
    ($words:ident, $out:ident, $strata:ident, $n:literal, $ty:ty, $open:ident, $load:ident, $add:ident, $div:ident, $set:ident, $store:ident) => {{
        let mut input = $words.chunks_exact($n);
        let mut output = $out.chunks_exact_mut($n);
        let mut first = $strata.map_or(0, |(i, _)| i);
        for (w, o) in input.by_ref().zip(output.by_ref()) {
            let mut block = [0_u64; $n];
            block.copy_from_slice(w);
            // SAFETY: this function has AVX2 enabled; block has the required lane count.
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

#[target_feature(enable = "avx2")]
pub(super) unsafe fn run<T: Float>(words: &[u64], out: &mut [T], strata: Option<(u32, T)>) {
    if T::MANTISSA_DIGITS == 53 {
        lanes!(
            words,
            out,
            strata,
            4,
            f64,
            open64,
            _mm256_loadu_pd,
            _mm256_add_pd,
            _mm256_div_pd,
            _mm256_set1_pd,
            _mm256_storeu_pd
        );
    } else {
        lanes!(
            words,
            out,
            strata,
            8,
            f32,
            open32,
            _mm256_loadu_ps,
            _mm256_add_ps,
            _mm256_div_ps,
            _mm256_set1_ps,
            _mm256_storeu_ps
        );
    }
}
