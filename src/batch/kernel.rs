//! Lane kernels: each lane does the operations of the scalar function, in the same order.
//! With the feature `simd` the AVX2 kernel does the whole vectors of a chunk first; the scalar
//! kernel does the other lanes.

use crate::Float;
use crate::uniform::uniform_open;

/// The most lanes that a kernel call gets.
pub(crate) const CHUNK: usize = 64;

/// The name of the scalar kernel.
pub(super) const NAME: &str = "scalar";

/// `uniform_open` for each word of the chunk.
pub(super) fn open_chunk<T: Float>(words: &[u64], out: &mut [T]) {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let done = crate::simd::x86_64::open_prefix(words, out);
    #[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
    let done = 0;
    for (slot, &word) in out.iter_mut().zip(words).skip(done) {
        *slot = uniform_open::<T>(word);
    }
}

/// `(index + uniform_open(word)) / denominator` for each word; `first` is the index of lane 0.
pub(super) fn stratified_chunk<T: Float>(words: &[u64], out: &mut [T], first: u32, denominator: T) {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let done = crate::simd::x86_64::stratified_prefix(words, out, first, denominator);
    #[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
    let done = 0;
    for (offset, (slot, &word)) in (0_u32..).zip(out.iter_mut().zip(words)).skip(done) {
        *slot = (T::from_u32(first + offset) + uniform_open::<T>(word)) / denominator;
    }
}
