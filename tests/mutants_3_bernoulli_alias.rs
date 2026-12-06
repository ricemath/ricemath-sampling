//! Boundary regressions for surviving sampling mutations.
#![cfg(test)]
mod common;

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
    let mut source = Words { words: &[255, u64::MAX, 0], draws: 0 };
    assert_eq!(standard_normal::<f32, _>(&mut source).unwrap().to_bits(), 0);
    assert_eq!(source.draws, 3);
}

#[test]
fn poisson_equal_gamma_split_uses_binomial_branch() {
    let words = [(3 << 60) | 1, 1 << 63, 0];
    let mut source = Words { words: &words, draws: 0 };
    let mean = gamma(15.0_f32, 1.0, &mut source).unwrap();
    assert!(mean > 17.15 && mean < 18.28);
    source.draws = 0;
    assert_eq!(poisson(mean, &mut source), Ok(14));
    assert_eq!(source.draws, 3);
}

#[test]
fn discover_gamma_boundaries() {
    'search: for k in 44000..65000_u64 {
        let word = (k << 48) | 256;
        let z = standard_normal::<f32, _>(&mut Words { words: &[word], draws: 0 }).unwrap();
        let alpha = z * z / 9.0 + 1.0 / 3.0;
        for bits in alpha.to_bits()-3..=alpha.to_bits()+3 {
            let a = f32::from_bits(bits);
            let d = a - 1.0 / 3.0;
            let c = 1.0 / libm::sqrtf(9.0 * d);
            if a >= 1.0 && (1.0 + c * z).to_bits() == 0 {
                eprintln!("w zero: word={word:#x} alpha={bits:#x}");
                break 'search;
            }
        }
    }
    for k in 1..10000_u64 {
        let word = (k << 48) | 1;
        let z = standard_normal::<f32, _>(&mut Words { words: &[word], draws: 0 }).unwrap();
        let d = 1.0_f32 - 1.0 / 3.0;
        let c = 1.0 / libm::sqrtf(9.0 * d);
        let w = 1.0 + c * z;
        let v = (w*w)*w;
        let rhs = (((0.5*z)*z+d)-d*v)+d*libm::logf(v);
        if rhs.to_bits() == libm::logf(f32::from_bits(1.0_f32.to_bits()-1)).to_bits() {
            eprintln!("ln equal: word={word:#x} rhs={rhs:?}");
            break;
        }
    }
}
