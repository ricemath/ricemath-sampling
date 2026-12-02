//! Replay of `cholesky_lower` and `multivariate_normal` over `tests/data/` (route O, route X)
//! and route P.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;
use ricemath_sampling::normal::{cholesky_lower, multivariate_normal};
use ricemath_sampling::{Error, Float};
/// The numbers of a comma list (an empty text is an empty list).
fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
/// One call of the row: `lower[j]` for `cholesky_lower`, `out[j]` for `multivariate_normal`.
fn call<T: Float>(function: &str, variant: &str, args: &str) -> Result<T, Error> {
    let (mut g, _) = rng::seeded(variant);
    let case = variant.split('/').next().unwrap();
    let j: usize = variant.rsplit_once("/j").unwrap().1.parse().unwrap();
    let (head, tail) = args.split_once(';').unwrap();
    if function == "cholesky_lower" {
        let n: usize = head.parse().unwrap();
        let cov = list::<T>(tail);
        let size = if case == "badlower" { n * n + 1 } else { n * n };
        let mut lower = vec![T::ZERO; size];
        cholesky_lower(&cov, n, &mut lower)?;
        return Ok(lower[j]);
    }
    assert_eq!(function, "multivariate_normal");
    let mean = list::<T>(head);
    let size = mean.len() + usize::from(case == "badout");
    let mut out = vec![T::ZERO; size];
    multivariate_normal(&mean, &list::<T>(tail), &mut out, &mut g)?;
    Ok(out[j])
}
fn replay<T: Float>(text: &str) {
    let num = |s: &str| s.parse::<f64>().unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next().unwrap(),
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"
    );
    let (mut values, mut errors) = ([0_u32; 2], [0_u32; 2]);
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        let which = usize::from(r[0] == "multivariate_normal");
        let got = call::<T>(r[0], r[1], r[2]);
        if r[3] != "-" {
            errors[which] += 1;
            match (r[3].strip_prefix("InvalidInput:"), got) {
                (Some(want), Err(Error::InvalidInput { name, .. })) => assert_eq!(name, want),
                (_, got) => panic!("{line}: got {got:?}"),
            }
            continue;
        }
        values[which] += 1;
        let y = got.unwrap().to_f64();
        let o = num(r[4]);
        let bound = num(r[7]) * T::EPSILON.to_f64() * num(r[6]);
        assert!((y - o).abs() <= bound, "{line}: route O, got {y:e}");
        if r[8] != "-" {
            let x = num(r[8]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X, got {y:e}"
            );
        }
    }
    assert!(values.iter().chain(&errors).all(|&n| n > 0));
}
#[test]
fn replay_data_files() {
    replay::<f64>(include_str!("data/multivariate_normal.tsv"));
    replay::<f32>(include_str!("data/multivariate_normal_f32.tsv"));
    // With mean 0 and factor 1 the sample is the standard normal value of the shared fixture.
    let one = common::replay::<f64, _>("standard_normal", |variant, _| {
        let (mut g, index) = rng::seeded(variant);
        let mut out = [0.0_f64];
        for _ in 0..=index {
            multivariate_normal(&[0.0], &[1.0], &mut out, &mut g)?;
        }
        Ok(out[0])
    });
    assert!(one.rows > 0);
}
/// A symmetric positive definite matrix of size `n` (a Hilbert-like one plus a diagonal).
fn spd<T: Float>(n: usize) -> Vec<T> {
    let mut c = vec![T::ZERO; n * n];
    for i in 0..n {
        for j in 0..n {
            let d = T::from_u32(u32::try_from(i + j + 1).unwrap());
            c[i * n + j] = T::ONE / d + if i == j { T::HALF } else { T::ZERO };
        }
    }
    c
}
fn route_p<T: Float>() {
    let n = 3;
    let cov = spd::<T>(n);
    let mut lower = vec![T::ZERO; n * n];
    cholesky_lower(&cov, n, &mut lower).unwrap();
    let bound = 8.0 * 3.0 * T::EPSILON.to_f64() * 3.0;
    for i in 0..n {
        for j in 0..n {
            let mut s = 0.0;
            for k in 0..n {
                s += lower[i * n + k].to_f64() * lower[j * n + k].to_f64();
            }
            assert!(
                (s - cov[i * n + j].to_f64()).abs() <= bound,
                "L L^T {i} {j}"
            );
            if j > i {
                assert_eq!(lower[i * n + j].to_f64().to_bits(), 0);
            }
        }
    }
    let mean: Vec<T> = [1.0, -2.0, 0.5].iter().map(|&v| T::from_f64(v)).collect();
    let mut g = rng::SplitMix64::new(11);
    let mut again = rng::SplitMix64::new(11);
    let draws = 20_000_u32;
    let (mut sum, mut prod) = ([0.0_f64; 3], [[0.0_f64; 3]; 3]);
    for _ in 0..draws {
        let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        multivariate_normal(&mean, &lower, &mut a, &mut g).unwrap();
        multivariate_normal(&mean, &lower, &mut b, &mut again).unwrap();
        for i in 0..n {
            assert_eq!(a[i].to_f64().to_bits(), b[i].to_f64().to_bits());
            let d = a[i].to_f64() - mean[i].to_f64();
            sum[i] += d;
            for (j, p) in prod[i].iter_mut().enumerate() {
                *p += d * (a[j].to_f64() - mean[j].to_f64());
            }
        }
    }
    let count = f64::from(draws);
    for i in 0..n {
        let var = cov[i * n + i].to_f64();
        assert!(
            (sum[i] / count).abs() <= 4.0 * (var / count).sqrt(),
            "mean {i}"
        );
        for j in 0..n {
            let c = cov[i * n + j].to_f64();
            let se = ((var * cov[j * n + j].to_f64() + c * c) / count).sqrt();
            assert!(
                (prod[i][j] / count - c).abs() <= 4.5 * se,
                "covariance {i} {j}"
            );
        }
    }
}
fn errors<T: Float>() {
    let named = |got: Result<(), Error>, want: &str| {
        assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == want));
    };
    let mut g = rng::SplitMix64::new(1);
    let start = format!("{g:?}");
    let mut out = [T::ZERO; 2];
    let id = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    named(
        multivariate_normal(&[T::ONE], &[T::ONE; 2], &mut out[..1], &mut g),
        "lower",
    );
    named(
        multivariate_normal(&[T::ONE; 2], &id, &mut out[..1], &mut g),
        "out",
    );
    named(cholesky_lower(&id, 0, &mut []), "n");
    named(cholesky_lower(&id, usize::MAX, &mut []), "n");
    named(cholesky_lower(&id, 2, &mut [T::ZERO; 3]), "lower");
    named(
        cholesky_lower(&[T::INFINITY], 1, &mut [T::ZERO]),
        "covariance",
    );
    assert_eq!(format!("{g:?}"), start, "an input error drew a word");
    assert!(out.iter().all(|v| v.to_f64().to_bits() == 0));
    // A result above the largest value: some seed gives z > 0, so NoValue.
    let big = [T::MAX];
    let seen = (1..40_u64).any(|seed| {
        let mut one = [T::ZERO];
        let mut g = rng::SplitMix64::new(seed);
        matches!(
            multivariate_normal(&big, &big, &mut one, &mut g),
            Err(Error::NoValue { .. })
        )
    });
    assert!(seen);
}
#[test]
fn route_p_both_types() {
    route_p::<f64>();
    errors::<f64>();
    route_p::<f32>();
    errors::<f32>();
}
