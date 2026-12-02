//! Given generated rows, multinomial replays counts and word consumption; properties check the chain.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;
use ricemath_sampling::bernoulli::multinomial;
use ricemath_sampling::{Error, Float, RandomSource};
struct Count(rng::SplitMix64, usize);
impl RandomSource for Count {
    fn next_u64(&mut self) -> u64 {
        self.1 += 1;
        self.0.next_u64()
    }
}
#[test]
fn replay() {
    common::replay::<f64, _>("gamma", |v, a| {
        let (mut source, index) = rng::seeded(v);
        let mut last = 0.0;
        for _ in 0..=index {
            last = ricemath_sampling::gamma::gamma(a[0], a[1], &mut source)?;
        }
        Ok(last)
    });
    for line in include_str!("data/multinomial.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let [_, variant, n, weights, len, error, expected, words] = f.as_slice() else {
            panic!("bad row")
        };
        let weights: Vec<f64> = weights
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        let mut out = vec![u64::MAX; len.parse().unwrap()];
        let mut source = Count(rng::seeded(variant).0, 0);
        let result = if variant.starts_with("f32/") {
            multinomial(
                n.parse().unwrap(),
                &weights
                    .iter()
                    .map(|&w| <f32 as Float>::from_f64(w))
                    .collect::<Vec<_>>(),
                &mut out,
                &mut source,
            )
        } else {
            multinomial(n.parse().unwrap(), &weights, &mut out, &mut source)
        };
        assert_eq!(source.1, words.parse::<usize>().unwrap(), "{line}");
        if *error == "-" {
            result.unwrap();
            assert_eq!(
                out,
                expected
                    .split(',')
                    .map(|s| s.parse::<u64>().unwrap())
                    .collect::<Vec<_>>(),
                "{line}"
            );
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if Some(name) == error.strip_prefix("InvalidInput:")),
                "{line}"
            );
            assert!(out.iter().all(|&v| v == u64::MAX));
        }
    }
}
#[test]
fn properties() {
    moments::<f32>();
    moments::<f64>();
}
fn moments<T: Float>() {
    let mut first = rng::SplitMix64::new(57);
    let mut second = first.clone();
    let weights = [T::ONE, T::ZERO, T::TWO, T::from_u32(3)];
    let mut sums = [0_u32; 4];
    for _ in 0..20_000 {
        let (mut out, mut repeated) = ([0; 4], [0; 4]);
        multinomial(60, &weights, &mut out, &mut first).unwrap();
        multinomial(60, &weights, &mut repeated, &mut second).unwrap();
        assert_eq!(out, repeated);
        assert_eq!(out.iter().sum::<u64>(), 60);
        assert_eq!(out[1], 0);
        for (sum, count) in sums.iter_mut().zip(out) {
            *sum += u32::try_from(count).unwrap();
        }
    }
    for (sum, p) in sums.into_iter().zip([1.0 / 6.0, 0.0, 2.0 / 6.0, 0.5]) {
        let deviation = (f64::from(sum) / 20_000.0 - 60.0 * p).abs();
        assert!(deviation <= 5.0 * (60.0 * p * (1.0 - p) / 20_000.0).sqrt());
    }
    for weights in [
        [T::ZERO, T::ONE, T::ZERO],
        [T::ONE, T::ZERO, T::ZERO],
        [T::ZERO, T::ZERO, T::ONE],
    ] {
        let mut out = [0; 3];
        let mut source = Count(first.clone(), 0);
        multinomial(100, &weights, &mut out, &mut source).unwrap();
        assert_eq!(source.1, 0);
        for (w, count) in weights.into_iter().zip(out) {
            assert_eq!(count, if w > T::ZERO { 100 } else { 0 });
        }
    }
}
#[test]
fn binomial_errors_pass_through() {
    struct Stalled;
    impl RandomSource for Stalled {
        fn next_u64(&mut self) -> u64 {
            u64::MAX
        }
    }
    assert!(matches!(
        multinomial(100, &[1.0_f64, 1.0], &mut [0; 2], &mut Stalled),
        Err(Error::NoConvergence { .. })
    ));
}
