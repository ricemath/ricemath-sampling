//! Given boundary random words, when sampling, then results and draw counts obey strict tests.
#![cfg(test)]

mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::bernoulli::{hypergeometric, multinomial, poisson};
use ricemath_sampling::{Float, RandomSource, gamma, standard_normal, uniform_fine};

struct Words<'a> {
    words: &'a [u64],
    used: usize,
}

impl RandomSource for Words<'_> {
    fn next_u64(&mut self) -> u64 {
        let word = *self.words.get(self.used).expect("unexpected extra draw");
        self.used += 1;
        word
    }
}

#[test]
fn normal_zero_at_last_layer_requires_a_wedge_draw() {
    // Given x = 0 at layer 255, when x equals the next edge, then test the wedge.
    let mut source = Words {
        words: &[255, 0],
        used: 0,
    };
    assert_eq!(
        standard_normal::<f64, _>(&mut source).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(source.used, 2);
}

#[test]
fn normal_wedge_equality_rejects_and_draws_another_layer() {
    // Given x = 0 and the f32 wedge rounds to 1, when y = exp(0), then reject.
    let mut source = Words {
        words: &[255, u64::MAX, 0],
        used: 0,
    };
    assert_eq!(
        standard_normal::<f32, _>(&mut source).unwrap().to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(source.used, 3);
}

#[test]
fn poisson_gamma_split_equality_returns_one_less_than_the_shape() {
    // Given a gamma split equal to the mean, then the conditional binomial has p = 1.
    let words = [3_u64 << 60 | 1, u64::MAX, 0];
    let mut probe = Words {
        words: &words,
        used: 0,
    };
    let mean = gamma::<f64, _>(20.0, 1.0, &mut probe).unwrap();
    assert!(mean > 16.0);
    assert_eq!((7.0 * mean / 8.0).floor().to_bits(), 20.0_f64.to_bits());
    let mut source = Words {
        words: &words,
        used: 0,
    };
    assert_eq!(poisson(mean, &mut source), Ok(19));
    assert_eq!(source.used, 3);
}

#[test]
fn hypergeometric_complements_and_multinomial_skips_preserve_draws() {
    // Given minority draws/marks or their complements, then exact counts conserve the population.
    for (population, successes, draws, expected) in [(4, 2, 2, 1), (5, 4, 4, 3), (5, 1, 4, 1)] {
        let mut source = Words {
            words: &[1 << 63, 1 << 63],
            used: 0,
        };
        let actual = hypergeometric(population, successes, draws, &mut source).unwrap();
        assert_eq!(actual, expected);
    }
    let mut source = Words {
        words: &[],
        used: 0,
    };
    let mut counts = [99; 3];
    multinomial(7, &[0.0_f64, 1.0, 0.0], &mut counts, &mut source).unwrap();
    assert_eq!(counts, [0, 7, 0]);
    assert_eq!(source.used, 0);
}

#[test]
fn fine_uniform_replays_both_fixture_precisions() {
    fn replay<T: Float>() {
        let report = common::replay::<T, _>("uniform_fine", |variant, _args| {
            let (mut source, index) = rng::seeded(variant);
            let mut value = T::ZERO;
            for _ in 0..=index {
                value = uniform_fine::<T, _>(&mut source);
            }
            Ok(value)
        });
        assert!(report.rows > 0);
    }
    replay::<f32>();
    replay::<f64>();
}

#[test]
fn gamma_zero_proposal_skips_acceptance_uniform() {
    // Given shape 1 and the rounded f32 normal closest to -sqrt(6), when w = 0,
    // then the next word starts a new normal proposal rather than an acceptance draw.
    let mut source = Words {
        words: &[0xab9a_c500_0000_0101, 0, u64::MAX, 0],
        used: 0,
    };
    let value = gamma::<f32, _>(1.0, 1.0, &mut source).unwrap();
    assert_eq!(value.to_bits(), (1.0_f32 - 1.0 / 3.0).to_bits());
    assert_eq!(source.used, 4);
}

#[test]
fn gamma_acceptance_equality_rejects_the_proposal() {
    // Given this f32 normal and u = 4095/4096, the rounded acceptance sides are equal.
    // When equality is rejected, then a zero normal proposal supplies the returned sample.
    let mut source = Words {
        words: &[
            0x1a40_b600_0000_0001,
            u64::MAX,
            0xffe0_0000_0000_0000,
            0,
            u64::MAX,
            0,
        ],
        used: 0,
    };
    let value = gamma::<f32, _>(1.0, 1.0, &mut source).unwrap();
    assert_eq!(value.to_bits(), (1.0_f32 - 1.0 / 3.0).to_bits());
    assert_eq!(source.used, 6);
}

#[test]
fn fine_uniform_zero_run_stops_at_each_precision_cap() {
    // Given only zero words, when the exponent cap is reached, then draw one significand.
    let mut wide = Words {
        words: &[0; 17],
        used: 0,
    };
    assert_eq!(
        uniform_fine::<f64, _>(&mut wide).to_bits(),
        f64::MIN_POSITIVE.to_bits()
    );
    assert_eq!(wide.used, 17);
    let mut narrow = Words {
        words: &[0; 3],
        used: 0,
    };
    assert_eq!(
        uniform_fine::<f32, _>(&mut narrow).to_bits(),
        f32::MIN_POSITIVE.to_bits()
    );
    assert_eq!(narrow.used, 3);
}

#[test]
fn below_rejection_stops_at_the_word_limit() {
    // Given rejected zero words, when the round limit is reached, then return without another draw.
    let mut source = Words {
        words: &[0; 64],
        used: 0,
    };
    assert!(matches!(
        ricemath_sampling::uniform_below(3, &mut source),
        Err(ricemath_sampling::Error::NoConvergence { .. })
    ));
    assert_eq!(source.used, 64);
}
