//! Tests of the module `uniform` (seed): the replay of every fixture row (exact values), the
//! test generator against its rows, and properties of the four functions (route P).
#![cfg(test)]

mod common;
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::uniform::{
    BELOW_ROUND_LIMIT, RandomSource, shuffle, uniform_below, uniform_fine, uniform_open,
};
use ricemath_sampling::{Error, Float};

/// A source that always gives 0 (a broken source).
struct Zero;
impl RandomSource for Zero {
    fn next_u64(&mut self) -> u64 {
        0
    }
}

/// A source that counts its calls.
struct Count(u64);
impl RandomSource for Count {
    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        self.0.wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }
}

fn replay_float<T: Float>() -> [(usize, usize, usize); 2] {
    let open = common::replay::<T, _>("uniform_open", |v, _| {
        Ok(uniform_open::<T>(v[1..].parse::<u64>().unwrap()))
    });
    let fine = common::replay::<T, _>("uniform_fine", |v, _| {
        let (mut r, index) = rng::seeded(v);
        let mut last = T::ZERO;
        for _ in 0..=index {
            last = uniform_fine::<T, _>(&mut r);
        }
        Ok(last)
    });
    assert!(open.worst <= 0.0 && fine.worst <= 0.0);
    [
        (open.rows, open.error_rows, open.x_rows),
        (fine.rows, fine.error_rows, fine.x_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_float::<f64>(), [(12, 0, 0), (29, 0, 29)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_float::<f32>(), [(12, 0, 0), (29, 0, 29)]);
}

#[test]
fn replay_integers() {
    let below = ints::replay_ints("uniform_below", |v, a| {
        let n: u64 = a[0].parse().unwrap();
        let (mut r, index) = rng::seeded(v);
        let mut last = 0;
        for _ in 0..=index {
            last = uniform_below(n, &mut r)?;
        }
        Ok(vec![last])
    });
    assert_eq!(below, (101, 1));
    let shuffled = ints::replay_ints("shuffle", |v, a| {
        let n: u64 = a[0].parse().unwrap();
        let (mut r, _) = rng::seeded(v);
        let mut items: Vec<u64> = (0..n).collect();
        shuffle(&mut items, &mut r)?;
        Ok(items)
    });
    assert_eq!(shuffled, (18, 0));
}

/// Given the original seeds and all nine seeds that overflowed at density 10, when
/// their first four words are replayed, then they equal the oracle exactly.
#[test]
fn the_test_generator_matches_the_oracle() {
    let rows = ints::replay_ints("splitmix64", |v, _| {
        let (mut r, _) = rng::seeded(v);
        Ok((0..4).map(|_| r.next_u64()).collect())
    });
    assert!(rows.0 >= 12);
    assert_eq!(rows.1, 0);
}

/// Route P: the ends of `uniform_open`, and the symmetry `u(b) + u(!b) = 1`.
#[test]
fn uniform_open_ends_and_symmetry() {
    assert_eq!(uniform_open::<f64>(0).to_bits(), 2f64.powi(-53).to_bits());
    assert_eq!(
        uniform_open::<f64>(u64::MAX).to_bits(),
        (1.0 - 2f64.powi(-53)).to_bits()
    );
    assert_eq!(uniform_open::<f32>(0).to_bits(), 2f32.powi(-24).to_bits());
    assert_eq!(
        uniform_open::<f32>(u64::MAX).to_bits(),
        (1.0 - 2f32.powi(-24)).to_bits()
    );
    let mut r = rng::SplitMix64::new(11);
    for _ in 0..1000 {
        let b = r.next_u64();
        let s = uniform_open::<f64>(b) + uniform_open::<f64>(!b);
        assert_eq!(s.to_bits(), 1.0_f64.to_bits());
    }
}

/// Route P: `uniform_fine` is in `(0, 1)`, its binades have the probabilities `2^-(z+1)`
/// (a count test), and its mean is near 1/2.
#[test]
fn uniform_fine_range_and_binades() {
    let mut r = rng::SplitMix64::new(5);
    let n = 40_000_u32;
    let mut counts = [0_u32; 4];
    let mut sum = 0.0;
    for _ in 0..n {
        let u: f64 = uniform_fine(&mut r);
        assert!(u > 0.0 && u < 1.0);
        sum += u;
        let z = (-u.log2()).floor();
        for (k, c) in counts.iter_mut().enumerate() {
            if (z - f64::from(u32::try_from(k).unwrap())).abs() < 0.5 {
                *c += 1;
            }
        }
    }
    let nf = f64::from(n);
    for (k, c) in counts.iter().enumerate() {
        let p = 0.5_f64.powi(i32::try_from(k).unwrap() + 1);
        let sd = (nf * p * (1.0 - p)).sqrt();
        assert!((f64::from(*c) - nf * p).abs() < 5.0 * sd, "binade {k}: {c}");
    }
    assert!((sum / nf - 0.5).abs() < 0.01);
}

/// Route P: `uniform_below` is in range and unbiased on a small `n` (chi-square bound), `n = 0`
/// is an error, and a source that always gives 0 ends with `NoConvergence`.
#[test]
fn uniform_below_range_bias_and_errors() {
    let mut r = rng::SplitMix64::new(9);
    let mut counts = [0_u32; 7];
    for _ in 0..70_000 {
        let v = uniform_below(7, &mut r).unwrap();
        counts[usize::try_from(v).unwrap()] += 1;
    }
    let chi2: f64 = counts
        .iter()
        .map(|&c| (f64::from(c) - 10_000.0).powi(2) / 10_000.0)
        .sum();
    assert!(chi2 < 30.0, "{chi2}");
    assert!(matches!(
        uniform_below(0, &mut r),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        uniform_below(3, &mut Zero),
        Err(Error::NoConvergence { .. })
    ));
    assert_eq!(BELOW_ROUND_LIMIT, 64);
}

/// Route P: `shuffle` gives a permutation, each of the 6 orders of 3 items about equally
/// often, and draws `len - 1` words for a good source.
#[test]
fn shuffle_is_a_uniform_permutation() {
    let mut r = rng::SplitMix64::new(1);
    let mut seen = std::collections::HashMap::new();
    for _ in 0..60_000 {
        let mut v = [0_u8, 1, 2];
        shuffle(&mut v, &mut r).unwrap();
        *seen.entry(v).or_insert(0_u32) += 1;
    }
    assert_eq!(seen.len(), 6);
    assert!(seen.values().all(|&c| c.abs_diff(10_000) < 500));
    let mut c = Count(0);
    let mut big: Vec<u32> = (0..100).collect();
    shuffle(&mut big, &mut c).unwrap();
    assert!(c.0 >= 99);
    big.sort_unstable();
    assert!(big.iter().copied().eq(0..100));
}
