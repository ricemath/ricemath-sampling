//! Fixture replay and route P checks for the exact integer alias table.
#![cfg(test)]
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::Error;
use ricemath_sampling::alias::{alias_build, alias_sample};
use ricemath_sampling::uniform::RandomSource;

/// A source that counts draws. `next_u64` is 0, so `uniform_below` of a power of two
/// accepts the first word.
struct Count(u32);
impl RandomSource for Count {
    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        0
    }
}

fn named(result: &Result<impl Sized, Error>, name: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name: n, .. }) if *n == name));
}

fn build(weights: &[u64]) -> (u64, Vec<u64>, Vec<u32>) {
    let n = weights.len();
    let (mut threshold, mut alias, mut work) = (vec![0; n], vec![0; n], vec![0; n]);
    let total = alias_build(weights, &mut threshold, &mut alias, &mut work).unwrap();
    (total, threshold, alias)
}

/// Column mass over `n * total`: `threshold[i]` plus the donated part of every other column
/// that names `i`. Equals `w_i * n` when the table is exact.
fn column_mass(threshold: &[u64], alias: &[u32], total: u64, index: usize) -> u128 {
    let mut mass = u128::from(threshold[index]);
    for (j, &a) in alias.iter().enumerate() {
        if j != index && usize::try_from(a).unwrap() == index {
            mass += u128::from(total - threshold[j]);
        }
    }
    mass
}

/// Weights of length `n` from `SplitMix64`, with a zero and one dominant weight when `n > 1`.
fn weights_of(n: usize) -> Vec<u64> {
    let mut source = rng::SplitMix64::new(u64::try_from(n).unwrap());
    let mut weights: Vec<u64> = (0..n).map(|_| source.next_u64() % 64).collect();
    if n == 1 {
        if weights[0] == 0 {
            weights[0] = 1;
        }
    } else {
        weights[0] = 0;
        weights[n - 1] = 1_000_003;
    }
    weights
}

#[test]
fn replay_fixtures() {
    let built = ints::replay_ints("alias_build", |_v, a| {
        let weights: Vec<u64> = a.iter().map(|s| s.parse().unwrap()).collect();
        let n = weights.len();
        let (mut threshold, mut alias, mut work) = (vec![0; n], vec![0; n], vec![0; n]);
        let total = alias_build(&weights, &mut threshold, &mut alias, &mut work)?;
        let mut out = Vec::with_capacity(1 + n + n);
        out.push(total);
        out.extend(threshold);
        out.extend(alias.iter().copied().map(u64::from));
        Ok(out)
    });
    assert_eq!(built, (11, 3));
    let sampled = ints::replay_ints("alias_sample", |v, a| {
        let weights: Vec<u64> = a.iter().map(|s| s.parse().unwrap()).collect();
        let (total, threshold, alias) = build(&weights);
        let (mut source, index) = rng::seeded(v);
        let mut last = 0;
        for _ in 0..=index {
            last = alias_sample(&threshold, &alias, total, &mut source)?;
        }
        Ok(vec![u64::try_from(last).unwrap()])
    });
    assert_eq!(sampled, (48, 0));
}

#[test]
fn table_probabilities_match_weights() {
    for n in 1..=40 {
        let weights = weights_of(n);
        let (total, threshold, alias) = build(&weights);
        let wide_n = u128::try_from(n).unwrap();
        for (i, &w) in weights.iter().enumerate() {
            let mass = column_mass(&threshold, &alias, total, i);
            assert_eq!(mass, u128::from(w) * wide_n, "n={n} i={i}");
        }
    }
}

#[test]
fn zero_weights_are_never_drawn() {
    let weights = [0_u64, 4, 0, 1, 0, 9];
    let (total, threshold, alias) = build(&weights);
    let mut source = rng::SplitMix64::new(11);
    for _ in 0..10_000 {
        let i = alias_sample(&threshold, &alias, total, &mut source).unwrap();
        assert_ne!(weights[i], 0);
    }
}

#[test]
fn frequencies_of_one_two_three_four() {
    let weights = [1_u64, 2, 3, 4];
    let (total, threshold, alias) = build(&weights);
    let mut source = rng::SplitMix64::new(19);
    let mut counts = [0_u32; 4];
    let n = 100_000_u32;
    for _ in 0..n {
        let i = alias_sample(&threshold, &alias, total, &mut source).unwrap();
        counts[i] += 1;
    }
    let nf = f64::from(n);
    let weight_total = 10.0_f64;
    for (i, &c) in counts.iter().enumerate() {
        let p = f64::from(u32::try_from(weights[i]).unwrap()) / weight_total;
        let sd = (nf * p * (1.0 - p)).sqrt();
        let diff = (f64::from(c) - nf * p).abs();
        assert!(diff < 5.0 * sd, "index {i}: count {c}");
    }
}

#[test]
fn input_errors_name_the_argument() {
    let mut threshold = [0_u64; 2];
    let mut alias = [0_u32; 2];
    let mut work = [0_u32; 2];
    let mut short_t = [0_u64; 1];
    let mut short_a = [0_u32; 1];
    let mut short_w = [0_u32; 1];
    let mut long_t = [0_u64; 3];
    named(
        &alias_build(&[], &mut threshold, &mut alias, &mut work),
        "weights",
    );
    named(
        &alias_build(&[0, 0], &mut threshold, &mut alias, &mut work),
        "weights",
    );
    named(
        &alias_build(&[u64::MAX, 1], &mut threshold, &mut alias, &mut work),
        "weights",
    );
    named(
        &alias_build(&[1, 2], &mut short_t, &mut alias, &mut work),
        "threshold",
    );
    named(
        &alias_build(&[1, 2], &mut long_t, &mut alias, &mut work),
        "threshold",
    );
    named(
        &alias_build(&[1, 2], &mut threshold, &mut short_a, &mut work),
        "alias",
    );
    named(
        &alias_build(&[1, 2], &mut threshold, &mut alias, &mut short_w),
        "work",
    );
    let mut draws = Count(0);
    named(&alias_sample(&[], &[], 1, &mut draws), "threshold");
    named(&alias_sample(&[1], &[], 1, &mut draws), "alias");
    named(&alias_sample(&[1], &[0], 0, &mut draws), "total");
    assert_eq!(draws.0, 0);
    // The alias index is checked after both draws, and only when it is the result.
    named(&alias_sample(&[0, 0], &[7, 7], 1, &mut draws), "alias");
    assert_eq!(draws.0, 2);
    let (total, threshold, alias) = build(&[1]);
    let mut once = Count(0);
    assert_eq!(
        alias_sample(&threshold, &alias, total, &mut once).unwrap(),
        0
    );
    assert_eq!(once.0, 2);
}
