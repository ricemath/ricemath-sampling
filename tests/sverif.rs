//! SVERIF-2: fresh route O points (`tests/sverif/generated/fresh_points.tsv`) and edge checks.
//!
//! The tolerance of a point is `64 * eps * scale` of its row (the route O rule of the fixture
//! headers, k = 64 over the minimum 16 because the points sit near range ends).
#![cfg(test)]
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::inversion::{cauchy, exponential, gumbel, logistic, pareto, weibull};
use ricemath_sampling::uniform::uniform_below;
use ricemath_sampling::{Error, RandomSource};

struct Fixed(u64);
impl RandomSource for Fixed {
    fn next_u64(&mut self) -> u64 {
        self.0
    }
}

fn fresh<T>(typ: &str, eps: f64, conv: impl Fn(&str) -> T, back: impl Fn(T) -> f64) -> usize
where
    T: Copy,
    T: ricemath_sampling::Float,
{
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut count = 0;
    let mut failed = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[1] != typ {
            continue;
        }
        let seed: u64 = f[2].parse().expect("seed");
        let a = conv(f[3]);
        let b = if f[4] == "-" { conv("1") } else { conv(f[4]) };
        let o: f64 = f[5].parse().expect("o");
        let scale: f64 = f[6].parse().expect("scale");
        let mut g = rng::SplitMix64::new(seed);
        let got = match f[0] {
            "exponential" => exponential(a, &mut g),
            "weibull" => weibull(a, b, &mut g),
            "gumbel" => gumbel(a, b, &mut g),
            "logistic" => logistic(a, b, &mut g),
            "cauchy" => cauchy(a, b, &mut g),
            "pareto" => pareto(a, b, &mut g),
            other => panic!("unknown function {other}"),
        };
        count += 1;
        match got {
            Ok(y) if (back(y) - o).abs() <= 64.0 * eps * scale => {}
            other => failed.push(format!("{line}: got {other:?}")),
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
    count
}

#[test]
fn fresh_points_f64() {
    assert!(
        fresh(
            "f64",
            f64::EPSILON,
            |s| s.parse::<f64>().expect("f64"),
            |v| v
        ) >= 20
    );
}

#[test]
fn fresh_points_f32() {
    assert!(
        fresh(
            "f32",
            f64::from(f32::EPSILON),
            |s| s.parse::<f32>().expect("f32"),
            f64::from
        ) >= 20
    );
}

#[test]
fn nan_is_invalid_before_any_draw() {
    let mut g = Fixed(0);
    assert!(matches!(
        exponential(f64::NAN, &mut g),
        Err(Error::InvalidInput { name: "rate", .. })
    ));
    assert!(matches!(
        weibull(1.0_f32, f32::NAN, &mut g),
        Err(Error::InvalidInput { name: "scale", .. })
    ));
}

#[test]
fn zero_and_negative_scale_name_the_first_bad_argument() {
    let mut g = Fixed(0);
    assert!(matches!(
        pareto(0.0_f64, -1.0, &mut g),
        Err(Error::InvalidInput { name: "shape", .. })
    ));
    assert!(matches!(
        gumbel(0.0_f64, 0.0, &mut g),
        Err(Error::InvalidInput { name: "scale", .. })
    ));
}

#[test]
fn fixture_variant_parser_reads_seed_and_index() {
    let (_g, i) = rng::seeded("b0/s5/i2");
    assert_eq!(i, 2);
}

#[test]
fn uniform_below_edges() {
    let mut g = rng::SplitMix64::new(7);
    assert!(matches!(
        uniform_below(0, &mut g),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(uniform_below(1, &mut g).expect("n=1"), 0);
    assert!(uniform_below(u64::MAX, &mut g).is_ok());
}

#[test]
fn constant_sources_do_not_loop() {
    for w in [0_u64, u64::MAX] {
        let r = uniform_below(3, &mut Fixed(w));
        assert!(matches!(r, Ok(_) | Err(Error::NoConvergence { .. })));
    }
}

#[test]
fn pareto_tiny_shape_overflows_to_no_value() {
    let mut g = rng::SplitMix64::new(11);
    assert!(matches!(
        pareto(1e-300_f64, 1.0, &mut g),
        Err(Error::NoValue { .. })
    ));
    let mut g = rng::SplitMix64::new(11);
    assert!(matches!(
        pareto(1e-30_f32, 1.0, &mut g),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn choose_sorted_and_shuffle_edges() {
    use ricemath_sampling::subset::choose_sorted;
    use ricemath_sampling::uniform::shuffle;
    let mut g = rng::SplitMix64::new(21);
    choose_sorted(5, &mut [], &mut g).expect("k=0");
    let mut all = [0_u64; 5];
    choose_sorted(5, &mut all, &mut g).expect("k=n");
    assert_eq!(all, [0, 1, 2, 3, 4]);
    let mut big = [0_u64; 6];
    assert!(matches!(
        choose_sorted(5, &mut big, &mut g),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    shuffle::<u8, _>(&mut [], &mut g).expect("empty");
    let mut one = [9_u8];
    shuffle(&mut one, &mut g).expect("one");
    assert_eq!(one, [9]);
}

#[test]
fn alias_edges_and_zero_weight_never_drawn() {
    use ricemath_sampling::alias::{alias_build, alias_sample};
    let (mut t, mut a, mut w) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    assert!(alias_build(&[], &mut [], &mut [], &mut []).is_err());
    assert!(alias_build(&[0, 0, 0], &mut t, &mut a, &mut w).is_err());
    assert!(alias_build(&[u64::MAX, 1, 0], &mut t, &mut a, &mut w).is_err());
    let total = alias_build(&[3, 0, 1], &mut t, &mut a, &mut w).expect("build");
    assert_eq!(total, 4);
    let mut g = rng::SplitMix64::new(5);
    let mut hits = [0_u32; 3];
    for _ in 0..20_000 {
        hits[alias_sample(&t, &a, total, &mut g).expect("sample")] += 1;
    }
    assert_eq!(hits[1], 0);
    assert!(hits[0] > 14_000 && hits[0] < 16_000);
}

#[test]
fn bernoulli_ends() {
    use ricemath_sampling::bernoulli::{bernoulli, bernoulli_ratio};
    let mut g = rng::SplitMix64::new(3);
    for _ in 0..200 {
        assert!(!bernoulli(0.0_f64, &mut g).expect("p=0"));
        assert!(bernoulli(1.0_f64, &mut g).expect("p=1"));
        assert!(bernoulli(1.0_f32, &mut g).expect("p=1 f32"));
    }
    assert!(bernoulli(1.5_f64, &mut g).is_err());
    assert!(bernoulli_ratio(1, 0, &mut g).is_err());
    assert!(bernoulli_ratio(3, 2, &mut g).is_err());
    assert!(bernoulli_ratio(4, 4, &mut g).expect("b/b"));
    assert!(!bernoulli_ratio(0, 4, &mut g).expect("0/b"));
}

#[test]
fn largest_finite_scale_never_gives_infinity() {
    let mut g = rng::SplitMix64::new(13);
    match logistic(0.0_f64, f64::MAX, &mut g) {
        Ok(v) => assert!(v.is_finite()),
        Err(e) => assert!(matches!(e, Error::NoValue { .. })),
    }
}

/// A source that counts the words it gives.
struct Counting(u64);
impl RandomSource for Counting {
    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        0
    }
}

fn names<T: core::fmt::Debug>(r: Result<T, Error>, want: &str, what: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, want, "{what}"),
        other => panic!("{what}: expected InvalidInput {want}, got {other:?}"),
    }
}

#[test]
fn nan_is_invalid_and_draws_no_word_for_every_float_function() {
    use ricemath_sampling::bernoulli::{binomial, geometric, multinomial, poisson};
    use ricemath_sampling::gamma::{beta, chi_squared, dirichlet, fisher_f, gamma, student_t};
    use ricemath_sampling::normal::{normal_between, normal_truncated};
    use ricemath_sampling::subset::reservoir_skip_next;
    use ricemath_sampling::{bernoulli, normal, normal_tail};
    let nan = f64::NAN;
    let mut c = Counting(0);
    names(exponential(nan, &mut c), "rate", "exponential");
    names(weibull(nan, 1.0, &mut c), "shape", "weibull shape");
    names(weibull(1.0, nan, &mut c), "scale", "weibull scale");
    names(gumbel(nan, 1.0, &mut c), "location", "gumbel loc");
    names(gumbel(0.0, nan, &mut c), "scale", "gumbel scale");
    names(logistic(nan, 1.0, &mut c), "location", "logistic loc");
    names(logistic(0.0, nan, &mut c), "scale", "logistic scale");
    names(cauchy(nan, 1.0, &mut c), "location", "cauchy loc");
    names(cauchy(0.0, nan, &mut c), "scale", "cauchy scale");
    names(pareto(nan, 1.0, &mut c), "shape", "pareto shape");
    names(pareto(1.0, nan, &mut c), "scale", "pareto scale");
    names(gamma(nan, 1.0, &mut c), "shape", "gamma shape");
    names(gamma(1.0, nan, &mut c), "scale", "gamma scale");
    names(beta(nan, 1.0, &mut c), "a", "beta a");
    names(beta(1.0, nan, &mut c), "b", "beta b");
    names(
        chi_squared(nan, &mut c),
        "degrees_of_freedom",
        "chi_squared",
    );
    names(student_t(nan, &mut c), "degrees_of_freedom", "student_t");
    names(fisher_f(nan, 1.0, &mut c), "d1", "fisher_f d1");
    names(fisher_f(1.0, nan, &mut c), "d2", "fisher_f d2");
    names(
        dirichlet(&[1.0, nan], &mut [0.0; 2], &mut c),
        "alpha",
        "dirichlet",
    );
    names(normal(nan, 1.0, &mut c), "mean", "normal mean");
    names(normal(0.0, nan, &mut c), "standard_deviation", "normal sd");
    names(normal_tail(nan, &mut c), "a", "normal_tail");
    names(normal_truncated(nan, 1.0, &mut c), "lower", "truncated lo");
    names(normal_truncated(0.0, nan, &mut c), "upper", "truncated hi");
    names(
        normal_between(nan, 1.0, 0.0, 1.0, &mut c),
        "mean",
        "between mean",
    );
    names(
        normal_between(0.0, nan, 0.0, 1.0, &mut c),
        "std_dev",
        "between sd",
    );
    names(poisson(nan, &mut c), "mean", "poisson");
    names(binomial(5, nan, &mut c), "p", "binomial");
    names(bernoulli(nan, &mut c), "p", "bernoulli");
    names(geometric(nan, &mut c), "p", "geometric");
    names(
        multinomial(5, &[1.0, nan], &mut [0; 2], &mut c),
        "weights",
        "multinomial",
    );
    let mut w = f64::NAN;
    names(reservoir_skip_next(3, &mut w, &mut c), "w", "skip_next");
    names(exponential(f32::NAN, &mut c), "rate", "exponential f32");
    names(gamma(f32::NAN, 1.0_f32, &mut c), "shape", "gamma f32");
    names(
        normal(0.0_f32, f32::NAN, &mut c),
        "standard_deviation",
        "normal f32",
    );
    assert_eq!(c.0, 0, "a word was drawn before the check");
}

#[test]
fn rejection_loops_end_on_constant_sources() {
    use ricemath_sampling::gamma::{beta, chi_squared, gamma, student_t};
    use ricemath_sampling::normal::{normal_between, normal_truncated};
    use ricemath_sampling::{normal_tail, standard_normal};
    fn ends<T>(r: Result<T, Error>, what: &str) {
        match r.map(drop) {
            Ok(()) | Err(Error::NoConvergence { .. } | Error::NoValue { .. }) => {}
            Err(e) => panic!("{what}: {e:?}"),
        }
    }
    for w in [0_u64, u64::MAX, 1 << 63, 1] {
        ends(standard_normal::<f64, _>(&mut Fixed(w)), "standard_normal");
        ends(normal_tail(3.0_f64, &mut Fixed(w)), "normal_tail");
        ends(normal_tail(0.0_f64, &mut Fixed(w)), "normal_tail 0");
        ends(normal_truncated(0.5_f64, 9.0, &mut Fixed(w)), "truncated");
        ends(
            normal_truncated(-1.0_f64, 1.0, &mut Fixed(w)),
            "truncated mid",
        );
        ends(
            normal_between(0.0_f64, 1.0, 2.0, 3.0, &mut Fixed(w)),
            "between",
        );
        for shape in [1e-3_f64, 0.5, 1.0, 2.5, 1e6] {
            ends(gamma(shape, 1.0, &mut Fixed(w)), "gamma");
            ends(chi_squared(shape, &mut Fixed(w)), "chi_squared");
            ends(student_t(shape, &mut Fixed(w)), "student_t");
            ends(beta(shape, 2.0, &mut Fixed(w)), "beta");
        }
        ends(gamma(2.5_f32, 1.0, &mut Fixed(w)), "gamma f32");
        ends(standard_normal::<f32, _>(&mut Fixed(w)), "normal f32");
    }
}

#[test]
fn inversion_samplers_are_monotone_in_the_word() {
    fn sorted(name: &str, v: &[f64]) {
        let up = v.windows(2).all(|p| p[0] <= p[1]);
        let down = v.windows(2).all(|p| p[0] >= p[1]);
        assert!(up || down, "{name} is not sorted: {v:?}");
    }
    // The top bit of the word picks the side; on each side the sample is monotone.
    fn run(name: &str, f: impl Fn(u64) -> Result<f64, Error>) {
        let step = (1_u64 << 63) / 201;
        for side in [0_u64, 1 << 63] {
            let v: Vec<f64> = (1..=200_u64)
                .map(|i| f(side + i * step).expect("value"))
                .collect();
            sorted(name, &v);
        }
    }
    run("exponential", |w| exponential(2.0, &mut Fixed(w)));
    run("weibull", |w| weibull(1.5, 2.0, &mut Fixed(w)));
    run("gumbel", |w| gumbel(0.5, 2.0, &mut Fixed(w)));
    run("logistic", |w| logistic(0.5, 2.0, &mut Fixed(w)));
    run("pareto", |w| pareto(2.0, 1.5, &mut Fixed(w)));
    run("cauchy", |w| cauchy(0.0, 1.0, &mut Fixed(w)));
}

#[test]
fn conservation_and_bounds_with_fixed_seeds() {
    use ricemath_sampling::bernoulli::{hypergeometric, multinomial};
    use ricemath_sampling::gamma::dirichlet;
    let mut g = rng::SplitMix64::new(2026);
    let weights = [0.5_f64, 0.0, 2.0, 1.5];
    let alpha = [0.3_f64, 1.0, 4.0];
    for _ in 0..1000 {
        let mut out = [0_u64; 4];
        multinomial(37, &weights, &mut out, &mut g).expect("multinomial");
        assert_eq!(out.iter().sum::<u64>(), 37);
        assert_eq!(out[1], 0, "zero weight drawn");
        let mut p = [0.0_f64; 3];
        dirichlet(&alpha, &mut p, &mut g).expect("dirichlet");
        assert!(p.iter().all(|&x| (0.0..=1.0).contains(&x)));
        assert!((p.iter().sum::<f64>() - 1.0).abs() <= 1e-12, "{p:?}");
        let (pop, succ, draws) = (50_u64, 20_u64, 35_u64);
        let h = hypergeometric(pop, succ, draws, &mut g).expect("hypergeometric");
        let lo = (draws + succ).saturating_sub(pop);
        assert!(h >= lo && h <= draws.min(succ), "h = {h}");
    }
}
