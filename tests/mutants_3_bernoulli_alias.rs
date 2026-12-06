//! Boundary regressions for surviving sampling mutations.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::bernoulli::poisson;
use ricemath_sampling::{RandomSource, gamma, standard_normal};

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
    let mut source = Words {
        words: &[255, u64::MAX, 0],
        draws: 0,
    };
    assert_eq!(standard_normal::<f32, _>(&mut source).unwrap().to_bits(), 0);
    assert_eq!(source.draws, 3);
}

#[test]
fn poisson_equal_gamma_split_uses_binomial_branch() {
    let words = [(3 << 60) | 1, 1 << 63, 0];
    let mut source = Words {
        words: &words,
        draws: 0,
    };
    // This mean equals the scripted gamma draw with shape 15; the equality
    // branch has binomial probability 1, hence exactly 15 - 1 successes.
    let mean = f32::from_bits(0x418b_99ff);
    assert_eq!(poisson(mean, &mut source), Ok(14));
    assert_eq!(source.draws, 3);
}

#[test]
fn gamma_zero_proposal_draws_no_acceptance_uniform() {
    let shape = f32::from_bits(0x3f8c_b6bb);
    // This negative normal proposal makes 1 + c*z exactly zero in binary32.
    let mut source = Words {
        words: &[0xabe0_0000_0000_0100, 0, 1 << 63, 0],
        draws: 0,
    };
    // A zero normal proposal returns the rounded shape minus one third.
    let expected = shape - 1.0 / 3.0;
    assert_eq!(
        gamma(shape, 1.0, &mut source).unwrap().to_bits(),
        expected.to_bits()
    );
    assert_eq!(source.draws, 4);
}

#[test]
fn gamma_equal_log_acceptance_threshold_rejects() {
    // At shape 1 this proposal has rhs = -2^-24, exactly ln(1 - 2^-24)
    // rounded to binary32. The following zero normal proposal is accepted.
    let mut source = Words {
        words: &[0x024e_0000_0000_0001, u64::MAX, u64::MAX, 0, 1 << 63, 0],
        draws: 0,
    };
    assert_eq!(
        gamma(1.0_f32, 1.0, &mut source).unwrap().to_bits(),
        (1.0_f32 - 1.0 / 3.0).to_bits()
    );
    assert_eq!(source.draws, 6);
}

#[test]
fn replay_normal_boundary_reference_rows() {
    let report = common::replay::<f32, _>("standard_normal", |variant, _args| {
        let (mut source, index) = rng::seeded(variant);
        let mut value = 0.0;
        for _ in 0..=index {
            value = standard_normal(&mut source)?;
        }
        Ok(value)
    });
    assert_eq!((report.rows, report.error_rows, report.x_rows), (66, 0, 66));
    assert!(report.worst.is_finite());
}
