//! Boundary tests for the mutation row 6 (bernoulli, float, alias, uniform, subset).
//!
//! The 16 mutants that the tests did not catch are equivalent (see
//! `docs/mutants/6-bernoulli-float.md`). These tests pin the boundaries that the
//! equivalence arguments use: a low part equal to `n`, an index equal to the reservoir
//! length, a dead branch of `hypergeometric`, zero weights of `multinomial`, discarded bits
//! of `alias_weights_from_float`, and the stops of the loops of the TIMEOUT mutants.
//! Every expected value is exact integer or binary arithmetic, worked out in the comments.
#![cfg(test)]

use ricemath_sampling::alias::alias_weights_from_float;
use ricemath_sampling::bernoulli::{hypergeometric, multinomial};
use ricemath_sampling::uniform::BELOW_ROUND_LIMIT;
use ricemath_sampling::{
    Error, RandomSource, alias_build, choose_sorted, reservoir_offer, uniform_below, uniform_fine,
};

/// Gives the same word every time and counts the words drawn.
struct Fixed {
    word: u64,
    drawn: u64,
}

impl Fixed {
    fn new(word: u64) -> Self {
        Self { word, drawn: 0 }
    }
}

impl RandomSource for Fixed {
    fn next_u64(&mut self) -> u64 {
        self.drawn += 1;
        self.word
    }
}

/// Panics when a word is drawn.
struct NoDraw;

impl RandomSource for NoDraw {
    fn next_u64(&mut self) -> u64 {
        panic!("no word may be drawn")
    }
}

// uniform.rs `lo < n` (mutant `<=`): x = 1 and n = 3 give the product 3, so lo = n = 3 and
// hi = 0. 2^64 mod 3 = 1 and 3 >= 1, so the word is accepted with or without the test.
#[test]
fn uniform_below_low_part_equal_to_n_is_accepted() {
    let mut rng = Fixed::new(1);
    assert_eq!(uniform_below(3, &mut rng), Ok(0));
    assert_eq!(rng.drawn, 1);
}

// uniform.rs `rounds += 1` (TIMEOUT mutant `*=`): word 0 gives lo = 0 < 2^64 mod 3 = 1, so
// every word is rejected and the round limit stops the loop.
#[test]
fn uniform_below_stops_at_the_round_limit() {
    let mut rng = Fixed::new(0);
    assert!(matches!(
        uniform_below(3, &mut rng),
        Err(Error::NoConvergence { .. })
    ));
    assert_eq!(rng.drawn, u64::from(BELOW_ROUND_LIMIT));
}

// uniform.rs `zeros += 64` (TIMEOUT mutant `*=`): all-zero words reach the cap 1021 after 16
// words (1024 zeros); one more word is the significand. The value is 2^52 * 2^(1-53-1021-1)
// = 2^-1022, the smallest normal f64.
#[test]
fn uniform_fine_all_zero_words_stop_at_the_cap() {
    let mut rng = Fixed::new(0);
    let v: f64 = uniform_fine(&mut rng);
    assert_eq!(v.to_bits(), f64::MIN_POSITIVE.to_bits());
    assert_eq!(rng.drawn, 17);
}

// subset.rs `j < k` (mutant `<=`): with 2 slots and seen = 2, the word u64::MAX gives
// uniform_below(3) = floor(3 (2^64 - 1) / 2^64) = 2 = k. Slot 2 does not exist, so nothing
// is written either way.
#[test]
fn reservoir_offer_index_equal_to_length_keeps_items() {
    let mut items = [7_u64, 8];
    let mut seen = 2_u64;
    let mut rng = Fixed::new(u64::MAX);
    assert_eq!(reservoir_offer(&mut items, &mut seen, 9, &mut rng), Ok(()));
    assert_eq!(items, [7, 8]);
    assert_eq!(seen, 3);
    assert_eq!(rng.drawn, 1);
}

// subset.rs `j += 1` (TIMEOUT mutant `*=`): k = n gives j = 0 at the start; the loop must
// still stop after n words. The word u64::MAX gives uniform_below(j + 1) = j with no reject.
#[test]
fn choose_sorted_full_selection_stops_after_n_words() {
    let mut out = [0_u64; 4];
    let mut rng = Fixed::new(u64::MAX);
    assert_eq!(choose_sorted(4, &mut out, &mut rng), Ok(()));
    assert_eq!(out, [0, 1, 2, 3]);
    assert_eq!(rng.drawn, 4);
}

// bernoulli.rs `hits += count - index`: count and marked are at most population / 2 and
// remaining = population - index > population / 2 for index < count, so marked == remaining
// is never true in the loop. The result stays in the support for every small input. The
// words 2^63 + 1 and u64::MAX give a low part of at least n, so uniform_below never rejects.
#[test]
fn hypergeometric_stays_in_its_support() {
    for population in 0_u64..=9 {
        for successes in 0..=population {
            for draws in 0..=population {
                for word in [(1 << 63) + 1, u64::MAX] {
                    let mut rng = Fixed::new(word);
                    let hits = hypergeometric(population, successes, draws, &mut rng).unwrap();
                    let low = (successes + draws).saturating_sub(population);
                    assert!(hits >= low && hits <= successes.min(draws));
                    assert!(rng.drawn <= draws.min(population - draws));
                }
            }
        }
    }
}

// bernoulli.rs `left == 0 || weight <= 0` (mutant `&&`): binomial with n = 0 or p = 0 returns
// 0 and draws no word, and weight 1 of suffix sum 1 gives p = 1 (all trials, no word).
#[test]
fn multinomial_zero_weights_and_zero_left_draw_no_word() {
    let mut out = [9_u64; 4];
    assert_eq!(
        multinomial(5, &[0.0_f64, 1.0, 0.0, 0.0], &mut out, &mut NoDraw),
        Ok(())
    );
    assert_eq!(out, [0, 5, 0, 0]);
}

// alias.rs line of `discarded` (mutant `bits >= 0`): 1.0 scales to 2^63 (2^64 would reach the
// limit), so 2^-70 (significand 2^52) is shifted right by 59 bits: it becomes 0 and is counted
// lost.
#[test]
fn alias_weights_from_float_counts_a_discarded_weight() {
    let tiny = f64::from_bits(0x3B90_0000_0000_0000); // 2^-70
    let mut scaled = [5_u64; 2];
    assert_eq!(
        alias_weights_from_float(&[1.0_f64, tiny], &mut scaled),
        Ok(1)
    );
    assert_eq!(scaled, [1_u64 << 63, 0]);
}

// alias.rs `weight > 0` (TIMEOUT mutant `>=`): all-zero weights are an error before the
// shift loop, which has no stop for a zero sum.
#[test]
fn alias_weights_from_float_rejects_all_zero_weights() {
    let mut scaled = [0_u64; 2];
    assert!(matches!(
        alias_weights_from_float(&[0.0_f64, 0.0], &mut scaled),
        Err(Error::InvalidInput { .. })
    ));
}

// alias.rs `counts.large > 0` (mutant `>=`): integer areas are exact, so the large stack
// empties only with the small stack. Weights [1, 1, 4]: W = 6, areas 3, 3, 12; both small
// columns take their alias from index 2, which keeps 12 - 3 - 3 = 6 = W.
#[test]
fn alias_build_pairs_until_both_stacks_are_done() {
    let mut threshold = [0_u64; 3];
    let mut alias = [0_u32; 3];
    let mut work = [0_u32; 3];
    let total = alias_build(&[1, 1, 4], &mut threshold, &mut alias, &mut work).unwrap();
    assert_eq!(total, 6);
    assert_eq!(threshold, [3, 3, 6]);
    assert_eq!(alias, [2, 2, 2]);
}
