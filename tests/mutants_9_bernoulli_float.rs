//! Boundary witnesses for the equivalent mutants in the ninth mutation group.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::alias::{alias_build, alias_weights_from_float};
use ricemath_sampling::bernoulli::hypergeometric;
use ricemath_sampling::{
    Float, RandomSource, bernoulli, reservoir_offer, uniform_below, uniform_fine,
};

/// A finite script makes an unexpected draw fail immediately.
struct Words<'a> {
    words: &'a [u64],
    draws: usize,
}

impl RandomSource for Words<'_> {
    fn next_u64(&mut self) -> u64 {
        let word = self.words[self.draws];
        self.draws += 1;
        word
    }
}

#[test]
fn bernoulli_equality_and_adjacent_words() {
    // Given p = 1/2, when the word meets or straddles its first binary digit,
    // then equality is false and the two neighbors give opposite outcomes in one draw.
    for (word, expected) in [
        ((1 << 63) - 1, true),
        (1 << 63, false),
        ((1 << 63) + 1, false),
    ] {
        let mut source = Words {
            words: &[word],
            draws: 0,
        };
        assert_eq!(bernoulli(0.5_f64, &mut source), Ok(expected));
        assert_eq!(source.draws, 1);
    }
}

#[test]
fn reservoir_at_capacity_draws_but_does_not_replace_at_index_k() {
    // Given one filled slot, when the next draw chooses index k = 1,
    // then the item survives, seen advances and exactly one word is consumed.
    let mut source = Words {
        words: &[u64::MAX],
        draws: 0,
    };
    let (mut items, mut seen) = ([7], 1);
    assert_eq!(
        reservoir_offer(&mut items, &mut seen, 9, &mut source),
        Ok(())
    );
    assert_eq!(items, [7]);
    assert_eq!(seen, 2);
    assert_eq!(source.draws, 1);
}

#[test]
fn uniform_below_low_product_equal_to_bound_is_accepted() {
    // Given n = 3 and word 1, when the low product equals n,
    // then the high product 0 is returned without a rejection draw.
    let mut source = Words {
        words: &[1],
        draws: 0,
    };
    assert_eq!(uniform_below(3, &mut source), Ok(0));
    assert_eq!(source.draws, 1);
}

#[test]
fn hypergeometric_half_population_can_exhaust_marks() {
    // Given two marks among four items, when both sampled items are marked,
    // then two successes are returned in two draws (including the half boundary).
    let mut source = Words {
        words: &[1, 1],
        draws: 0,
    };
    assert_eq!(hypergeometric(4, 2, 2, &mut source), Ok(2));
    assert_eq!(source.draws, 2);
    // Complementing marks and draws on an odd population preserves exact support.
    let mut source = Words {
        words: &[1, 1],
        draws: 0,
    };
    assert_eq!(hypergeometric(5, 3, 3, &mut source), Ok(3));
    assert_eq!(source.draws, 2);
}

#[test]
fn alias_pair_finishes_with_full_columns() {
    // Given weights [0, 1, 2], when a zero column takes mass from the large column,
    // then the two remaining columns are full and no small-only stack remains.
    let (mut threshold, mut aliases, mut work) = ([0; 3], [0; 3], [0; 3]);
    assert_eq!(
        alias_build(&[0, 1, 2], &mut threshold, &mut aliases, &mut work),
        Ok(3)
    );
    assert_eq!(threshold, [0, 3, 3]);
    assert_eq!(aliases, [2, 1, 2]);
}

#[test]
fn alias_scaling_distinguishes_exact_and_discarded_small_weights() {
    // Given a dominant unit weight, when tiny weights are scaled,
    // then 2^-63 is retained exactly and 2^-64 loses its sole bit.
    let mut scaled = [0; 3];
    assert_eq!(
        alias_weights_from_float(
            &[1.0_f64, 2.0_f64.powi(-63), 2.0_f64.powi(-64)],
            &mut scaled
        ),
        Ok(1)
    );
    assert_eq!(scaled, [1 << 63, 1, 0]);
}

#[test]
fn float_fields_preserve_sign_hidden_bit_and_subnormal_boundary() {
    // Given exact dyadic values, when narrowing and decomposing,
    // then signs, the hidden bit and the smallest subnormal survive.
    for value in [
        0.0_f32,
        -0.0,
        1.5,
        -1.5,
        f32::MIN_POSITIVE,
        f32::from_bits(1),
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from(value)).to_bits(),
            value.to_bits()
        );
    }
    assert_eq!(1.5_f64.decompose(), (3 << 51, -52));
    assert_eq!((-1.5_f32).decompose(), (3 << 22, -23));
    assert_eq!(f32::from_bits(1).decompose(), (1, -149));
    // A quiet NaN keeps its payload, including its already set quiet bit.
    assert_eq!(
        <f32 as Float>::from_f64(f64::from_bits(0x7FF8_0000_0000_0000)).to_bits(),
        0x7FC0_0000
    );
}

#[test]
fn uniform_fine_keeps_hidden_bit_with_a_full_fraction() {
    // Given a leading one and all fraction bits set, when sampling,
    // then the result is the greatest representable value below one in each type.
    let mut source = Words {
        words: &[1 << 63, u64::MAX],
        draws: 0,
    };
    let value: f64 = uniform_fine(&mut source);
    assert_eq!(value.to_bits(), 1.0_f64.to_bits() - 1);
    assert_eq!(source.draws, 2);
    let mut source = Words {
        words: &[1 << 63, u64::MAX],
        draws: 0,
    };
    let value: f32 = uniform_fine(&mut source);
    assert_eq!(value.to_bits(), 1.0_f32.to_bits() - 1);
    assert_eq!(source.draws, 2);
}

#[test]
fn replay_fine_uniform_reference_values() {
    // Given the independent O/X fixtures, when replayed, then both reference bounds hold.
    let report = common::replay::<f64, _>("uniform_fine", |variant, _| {
        let (mut source, index) = rng::seeded(variant);
        let mut value = 0.0;
        for _ in 0..=index {
            value = uniform_fine(&mut source);
        }
        Ok(value)
    });
    assert!(report.rows > 0);
}
