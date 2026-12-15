//! Guarded SIMD dispatch. The scalar kernels define each lane.

use crate::Float;
#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(feature = "std")]
std::thread_local! { static SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

#[cfg(feature = "std")]
pub(crate) fn with_scalar<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCALAR.set(self.0);
        }
    }
    let _restore = Restore(SCALAR.replace(true));
    f()
}

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        return !SCALAR.get() && std::is_x86_feature_detected!("avx2");
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    false
}

pub(crate) fn run<T: Float>(words: &[u64], out: &mut [T], strata: Option<(u32, T)>) -> bool {
    if !available() {
        return false;
    }
    #[cfg(target_arch = "x86_64")]
    // SAFETY: available checked AVX2 support; the batch caller checked equal lengths.
    unsafe {
        x86_64::run(words, out, strata);
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = (words, out, strata);
    true
}
