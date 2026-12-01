//! Replay fixtures and check strata for stratified and Latin hypercube samples.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::stratified::{latin_hypercube, stratified};
use ricemath_sampling::{Error, Float};

fn arg<T: Float>(x: T) -> usize {
    x.to_f64()
        .to_string()
        .parse::<u32>()
        .ok()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

fn replay<T: Float>() {
    let r = common::replay::<T, _>("stratified", |v, a| {
        let n = arg(a[0]);
        let (mut rng, i) = rng::seeded(v);
        let mut out = vec![T::ZERO; n];
        stratified(&mut out, &mut rng).map(|()| out[i])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (16, 1, 15));
    let r = common::replay::<T, _>("latin_hypercube", |v, a| {
        let (n, d) = (arg(a[0]), arg(a[1]));
        let (mut rng, i) = rng::seeded(v);
        let mut out = vec![T::ZERO; n * d];
        let mut perm = vec![0_u32; n];
        latin_hypercube(n, &mut out, &mut perm, &mut rng).map(|()| out[i])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (62, 2, 60));
}

#[test]
fn fixture_replay() {
    replay::<f64>();
    replay::<f32>();
}

fn strata<T: Float>(n: usize, x: &[T]) {
    let n = T::from_u32(u32::try_from(n).unwrap_or(u32::MAX));
    for i in 0..x.len() {
        let lo = T::from_u32(u32::try_from(i).unwrap_or(u32::MAX)) / n;
        let hi = T::from_u32(u32::try_from(i + 1).unwrap_or(u32::MAX)) / n;
        assert_eq!(x.iter().filter(|&&v| v >= lo && v < hi).count(), 1);
    }
}

#[test]
fn latin_strata_and_unit_interval() {
    for n in [1_usize, 2, 7, 100] {
        for d in [1_usize, 3] {
            let mut out = vec![0.0_f64; n * d];
            latin_hypercube(n, &mut out, &mut vec![0; n], &mut rng::SplitMix64::new(17)).unwrap();
            for j in 0..d {
                let col: Vec<f64> = (0..n).map(|i| out[i * d + j]).collect();
                strata(n, &col);
                assert!(col.iter().all(|x| *x >= 0.0 && *x < 1.0));
            }
        }
    }
}

#[test]
fn stratified_strata_repeat_and_large_f32_range() {
    for n in [1_usize, 2, 7, 100] {
        let (mut a, mut b) = (vec![0.0_f64; n], vec![0.0_f64; n]);
        stratified(&mut a, &mut rng::SplitMix64::new(11)).unwrap();
        stratified(&mut b, &mut rng::SplitMix64::new(11)).unwrap();
        strata(n, &a);
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
        assert!(a.iter().all(|x| *x >= 0.0 && *x < 1.0));
    }
    let mut x = vec![0.0_f32; 1_usize << 20];
    stratified(&mut x, &mut rng::SplitMix64::new(19)).unwrap();
    assert!(x.iter().all(|v| *v >= 0.0 && *v < 1.0));
}

#[test]
fn invalid_inputs_name_arguments() {
    let mut rng = rng::SplitMix64::new(0);
    assert!(matches!(
        stratified::<f64, _>(&mut [], &mut rng),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let (mut out, mut perm) = ([0.0_f64; 2], [0_u32; 2]);
    assert!(matches!(
        latin_hypercube(0, &mut out, &mut perm, &mut rng),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        latin_hypercube(2, &mut out[..1], &mut perm, &mut rng),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        latin_hypercube(2, &mut out, &mut perm[..1], &mut rng),
        Err(Error::InvalidInput { name: "perm", .. })
    ));
}
