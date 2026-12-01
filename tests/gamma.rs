//! Replay of the gamma family (routes O and X) and route P: the same seed, moments,
//! support, and input errors that draw no word.
#![cfg(test)]

mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::gamma::{beta, chi_squared, gamma, student_t};
use ricemath_sampling::uniform::RandomSource;
use ricemath_sampling::{Error, Float};

/// A source that counts calls and returns 0.
struct Draws(u32);

impl RandomSource for Draws {
    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        0
    }
}

fn replay_fn<T: Float>(
    name: &str,
    counts: (usize, usize, usize),
    sample: impl Fn(&mut rng::SplitMix64, &[T]) -> Result<T, Error>,
) {
    let r = common::replay::<T, _>(name, |v, a| {
        let (mut g, i) = rng::seeded(v);
        let mut last = T::ZERO;
        for _ in 0..=i {
            last = sample(&mut g, a)?;
        }
        Ok(last)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), counts);
}

#[test]
fn replay_f64() {
    replay_fn::<f64>("gamma", (99, 3, 96), |g, a| gamma(a[0], a[1], g));
    replay_fn::<f64>("beta", (66, 2, 64), |g, a| beta(a[0], a[1], g));
    replay_fn::<f64>("chi_squared", (65, 1, 64), |g, a| {
        chi_squared(a[0], g)
    });
    replay_fn::<f64>("student_t", (81, 1, 80), |g, a| student_t(a[0], g));
}

#[test]
fn replay_f32() {
    replay_fn::<f32>("gamma", (99, 3, 96), |g, a| gamma(a[0], a[1], g));
    replay_fn::<f32>("beta", (66, 2, 64), |g, a| beta(a[0], a[1], g));
    replay_fn::<f32>("chi_squared", (65, 1, 64), |g, a| {
        chi_squared(a[0], g)
    });
    replay_fn::<f32>("student_t", (81, 1, 80), |g, a| student_t(a[0], g));
}

fn same_seed_same_bits<T: Float>() {
    let mut first = rng::SplitMix64::new(42);
    let mut second = rng::SplitMix64::new(42);
    for _ in 0..16_u32 {
        let a = gamma(T::from_u32(5), T::ONE, &mut first).unwrap();
        let b = gamma(T::from_u32(5), T::ONE, &mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        let a = beta(T::from_u32(2), T::from_u32(5), &mut first).unwrap();
        let b = beta(T::from_u32(2), T::from_u32(5), &mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        let a = chi_squared(T::from_u32(3), &mut first).unwrap();
        let b = chi_squared(T::from_u32(3), &mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        let a = student_t(T::from_u32(5), &mut first).unwrap();
        let b = student_t(T::from_u32(5), &mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
}

fn mean_of(
    n: u32,
    seed: u64,
    expect: f64,
    variance: f64,
    mut draw: impl FnMut(&mut rng::SplitMix64) -> f64,
) {
    let mut g = rng::SplitMix64::new(seed);
    let mut sum = 0.0_f64;
    for _ in 0..n {
        sum += draw(&mut g);
    }
    let mean = sum / f64::from(n);
    let se = (variance / f64::from(n)).sqrt();
    let err = (mean - expect).abs();
    assert!(
        err <= 4.0 * se,
        "mean {mean} expect {expect} err {err} se {se}"
    );
}

fn moments_and_support<T: Float>() {
    let n = 20_000_u32;
    let shape = T::from_f64(0.3);
    let scale = T::from_u32(2);
    let expect = shape.to_f64() * scale.to_f64();
    let variance = shape.to_f64() * scale.to_f64() * scale.to_f64();
    mean_of(n, 1, expect, variance, |g| {
        let y = gamma(shape, scale, g).unwrap();
        assert!(y >= T::ZERO);
        y.to_f64()
    });
    let shape = T::from_u32(5);
    let scale = T::ONE;
    mean_of(n, 2, 5.0, 5.0, |g| {
        let y = gamma(shape, scale, g).unwrap();
        assert!(y >= T::ZERO);
        y.to_f64()
    });
    let a = T::from_u32(2);
    let b = T::from_u32(5);
    let af = a.to_f64();
    let bf = b.to_f64();
    let expect = af / (af + bf);
    let variance = (af * bf) / ((af + bf) * (af + bf) * (af + bf + 1.0));
    mean_of(n, 3, expect, variance, |g| {
        let y = beta(a, b, g).unwrap();
        assert!(y >= T::ZERO && y <= T::ONE);
        y.to_f64()
    });
    let k = T::from_u32(3);
    mean_of(n, 4, 3.0, 6.0, |g| {
        let y = chi_squared(k, g).unwrap();
        assert!(y >= T::ZERO);
        y.to_f64()
    });
    let nu = T::from_u32(5);
    let nf = nu.to_f64();
    mean_of(n, 5, 0.0, nf / (nf - 2.0), |g| {
        student_t(nu, g).unwrap().to_f64()
    });
}

fn named<T: Float>(got: Result<T, Error>, name: &str) {
    match got {
        Err(Error::InvalidInput { name: got_name, .. }) => assert_eq!(got_name, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

fn input_errors<T: Float>() {
    let mut d = Draws(0);
    named(gamma(T::NAN, T::ONE, &mut d), "shape");
    named(gamma(T::INFINITY, T::ONE, &mut d), "shape");
    named(gamma(-T::INFINITY, T::ONE, &mut d), "shape");
    named(gamma(T::ZERO, T::ONE, &mut d), "shape");
    named(gamma(-T::ONE, T::ONE, &mut d), "shape");
    named(gamma(T::NAN, T::NAN, &mut d), "shape");
    named(gamma(T::ONE, T::NAN, &mut d), "scale");
    named(gamma(T::ONE, T::INFINITY, &mut d), "scale");
    named(gamma(T::ONE, -T::INFINITY, &mut d), "scale");
    named(gamma(T::ONE, T::ZERO, &mut d), "scale");
    named(gamma(T::ONE, -T::ONE, &mut d), "scale");
    named(beta(T::ZERO, T::ONE, &mut d), "a");
    named(beta(T::NAN, T::ONE, &mut d), "a");
    named(beta(-T::ONE, T::NAN, &mut d), "a");
    named(beta(T::INFINITY, T::ONE, &mut d), "a");
    named(beta(T::ONE, T::ZERO, &mut d), "b");
    named(beta(T::ONE, T::NAN, &mut d), "b");
    named(beta(T::ONE, -T::ONE, &mut d), "b");
    named(beta(T::ONE, T::INFINITY, &mut d), "b");
    named(chi_squared(T::ZERO, &mut d), "degrees_of_freedom");
    named(chi_squared(T::NAN, &mut d), "degrees_of_freedom");
    named(chi_squared(T::INFINITY, &mut d), "degrees_of_freedom");
    named(chi_squared(-T::INFINITY, &mut d), "degrees_of_freedom");
    named(chi_squared(-T::ONE, &mut d), "degrees_of_freedom");
    named(student_t(T::ZERO, &mut d), "degrees_of_freedom");
    named(student_t(T::NAN, &mut d), "degrees_of_freedom");
    named(student_t(T::INFINITY, &mut d), "degrees_of_freedom");
    named(student_t(-T::INFINITY, &mut d), "degrees_of_freedom");
    named(student_t(-T::ONE, &mut d), "degrees_of_freedom");
    assert_eq!(d.0, 0);
}

#[test]
fn route_p_f64() {
    same_seed_same_bits::<f64>();
    moments_and_support::<f64>();
    input_errors::<f64>();
}

#[test]
fn route_p_f32() {
    same_seed_same_bits::<f32>();
    moments_and_support::<f32>();
    input_errors::<f32>();
}
