//! Fixture and statistical tests for exact subset sampling.
#![cfg(test)]
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::subset::{choose_sorted, reservoir_offer};
use ricemath_sampling::uniform::{RandomSource, uniform_below};

#[test]
fn choose_sorted_replays_integer_rows() {
    let (rows, error_rows) = ints::replay_ints("choose_sorted", |variant, args| {
        let n = args[0].parse().expect("n is u64");
        let k = args[1].parse::<usize>().expect("k is usize");
        let mut out = vec![0; k];
        let (mut source, _) = rng::seeded(variant);
        choose_sorted(n, &mut out, &mut source).map(|()| out)
    });
    assert_eq!((rows, error_rows), (15, 1));
}

#[test]
fn reservoir_offer_replays_integer_rows() {
    let (rows, error_rows) = ints::replay_ints("reservoir_offer", |variant, args| {
        let n = args[0].parse::<u64>().expect("n is u64");
        let k = args[1].parse::<usize>().expect("k is usize");
        let (mut source, _) = rng::seeded(variant);
        let mut items = vec![0; k];
        let mut seen = 0;
        for item in 0..n {
            reservoir_offer(&mut items, &mut seen, item, &mut source)?;
        }
        items.truncate(usize::try_from(n.min(u64::try_from(k).unwrap_or(u64::MAX))).unwrap_or(k));
        Ok(items)
    });
    assert_eq!((rows, error_rows), (11, 1));
}

struct Words(u64);
impl RandomSource for Words {
    fn next_u64(&mut self) -> u64 {
        self.0
    }
}

#[test]
fn choose_sorted_is_sorted_distinct_and_in_range() {
    for (n, k) in [(10, 7), (u64::MAX, 8)] {
        let mut out = vec![0; k];
        choose_sorted(n, &mut out, &mut rng::SplitMix64::new(7)).unwrap();
        assert!(out.iter().all(|v| *v < n));
        assert!(out.windows(2).all(|w| w[0] < w[1]));
    }
    let mut out = [0; 5];
    choose_sorted(5, &mut out, &mut rng::SplitMix64::new(7)).unwrap();
    assert_eq!(out, [0, 1, 2, 3, 4]);
}

#[test]
fn choose_sorted_subset_frequencies_are_uniform() {
    let mut counts = [0_u32; 10];
    for seed in 0..50_000_u64 {
        let mut out = [0; 2];
        choose_sorted(5, &mut out, &mut rng::SplitMix64::new(seed)).unwrap();
        let mut index = 0;
        for a in 0..5 {
            for b in (a + 1)..5 {
                if out == [a, b] {
                    counts[index] += 1;
                }
                index += 1;
            }
        }
    }
    for count in counts {
        assert!((4_646..=5_354).contains(&count));
    }
}

#[test]
fn reservoir_item_frequencies_are_uniform() {
    let mut counts = [0_u32; 10];
    for seed in 0..50_000_u64 {
        let mut source = rng::SplitMix64::new(seed);
        let mut items = [0; 3];
        let mut seen = 0;
        for item in 0..10 {
            reservoir_offer(&mut items, &mut seen, item, &mut source).unwrap();
        }
        for item in items {
            counts[usize::try_from(item).unwrap()] += 1;
        }
    }
    for count in counts {
        assert!((14_500..=15_500).contains(&count));
    }
}

#[test]
fn subset_input_errors_name_arguments() {
    let mut out = [0; 1];
    assert!(matches!(
        choose_sorted(0, &mut out, &mut Words(0)),
        Err(ricemath_sampling::Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        reservoir_offer(&mut [], &mut 0, 1, &mut Words(0)),
        Err(ricemath_sampling::Error::InvalidInput { name: "items", .. })
    ));
    let mut items = [0];
    let mut seen = u64::MAX;
    assert!(matches!(
        reservoir_offer(&mut items, &mut seen, 1, &mut Words(0)),
        Err(ricemath_sampling::Error::InvalidInput { name: "seen", .. })
    ));
    assert_eq!(uniform_below(1, &mut Words(0)), Ok(0));
}
