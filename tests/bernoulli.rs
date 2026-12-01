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

struct Alarm;

impl RandomSource for Alarm {
    fn next_u64(&mut self) -> u64 {
        panic!("drew a word");
    }
}

fn play<T: Float>(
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

fn play_bool<T: Float>(
    variant: &str,
    args: &[&str],
    step: impl Fn(T, &mut rng::SplitMix64) -> Result<bool, Error>,
) -> Result<Vec<u64>, Error> {
    play(variant, args, |p, source| Ok(u64::from(step(p, source)?)))
}

fn tally(variant: &str, wide: &Cell<(usize, usize)>, narrow: &Cell<(usize, usize)>) {
    let slot = if variant.starts_with("f32/") {
        narrow
    } else {
        wide
    };
    let (rows, errors) = slot.get();
    slot.set((rows + 1, errors + usize::from(variant.contains("/bad/"))));
}

/// Route O: each function replays its rows exactly, including the error rows.
#[test]
fn replay_integers() {
    let wide = Cell::new((0_usize, 0_usize));
    let narrow = Cell::new((0_usize, 0_usize));
    let rows = ints::replay_ints("bernoulli", |variant, args| {
        tally(variant, &wide, &narrow);
        if variant.starts_with("f32/") {
            play_bool::<f32>(variant, args, bernoulli)
        } else {
            play_bool::<f64>(variant, args, bernoulli)
        }
    });
    assert_eq!(
        (rows, wide.get(), narrow.get()),
        ((126, 6), (63, 3), (63, 3))
    );

    let ratio = ints::replay_ints("bernoulli_ratio", |variant, args| {
        let numerator = args[0].parse().unwrap();
        let denominator = args[1].parse().unwrap();
        let (mut source, index) = rng::seeded(variant);
        let mut last = false;
        for _ in 0..=index {
            last = bernoulli_ratio(numerator, denominator, &mut source)?;
        }
        Ok(vec![u64::from(last)])
    });
    assert_eq!(ratio, (20, 2));

    let g64 = Cell::new((0_usize, 0_usize));
    let g32 = Cell::new((0_usize, 0_usize));
    let geo = ints::replay_ints("geometric", |variant, args| {
        tally(variant, &g64, &g32);
        if variant.starts_with("f32/") {
            play::<f32>(variant, args, geometric)
        } else {
            play::<f64>(variant, args, geometric)
        }
    });
    assert_eq!((geo, g64.get(), g32.get()), ((98, 8), (53, 4), (45, 4)));
}

fn near_rate(hits: u32, trials: u32, probability: f64) {
    let n = f64::from(trials);
    let mean = n * probability;
    let spread = (n * probability * (1.0 - probability)).sqrt();
    let gap = (f64::from(hits) - mean).abs();
    assert!(
        gap <= 5.0 * spread,
        "hits {hits} mean {mean} spread {spread}"
    );
}

fn count_hits(trials: u32, seed: u64, step: impl Fn(&mut rng::SplitMix64) -> bool) -> u32 {
    let mut source = rng::SplitMix64::new(seed);
    let mut hits = 0_u32;
    for _ in 0..trials {
        hits += u32::from(step(&mut source));
    }
    hits
}

/// Route P: `p = 0` and `p = 1` draw no word.
#[test]
fn ends_draw_no_word() {
    assert_eq!(bernoulli(0.0_f64, &mut Alarm), Ok(false));
    assert_eq!(bernoulli(-0.0_f64, &mut Alarm), Ok(false));
    assert_eq!(bernoulli(1.0_f64, &mut Alarm), Ok(true));
    assert_eq!(bernoulli(0.0_f32, &mut Alarm), Ok(false));
    assert_eq!(bernoulli(1.0_f32, &mut Alarm), Ok(true));
}

/// Route P: frequencies of `1/3`, of the ratio `1/3`, and of `p = 0.9` in `f32`.
#[test]
fn frequencies_stay_within_five_deviations() {
    let trials = 100_000_u32;
    let third = 1.0 / 3.0;
    near_rate(
        count_hits(trials, 1, |s| bernoulli(third, s).unwrap()),
        trials,
        third,
    );
    near_rate(
        count_hits(trials, 2, |s| bernoulli_ratio(1, 3, s).unwrap()),
        trials,
        third,
    );
    let high = f32::from(9_u8) / f32::from(10_u8);
    near_rate(
        count_hits(trials, 3, |s| bernoulli(high, s).unwrap()),
        trials,
        f64::from(high),
    );
}

/// Route P: `p = 2^-60` is false for 1000 seeds.
#[test]
fn a_tiny_probability_is_false() {
    let tiny = 2.0_f64.powi(-60);
    for seed in 0..1_000_u64 {
        assert_eq!(bernoulli(tiny, &mut rng::SplitMix64::new(seed)), Ok(false));
    }
}

/// Route P: the mean of `geometric(0.25)` is near 3, and `geometric(1)` is 0.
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

fn named<T>(err: &Result<T, Error>, name: &str) {
    assert!(matches!(
        err,
        Err(Error::InvalidInput { name: got, .. }) if *got == name
    ));
}

/// Route P: each rejected input is `InvalidInput` named for that argument.
#[test]
fn bad_inputs_name_the_argument() {
    for p in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5, 1.5] {
        named(&bernoulli(p, &mut Alarm), "p");
        named(&geometric(p, &mut Alarm), "p");
    }
    for p in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -0.5_f32,
        1.5_f32,
    ] {
        named(&bernoulli(p, &mut Alarm), "p");
        named(&geometric(p, &mut Alarm), "p");
    }
    assert_eq!(bernoulli(0.0_f64, &mut Alarm), Ok(false));
    named(&geometric(0.0_f64, &mut Alarm), "p");
    named(&geometric(-0.0_f32, &mut Alarm), "p");
    named(&bernoulli_ratio(1, 0, &mut Alarm), "denominator");
    named(&bernoulli_ratio(5, 0, &mut Alarm), "denominator");
    named(&bernoulli_ratio(4, 3, &mut Alarm), "numerator");
}
