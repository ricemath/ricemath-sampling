//! Mutation regressions for `src/float.rs`, `src/uniform.rs` and `src/subset.rs`.
//!
//! The narrowing conversion to `f32` is checked by bits at the NaN and overflow edges, and
//! three loops that a mutation keeps from advancing are checked with finite word scripts:
//! the script panics on an extra draw, so a stalled loop fails fast instead of timing out.
#![cfg(test)]
#[path = "common/ints.rs"]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::{
    BELOW_ROUND_LIMIT, Error, Float, RandomSource, choose_sorted, uniform_below, uniform_fine,
};

/// A finite script: an extra draw panics, which bounds a mutated loop that does not advance.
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

fn narrow(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn f32_from_f64_keeps_the_high_nan_payload_bits() {
    // Given a signalling f64 NaN with fraction 2^50, the f32 payload is 2^50 >> 29 = 2^21,
    // and the conversion sets the quiet bit 2^22. The sign bit is kept.
    assert_eq!(narrow(0x7FF4_0000_0000_0000), 0x7FE0_0000);
    assert_eq!(narrow(0xFFF4_0000_0000_0000), 0xFFE0_0000);
    // Given the full 23 high fraction bits, every payload bit survives.
    assert_eq!(narrow(0x7FFF_FFFF_E000_0000), 0x7FFF_FFFF);
    // Given a NaN whose payload is only in the low 29 bits, only the quiet bit is set.
    assert_eq!(narrow(0x7FF0_0000_0000_0001), 0x7FC0_0000);
    // Infinity has fraction 0 and stays infinity.
    assert_eq!(narrow(f64::INFINITY.to_bits()), 0x7F80_0000);
}

#[test]
fn f32_from_f64_overflows_to_infinity_from_exponent_1151() {
    // Given 2^128 (biased exponent 1151), the first value beyond the f32 range, the result is
    // infinity with the sign of the input, not zero.
    assert_eq!(narrow(0x47F0_0000_0000_0000), 0x7F80_0000);
    assert_eq!(narrow(0xC7F0_0000_0000_0000), 0xFF80_0000);
    // Given f64::MAX (biased exponent 2046), the result is also infinity.
    assert_eq!(narrow(f64::MAX.to_bits()), 0x7F80_0000);
    assert_eq!(narrow(f64::MIN.to_bits()), 0xFF80_0000);
    // The largest finite f32 (exponent 1150) is kept exactly.
    assert_eq!(narrow(f64::from(f32::MAX).to_bits()), f32::MAX.to_bits());
}

#[test]
fn uniform_fine_f64_stops_counting_zero_words_at_the_cap() {
    // Given 16 zero words (1024 leading zeros, at least the cap 1021) and a zero word for the
    // significand, the value is 2^52 * 2^(1 - 53 - 1021 - 1) = 2^-1022 after exactly 17 draws.
    let words = [0_u64; 17];
    let mut source = Words {
        words: &words,
        draws: 0,
    };
    let v: f64 = uniform_fine(&mut source);
    assert_eq!(v.to_bits(), f64::MIN_POSITIVE.to_bits());
    assert_eq!(source.draws, 17);
}

#[test]
fn uniform_fine_f32_stops_counting_zero_words_at_the_cap() {
    // Given 2 zero words (128 leading zeros, at least the cap 125) and a zero significand word,
    // the value is 2^23 * 2^(1 - 24 - 125 - 1) = 2^-126 after exactly 3 draws.
    let words = [0_u64; 3];
    let mut source = Words {
        words: &words,
        draws: 0,
    };
    let v: f32 = uniform_fine(&mut source);
    assert_eq!(v.to_bits(), f32::MIN_POSITIVE.to_bits());
    assert_eq!(source.draws, 3);
}

#[test]
fn uniform_below_stops_after_the_round_limit() {
    // Given n = 2^63 + 1, the rejection bound is 2^64 mod n = 2^63 - 1, and the word 0 gives
    // a low part 0, so every word is rejected. The call fails after BELOW_ROUND_LIMIT words.
    let limit = usize::try_from(BELOW_ROUND_LIMIT).expect("limit fits usize");
    let words = vec![0_u64; limit];
    let mut source = Words {
        words: &words,
        draws: 0,
    };
    let result = uniform_below((1_u64 << 63) + 1, &mut source);
    assert!(matches!(result, Err(Error::NoConvergence { .. })));
    assert_eq!(source.draws, limit);
}

#[test]
fn choose_sorted_full_subset_draws_one_word_per_slot() {
    // Given k = n = 2, the loop starts at j = 0: one word below 1 gives 0, then the word 0
    // below 2 gives 0 again, which is taken, so j = 1 is stored. Two draws, the result [0, 1].
    let mut source = Words {
        words: &[0, 0],
        draws: 0,
    };
    let mut out = [u64::MAX; 2];
    assert_eq!(choose_sorted(2, &mut out, &mut source), Ok(()));
    assert_eq!(out, [0, 1]);
    assert_eq!(source.draws, 2);
}

#[test]
fn replay_uniform_below_reference_rows() {
    // The fixture rows of uniform_below replay through a finite script of the seeded words,
    // so a mutated rejection loop that does not stop fails instead of running on.
    let counts = common::replay_ints("uniform_below", |variant, args| {
        // The variant `i<index>` names the call: calls 0..=index use the same source.
        let (mut seeded, index) = rng::seeded(variant);
        let limit = usize::try_from(BELOW_ROUND_LIMIT).expect("limit fits usize");
        let words: Vec<_> = (0..(index + 1) * limit)
            .map(|_| seeded.next_u64())
            .collect();
        let mut source = Words {
            words: &words,
            draws: 0,
        };
        let n = args[0].parse().expect("n");
        let mut last = Ok(0);
        for _ in 0..=index {
            last = uniform_below(n, &mut source);
            if last.is_err() {
                break;
            }
        }
        last.map(|v| vec![v])
    });
    assert!(counts.0 > 0);
}
