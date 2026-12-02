//! Concurrent fixture calls with independent sources match the sequential results.
#![cfg(test)]
use core::{ffi::c_void, ptr};
use ricemath_sampling::{self as core_api, RandomSource};
use ricemath_sampling_capi::*;

#[derive(Debug)]
struct Source { state: u64, calls: usize }
impl RandomSource for Source {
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
    // SAFETY: the context is an exclusive, live Source for the duration of the call.
    unsafe { &mut *ctx.cast::<Source>() }.next_u64()
}
fn detail(mark: bool) -> RmSamplingErrorDetail {
    RmSamplingErrorDetail {
        code: i32::from(mark), set: u32::from(mark), expected: u64::from(mark),
        found: u64::from(mark), index: u64::from(mark),
        expected_value: f64::from(u32::from(mark)), found_value: f64::from(u32::from(mark)),
        field: [core::ffi::c_char::from(mark); 32], reason: [core::ffi::c_char::from(mark); 128],
    }
}
fn same_detail(a: &RmSamplingErrorDetail, b: &RmSamplingErrorDetail) -> bool {
    a == b && a.expected_value.to_bits() == b.expected_value.to_bits()
        && a.found_value.to_bits() == b.found_value.to_bits()
}
