//! Replay fixtures and check strata for stratified and Latin hypercube samples.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::stratified::{latin_hypercube, stratified};
use ricemath_sampling::{Error, Float};

fn arg_usize<T: Float>(value: T) -> usize {
    let text = value.to_f64().to_string();
    let integer = text.parse::<u32>().unwrap_or(0);
    usize::try_from(integer).unwrap_or(0)
}

fn replay_stratified<T: Float>() {
    let r = common::replay::<T, _>("stratified", |v, a| {
        let n = arg_usize(a[0]);
        let (mut source, index) = rng::seeded(v);
        let mut out = vec![T::ZERO; n];
        stratified(&mut out, &mut source).map(|()| out[index])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (16, 1, 15));
}

fn replay_latin<T: Float>() {
    let r = common::replay::<T, _>("latin_hypercube", |v, a| {
        let n = arg_usize(a[0]);
        let d = arg_usize(a[1]);
        let (mut source, index) = rng::seeded(v);
        let mut out = vec![T::ZERO; n * d];
        let mut perm = vec![0_u32; n];
        latin_hypercube(n, &mut out, &mut perm, &mut source).map(|()| out[index])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (62, 2, 60));
}

#[test]
fn fixtures_f64() {
    replay_stratified::<f64>();
    replay_latin::<f64>();
}

#[test]
fn fixtures_f32() {
    replay_stratified::<f32>();
    replay_latin::<f32>();
}

fn check_strata<T: Float>(n: usize, values: &[T]) {
    let nf = T::from_u32(u32::try_from(n).unwrap_or(u32::MAX));
    for stratum in 0..n {
        let lo = T::from_u32(u32::try_from(stratum).unwrap_or(u32::MAX)) / nf;
        let hi = T::from_u32(u32::try_from(stratum + 1).unwrap_or(u32::MAX)) / nf;
        assert_eq!(values.iter().filter(|&&v| v >= lo && v < hi).count(), 1);
    }
}

#[test]
fn stratified_has_one_value_per_stratum_and_repeats_bits() {
    for n in [1_usize, 2, 7, 100] {
        let mut a = vec![0.0_f64; n];
        let mut b = vec![0.0_f64; n];
        stratified(&mut a, &mut rng::SplitMix64::new(11)).unwrap();
        stratified(&mut b, &mut rng::SplitMix64::new(11)).unwrap();
        check_strata(n, &a);
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
        assert!(a.iter().all(|x| *x >= 0.0 && *x < 1.0));
    }
}

#[test]
fn latin_has_one_value_per_stratum_in_each_column() {
    for n in [1_usize, 2, 7, 100] {
        for d in [1_usize, 3] {
            let mut out = vec![0.0_f64; n * d];
            let mut perm = vec![0_u32; n];
            latin_hypercube(n, &mut out, &mut perm, &mut rng::SplitMix64::new(17)).unwrap();
            for j in 0..d {
                let column: Vec<f64> = (0..n).map(|i| out[i * d + j]).collect();
                check_strata(n, &column);
                assert!(column.iter().all(|x| *x >= 0.0 && *x < 1.0));
            }
        }
    }
}

#[test]
fn f32_values_stay_in_unit_interval_at_large_n() {
    let n = 1_usize << 20;
    let mut out = vec![0.0_f32; n];
    stratified(&mut out, &mut rng::SplitMix64::new(19)).unwrap();
    assert!(out.iter().all(|x| *x >= 0.0 && *x < 1.0));
}

#[test]
fn invalid_inputs_name_the_argument() {
    assert!(matches!(
        stratified::<f64, _>(&mut [], &mut rng::SplitMix64::new(0)),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut out = [0.0_f64; 2];
    let mut perm = [0_u32; 2];
    assert!(matches!(
        latin_hypercube(0, &mut out, &mut perm, &mut rng::SplitMix64::new(0)),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        latin_hypercube(2, &mut out[..1], &mut perm, &mut rng::SplitMix64::new(0)),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        latin_hypercube(2, &mut out, &mut perm[..1], &mut rng::SplitMix64::new(0)),
        Err(Error::InvalidInput { name: "perm", .. })
    ));
}
