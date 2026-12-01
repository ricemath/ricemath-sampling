//! Tests of the normal ziggurat: replay of every fixture row (routes O and X) and route P
//! (the same seed, moments, the tail bound, the round limit, and input errors).
#![cfg(test)]

mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::normal::{ROUND_LIMIT, normal, normal_tail, standard_normal};
use ricemath_sampling::uniform::RandomSource;
use ricemath_sampling::{Error, Float};

/// A source that repeats one word.
struct Word(u64);

impl RandomSource for Word {
    fn next_u64(&mut self) -> u64 {
        self.0
    }
}

/// A source that counts calls and returns 0.
struct Draws(u32);

impl RandomSource for Draws {
    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        0
    }
}

fn assert_replay<T: Float>(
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
    assert!(r.worst.is_finite(), "{name}");
}

#[test]
fn replay_f64() {
    assert_replay::<f64>("standard_normal", (66, 0, 66), |g, _a| standard_normal(g));
    assert_replay::<f64>("normal", (63, 3, 60), |g, a| normal(a[0], a[1], g));
    assert_replay::<f64>("normal_tail", (117, 3, 114), |g, a| normal_tail(a[0], g));
}

#[test]
fn replay_f32() {
    assert_replay::<f32>("standard_normal", (66, 0, 66), |g, _a| standard_normal(g));
    assert_replay::<f32>("normal", (52, 4, 48), |g, a| normal(a[0], a[1], g));
    assert_replay::<f32>("normal_tail", (117, 3, 114), |g, a| normal_tail(a[0], g));
}

fn same_seed_same_bits<T: Float>() {
    let mut first = rng::SplitMix64::new(42);
    let mut second = rng::SplitMix64::new(42);
    for _ in 0..16_u32 {
        let a = standard_normal::<T, _>(&mut first).unwrap();
        let b = standard_normal::<T, _>(&mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        let a = normal(T::from_u32(3), T::HALF, &mut first).unwrap();
        let b = normal(T::from_u32(3), T::HALF, &mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        let a = normal_tail(T::ONE, &mut first).unwrap();
        let b = normal_tail(T::ONE, &mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
}

fn standard_normal_moments<T: Float>() {
    let mut g = rng::SplitMix64::new(1);
    let n = 20_000_u32;
    let mut sum = 0.0_f64;
    let mut sumsq = 0.0_f64;
    let mut neg = 0_u32;
    for _ in 0..n {
        let z = standard_normal::<T, _>(&mut g).unwrap().to_f64();
        sum += z;
        sumsq += z * z;
        if z < 0.0 {
            neg += 1;
        }
    }
    let nf = f64::from(n);
    let mean = sum / nf;
    let var = sumsq / nf - mean * mean;
    assert!(mean.abs() < 0.03, "M={} mean {mean}", T::MANTISSA_DIGITS);
    assert!(
        (var - 1.0).abs() < 0.04,
        "M={} var {var}",
        T::MANTISSA_DIGITS
    );
    let frac = f64::from(neg) / nf;
    assert!(
        (frac - 0.5).abs() < 0.02,
        "M={} frac {frac}",
        T::MANTISSA_DIGITS
    );
}

fn tail_is_above_a<T: Float>() {
    let points = [
        T::ZERO,
        T::ONE,
        T::from_u32(4),
        T::from_u32(10),
        T::from_u32(1000),
    ];
    for (k, a) in points.into_iter().enumerate() {
        let seed = u64::try_from(k).unwrap_or(0);
        let mut g = rng::SplitMix64::new(seed.wrapping_add(4));
        for _ in 0..1_000_u32 {
            let x = normal_tail(a, &mut g).unwrap();
            assert!(x >= a, "{x} < {a}");
        }
    }
}

fn tail_mean_beyond_4<T: Float>() {
    let a = T::from_u32(4);
    let mut g = rng::SplitMix64::new(4);
    let n = 10_000_u32;
    let mut sum = 0.0_f64;
    for _ in 0..n {
        let x = normal_tail(a, &mut g).unwrap();
        assert!(x >= a);
        sum += x.to_f64();
    }
    let mean = sum / f64::from(n);
    assert!(
        (mean - 4.2256).abs() < 0.01,
        "M={} mean {mean}",
        T::MANTISSA_DIGITS
    );
}

fn constant_sources_end<T: Float>(word: u64) {
    let z = standard_normal::<T, _>(&mut Word(word));
    assert!(z.is_ok() || matches!(z, Err(Error::NoConvergence { .. })));
    let y = normal::<T, _>(T::ZERO, T::ONE, &mut Word(word));
    assert!(y.is_ok() || matches!(y, Err(Error::NoConvergence { .. })));
    let t = normal_tail::<T, _>(T::ZERO, &mut Word(word));
    assert!(t.is_ok() || matches!(t, Err(Error::NoConvergence { .. })));
    let t = normal_tail::<T, _>(T::from_u32(4), &mut Word(word));
    assert!(t.is_ok() || matches!(t, Err(Error::NoConvergence { .. })));
}

fn named<T: Float>(got: Result<T, Error>, name: &str) {
    match got {
        Err(Error::InvalidInput { name: got_name, .. }) => assert_eq!(got_name, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

fn input_errors<T: Float>() {
    let mut d = Draws(0);
    named(normal::<T, _>(T::NAN, T::ONE, &mut d), "mean");
    named(normal::<T, _>(T::INFINITY, T::ONE, &mut d), "mean");
    named(normal::<T, _>(-T::INFINITY, T::NAN, &mut d), "mean");
    named(
        normal::<T, _>(T::ZERO, T::NAN, &mut d),
        "standard_deviation",
    );
    named(
        normal::<T, _>(T::ZERO, T::INFINITY, &mut d),
        "standard_deviation",
    );
    named(
        normal::<T, _>(T::ZERO, -T::INFINITY, &mut d),
        "standard_deviation",
    );
    named(
        normal::<T, _>(T::ZERO, -T::ONE, &mut d),
        "standard_deviation",
    );
    named(normal_tail::<T, _>(T::NAN, &mut d), "a");
    named(normal_tail::<T, _>(T::INFINITY, &mut d), "a");
    named(normal_tail::<T, _>(-T::INFINITY, &mut d), "a");
    named(normal_tail::<T, _>(-T::ONE, &mut d), "a");
    named(normal_tail::<T, _>(T::ONE.scale_pow2(33), &mut d), "a");
    assert_eq!(d.0, 0);

    let mut d = Draws(0);
    let edge = normal_tail(T::ONE.scale_pow2(32), &mut d);
    assert!(
        matches!(edge, Ok(_) | Err(Error::NoConvergence { .. })),
        "{edge:?}"
    );
    assert!(d.0 > 0);
    let mut d = Draws(0);
    let y = normal(T::from_u32(4), T::ZERO, &mut d).unwrap();
    assert_eq!(y.to_f64().to_bits(), 4.0_f64.to_bits());
    assert!(d.0 > 0);
    let z = standard_normal::<T, _>(&mut Word(0)).unwrap();
    assert_eq!(z.to_f64().to_bits(), 0.0_f64.to_bits());
}

#[test]
fn route_p_f64() {
    same_seed_same_bits::<f64>();
    standard_normal_moments::<f64>();
    tail_is_above_a::<f64>();
    tail_mean_beyond_4::<f64>();
    constant_sources_end::<f64>(0);
    constant_sources_end::<f64>(u64::MAX);
    input_errors::<f64>();
}

#[test]
fn route_p_f32() {
    same_seed_same_bits::<f32>();
    standard_normal_moments::<f32>();
    tail_is_above_a::<f32>();
    tail_mean_beyond_4::<f32>();
    constant_sources_end::<f32>(0);
    constant_sources_end::<f32>(u64::MAX);
    input_errors::<f32>();
}

#[test]
fn round_limit_is_1000() {
    assert_eq!(ROUND_LIMIT, 1000);
}
