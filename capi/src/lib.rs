//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::size_of, ptr};
    #[derive(Debug, PartialEq, Eq)]
    struct Words { state: u64, calls: u64 }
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
    unsafe extern "C" fn constant(_: *mut c_void) -> u64 { 1 << 63 }
    macro_rules! cases {
        ($test:ident, $t:ty, $normal:ident, $tail:ident, $std:ident, $exp:ident, $wei:ident, $gum:ident, $log:ident, $cau:ident, $par:ident, $gam:ident, $beta:ident, $chi:ident, $student:ident, $open:ident, $fine:ident, $overflow:expr) => {
            #[test]
            fn $test() {
                macro_rules! replay {
                    ($c:ident, $core:path $(, $arg:expr)*) => {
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
                replay!($std, ricemath_sampling::standard_normal);
                replay!($normal, ricemath_sampling::normal, 0.0, 1.0);
                replay!($tail, ricemath_sampling::normal_tail, 2.0);
                replay!($exp, ricemath_sampling::exponential, 1.0);
                replay!($wei, ricemath_sampling::weibull, 1.5, 2.0);
                replay!($gum, ricemath_sampling::gumbel, 0.0, 1.0);
                replay!($log, ricemath_sampling::logistic, 0.0, 1.0);
                replay!($cau, ricemath_sampling::cauchy, 0.0, 1.0);
                replay!($par, ricemath_sampling::pareto, 2.0, 1.0);
                replay!($gam, ricemath_sampling::gamma, 0.4, 1.0);
                replay!($gam, ricemath_sampling::gamma, 3.5, 2.0);
                replay!($beta, ricemath_sampling::beta, 2.0, 5.0);
                replay!($chi, ricemath_sampling::chi_squared, 3.0);
                replay!($student, ricemath_sampling::student_t, 3.0);
                for seed in [1, 2, 3] {
                    let mut c = Words { state: seed, calls: 0 };
                    let mut rust = Words { state: seed, calls: 0 };
                    let mut out: $t = -99.0;
                    // SAFETY: both pointers reference exclusive live values.
                    assert_eq!(unsafe { $fine(Some(splitmix), ptr::from_mut(&mut c).cast(), &mut out) }, 0);
                    assert_eq!(out.to_bits(), ricemath_sampling::uniform_fine::<$t, _>(&mut rust).to_bits());
                    assert_eq!(c, rust);
                }
                let mut out: $t = -99.0;
                for bits in [0, 1 << 63, u64::MAX] {
                    // SAFETY: out is aligned and writable.
                    assert_eq!(unsafe { $open(bits, &mut out) }, 0);
                    assert_eq!(out.to_bits(), ricemath_sampling::uniform_open::<$t>(bits).to_bits());
                }
                out = -99.0;
                let mut c = Words { state: 1, calls: 0 };
                let ctx = ptr::from_mut(&mut c).cast();
                // SAFETY: pointers are valid, or null to exercise validation before access.
                unsafe {
                    assert_eq!($normal(<$t>::NAN, 1.0, Some(splitmix), ctx, &mut out), 257);
                    assert_eq!($wei(1.5, -1.0, Some(splitmix), ctx, &mut out), 513);
                    assert_eq!($chi(0.0, Some(splitmix), ctx, &mut out), 257);
                    assert_eq!($normal(0.0, 1.0, None, ctx, &mut out), 772);
                    assert_eq!($normal(0.0, 1.0, Some(splitmix), ctx, ptr::null_mut()), 1284);
                    assert_eq!($normal(0.0, 1.0, None, ctx, ptr::null_mut()), 772);
                    assert_eq!($open(0, ptr::null_mut()), 516);
                }
                assert_eq!(out.to_bits(), (-99.0 as $t).to_bits());
                assert_eq!(c.calls, 0);
                c.state = $overflow;
                let mut rust = Words { state: $overflow, calls: 0 };
                // SAFETY: ctx and out reference exclusive live values.
                assert_eq!(unsafe { $par(0.002, 1.0, Some(splitmix), ctx, &mut out) }, 2);
                assert!(matches!(ricemath_sampling::pareto::<$t, _>(0.002, 1.0, &mut rust), Err(Error::NoValue { .. })));
                assert_eq!(out.to_bits(), (-99.0 as $t).to_bits());
                assert_eq!(c, rust);
                // SAFETY: constant ignores the null context, and out is writable.
                assert_eq!(unsafe { $fine(Some(constant), ptr::null_mut(), &mut out) }, 0);
            }
        };
    }
    cases!(replay_f64, f64, rm_sampling_normal, rm_sampling_normal_tail, rm_sampling_standard_normal, rm_sampling_exponential, rm_sampling_weibull, rm_sampling_gumbel, rm_sampling_logistic, rm_sampling_cauchy, rm_sampling_pareto, rm_sampling_gamma, rm_sampling_beta, rm_sampling_chi_squared, rm_sampling_student_t, rm_sampling_uniform_open, rm_sampling_uniform_fine, 13);
    cases!(replay_f32, f32, rm_sampling_normal_f32, rm_sampling_normal_tail_f32, rm_sampling_standard_normal_f32, rm_sampling_exponential_f32, rm_sampling_weibull_f32, rm_sampling_gumbel_f32, rm_sampling_logistic_f32, rm_sampling_cauchy_f32, rm_sampling_pareto_f32, rm_sampling_gamma_f32, rm_sampling_beta_f32, rm_sampling_chi_squared_f32, rm_sampling_student_t_f32, rm_sampling_uniform_open_f32, rm_sampling_uniform_fine_f32, 1);
    #[test]
    fn codes_and_metadata() {
        let error = Error::InvalidInput { name: "scale", reason: "test" };
        assert_eq!(error_code(&error, &["shape", "scale"]), 513);
        assert_eq!(error_code(&error, &["unknown"]), 1);
        assert_eq!(error_code(&Error::NoConvergence { reason: "test" }, &[]), 3);
        assert_eq!(rm_sampling_error_kind(1284), 4);
        for (code, name) in (0..7).zip(["ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"]).chain([(99, "unknown")]) {
            // SAFETY: the export returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_sampling_error_kind_name(code)) }.to_str(), Ok(name));
        }
        // SAFETY: version returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_sampling_version()) }.to_str(), Ok(ricemath_sampling::VERSION));
        assert_eq!(RM_SAMPLING_BELOW_ROUND_LIMIT, ricemath_sampling::BELOW_ROUND_LIMIT);
        assert_eq!(size_of::<RmSamplingNextU64>(), size_of::<usize>());
    }
}
