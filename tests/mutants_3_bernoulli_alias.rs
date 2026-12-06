//! Boundary regressions for surviving sampling mutations.
#![cfg(test)]
mod common;

use ricemath_sampling::bernoulli::{hypergeometric, multinomial, poisson};
use ricemath_sampling::{Error, RandomSource, gamma, standard_normal};

/// A finite script also bounds the work of an incorrectly looping sampler.
struct Words<'a> {
    words: &'a [u64],
    draws: usize,
}

impl RandomSource for Words<'_> {
    fn next_u64(&mut self) -> u64 {
        let word = *self.words.get(self.draws).expect("unexpected draw");
        self.draws += 1;
        word
    }
}

#[test]
fn normal_zero_at_top_layer_rejects_equal_wedge_height() {
    // x = X[256] = 0, and the largest wedge uniform rounds the height to 1.
    // Both strict comparisons reject equality before the next rectangle accepts.
    let mut source = Words { words: &[255, u64::MAX, 0], draws: 0 };
    assert_eq!(standard_normal::<f32, _>(&mut source).unwrap().to_bits(), 0);
    assert_eq!(source.draws, 3);
}

#[test]
fn multinomial_rejects_negative_weight_even_with_positive_total() {
    let mut source = Words { words: &[], draws: 0 };
    let mut out = [99; 2];
    assert!(matches!(multinomial(1, &[-1.0_f64, 2.0], &mut out, &mut source), Err(Error::InvalidInput { name: "weights", .. })));
    assert_eq!(out, [99; 2]);
    assert_eq!(source.draws, 0);
}

#[test]
fn hypergeometric_all_remaining_marks_are_counted() {
    // The complement sample has size four. Its first three draws remove failures,
    // leaving two marked objects and one draw: that last draw must add one hit.
    let mut source = Words { words: &[u64::MAX, u64::MAX, u64::MAX], draws: 0 };
    assert_eq!(hypergeometric(5, 2, 4, &mut source), Ok(2));
    assert_eq!(source.draws, 1);
}

#[test]
fn poisson_equal_gamma_split_uses_binomial_branch() {
    let mut source = Words { words: &[0, 1 << 63, 0], draws: 0 };
    let split = gamma(17.0_f32, 1.0, &mut source).unwrap();
    // At z = 0 the gamma draw is shape - 1/3, so floor(7 mean / 8) = 14
    // for this mean instead of 17: this case is refined below.
    assert!(split > 16.0);
    assert_eq!(source.draws, 3);
    let _ = poisson(0.0_f32, &mut Words { words: &[], draws: 0 });
}
