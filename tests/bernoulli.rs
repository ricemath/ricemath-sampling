//! Tests of exact Bernoulli trials and geometric samples: every row of
//! `tests/fixtures/integers.tsv`, and the route P properties of the module doc.
#![cfg(test)]

#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use core::cell::Cell;

use ricemath_sampling::bernoulli::{bernoulli, bernoulli_ratio, geometric};
use ricemath_sampling::uniform::RandomSource;
use ricemath_sampling::{Error, Float};

/// A source that panics when a function draws a word.
struct Alarm;

impl RandomSource for Alarm {
    fn next_u64(&mut self) -> u64 {
        panic!("drew a word");
    }
}

/// Two words, in order (the comparison that continues past word 0).
struct Words {
    first: u64,
    second: u64,
    calls: u32,
}

impl RandomSource for Words {
    fn next_u64(&mut self) -> u64 {
        self.calls += 1;
        if self.calls == 1 {
            self.first
        } else {
            self.second
        }
    }
}

fn typed_value<T: Float>(
    variant: &str,
    args: &[&str],
    step: impl Fn(T, &mut rng::SplitMix64) -> Result<u64, Error>,
) -> Result<Vec<u64>, Error> {
    let p = T::from_f64(args[0].parse().unwrap());
    let (mut source, index) = rng::seeded(variant);
    let mut last = 0_u64;
    for _ in 0..=index {
        last = step(p, &mut source)?;
    }
    Ok(vec![last])
}

fn typed_bool<T: Float>(
    variant: &str,
    args: &[&str],
    step: impl Fn(T, &mut rng::SplitMix64) -> Result<bool, Error>,
) -> Result<Vec<u64>, Error> {
    typed_value(variant, args, |p, source| Ok(u64::from(step(p, source)?)))
}

fn count_typed(variant: &str, f64_count: &Cell<(usize, usize)>, f32_count: &Cell<(usize, usize)>) {
    let count = if variant.starts_with("f32/") {
        f32_count
    } else {
        f64_count
    };
    let (rows, errors) = count.get();
    let bad = usize::from(variant.contains("/bad/"));
    count.set((rows + 1, errors + bad));
}

/// Route O: each function replays its rows exactly, including the error rows.
#[test]
fn replay_integers() {
    let f64_count = Cell::new((0_usize, 0_usize));
    let f32_count = Cell::new((0_usize, 0_usize));
    let bernoulli_rows = ints::replay_ints("bernoulli", |variant, args| {
        count_typed(variant, &f64_count, &f32_count);
        if variant.starts_with("f32/") {
            typed_bool::<f32>(variant, args, |p, source| bernoulli(p, source))
        } else {
            typed_bool::<f64>(variant, args, |p, source| bernoulli(p, source))
        }
    });
    assert_eq!(bernoulli_rows, (126, 6));
    assert_eq!(f64_count.get(), (63, 3));
    assert_eq!(f32_count.get(), (63, 3));

    let ratio_rows = ints::replay_ints("bernoulli_ratio", |variant, args| {
        let numerator = args[0].parse().unwrap();
        let denominator = args[1].parse().unwrap();
        let (mut source, index) = rng::seeded(variant);
        let mut last = false;
        for _ in 0..=index {
            last = bernoulli_ratio(numerator, denominator, &mut source)?;
        }
        Ok(vec![u64::from(last)])
    });
    assert_eq!(ratio_rows, (20, 2));

    let f64_geo = Cell::new((0_usize, 0_usize));
    let f32_geo = Cell::new((0_usize, 0_usize));
    let geometric_rows = ints::replay_ints("geometric", |variant, args| {
        count_typed(variant, &f64_geo, &f32_geo);
        if variant.starts_with("f32/") {
            typed_value::<f32>(variant, args, |p, source| geometric(p, source))
        } else {
            typed_value::<f64>(variant, args, |p, source| geometric(p, source))
        }
    });
    assert_eq!(geometric_rows, (98, 8));
    assert_eq!(f64_geo.get(), (53, 4));
    assert_eq!(f32_geo.get(), (45, 4));
}

fn near_rate(hits: u32, trials: u32, probability: f64) {
    let n = f64::from(trials);
    let mean = n * probability;
    let deviation = (n * probability * (1.0 - probability)).sqrt();
    let gap = (f64::from(hits) - mean).abs();
    assert!(
        gap <= 5.0 * deviation,
        "hits {hits} mean {mean} deviation {deviation}"
    );
}

/// Route P: `p = 0` and `p = 1` draw no word; a matching first word uses word 1.
#[test]
fn ends_draw_no_word_and_the_comparison_continues() {
    assert_eq!(bernoulli(0.0_f64, &mut Alarm), Ok(false));
    assert_eq!(bernoulli(1.0_f64, &mut Alarm), Ok(true));
    assert_eq!(bernoulli(0.0_f32, &mut Alarm), Ok(false));
    assert_eq!(bernoulli(1.0_f32, &mut Alarm), Ok(true));
    assert_eq!(bernoulli(-0.0_f64, &mut Alarm), Ok(false));
    // `2^-13 = (1 << 52) * 2^-65`: word 0 is `1 << 51`, and word 1 is the same.
    let first = 1_u64 << 51;
    let p = 2.0_f64.powi(-13);
    assert_eq!(
        bernoulli(
            p,
            &mut Words {
                first,
                second: first - 1,
                calls: 0
            }
        ),
        Ok(true)
    );
    assert_eq!(
        bernoulli(
            p,
            &mut Words {
                first,
                second: first,
                calls: 0
            }
        ),
        Ok(false)
    );
    assert_eq!(
        bernoulli(
            p,
            &mut Words {
                first,
                second: first + 1,
                calls: 0
            }
        ),
        Ok(false)
    );
}

/// Route P: frequencies of `1/3`, of the ratio `1/3`, and of `p = 0.9` in `f32`.
#[test]
fn frequencies_stay_within_five_deviations() {
    let trials = 100_000_u32;
    let mut source = rng::SplitMix64::new(1);
    let mut hits = 0_u32;
    let third = 1.0_f64 / 3.0;
    for _ in 0..trials {
        if bernoulli(third, &mut source).unwrap() {
            hits += 1;
        }
    }
    near_rate(hits, trials, third);

    let mut source = rng::SplitMix64::new(2);
    hits = 0;
    for _ in 0..trials {
        if bernoulli_ratio(1, 3, &mut source).unwrap() {
            hits += 1;
        }
    }
    near_rate(hits, trials, third);

    let mut source = rng::SplitMix64::new(3);
    hits = 0;
    let high = f32::from(9_u8) / f32::from(10_u8);
    for _ in 0..trials {
        if bernoulli(high, &mut source).unwrap() {
            hits += 1;
        }
    }
    near_rate(hits, trials, f64::from(high));
}

/// Route P: `p = 2^-60` is false for 1000 seeds (the chance of a success is negligible).
#[test]
fn a_tiny_probability_is_false() {
    let tiny = 2.0_f64.powi(-60);
    for seed in 0..1000_u64 {
        assert_eq!(bernoulli(tiny, &mut rng::SplitMix64::new(seed)), Ok(false));
    }
}

/// Route P: the mean of `geometric(0.25)` is near 3, and `geometric(1)` is 0 with no draw.
#[test]
fn geometric_mean_is_near_three_and_one_is_zero() {
    let mut source = rng::SplitMix64::new(4);
    let trials = 50_000_u32;
    let mut sum = 0.0_f64;
    for _ in 0..trials {
        let failures = geometric(0.25_f64, &mut source).unwrap();
        sum += f64::from(u32::try_from(failures).unwrap());
    }
    let mean = sum / f64::from(trials);
    assert!((mean - 3.0).abs() <= 0.06, "mean {mean}");
    assert_eq!(geometric(1.0_f64, &mut Alarm), Ok(0));
    assert_eq!(geometric(1.0_f32, &mut Alarm), Ok(0));
    assert!(matches!(
        geometric(f64::from_bits(1), &mut rng::SplitMix64::new(5)),
        Err(Error::NoValue { .. })
    ));
}

fn assert_p_invalid<T: Float>(p: T) {
    assert!(matches!(
        bernoulli(p, &mut Alarm),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        geometric(p, &mut Alarm),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}

/// Route P: each rejected input is `InvalidInput` named for that argument, and draws nothing.
#[test]
fn bad_inputs_name_the_argument() {
    assert_p_invalid(f64::NAN);
    assert_p_invalid(f64::INFINITY);
    assert_p_invalid(f64::NEG_INFINITY);
    assert_p_invalid(-0.5_f64);
    assert_p_invalid(1.5_f64);
    assert_p_invalid(f32::NAN);
    assert_p_invalid(f32::INFINITY);
    assert_p_invalid(-0.5_f32);
    assert_p_invalid(1.5_f32);
    // `0` is a valid Bernoulli probability and an invalid geometric probability.
    assert_eq!(bernoulli(0.0_f64, &mut Alarm), Ok(false));
    assert!(matches!(
        geometric(0.0_f64, &mut Alarm),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        geometric(-0.0_f32, &mut Alarm),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        bernoulli_ratio(1, 0, &mut Alarm),
        Err(Error::InvalidInput {
            name: "denominator",
            ..
        })
    ));
    assert!(matches!(
        bernoulli_ratio(5, 0, &mut Alarm),
        Err(Error::InvalidInput {
            name: "denominator",
            ..
        })
    ));
    assert!(matches!(
        bernoulli_ratio(4, 3, &mut Alarm),
        Err(Error::InvalidInput {
            name: "numerator",
            ..
        })
    ));
}
