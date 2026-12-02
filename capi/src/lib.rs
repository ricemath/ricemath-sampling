//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{c_char, c_void};
use ricemath_sampling::{Error, RandomSource};

// The core functions return errors and do not panic; a static library is the last Rust
// artifact of a firmware image, so it must hold the handler; firmware links one Rust
// static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_SAMPLING_OK: i32 = 0;
/// `Error::InvalidInput`.
pub const RM_SAMPLING_INVALID_INPUT: i32 = 1;
/// `Error::NoValue`.
pub const RM_SAMPLING_NO_VALUE: i32 = 2;
/// `Error::NoConvergence`.
pub const RM_SAMPLING_NO_CONVERGENCE: i32 = 3;
/// A required pointer or callback is null.
pub const RM_SAMPLING_NULL_POINTER: i32 = 4;
/// A Rust panic was caught.
pub const RM_SAMPLING_PANIC: i32 = 5;
/// An error variant unknown to this version.
pub const RM_SAMPLING_UNKNOWN_ERROR: i32 = 6;
/// Equals `ricemath_sampling::BELOW_ROUND_LIMIT`.
pub const RM_SAMPLING_BELOW_ROUND_LIMIT: u32 = 64;

/// Gives 64 uniform random bits per call; ctx is passed unchanged and may be null.
pub type RmSamplingNextU64 = Option<unsafe extern "C" fn(ctx: *mut c_void) -> u64>;

struct CallbackSource {
    next: unsafe extern "C" fn(*mut c_void) -> u64,
    ctx: *mut c_void,
}
impl RandomSource for CallbackSource {
    fn next_u64(&mut self) -> u64 {
        // SAFETY: the caller of the export guarantees that next_u64 may be called with ctx.
        unsafe { (self.next)(self.ctx) }
    }
}

fn named_code(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    let position = inputs.iter().position(|&input| input == name);
    kind + position
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .unwrap_or(0)
}

/// Encode an error kind and the one-based position of its named input, if present.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => named_code(RM_SAMPLING_INVALID_INPUT, name, inputs),
        Error::NoValue { .. } => RM_SAMPLING_NO_VALUE,
        Error::NoConvergence { .. } => RM_SAMPLING_NO_CONVERGENCE,
        _ => RM_SAMPLING_UNKNOWN_ERROR,
    }
}

// The export guarantees alignment and writability for a non-null out pointer.
unsafe fn sample<T>(
    out: *mut T,
    names: &[&str],
    operation: impl FnOnce() -> Result<T, Error>,
) -> i32 {
    if out.is_null() {
        return named_code(RM_SAMPLING_NULL_POINTER, "out", names);
    }
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(operation)) {
        Ok(value) => value,
        Err(_) => return RM_SAMPLING_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = operation();
    match result {
        Ok(value) => {
            // SAFETY: out is non-null and the export caller guarantees alignment and writability.
            unsafe {
                out.write(value);
            }
            RM_SAMPLING_OK
        }
        Err(e) => error_code(&e, names),
    }
}

macro_rules! draw {
    ($doc:literal, $f64:ident, $f32:ident, $($core:ident)::+ $(, $p:ident)*) => {
        draw!(@one $doc, $f64, f64, $($core)::+ $(, $p)*);
        draw!(@one $doc, $f32, f32, $($core)::+ $(, $p)*);
    };
    (@one $doc:literal, $name:ident, $t:ty, $($core:ident)::+ $(, $p:ident)*) => {
        #[doc = $doc]
        /// # Safety
        /// out must be aligned and writable; next_u64 must be callable with ctx.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: $t,)* next_u64: RmSamplingNextU64, ctx: *mut c_void, out: *mut $t) -> i32 {
            let names = &[$(stringify!($p),)* "next_u64", "ctx", "out"];
            let Some(next) = next_u64 else { return named_code(RM_SAMPLING_NULL_POINTER, "next_u64", names); };
            // SAFETY: the export caller guarantees alignment and writability of non-null out.
            unsafe { sample(out, names, || draw!(@call $($core)::+, $t, &mut CallbackSource { next, ctx } $(, $p)*)) }
        }
    };
    (@call ricemath_sampling::uniform::uniform_fine, $t:ty, $rng:expr) => { Ok(ricemath_sampling::uniform::uniform_fine::<$t, _>($rng)) };
    (@call $($core:ident)::+, $t:ty, $rng:expr $(, $p:ident)*) => { $($core)::+($($p,)* $rng) };
    (@open $name:ident, $t:ty) => {
        /// Convert one word to an open uniform sample.
        /// # Safety
        /// out must be aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(bits: u64, out: *mut $t) -> i32 {
            // SAFETY: the export caller guarantees alignment and writability of non-null out.
            unsafe { sample(out, &["bits", "out"], || Ok(ricemath_sampling::uniform::uniform_open::<$t>(bits))) }
        }
    };
}

draw! { "Draw a standard normal sample.", rm_sampling_standard_normal, rm_sampling_standard_normal_f32, ricemath_sampling::normal::standard_normal }
draw! { "Draw a normal sample.", rm_sampling_normal, rm_sampling_normal_f32, ricemath_sampling::normal::normal, mean, standard_deviation }
draw! { "Draw a normal tail sample.", rm_sampling_normal_tail, rm_sampling_normal_tail_f32, ricemath_sampling::normal::normal_tail, a }
draw! { "Draw a exponential sample.", rm_sampling_exponential, rm_sampling_exponential_f32, ricemath_sampling::inversion::exponential, rate }
draw! { "Draw a weibull sample.", rm_sampling_weibull, rm_sampling_weibull_f32, ricemath_sampling::inversion::weibull, shape, scale }
draw! { "Draw a gumbel sample.", rm_sampling_gumbel, rm_sampling_gumbel_f32, ricemath_sampling::inversion::gumbel, location, scale }
draw! { "Draw a logistic sample.", rm_sampling_logistic, rm_sampling_logistic_f32, ricemath_sampling::inversion::logistic, location, scale }
draw! { "Draw a cauchy sample.", rm_sampling_cauchy, rm_sampling_cauchy_f32, ricemath_sampling::inversion::cauchy, location, scale }
draw! { "Draw a pareto sample.", rm_sampling_pareto, rm_sampling_pareto_f32, ricemath_sampling::inversion::pareto, shape, scale }
draw! { "Draw a gamma sample.", rm_sampling_gamma, rm_sampling_gamma_f32, ricemath_sampling::gamma::gamma, shape, scale }
draw! { "Draw a beta sample.", rm_sampling_beta, rm_sampling_beta_f32, ricemath_sampling::gamma::beta, a, b }
draw! { "Draw a chi squared sample.", rm_sampling_chi_squared, rm_sampling_chi_squared_f32, ricemath_sampling::gamma::chi_squared, degrees_of_freedom }
draw! { "Draw a student t sample.", rm_sampling_student_t, rm_sampling_student_t_f32, ricemath_sampling::gamma::student_t, degrees_of_freedom }
draw! { "Draw a fine uniform sample.", rm_sampling_uniform_fine, rm_sampling_uniform_fine_f32, ricemath_sampling::uniform::uniform_fine }
draw!(@open rm_sampling_uniform_open, f64);
draw!(@open rm_sampling_uniform_open_f32, f32);

/// The low byte of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sampling_error_kind(code: i32) -> i32 {
    code & 255
}

/// A static NUL-terminated name for the status kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sampling_error_kind_name(code: i32) -> *const c_char {
    match rm_sampling_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// The static NUL-terminated core version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sampling_version() -> *const c_char {
    static VERSION: [u8; ricemath_sampling::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_sampling::VERSION.len() + 1];
        let mut source = ricemath_sampling::VERSION.as_bytes();
        let mut destination: &mut [u8] = &mut bytes;
        while let (Some((byte, rest)), Some((slot, tail))) =
            (source.split_first(), destination.split_first_mut())
        {
            *slot = *byte;
            source = rest;
            destination = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::size_of, ptr};
    #[derive(Debug, PartialEq, Eq)]
    struct Words {
        state: u64,
        calls: u64,
    }
    impl RandomSource for Words {
        fn next_u64(&mut self) -> u64 {
            self.calls += 1;
            self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
    }
    unsafe extern "C" fn splitmix(ctx: *mut c_void) -> u64 {
        // SAFETY: tests pass an exclusive, aligned Words pointer for the call.
        let words = unsafe { &mut *ctx.cast::<Words>() };
        words.next_u64()
    }
    unsafe extern "C" fn constant(_: *mut c_void) -> u64 {
        1 << 63
    }
    macro_rules! replay {
                    ($t:ty, $c:ident, $core:path $(, $arg:expr)*) => {
                        for seed in [1, 2, 3] {
                            let mut c = Words { state: seed, calls: 0 };
                            let mut rust = Words { state: seed, calls: 0 };
                            let mut out: $t = -99.0;
                            // SAFETY: the callback context and output are exclusive live values.
                            let code = unsafe { $c($($arg,)* Some(splitmix), ptr::from_mut(&mut c).cast(), &mut out) };
                            assert_eq!(code, 0);
                            let expected: $t = $core($($arg,)* &mut rust).expect("valid sample");
                            assert_eq!(out.to_bits(), expected.to_bits());
                            assert_eq!(c, rust);
                        }
                    };
                }
    macro_rules! cases {
        ($test:ident, $t:ty, $normal:ident, $tail:ident, $std:ident, $exp:ident, $wei:ident, $gum:ident, $log:ident, $cau:ident, $par:ident, $gam:ident, $beta:ident, $chi:ident, $student:ident, $open:ident, $fine:ident, $overflow:expr) => {
            #[test]
            fn $test() {
                replay!($t, $std, ricemath_sampling::standard_normal);
                replay!($t, $normal, ricemath_sampling::normal, 0.0, 1.0);
                replay!($t, $tail, ricemath_sampling::normal_tail, 2.0);
                replay!($t, $exp, ricemath_sampling::exponential, 1.0);
                replay!($t, $wei, ricemath_sampling::weibull, 1.5, 2.0);
                replay!($t, $gum, ricemath_sampling::gumbel, 0.0, 1.0);
                replay!($t, $log, ricemath_sampling::logistic, 0.0, 1.0);
                replay!($t, $cau, ricemath_sampling::cauchy, 0.0, 1.0);
                replay!($t, $par, ricemath_sampling::pareto, 2.0, 1.0);
                replay!($t, $gam, ricemath_sampling::gamma, 0.4, 1.0);
                replay!($t, $gam, ricemath_sampling::gamma, 3.5, 2.0);
                replay!($t, $beta, ricemath_sampling::beta, 2.0, 5.0);
                replay!($t, $chi, ricemath_sampling::chi_squared, 3.0);
                replay!($t, $student, ricemath_sampling::student_t, 3.0);
                for seed in [1, 2, 3] {
                    let mut c = Words {
                        state: seed,
                        calls: 0,
                    };
                    let mut rust = Words {
                        state: seed,
                        calls: 0,
                    };
                    let mut out: $t = -99.0;
                    // SAFETY: both pointers reference exclusive live values.
                    assert_eq!(
                        unsafe { $fine(Some(splitmix), ptr::from_mut(&mut c).cast(), &mut out) },
                        0
                    );
                    assert_eq!(
                        out.to_bits(),
                        ricemath_sampling::uniform_fine::<$t, _>(&mut rust).to_bits()
                    );
                    assert_eq!(c, rust);
                }
                let mut out: $t = -99.0;
                for bits in [0, 1 << 63, u64::MAX] {
                    // SAFETY: out is aligned and writable.
                    assert_eq!(unsafe { $open(bits, &mut out) }, 0);
                    assert_eq!(
                        out.to_bits(),
                        ricemath_sampling::uniform_open::<$t>(bits).to_bits()
                    );
                }
                out = -99.0;
                let mut c = Words { state: 1, calls: 0 };
                let ctx = ptr::from_mut(&mut c).cast();
                // SAFETY: pointers are valid, or null to exercise validation before access.
                assert_eq!(
                    unsafe { $normal(<$t>::NAN, 1.0, Some(splitmix), ctx, &mut out) },
                    257
                );
                // SAFETY: pointers are valid, or null to exercise validation before access.
                assert_eq!(
                    unsafe { $wei(1.5, -1.0, Some(splitmix), ctx, &mut out) },
                    513
                );
                // SAFETY: pointers are valid, or null to exercise validation before access.
                assert_eq!(unsafe { $chi(0.0, Some(splitmix), ctx, &mut out) }, 257);
                // SAFETY: pointers are valid, or null to exercise validation before access.
                assert_eq!(unsafe { $normal(0.0, 1.0, None, ctx, &mut out) }, 772);
                // SAFETY: pointers are valid, or null to exercise validation before access.
                assert_eq!(
                    unsafe { $normal(0.0, 1.0, Some(splitmix), ctx, ptr::null_mut()) },
                    1284
                );
                // SAFETY: pointers are valid, or null to exercise validation before access.
                assert_eq!(
                    unsafe { $normal(0.0, 1.0, None, ctx, ptr::null_mut()) },
                    772
                );
                // SAFETY: pointers are valid, or null to exercise validation before access.
                assert_eq!(unsafe { $open(0, ptr::null_mut()) }, 516);
                assert_eq!(out.to_bits(), (<$t>::from(-99.0_f32)).to_bits());
                assert_eq!(c.calls, 0);
                c.state = $overflow;
                let mut rust = Words {
                    state: $overflow,
                    calls: 0,
                };
                // SAFETY: ctx and out reference exclusive live values.
                assert_eq!(
                    unsafe { $par(0.002, 1.0, Some(splitmix), ctx, &mut out) },
                    2
                );
                assert!(matches!(
                    ricemath_sampling::pareto::<$t, _>(0.002, 1.0, &mut rust),
                    Err(Error::NoValue { .. })
                ));
                assert_eq!(out.to_bits(), (<$t>::from(-99.0_f32)).to_bits());
                assert_eq!(c, rust);
                // SAFETY: constant ignores the null context, and out is writable.
                assert_eq!(
                    unsafe { $fine(Some(constant), ptr::null_mut(), &mut out) },
                    0
                );
            }
        };
    }
    cases! { replay_f64, f64, rm_sampling_normal, rm_sampling_normal_tail, rm_sampling_standard_normal, rm_sampling_exponential, rm_sampling_weibull, rm_sampling_gumbel, rm_sampling_logistic, rm_sampling_cauchy, rm_sampling_pareto, rm_sampling_gamma, rm_sampling_beta, rm_sampling_chi_squared, rm_sampling_student_t, rm_sampling_uniform_open, rm_sampling_uniform_fine, 13 }
    cases! { replay_f32, f32, rm_sampling_normal_f32, rm_sampling_normal_tail_f32, rm_sampling_standard_normal_f32, rm_sampling_exponential_f32, rm_sampling_weibull_f32, rm_sampling_gumbel_f32, rm_sampling_logistic_f32, rm_sampling_cauchy_f32, rm_sampling_pareto_f32, rm_sampling_gamma_f32, rm_sampling_beta_f32, rm_sampling_chi_squared_f32, rm_sampling_student_t_f32, rm_sampling_uniform_open_f32, rm_sampling_uniform_fine_f32, 1 }
    #[test]
    fn codes_and_metadata() {
        let error = Error::InvalidInput {
            name: "scale",
            reason: "test",
        };
        assert_eq!(error_code(&error, &["shape", "scale"]), 513);
        assert_eq!(error_code(&error, &["unknown"]), 1);
        assert_eq!(error_code(&Error::NoConvergence { reason: "test" }, &[]), 3);
        assert_eq!(rm_sampling_error_kind(1284), 4);
        for (code, name) in (0..7)
            .zip([
                "ok",
                "invalid_input",
                "no_value",
                "no_convergence",
                "null_pointer",
                "panic",
                "unknown_error",
            ])
            .chain([(99, "unknown")])
        {
            // SAFETY: the export returns a static NUL-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_sampling_error_kind_name(code)) }.to_str(),
                Ok(name)
            );
        }
        // SAFETY: version returns a static NUL-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_sampling_version()) }.to_str(),
            Ok(ricemath_sampling::VERSION)
        );
        assert_eq!(
            RM_SAMPLING_BELOW_ROUND_LIMIT,
            ricemath_sampling::BELOW_ROUND_LIMIT
        );
        assert_eq!(size_of::<RmSamplingNextU64>(), size_of::<usize>());
    }
}
