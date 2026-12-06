//! Exact subset boundaries and finite draw budgets for mutation regressions.
#![cfg(test)]
#[path = "common/ints.rs"]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::{BELOW_ROUND_LIMIT, Error, RandomSource, choose_sorted, reservoir_offer};

/// Exhausting the script fails promptly even when a mutated loop stops advancing.
struct Words<'a> {
    words: &'a [u64],
    draws: usize,
}

impl RandomSource for Words<'_> {
    fn next_u64(&mut self) -> u64 {
        let word = *self.words.get(self.draws).expect("unexpected random draw");
        self.draws += 1;
        word
    }
}

#[test]
fn choose_sorted_single_slot_finishes_after_one_draw() {
    // Given two candidates and one slot, the largest word selects index 1.
    // When choosing, then exactly one draw returns the singleton subset {1}.
    let mut source = Words {
        words: &[u64::MAX],
        draws: 0,
    };
    let mut out = [99];
    assert_eq!(choose_sorted(2, &mut out, &mut source), Ok(()));
    assert_eq!(out, [1]);
    assert_eq!(source.draws, 1);
}

#[test]
fn reservoir_full_boundary_replaces_only_valid_slots() {
    // Given capacity 2 and three prior offers, quarter, half and maximal
    // words select indices 1, 2 and 3 from four equiprobable indices.
    // When offered an item, then only index 1 replaces a slot; each offer
    // consumes one word and increments seen, including discarded offers.
    for (word, expected) in [
        (1 << 62, [10, 99]),
        (1 << 63, [10, 20]),
        (u64::MAX, [10, 20]),
    ] {
        let mut source = Words {
            words: &[word],
            draws: 0,
        };
        let mut items = [10, 20];
        let mut seen = 3;
        assert_eq!(
            reservoir_offer(&mut items, &mut seen, 99, &mut source),
            Ok(())
        );
        assert_eq!(items, expected);
        assert_eq!(seen, 4);
        assert_eq!(source.draws, 1);
    }
}

#[test]
fn reservoir_first_post_fill_rejection_preserves_state() {
    // Given a just-filled reservoir and a source whose words are all rejected,
    // when the next item is offered, then the error preserves items and seen
    // after exactly the public rejection limit, rather than silently discarding.
    let words = vec![0; usize::try_from(BELOW_ROUND_LIMIT).unwrap()];
    let mut source = Words {
        words: &words,
        draws: 0,
    };
    let mut items = [10, 20];
    let mut seen = 2;
    assert!(matches!(
        reservoir_offer(&mut items, &mut seen, 99, &mut source),
        Err(Error::NoConvergence { .. })
    ));
    assert_eq!(items, [10, 20]);
    assert_eq!(seen, 2);
    assert_eq!(source.draws, words.len());
}

#[test]
fn replay_subset_reference_rows() {
    let counts = common::replay_ints("choose_sorted", |variant, args| {
        let mut out = vec![0; args[1].parse().unwrap()];
        let (mut seeded, _) = rng::seeded(variant);
        // Each requested integer consumes at most the public rejection limit.
        // A finite script also bounds replay if the outer loop stops advancing.
        let budget = out.len() * usize::try_from(BELOW_ROUND_LIMIT).unwrap();
        let words: Vec<_> = (0..budget).map(|_| seeded.next_u64()).collect();
        let mut source = Words {
            words: &words,
            draws: 0,
        };
        choose_sorted(args[0].parse().unwrap(), &mut out, &mut source).map(|()| out)
    });
    assert_eq!(counts, (15, 1));
}
