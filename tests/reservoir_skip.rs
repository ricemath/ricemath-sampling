//! Algorithm L word replay, error handling, and uniform inclusion properties.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::subset::{reservoir_skip_next, reservoir_skip_start};
use ricemath_sampling::{Error, Float, RandomSource};

fn integer(text: &str) -> u64 {
    text.parse()
        .unwrap_or_else(|e| panic!("invalid integer: {e}"))
}

fn replay<T: Float>(kind: &str) {
    let mut count = 0;
    for line in include_str!("data/reservoir_skip.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        if !f[1].starts_with(kind) && !f[1].starts_with("error") {
            continue;
        }
        count += 1;
        let args: Vec<_> = f[2].split(',').collect();
        let k = integer(args[0]);
        let (mut source, step) = rng::seeded(f[1]);
        if f[3] != "-" {
            let before = source.clone().next_u64();
            let mut w = T::from_f64(args[1].parse().unwrap_or(f64::NAN));
            let bits = w.to_f64().to_bits();
            let result = if f[0] == "reservoir_skip_start" {
                reservoir_skip_start::<T, _>(k, &mut source).map(|_| (0, 0))
            } else {
                reservoir_skip_next(k, &mut w, &mut source)
            };
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == f[3]));
            assert_eq!(source.next_u64(), before);
            assert_eq!(w.to_f64().to_bits(), bits);
            continue;
        }
        let mut w = reservoir_skip_start::<T, _>(k, &mut source).unwrap();
        let mut result = (0, 0);
        for _ in 0..step {
            result = reservoir_skip_next(k, &mut w, &mut source).unwrap();
        }
        assert_eq!(result, (integer(f[4]), integer(f[5])), "{line}");
        let expected = f64::from_bits(integer(f[6]));
        let bound: f64 = f[7].parse().unwrap();
        assert!(
            (w.to_f64() - expected).abs() <= bound * T::EPSILON.to_f64() * expected.abs(),
            "{line}"
        );
        assert_eq!(source.next_u64(), integer(f[8]), "{line}");
    }
    assert_eq!(count, 222);
}

#[test]
fn generated_replay_and_errors() {
    common::replay::<f64, _>("gamma", |v, a| {
        let (mut source, index) = rng::seeded(v);
        (0..=index).try_fold(0.0, |_, _| {
            ricemath_sampling::gamma(a[0], a[1], &mut source)
        })
    });
    replay::<f64>("f64");
    replay::<f32>("f32");
    let header = include_str!("data/reservoir_skip.tsv")
        .lines()
        .find_map(|s| s.strip_prefix("# X p="))
        .unwrap();
    let p: f64 = header.split(';').next().unwrap().parse().unwrap();
    assert!(p > 0.001);
}

#[test]
fn inclusion_and_repeatability() {
    let mut counts = [0_u32; 40];
    for seed in 0..20000 {
        let mut a = rng::SplitMix64::new(seed);
        let mut b = a.clone();
        let mut w = reservoir_skip_start::<f64, _>(4, &mut a).unwrap();
        let mut v = reservoir_skip_start::<f64, _>(4, &mut b).unwrap();
        assert_eq!(w.to_bits(), v.to_bits());
        let (mut items, mut index) = ([0, 1, 2, 3], 4_u64);
        loop {
            let old = w;
            let result = reservoir_skip_next(4, &mut w, &mut a).unwrap();
            assert_eq!(result, reservoir_skip_next(4, &mut v, &mut b).unwrap());
            assert_eq!(w.to_bits(), v.to_bits());
            assert!(w > 0.0 && w < 1.0 && w <= old && result.1 < 4);
            index += result.0;
            if index >= 40 {
                break;
            }
            items[usize::try_from(result.1).unwrap()] = usize::try_from(index).unwrap();
            index += 1;
        }
        for item in items {
            counts[item] += 1;
        }
    }
    let bound = 5.0 * (20000.0_f64 * 0.1 * 0.9).sqrt();
    for count in counts {
        assert!((f64::from(count) - 2000.0).abs() < bound);
    }
}

#[test]
fn geometric_overflow_leaves_weight_unchanged() {
    let mut source = rng::SplitMix64::new(1);
    let before = source.clone();
    let mut w = f64::MIN_POSITIVE;
    assert!(matches!(
        reservoir_skip_next(1, &mut w, &mut source),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(w.to_bits(), f64::MIN_POSITIVE.to_bits());
    let mut expected = before;
    ricemath_sampling::uniform_fine::<f64, _>(&mut expected);
    assert_eq!(source.next_u64(), expected.next_u64());
}
