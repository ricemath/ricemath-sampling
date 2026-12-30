//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
#![cfg(test)]

#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::alias::{alias_build, alias_sample};
use ricemath_sampling::bernoulli::{binomial, hypergeometric};
use ricemath_sampling::directional::von_mises;
use ricemath_sampling::gamma::dirichlet;
use ricemath_sampling::normal::{
    cholesky_lower, normal_between, normal_truncated, unit_ball, unit_sphere,
};
use ricemath_sampling::stratified::{latin_hypercube, latin_hypercube_centered};
use ricemath_sampling::*;
use rng::SplitMix64;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

impl Random {
    /// A whole number in `1..=high`.
    fn whole(&mut self, high: u64) -> u64 {
        self.number(0.0, 1.0);
        self.0 % high + 1
    }
}

/// Runs a law with `N` random whole numbers, each in `1..=high`.
fn law_whole<const N: usize>(seed: u64, highs: [u64; N], check: impl Fn([u64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(highs.map(|high| random.whole(high)));
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The seed of the random source of a case: the bits of the first number.
fn source(x: f64) -> SplitMix64 {
    SplitMix64::new(x.to_bits())
}

// uniform: the value is in (0, 1), and it grows with the bits (an order law).
#[test]
fn uniform_open_is_inside_and_in_order() {
    law_whole(1, [u64::MAX, u64::MAX], |[x, y]| {
        let (u, v) = (uniform_open::<f64>(x), uniform_open::<f64>(y));
        assert!(u > 0.0 && u < 1.0 && v > 0.0 && v < 1.0, "{x} {y}");
        assert!((x <= y) == (u <= v), "order: {x} {y} gave {u:e} {v:e}");
    });
}

// uniform: the result is below n, and a shuffle keeps the items (a permutation).
#[test]
fn uniform_below_is_below_and_shuffle_permutes() {
    law_whole(2, [1_000_000_000, u64::MAX], |[n, s]| {
        let mut r = SplitMix64::new(s);
        assert!(uniform_below(n, &mut r).unwrap() < n, "n = {n}");
        let mut items: Vec<u32> = (0..9).collect();
        shuffle(&mut items, &mut r).unwrap();
        items.sort_unstable();
        assert_eq!(items, (0..9).collect::<Vec<u32>>());
    });
}

// inversion: a scale law. The same words give value(scale) = scale * value(1).
#[test]
fn inversion_samplers_obey_the_scale_law() {
    law(
        3,
        [(0.3, 5.0), (0.1, 100.0), (0.0, 1.0)],
        |[shape, scale, s]| {
            let x = weibull(shape, scale, &mut source(s)).unwrap();
            let y = weibull(shape, 1.0, &mut source(s)).unwrap();
            close("weibull", x, scale * y, 1e-13);
            let x = exponential(scale, &mut source(s)).unwrap();
            let y = exponential(1.0, &mut source(s)).unwrap();
            close("exponential", x, y / scale, 1e-13);
            let x = pareto(shape, scale, &mut source(s)).unwrap();
            let y = pareto(shape, 1.0, &mut source(s)).unwrap();
            close("pareto", x, scale * y, 1e-13);
        },
    );
}

// inversion: a location law for the symmetric laws, value(location) = location + value(0).
#[test]
fn location_samplers_are_shifted() {
    law(
        4,
        [(1.0, 50.0), (0.1, 10.0), (0.0, 1.0)],
        |[loc, scale, s]| {
            let x = logistic(loc, scale, &mut source(s)).unwrap();
            let y = logistic(0.0, scale, &mut source(s)).unwrap();
            assert!(
                (x - (loc + y)).abs() <= 1e-13 * (loc.abs() + y.abs()),
                "logistic {x:e} {y:e}"
            );
            let x = gumbel(loc, scale, &mut source(s)).unwrap();
            let y = gumbel(0.0, scale, &mut source(s)).unwrap();
            assert!(
                (x - (loc + y)).abs() <= 1e-13 * (loc.abs() + y.abs()),
                "gumbel {x:e} {y:e}"
            );
        },
    );
}

// normal: mean + sd * z for the same words, and a truncated value stays inside its bounds.
#[test]
fn normal_is_an_affine_map_and_truncation_keeps_bounds() {
    law(
        5,
        [(-20.0, 20.0), (0.1, 10.0), (0.0, 1.0), (0.1, 3.0)],
        |[m, sd, s, w]| {
            let z: f64 = standard_normal(&mut source(s)).unwrap();
            let x = normal(m, sd, &mut source(s)).unwrap();
            assert!(
                (x - (m + sd * z)).abs() <= 1e-13 * (m.abs() + (sd * z).abs()),
                "{x:e} {z:e}"
            );
            let t = normal_truncated(m, m + w, &mut source(s)).unwrap();
            assert!(
                t >= m && t <= m + w,
                "truncated {t:e} not in [{m}, {}]",
                m + w
            );
            let b = normal_between(m, sd, m - w, m + w, &mut source(s)).unwrap();
            assert!(b >= m - w && b <= m + w, "between {b:e}");
        },
    );
}

// normal: the unit sphere has norm 1 and the unit ball has norm at most 1.
#[test]
fn sphere_and_ball_have_the_right_norm() {
    law(6, [(0.0, 1.0)], |[s]| {
        let mut v = [0.0_f64; 4];
        unit_sphere(&mut v, &mut source(s)).unwrap();
        close(
            "sphere",
            v.iter().map(|x| x * x).sum::<f64>().sqrt(),
            1.0,
            1e-14,
        );
        unit_ball(&mut v, &mut source(s)).unwrap();
        assert!(v.iter().map(|x| x * x).sum::<f64>() <= 1.0 + 1e-14, "{v:?}");
    });
}

// normal: a round trip. L * L^T gives the covariance matrix back.
#[test]
fn cholesky_factor_reproduces_the_matrix() {
    law(7, [(0.5, 5.0), (-0.9, 0.9), (0.5, 5.0)], |[a, rho, c]| {
        // The covariance [[a, b], [b, c]] with b = rho * sqrt(a * c) is positive definite.
        let b = rho * (a * c).sqrt();
        let mut l = [0.0; 4];
        cholesky_lower(&[a, b, b, c], 2, &mut l).unwrap();
        close("a", l[0] * l[0], a, 1e-14);
        close("b", l[2] * l[0], b.abs().max(1e-300) * b.signum(), 1e-13);
        close("c", l[2] * l[2] + l[3] * l[3], c, 1e-13);
    });
}

// directional: a von Mises angle is wrapped into [-pi, pi].
#[test]
fn von_mises_stays_within_one_turn() {
    law(8, [(-3.0, 3.0), (0.1, 50.0), (0.0, 1.0)], |[loc, k, s]| {
        let x = von_mises(loc, k, &mut source(s)).unwrap();
        assert!(x.abs() <= core::f64::consts::PI, "{x:e} for {loc}, {k}");
    });
}

// gamma: a scale law, and the Dirichlet parts sum to 1.
#[test]
fn gamma_scales_and_dirichlet_sums_to_one() {
    law(
        9,
        [(0.2, 20.0), (0.1, 50.0), (0.0, 1.0)],
        |[shape, scale, s]| {
            let x = gamma(shape, scale, &mut source(s)).unwrap();
            let y = gamma(shape, 1.0, &mut source(s)).unwrap();
            close("gamma", x, scale * y, 1e-13);
            let mut out = [0.0; 4];
            dirichlet(&[shape, scale, 1.0, 2.0], &mut out, &mut source(s)).unwrap();
            close("sum", out.iter().sum::<f64>(), 1.0, 1e-13);
        },
    );
}

// bernoulli: a count never exceeds its limit (binomial <= n, hypergeometric <= draws).
#[test]
fn counts_stay_inside_their_limits() {
    law_whole(10, [5000, 999, u64::MAX], |[n, p, s]| {
        let p = f64::from(u32::try_from(p).unwrap()) / 1000.0;
        assert!(
            binomial(n, p, &mut SplitMix64::new(s)).unwrap() <= n,
            "binomial {n} {p}"
        );
        let draws = n / 3 + 1;
        let got = hypergeometric(n + 10, n / 2 + 1, draws, &mut SplitMix64::new(s)).unwrap();
        assert!(got <= draws.min(n / 2 + 1), "hypergeometric {got}");
    });
}

// alias: the table keeps the total, and a draw is an index below the length.
#[test]
fn alias_table_has_the_total_and_valid_draws() {
    law_whole(11, [1000, 1000, 1000, u64::MAX], |[a, b, c, s]| {
        let weights = [a, b, c];
        let (mut t, mut al, mut w) = ([0u64; 3], [0u32; 3], [0u32; 3]);
        let total = alias_build(&weights, &mut t, &mut al, &mut w).unwrap();
        assert_eq!(total, weights.iter().sum::<u64>());
        assert!(alias_sample(&t, &al, total, &mut SplitMix64::new(s)).unwrap() < 3);
    });
}

// stratified: each stratum holds one point (the Latin hypercube law), and the centred design sits on cell centres.
#[test]
fn latin_hypercube_has_one_point_in_each_stratum() {
    law_whole(12, [39, u64::MAX], |[n, s]| {
        let n = u32::try_from(n + 1).unwrap();
        let size = usize::try_from(n).unwrap();
        let (mut out, mut perm) = (vec![0.0_f64; 2 * size], vec![0u32; size]);
        latin_hypercube(size, &mut out, &mut perm, &mut SplitMix64::new(s)).unwrap();
        let width = 1.0 / f64::from(n);
        for dim in 0..2 {
            for cell in 0..n {
                let (low, high) = (f64::from(cell) * width, f64::from(cell + 1) * width);
                let inside =
                    (0..size).filter(|i| out[i * 2 + dim] >= low && out[i * 2 + dim] < high);
                assert_eq!(inside.count(), 1, "dimension {dim}, cell {cell} of {n}");
            }
        }
        latin_hypercube_centered(size, &mut out, &mut perm, &mut SplitMix64::new(s)).unwrap();
        for x in &out {
            let cell = x * f64::from(n) - 0.5;
            assert!((cell - cell.round()).abs() <= 1e-9, "{x:e} is no centre");
        }
    });
}

// subset: choose_sorted gives strictly increasing indices below n.
#[test]
fn choose_sorted_is_increasing_and_below_n() {
    law_whole(13, [100_000, u64::MAX], |[n, s]| {
        let n = n + 5;
        let mut out = [0u64; 5];
        choose_sorted(n, &mut out, &mut SplitMix64::new(s)).unwrap();
        assert!(
            out.windows(2).all(|w| w[0] < w[1]) && out[4] < n,
            "{out:?} for {n}"
        );
    });
}

// weighted reservoir: the number kept is the capacity once enough items were offered.
#[test]
fn weighted_reservoir_fills_to_its_capacity() {
    law(14, [(0.1, 10.0), (0.0, 1.0)], |[weight, s]| {
        let (mut items, mut keys, mut len) = ([0u64; 3], [0.0_f64; 3], 0usize);
        let mut r = source(s);
        for i in 0..10 {
            weighted_reservoir_offer(&mut items, &mut keys, &mut len, i, weight, &mut r).unwrap();
        }
        assert_eq!(len, 3);
        assert!(keys.iter().all(|k| *k <= 0.0), "{keys:?}");
    });
}

// The helper of the seeds: the variant `s<seed>/i<index>` gives the generator of that seed.
#[test]
fn a_variant_gives_the_generator_of_its_seed() {
    law_whole(15, [u64::MAX], |[seed]| {
        let (mut a, index) = rng::seeded(&format!("p/s{seed}/i2"));
        let mut b = SplitMix64::new(seed);
        assert_eq!((a.next_u64(), index), (b.next_u64(), 2));
    });
}
