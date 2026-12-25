//! Von Mises directions: input errors, range, mean of cos (route P, quadrature), chi-square
//! with 20 equal-probability bins, variance for large k, and the acceptance rate.
//!
//! The reference mean of cos is `I1(k)/I0(k)` from `tests/fixtures/von_mises.tsv` (mpmath, written
//! by `tools/oracle/gen_von_mises.py`, which shares no code with the crate). The chi-square
//! bin edges are from a quadrature of the density, also independent of the crate.
#![cfg(test)]
// Counts and sample sizes here are far below 2^52, so the integer to f64 casts are exact.
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::directional::{MAX_CONCENTRATION, von_mises};
use ricemath_sampling::{Error, RandomSource};
use rng::SplitMix64;

const N: usize = 200_000;
const VON_MISES_REFERENCE: &str = include_str!("fixtures/von_mises.tsv");
const PI: f64 = core::f64::consts::PI;

/// Counts the words drawn, so that the acceptance rate is the number of samples over the
/// tries (two words per try).
struct Counting<R> {
    inner: R,
    words: usize,
}

impl<R: RandomSource> RandomSource for Counting<R> {
    fn next_u64(&mut self) -> u64 {
        self.words += 1;
        self.inner.next_u64()
    }
}

/// Converts a count (far below 2^32) to `f64` exactly.
fn cnt(n: usize) -> f64 {
    f64::from(u32::try_from(n).expect("count below 2^32"))
}

/// The unnormalised density `exp(k (cos t - 1))` (scaled to avoid overflow for large k).
fn weight(k: f64, t: f64) -> f64 {
    (k * (t.cos() - 1.0)).exp()
}

/// The cumulative trapezoid of the weight on `[-pi, pi]` with `steps` steps, and its total.
fn cumulative(k: f64, steps: usize) -> (Vec<f64>, Vec<f64>, f64) {
    let h = 2.0 * PI / cnt(steps);
    let mut grid = Vec::with_capacity(steps + 1);
    let mut cum = Vec::with_capacity(steps + 1);
    cum.push(0.0);
    let mut prev = weight(k, -PI);
    grid.push(-PI);
    for i in 1..=steps {
        let t = -PI + cnt(i) * h;
        let w = weight(k, t);
        cum.push(cum[i - 1] + h * 0.5 * (prev + w));
        grid.push(t);
        prev = w;
    }
    let total = cum[steps];
    (grid, cum, total)
}

/// The reference mean of cos x (equals `I1(k)/I0(k)`) from `tests/fixtures/von_mises.tsv`, which
/// the mpmath generator `tools/oracle/gen_von_mises.py` wrote at 50 digits.
fn mean_cos(k: f64) -> f64 {
    VON_MISES_REFERENCE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let mut cols = l.split('\t');
            cols.next()?;
            let kk: f64 = cols.next()?.parse().ok()?;
            let mean: f64 = cols.next()?.parse().ok()?;
            ((kk - k).abs() < 1e-12).then_some(mean)
        })
        .unwrap_or_else(|| panic!("no reference row for k = {k}"))
}

/// The 20 equal-probability bin edges (`edges[0] = -pi`, `edges[20] = pi`) for location 0.
fn equal_edges(k: f64) -> Vec<f64> {
    let (grid, cum, total) = cumulative(k, 200_000);
    let mut edges = vec![-PI];
    for j in 1..20 {
        let target = total * f64::from(j) / 20.0;
        let i = cum.partition_point(|&c| c < target).max(1);
        let (c0, c1) = (cum[i - 1], cum[i]);
        let frac = if c1 > c0 {
            (target - c0) / (c1 - c0)
        } else {
            0.0
        };
        edges.push(grid[i - 1] + frac * (grid[i] - grid[i - 1]));
    }
    edges.push(PI);
    edges
}

fn draws(k: f64, location: f64, seed: u64, n: usize) -> (Vec<f64>, usize) {
    let mut g = Counting {
        inner: SplitMix64::new(seed),
        words: 0,
    };
    let out = (0..n)
        .map(|_| von_mises(location, k, &mut g).unwrap())
        .collect();
    (out, g.words)
}

#[test]
fn location_must_be_finite() {
    let mut g = SplitMix64::new(1);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            von_mises(bad, 1.0, &mut g),
            Err(Error::InvalidInput {
                name: "location",
                reason: "must be finite"
            })
        );
    }
}

#[test]
fn concentration_must_be_in_its_range() {
    let mut g = SplitMix64::new(2);
    for bad in [-1.0, f64::NAN, f64::INFINITY, MAX_CONCENTRATION * 2.0] {
        let r = von_mises(0.0_f64, bad, &mut g);
        assert!(
            matches!(
                r,
                Err(Error::InvalidInput {
                    name: "concentration",
                    ..
                })
            ),
            "k = {bad}: {r:?}"
        );
    }
}

#[test]
fn the_same_error_for_f32() {
    let (mut g, _) = rng::seeded("s7/von_mises_f32");
    assert!(matches!(
        von_mises(0.0_f32, -0.5_f32, &mut g),
        Err(Error::InvalidInput {
            name: "concentration",
            ..
        })
    ));
}

#[test]
fn output_is_in_range_and_wraps_the_location() {
    for &k in &[0.0, 0.0005, 0.3, 1.0, 5.0, 20.0, 1000.0] {
        for &loc in &[0.0, 0.7, 10.0, -100.0] {
            let (out, _) = draws(k, loc, 42, 2000);
            for x in out {
                assert!(x.is_finite());
                assert!(x > -PI && x <= PI, "k {k} loc {loc}: {x}");
            }
        }
    }
}

#[test]
fn mean_of_cos_matches_bessel_ratio() {
    for &k in &[0.0, 0.3, 1.0, 5.0, 20.0] {
        let loc = 0.7;
        let (out, _) = draws(k, loc, 7, N);
        let c: Vec<f64> = out.iter().map(|x| (x - loc).cos()).collect();
        let mean = c.iter().sum::<f64>() / cnt(N);
        let var = c.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / cnt(N - 1);
        let se = (var / cnt(N)).sqrt();
        let want = mean_cos(k);
        assert!(
            (mean - want).abs() <= 5.0 * se,
            "k {k}: mean {mean} want {want} se {se}"
        );
    }
}

#[test]
fn chi_square_with_twenty_equal_bins() {
    // Critical value of chi-square with 19 degrees of freedom at p = 0.001 is 43.82.
    for &k in &[0.1, 1.0, 10.0, 1000.0] {
        let edges = equal_edges(k);
        let mut counts = [0_usize; 20];
        let (out, _) = draws(k, 0.0, 99, N);
        for x in out {
            let bin = edges[1..20].partition_point(|&e| e < x);
            counts[bin] += 1;
        }
        let expect = cnt(N) / 20.0;
        let chi2: f64 = counts
            .iter()
            .map(|&o| {
                let d = cnt(o) - expect;
                d * d / expect
            })
            .sum();
        assert!(chi2 < 43.82, "k {k}: chi2 {chi2} counts {counts:?}");
    }
}

#[test]
fn variance_is_near_one_over_k_for_large_k() {
    for &k in &[100.0, 1000.0] {
        let (out, _) = draws(k, 0.0, 5, N);
        let mean = out.iter().sum::<f64>() / cnt(N);
        let var = out.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / cnt(N - 1);
        let rel = (var * k - 1.0).abs();
        assert!(rel < 0.03, "k {k}: var {var} times k off by {rel}");
    }
}

#[test]
fn acceptance_rate_is_high() {
    for &k in &[0.0, 0.3, 1.0, 20.0, 1000.0] {
        let (_, words) = draws(k, 0.0, 11, N);
        let tries = cnt(words) / 2.0;
        let rate = cnt(N) / tries;
        assert!(rate > 0.5, "k {k}: acceptance {rate}");
    }
}

#[test]
fn the_same_seed_gives_the_same_bits() {
    let (a, _) = draws(3.0, 0.5, 1234, 100);
    let (b, _) = draws(3.0, 0.5, 1234, 100);
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
}
