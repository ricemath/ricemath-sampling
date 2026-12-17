//! Scalar lane kernels: each lane does the operations of the scalar function, in the same order.

use crate::Float;
use crate::uniform::uniform_open;

/// The most lanes that a kernel call gets.
pub(super) const CHUNK: usize = 64;

/// The name of the kernel in use.
pub(super) const NAME: &str = "scalar";

/// `uniform_open` for each word of the chunk.
pub(super) fn open_chunk<T: Float>(words: &[u64], out: &mut [T]) {
    #[cfg(feature = "simd")]
    if crate::simd::run(words, out, None) {
        return;
    }
    for (slot, &word) in out.iter_mut().zip(words) {
        *slot = uniform_open::<T>(word);
    }
}

/// `(index + uniform_open(word)) / denominator` for each word; `first` is the index of lane 0.
pub(super) fn stratified_chunk<T: Float>(words: &[u64], out: &mut [T], first: u32, denominator: T) {
    #[cfg(feature = "simd")]
    if crate::simd::run(words, out, Some((first, denominator))) {
        return;
    }
    for (offset, (slot, &word)) in (0_u32..).zip(out.iter_mut().zip(words)) {
        *slot = (T::from_u32(first + offset) + uniform_open::<T>(word)) / denominator;
    }
}
