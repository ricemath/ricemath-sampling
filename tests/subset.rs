//! Fixture and property checks for subset sampling.
#![cfg(test)]
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::subset::{choose_sorted, reservoir_offer};
use ricemath_sampling::uniform::RandomSource;

struct Zero;
impl RandomSource for Zero {
    fn next_u64(&mut self) -> u64 {
        0
    }
}

#[test]
fn replay_fixtures() {
    let a = ints::replay_ints("choose_sorted", |v, x| {
        let mut out = vec![0; x[1].parse().expect("k")];
        let (mut r, _) = rng::seeded(v);
        choose_sorted(x[0].parse().expect("n"), &mut out, &mut r).map(|()| out)
    });
    assert_eq!(a, (15, 1));
    let b = ints::replay_ints("reservoir_offer", |v, x| {
        let (mut r, _) = rng::seeded(v);
        let (n, k) = (
            x[0].parse::<u64>().expect("n"),
            x[1].parse::<usize>().expect("k"),
        );
        let (mut items, mut seen) = (vec![0; k], 0);
        for item in 0..n {
            reservoir_offer(&mut items, &mut seen, item, &mut r)?;
        }
        items.truncate(usize::try_from(n.min(u64::try_from(k).unwrap_or(u64::MAX))).unwrap_or(k));
        Ok(items)
    });
    assert_eq!(b, (11, 1));
}

#[test]
fn subset_support_and_frequencies() {
    for (n, k) in [(10, 7), (u64::MAX, 8), (5, 5)] {
        let mut out = vec![0; k];
        choose_sorted(n, &mut out, &mut rng::SplitMix64::new(7)).unwrap();
        assert!(out.iter().all(|v| *v < n));
        assert!(out.windows(2).all(|w| w[0] < w[1]));
    }
    let mut counts = [0_u32; 10];
    for seed in 0..50_000_u64 {
        let mut out = [0; 2];
        choose_sorted(5, &mut out, &mut rng::SplitMix64::new(seed)).unwrap();
        for (i, (a, b)) in (0..5)
            .flat_map(|a| ((a + 1)..5).map(move |b| (a, b)))
            .enumerate()
        {
            if out == [a, b] {
                counts[i] += 1;
            }
        }
    }
    assert!(counts.into_iter().all(|c| (4_646..=5_354).contains(&c)));
}

#[test]
fn reservoir_frequencies_and_input_errors() {
    let mut counts = [0_u32; 10];
    for seed in 0..50_000_u64 {
        let (mut r, mut items, mut seen) = (rng::SplitMix64::new(seed), [0; 3], 0);
        for item in 0..10 {
            reservoir_offer(&mut items, &mut seen, item, &mut r).unwrap();
        }
        for item in items {
            counts[usize::try_from(item).unwrap()] += 1;
        }
    }
    assert!(counts.into_iter().all(|c| (14_500..=15_500).contains(&c)));
    let mut out = [0; 1];
    let mut invalid_items = [];
    let mut zero_seen = 0;
    let mut full = [0];
    let mut max_seen = u64::MAX;
    assert!(matches!(
        choose_sorted(0, &mut out, &mut Zero),
        Err(ricemath_sampling::Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        reservoir_offer(&mut invalid_items, &mut zero_seen, 1, &mut Zero),
        Err(ricemath_sampling::Error::InvalidInput { name: "items", .. })
    ));
    assert!(matches!(
        reservoir_offer(&mut full, &mut max_seen, 1, &mut Zero),
        Err(ricemath_sampling::Error::InvalidInput { name: "seen", .. })
    ));
}
