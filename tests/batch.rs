//! Batch functions: each lane has the bits or the error of the scalar function.
#![cfg(test)]
mod common;

use ricemath_sampling::batch::{BatchError, batch_kernel, stratified_batch, uniform_open_batch};
use ricemath_sampling::{Error, Float, RandomSource, stratified, uniform_open};

const LANES: [usize; 15] = [0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 63, 64, 65, 200];

fn words(n: usize) -> Vec<u64> {
    let mut s = 7_u64;
    (0..n)
        .map(|i| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            match i % 7 {
                0 => 0,
                1 => u64::MAX,
                _ => s,
            }
        })
        .collect()
}

struct Replay(Vec<u64>, usize);
impl RandomSource for Replay {
    fn next_u64(&mut self) -> u64 {
        self.1 += 1;
        self.0[self.1 - 1]
    }
}

fn bits<T: Float>(v: T) -> u64 {
    v.to_f64().to_bits()
}

fn open_lanes<T: Float>() {
    for n in LANES {
        let w = words(n);
        let mut out = vec![T::ZERO; n];
        uniform_open_batch(&w, &mut out).unwrap();
        for (o, &x) in out.iter().zip(&w) {
            assert_eq!(bits(*o), bits(uniform_open::<T>(x)));
        }
    }
}

fn stratified_lanes<T: Float>() {
    for n in LANES.into_iter().filter(|&n| n > 0) {
        let w = words(n);
        let mut out = vec![T::ZERO; n];
        stratified_batch(&w, &mut out).unwrap();
        let mut scalar = vec![T::ZERO; n];
        stratified(&mut scalar, &mut Replay(w, 0)).unwrap();
        for (a, b) in out.iter().zip(&scalar) {
            assert_eq!(bits(*a), bits(*b));
        }
    }
}

#[test]
fn open_matches_scalar() {
    open_lanes::<f64>();
    open_lanes::<f32>();
}

#[test]
fn stratified_matches_scalar() {
    stratified_lanes::<f64>();
    stratified_lanes::<f32>();
}

#[test]
fn wrong_lengths_give_the_error_and_write_nothing() {
    let mismatch = Err(BatchError::LengthMismatch {
        input: 3,
        output: 2,
    });
    let mut out = [1.5_f64; 2];
    assert_eq!(uniform_open_batch(&[1, 2, 3], &mut out), mismatch);
    assert_eq!(out.map(f64::to_bits), [1.5_f64.to_bits(); 2]);
    assert_eq!(stratified_batch(&[1, 2, 3], &mut out), mismatch);
    assert_eq!(out.map(f64::to_bits), [1.5_f64.to_bits(); 2]);
    let mut longer = [1.5_f32; 3];
    assert_eq!(
        uniform_open_batch(&[1, 2], &mut longer),
        Err(BatchError::LengthMismatch {
            input: 2,
            output: 3
        })
    );
    assert_eq!(longer.map(f32::to_bits), [1.5_f32.to_bits(); 3]);
}

#[test]
fn empty_stratified_has_the_scalar_error() {
    let scalar = stratified::<f64, _>(&mut [], &mut Replay(vec![], 0)).unwrap_err();
    assert_eq!(
        stratified_batch::<f64>(&[], &mut []),
        Err(BatchError::Scalar(scalar))
    );
    assert!(matches!(scalar, Error::InvalidInput { name: "out", .. }));
}

#[test]
#[cfg(not(all(
    feature = "simd",
    any(target_arch = "aarch64", all(feature = "std", target_arch = "x86_64"))
)))]
fn the_kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

#[test]
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn dispatch_and_forced_scalar_match() {
    assert_eq!(
        batch_kernel(),
        if std::is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "scalar"
        }
    );
    ricemath_sampling::batch::with_scalar_kernel(|| {
        assert_eq!(batch_kernel(), "scalar");
        open_lanes::<f64>();
        open_lanes::<f32>();
        stratified_lanes::<f64>();
        stratified_lanes::<f32>();
        wrong_lengths_give_the_error_and_write_nothing();
        empty_stratified_has_the_scalar_error();
        batch_matches_oracle();
    });
}

fn replay_batch<T: Float>() {
    let report = common::replay::<T, _>("uniform_open", |v, _| {
        let w = v[1..].parse::<u64>().unwrap();
        let mut out = [T::ZERO; 9];
        uniform_open_batch(&[w; 9], &mut out).unwrap();
        Ok(out[0])
    });
    assert_eq!((report.rows, report.error_rows, report.x_rows), (12, 0, 0));
    assert!(report.worst <= 0.0);
}

#[test]
fn batch_matches_oracle() {
    replay_batch::<f32>();
    replay_batch::<f64>();
}

#[test]
#[cfg(all(feature = "simd", feature = "std"))]
fn scalar_hook_restores_after_nesting_and_panic() {
    use ricemath_sampling::batch::with_scalar_kernel;
    let selected = batch_kernel();
    with_scalar_kernel(|| {
        with_scalar_kernel(|| assert_eq!(batch_kernel(), "scalar"));
        assert_eq!(batch_kernel(), "scalar");
    });
    assert_eq!(batch_kernel(), selected);
    let result = std::panic::catch_unwind(|| with_scalar_kernel(|| panic!("restore test")));
    assert!(result.is_err());
    assert_eq!(batch_kernel(), selected);
}

// Given ARM64 with simd, when both batch functions run, then NEON keeps the scalar bits.
#[test]
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
fn neon_dispatch_matches_scalar() {
    assert_eq!(batch_kernel(), "neon");
    open_lanes::<f64>();
    open_lanes::<f32>();
    stratified_lanes::<f64>();
    stratified_lanes::<f32>();
    #[cfg(feature = "std")]
    ricemath_sampling::batch::with_scalar_kernel(|| {
        assert_eq!(batch_kernel(), "scalar");
        open_lanes::<f64>();
        open_lanes::<f32>();
        stratified_lanes::<f64>();
        stratified_lanes::<f32>();
    });
    assert_eq!(batch_kernel(), "neon");
}
