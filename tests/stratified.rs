//! Replay stratified fixtures and verify unit-cube strata.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::stratified::{latin_hypercube, stratified};
use ricemath_sampling::{Error, Float};

fn n<T: Float>(x: T) -> usize {
    x.to_f64()
        .to_string()
        .parse::<u32>()
        .ok()
        .and_then(|v| usize::try_from(v).ok())
        .unwrap_or(0)
}

fn replay<T: Float>() {
    let r = common::replay::<T, _>("stratified", |v, a| {
        let (mut g, i) = rng::seeded(v);
        let mut x = vec![T::ZERO; n(a[0])];
        stratified(&mut x, &mut g).map(|()| x[i])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (16, 1, 15));
    let r = common::replay::<T, _>("latin_hypercube", |v, a| {
        let (rows, d) = (n(a[0]), n(a[1]));
        let (mut g, i) = rng::seeded(v);
        let mut x = vec![T::ZERO; rows * d];
        latin_hypercube(rows, &mut x, &mut vec![0; rows], &mut g).map(|()| x[i])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (62, 2, 60));
}

#[test]
fn fixtures() {
    replay::<f64>();
    replay::<f32>();
}

fn check_strata<T: Float>(x: &[T], n: usize) {
    for i in 0..n {
        let lo =
            T::from_u32(u32::try_from(i).unwrap_or(0)) / T::from_u32(u32::try_from(n).unwrap_or(1));
        let hi = T::from_u32(u32::try_from(i + 1).unwrap_or(0))
            / T::from_u32(u32::try_from(n).unwrap_or(1));
        assert_eq!(x.iter().filter(|&&v| v >= lo && v < hi).count(), 1);
    }
}

#[test]
fn strata_ranges_and_repeatability() {
    for n in [1_usize, 2, 7, 100] {
        let mut x = vec![0.0; n * 3];
        latin_hypercube(n, &mut x, &mut vec![0; n], &mut rng::SplitMix64::new(9)).unwrap();
        for j in 0..3 {
            let col: Vec<_> = (0..n).map(|i| x[i * 3 + j]).collect();
            check_strata(&col, n);
            assert!(col.iter().all(|v| *v >= 0.0 && *v < 1.0));
        }
        let mut a = vec![0.0_f64; n];
        let mut b = a.clone();
        stratified(&mut a, &mut rng::SplitMix64::new(9)).unwrap();
        stratified(&mut b, &mut rng::SplitMix64::new(9)).unwrap();
        check_strata(&a, n);
        assert!(a.iter().zip(&b).all(|(a, b)| a.to_bits() == b.to_bits()));
    }
    let mut x = vec![0.0_f32; 1 << 20];
    stratified(&mut x, &mut rng::SplitMix64::new(5)).unwrap();
    assert!(x.iter().all(|v| *v >= 0.0 && *v < 1.0));
}

#[test]
fn invalid_argument_names() {
    let (mut x, mut p, mut g) = ([0.0; 2], [0_u32; 2], rng::SplitMix64::new(0));
    assert!(matches!(
        stratified::<f64, _>(&mut [], &mut g),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        latin_hypercube(0, &mut x, &mut p, &mut g),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        latin_hypercube(2, &mut x[..1], &mut p, &mut g),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        latin_hypercube(2, &mut x, &mut p[..1], &mut g),
        Err(Error::InvalidInput { name: "perm", .. })
    ));
}
