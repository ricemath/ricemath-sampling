//! Replay and distribution properties for gamma and beta splitting.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;
use ricemath_sampling::bernoulli::{binomial, poisson};
use ricemath_sampling::{Error, Float, RandomSource};

fn sample<T: Float>(
    name: &str,
    args: &[&str],
    source: &mut impl RandomSource,
) -> Result<u64, Error> {
    if name == "poisson" {
        poisson(T::from_f64(args[0].parse().unwrap()), source)
    } else {
        binomial(
            args[0].parse().unwrap(),
            T::from_f64(args[1].parse().unwrap()),
            source,
        )
    }
}

#[test]
fn replay() {
    let report = common::replay::<f64, _>("gamma", |v, a| {
        let (mut source, index) = rng::seeded(v);
        let mut last = 0.0;
        for _ in 0..=index {
            last = ricemath_sampling::gamma::gamma(a[0], a[1], &mut source)?;
        }
        Ok(last)
    });
    assert!(report.rows > 0);
    let mut counts = [0; 2];
    for line in include_str!("data/poisson_binomial.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, variant, args, error, expected] = fields.as_slice() else {
            panic!("bad row")
        };
        let args: Vec<_> = args.split(',').collect();
        let (mut source, _) = rng::seeded(variant);
        let result = if variant.starts_with("f32/") {
            counts[0] += 1;
            sample::<f32>(name, &args, &mut source)
        } else {
            counts[1] += 1;
            sample::<f64>(name, &args, &mut source)
        };
        if *error == "-" {
            assert_eq!(result.unwrap(), expected.parse::<u64>().unwrap(), "{line}");
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if Some(name) == error.strip_prefix("InvalidInput:")),
                "{line}"
            );
        }
    }
    assert!(counts.iter().all(|&n| n >= 200));
}

#[test]
fn moments_and_repeatability() {
    for narrow in [false, true] {
        for (name, args, mean, variance, fourth) in [
            ("poisson", vec!["3"], 3.0, 3.0, 30.0),
            ("poisson", vec!["100"], 100.0, 100.0, 30100.0),
            ("binomial", vec!["16", "0.3"], 4.8, 3.36, 32.9952),
            ("binomial", vec!["100", "0.3"], 30.0, 21.0, 1317.54),
        ] {
            let mut first = rng::SplitMix64::new(57);
            let mut second = first.clone();
            let (mut sum, mut squares) = (0.0, 0.0);
            for _ in 0..20_000 {
                let draw = |source: &mut rng::SplitMix64| {
                    if narrow {
                        sample::<f32>(name, &args, source)
                    } else {
                        sample::<f64>(name, &args, source)
                    }
                };
                let x = draw(&mut first).unwrap();
                assert_eq!(Ok(x), draw(&mut second));
                let x = f64::from(u32::try_from(x).unwrap());
                sum += x;
                squares += (x - mean) * (x - mean);
            }
            assert!((sum / 20_000.0 - mean).abs() < 5.0 * f64::sqrt(variance / 20_000.0));
            let estimated_variance = squares / 20_000.0 - (sum / 20_000.0 - mean).powi(2);
            assert!(
                (estimated_variance - variance).abs()
                    < 5.0 * f64::sqrt((fourth - variance * variance) / 20_000.0)
            );
        }
    }
}

struct Word(Option<u64>);
impl RandomSource for Word {
    fn next_u64(&mut self) -> u64 {
        self.0.expect("unexpected draw")
    }
}
#[test]
fn endpoints_and_checks() {
    let mut no_draw = Word(None);
    assert_eq!(poisson(0.0_f64, &mut no_draw), Ok(0));
    assert_eq!(binomial(100, 0.0_f32, &mut no_draw), Ok(0));
    assert_eq!(binomial(100, 1.0_f64, &mut no_draw), Ok(100));
    assert_eq!(binomial(0, 0.3_f64, &mut no_draw), Ok(0));
    for mean in [-1.0, f64::NAN, f64::INFINITY, 2.0_f64.powi(53)] {
        invalid(poisson(mean, &mut no_draw), "mean");
    }
    for p in [-1.0, 2.0, f64::NAN, f64::INFINITY] {
        invalid(binomial(0, p, &mut no_draw), "p");
    }
    invalid(binomial(1 << 24, f32::NAN, &mut no_draw), "n");
    let stalled = poisson(16.0_f64, &mut Word(Some(u64::MAX)));
    assert!(matches!(stalled, Err(Error::NoConvergence { .. })));
}

fn invalid(result: Result<u64, Error>, expected: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
}
