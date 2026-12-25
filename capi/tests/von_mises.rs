//! The von Mises exports: mean of cos against the reference table, and invalid input.
#![cfg(test)]
use core::{ffi::c_void, ptr};
use ricemath_sampling_capi::*;

unsafe extern "C" fn splitmix(ctx: *mut c_void) -> u64 {
    // SAFETY: the context is an exclusive, live u64 for the duration of the call.
    let state = unsafe { &mut *ctx.cast::<u64>() };
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn reference(k: f64) -> f64 {
    include_str!("../../tests/fixtures/von_mises.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[0] == "von_mises" && (c[1].parse::<f64>().ok()? - k).abs() < 1e-12)
                .then(|| c[2].parse().unwrap())
        })
        .expect("reference row")
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::multiple_unsafe_ops_per_block,
    reason = "the f32 call needs a narrowed k; one unsafe block holds both exports"
)]
fn mean_cos_matches_reference_f64_and_f32() {
    let n = 40_000_u32;
    for k in [0.3_f64, 1.0, 5.0, 20.0] {
        for narrow in [false, true] {
            let mut state = 7_u64;
            let mut values = Vec::new();
            for _ in 0..n {
                let (mut a, mut b) = (0.0_f64, 0.0_f32);
                // SAFETY: output, detail and context are live and disjoint.
                let code = unsafe {
                    if narrow {
                        rm_sampling_von_mises_f32(
                            0.7,
                            k as f32,
                            Some(splitmix),
                            ptr::from_mut(&mut state).cast(),
                            &raw mut b,
                            ptr::null_mut(),
                        )
                    } else {
                        rm_sampling_von_mises(
                            0.7,
                            k,
                            Some(splitmix),
                            ptr::from_mut(&mut state).cast(),
                            &raw mut a,
                            ptr::null_mut(),
                        )
                    }
                };
                assert_eq!(code, 0);
                let x = if narrow { f64::from(b) } else { a };
                values.push((x - 0.7).cos());
            }
            let m = values.iter().sum::<f64>() / f64::from(n);
            let v = values.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / f64::from(n - 1);
            let se = (v / f64::from(n)).sqrt();
            let tol = if narrow { 5.0 * se + 1e-4 } else { 5.0 * se };
            assert!(
                (m - reference(k)).abs() <= tol,
                "k {k} narrow {narrow}: {m}"
            );
        }
    }
}

#[test]
fn invalid_input_gives_code_and_leaves_output() {
    let mut state = 1_u64;
    let mut out = -123.0_f64;
    // SAFETY: output, detail and context are live and disjoint.
    let code = unsafe {
        rm_sampling_von_mises(
            0.0,
            -1.0,
            Some(splitmix),
            ptr::from_mut(&mut state).cast(),
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256 * 2);
    assert_eq!(out, -123.0);
    let mut out32 = -123.0_f32;
    // SAFETY: as above.
    let code = unsafe {
        rm_sampling_von_mises_f32(
            f32::NAN,
            1.0,
            Some(splitmix),
            ptr::from_mut(&mut state).cast(),
            &raw mut out32,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256);
}
