//! C exports of `von_mises`: replay of the reference file, bad inputs, failing callbacks.
#![cfg(test)]
use core::ffi::c_void;
use ricemath_sampling::{RandomSource, directional};
use ricemath_sampling_capi::*;

const REFERENCE: &str = include_str!("../../tests/fixtures/von_mises.tsv");
const DRAWS: usize = 200_000;

struct Source(u64);
impl RandomSource for Source {
    fn next_u64(&mut self) -> u64 {
        // SAFETY: the pointer comes from a live exclusive borrow.
        unsafe { splitmix(core::ptr::from_mut(&mut self.0).cast()) }
    }
}
unsafe extern "C" fn splitmix(ctx: *mut c_void) -> u64 {
    // SAFETY: each call supplies a live, exclusively borrowed u64 state.
    let state = unsafe { &mut *ctx.cast::<u64>() };
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
unsafe extern "C" fn constant(ctx: *mut c_void) -> u64 {
    // SAFETY: each call supplies a live u64 value.
    unsafe { *ctx.cast::<u64>() }
}
type Cb = unsafe extern "C" fn(*mut c_void) -> u64;
fn call64(
    location: f64,
    k: f64,
    cb: Option<Cb>,
    state: &mut u64,
    out: Option<&mut f64>,
    detail: Option<&mut RmSamplingErrorDetail>,
) -> i32 {
    let out = out.map_or(core::ptr::null_mut(), core::ptr::from_mut);
    let detail = detail.map_or(core::ptr::null_mut(), core::ptr::from_mut);
    // SAFETY: every pointer is null or comes from a live exclusive borrow; the callback reads the u64 state.
    unsafe {
        rm_sampling_von_mises(
            location,
            k,
            cb,
            core::ptr::from_mut(state).cast(),
            out,
            detail,
        )
    }
}
fn call32(
    location: f32,
    k: f32,
    state: &mut u64,
    out: &mut f32,
    detail: &mut RmSamplingErrorDetail,
) -> i32 {
    // SAFETY: every pointer comes from a live exclusive borrow; the callback reads the u64 state.
    unsafe {
        rm_sampling_von_mises_f32(
            location,
            k,
            Some(splitmix),
            core::ptr::from_mut(state).cast(),
            out,
            detail,
        )
    }
}
fn blank() -> RmSamplingErrorDetail {
    RmSamplingErrorDetail {
        code: -1,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
fn reference() -> Vec<(f64, f64)> {
    REFERENCE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut c = l.split('\t');
            c.next()?;
            Some((c.next()?.parse().ok()?, c.next()?.parse().ok()?))
        })
        .collect()
}

#[test]
fn matches_the_rust_core_word_for_word() {
    for (location, k) in [(0.0_f64, 0.0_f64), (1.5, 0.3), (-2.0, 5.0), (3.0, 1000.0)] {
        let (mut state, mut core_source) = (7_u64, Source(7));
        for _ in 0..50 {
            let mut out = 0.0_f64;
            assert_eq!(
                call64(
                    location,
                    k,
                    Some(splitmix),
                    &mut state,
                    Some(&mut out),
                    None
                ),
                0
            );
            let want: f64 = directional::von_mises(location, k, &mut core_source).unwrap();
            assert_eq!(out.to_bits(), want.to_bits());
        }
    }
    let (mut state, mut core_source) = (9_u64, Source(9));
    for _ in 0..50 {
        let (mut out, mut detail) = (0.0_f32, blank());
        assert_eq!(call32(0.5, 2.0, &mut state, &mut out, &mut detail), 0);
        let want: f32 = directional::von_mises(0.5_f32, 2.0, &mut core_source).unwrap();
        assert_eq!(out.to_bits(), want.to_bits());
        assert_eq!(detail.code, 0);
    }
}

#[test]
fn mean_cosine_matches_the_reference_file() {
    let rows = reference();
    assert!(rows.len() >= 5);
    // Five standard errors; the standard deviation of cos is below 0.71.
    let bound = 5.0 * 0.71 / f64::from(u32::try_from(DRAWS).unwrap()).sqrt();
    for (k, mean) in rows {
        let mut state = 11_u64;
        let mut sum = 0.0_f64;
        for _ in 0..DRAWS {
            let mut out = 0.0_f64;
            assert_eq!(
                call64(0.0, k, Some(splitmix), &mut state, Some(&mut out), None),
                0
            );
            assert!(out > -core::f64::consts::PI - 1e-12 && out <= core::f64::consts::PI);
            sum += out.cos();
        }
        let got = sum / f64::from(u32::try_from(DRAWS).unwrap());
        assert!((got - mean).abs() < bound, "k = {k}");
    }
}

#[test]
fn invalid_input_gives_status_detail_and_no_result() {
    let mut state = 1_u64;
    let cases = [
        (f64::NAN, 1.0, "location", 0_i32),
        (f64::INFINITY, 1.0, "location", 0),
        (0.0, -1.0, "concentration", 1),
        (0.0, f64::NAN, "concentration", 1),
        (0.0, 2e15, "concentration", 1),
    ];
    for (location, k, field, index) in cases {
        let (mut out, mut detail) = (-123.0_f64, blank());
        let code = call64(
            location,
            k,
            Some(splitmix),
            &mut state,
            Some(&mut out),
            Some(&mut detail),
        );
        assert_eq!(code, RM_SAMPLING_INVALID_INPUT + 256 * (index + 1));
        assert_eq!(detail.code, code);
        let name: Vec<u8> = detail
            .field
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c.to_ne_bytes()[0])
            .collect();
        assert_eq!(name, field.as_bytes());
        assert_eq!(out.to_bits(), (-123.0_f64).to_bits());
    }
    let (mut out32, mut detail) = (-123.0_f32, blank());
    let code = call32(0.0, -1.0, &mut state, &mut out32, &mut detail);
    assert_eq!(code, RM_SAMPLING_INVALID_INPUT + 512);
    assert_eq!(out32.to_bits(), (-123.0_f32).to_bits());
}

#[test]
fn null_pointers_give_status_four() {
    let mut state = 1_u64;
    let mut out = 0.0_f64;
    let code = call64(0.0, 1.0, None, &mut state, Some(&mut out), None);
    assert_eq!(code & 255, RM_SAMPLING_NULL_POINTER);
    let code = call64(0.0, 1.0, Some(splitmix), &mut state, None, None);
    assert_eq!(code & 255, RM_SAMPLING_NULL_POINTER);
}

#[test]
fn a_failing_source_comes_back_as_a_status() {
    // A source stuck on one word is a bad source; the call must end with a status code and
    // no unwinding, whatever the library decides.
    for word in [0_u64, u64::MAX] {
        let mut value = word;
        let (mut out, mut detail) = (-123.0_f64, blank());
        let code = call64(
            0.0,
            1.0,
            Some(constant),
            &mut value,
            Some(&mut out),
            Some(&mut detail),
        );
        if code == 0 {
            assert!(out.is_finite());
        } else {
            assert!(matches!(code & 255, 1 | 3 | 5));
            assert_eq!(out.to_bits(), (-123.0_f64).to_bits());
        }
        assert_eq!(detail.code, code);
    }
}
