//! Mutation tests of `multinomial` for weights near `f64::MAX`.
//!
//! The weights are built from exact powers of two and `f64::MAX`. Their compensated sum is
//! finite, so they are accepted, but the compensated sum of the suffix that starts at the
//! zero weight is not a number. A zero weight must still get no trial.
#![cfg(test)]

use ricemath_sampling::{RandomSource, bernoulli::multinomial};

/// A source that gives the same word at each call.
struct Word(u64);

impl RandomSource for Word {
    fn next_u64(&mut self) -> u64 {
        self.0
    }
}

#[test]
fn multinomial_zero_weight_gets_no_trial_when_its_suffix_sum_overflows() {
    // The largest value below 2^1022 and below 2^1023.
    let quarter = f64::from_bits(f64::MAX.to_bits() - (2_u64 << 52));
    let half = f64::from_bits(f64::MAX.to_bits() - (1_u64 << 52));
    let weights = [
        2.0_f64.powi(968),
        0.0,
        quarter,
        half,
        quarter,
        2.0_f64.powi(970),
        0.0,
    ];
    // The first weight is below 2^-55 of the total, so the largest word gives it no trial
    // and all trials are still left at the zero weight.
    for trials in [1_u64, 10] {
        let mut out = [u64::MAX; 7];
        assert_eq!(
            multinomial(trials, &weights, &mut out, &mut Word(u64::MAX)),
            Ok(())
        );
        assert_eq!(out[0], 0);
        assert_eq!(out[1], 0);
        assert_eq!(out.iter().sum::<u64>(), trials);
    }
}
