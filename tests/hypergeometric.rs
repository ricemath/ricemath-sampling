//! Exact integer replay, support, moments and draw discipline for hypergeometric sampling.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;
use ricemath_sampling::bernoulli::hypergeometric;
use ricemath_sampling::{Error, RandomSource};

#[test]
fn replay_every_row() {
    common::replay::<f64, _>("gamma", |v, a| {
        let (mut source, index) = rng::seeded(v);
        let mut last = 0.0;
        for _ in 0..=index {
            last = ricemath_sampling::gamma::gamma(a[0], a[1], &mut source)?;
        }
        Ok(last)
    });
    let mut rows = 0;
    for line in include_str!("data/hypergeometric.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, variant, args, error, expected] = fields.as_slice() else {
            panic!("bad row")
        };
        assert_eq!(*name, "hypergeometric");
        let args: Vec<u64> = args.split(',').map(|s| s.parse().unwrap()).collect();
        let (mut source, index) = rng::seeded(variant);
        let mut before = source.clone();
        let mut result = Ok(0);
        for _ in 0..=index {
            result = hypergeometric(args[0], args[1], args[2], &mut source);
        }
        if *error == "-" {
            assert_eq!(result.unwrap(), expected.parse::<u64>().unwrap(), "{line}");
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. })
                if Some(name) == error.strip_prefix("InvalidInput:")),
                "{line}"
            );
            assert_eq!(source.next_u64(), before.next_u64(), "error drew a word");
        }
        rows += 1;
    }
    assert_eq!(rows, 360);
}

#[test]
fn support_moments_and_repeatability() {
    for (population, successes, draws) in [
        (10, 3, 4),
        (10, 7, 8),
        (50, 25, 25),
        (1000, 1, 999),
        (100_000, 400, 300),
        (1_000_000, 500_000, 10),
        (1_u32 << 31, 1_u32 << 30, 1000),
    ] {
        let (n, k, d) = (
            f64::from(population),
            f64::from(successes),
            f64::from(draws),
        );
        let mean = d * k / n;
        let variance = d * (k / n) * (1.0 - k / n) * (n - d) / (n - 1.0);
        // Falling factorial moments E[(X)_r] = (draws)_r (successes)_r / (population)_r.
        let (mut factorial, mut raw) = (1.0, [0.0; 4]);
        for (j, value) in (0..4).zip(&mut raw) {
            let j = f64::from(j);
            factorial *= (d - j) * (k - j) / (n - j);
            *value = factorial;
        }
        let [f1, f2, f3, f4] = raw;
        let fourth = f4 + 6.0 * f3 + 7.0 * f2 + f1 - 4.0 * mean * (f3 + 3.0 * f2 + f1)
            + 6.0 * mean * mean * (f2 + f1)
            - 3.0 * mean.powi(4);
        let mut first = rng::SplitMix64::new(57);
        let mut second = first.clone();
        let (mut sum, mut squares) = (0.0, 0.0);
        for _ in 0..20_000 {
            let args = (
                u64::from(population),
                u64::from(successes),
                u64::from(draws),
            );
            let x = hypergeometric(args.0, args.1, args.2, &mut first).unwrap();
            assert!(x >= (args.1 + args.2).saturating_sub(args.0) && x <= args.1.min(args.2));
            assert_eq!(Ok(x), hypergeometric(args.0, args.1, args.2, &mut second));
            let x = f64::from(u32::try_from(x).unwrap());
            sum += x;
            squares += (x - mean).powi(2);
        }
        let estimated = squares / 20_000.0 - (sum / 20_000.0 - mean).powi(2);
        assert!((sum / 20_000.0 - mean).abs() < 5.0 * (variance / 20_000.0).sqrt());
        assert!(
            (estimated - variance).abs() < 5.0 * ((fourth - variance.powi(2)) / 20_000.0).sqrt()
        );
    }
}

struct Word(Option<u64>);
impl RandomSource for Word {
    fn next_u64(&mut self) -> u64 {
        self.0.expect("unexpected draw")
    }
}
#[test]
fn endpoints_validation_and_rejection_limit() {
    for (n, k, d, expected) in [
        (0, 0, 0, 0),
        (10, 0, 4, 0),
        (10, 10, 4, 4),
        (10, 3, 0, 0),
        (10, 3, 10, 3),
        (u64::from(u32::MAX), u64::from(u32::MAX), 1, 1),
    ] {
        assert_eq!(hypergeometric(n, k, d, &mut Word(None)), Ok(expected));
    }
    for (n, k, d, expected) in [
        (10, 11, 11, "successes"),
        (10, 3, 11, "draws"),
        (1 << 32, 1, 1, "population"),
        (u64::MAX, 0, 0, "population"),
    ] {
        assert!(matches!(hypergeometric(n, k, d, &mut Word(None)),
            Err(Error::InvalidInput { name, .. }) if name == expected));
    }
    assert!(matches!(
        hypergeometric(3, 1, 1, &mut Word(Some(0))),
        Err(Error::NoConvergence { .. })
    ));
    // With four items and two marked, these sources exhaust the marked or unmarked items.
    assert_eq!(hypergeometric(4, 2, 2, &mut Word(Some(1 << 62))), Ok(2));
    assert_eq!(hypergeometric(4, 2, 2, &mut Word(Some(u64::MAX))), Ok(0));
}
