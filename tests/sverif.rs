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
use ricemath_sampling::{
    beta, chi_squared, gamma, latin_hypercube, normal, normal_tail, standard_normal, stratified,
    student_t, uniform_fine,
};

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
        let a = if f[3] == "-" { conv("1") } else { conv(f[3]) };
        let b = if f[4] == "-" { conv("1") } else { conv(f[4]) };
        let o: f64 = f[5].parse().expect("o");
        let scale: f64 = f[6].parse().expect("scale");
        let index: usize = f[8].parse().expect("index");
        let mut g = rng::SplitMix64::new(seed);
        let got = match f[0] {
            "exponential" => exponential(a, &mut g),
            "weibull" => weibull(a, b, &mut g),
            "gumbel" => gumbel(a, b, &mut g),
            "logistic" => logistic(a, b, &mut g),
            "cauchy" => cauchy(a, b, &mut g),
            "pareto" => pareto(a, b, &mut g),
            "standard_normal" => standard_normal(&mut g),
            "normal" => normal(a, b, &mut g),
            "normal_tail" => normal_tail(a, &mut g),
            "gamma" => gamma(a, b, &mut g),
            "beta" => beta(a, b, &mut g),
            "chi_squared" => chi_squared(a, &mut g),
            "student_t" => student_t(a, &mut g),
            "uniform_fine" => Ok(uniform_fine(&mut g)),
            "stratified" => {
                let n: usize = f[3].parse().expect("n");
                let mut out = vec![conv("0"); n];
                stratified(&mut out, &mut g).map(|()| out[index])
            }
            "latin_hypercube" => {
                let n: usize = f[3].parse().expect("n");
                let dim: usize = f[4].parse().expect("dim");
                let mut out = vec![conv("0"); n * dim];
                latin_hypercube(n, &mut out, &mut vec![0; n], &mut g).map(|()| out[index])
            }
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
        ) >= 100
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
        ) >= 100
    );
}

/// Every function of the tsv has at least 3 rows for each type, and no row is a fixture row.
#[test]
fn fresh_points_cover_functions_and_are_not_fixtures() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let text = std::fs::read_to_string(format!("{dir}/tests/sverif/generated/fresh_points.tsv"))
        .expect("tsv");
    let mut counts = std::collections::BTreeMap::new();
    let mut points = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        *counts.entry((f[0], f[1])).or_insert(0_usize) += 1;
        points.push((f[0], f[1], f[2], f[3], f[4]));
    }
    for fname in [
        "exponential",
        "weibull",
        "gumbel",
        "logistic",
        "cauchy",
        "pareto",
        "standard_normal",
        "normal",
        "normal_tail",
        "gamma",
        "beta",
        "chi_squared",
        "student_t",
        "uniform_fine",
        "stratified",
        "latin_hypercube",
    ] {
        for typ in ["f64", "f32"] {
            let n = counts.get(&(fname, typ)).copied().unwrap_or(0);
            assert!(n >= 3, "{fname} {typ}: {n} rows");
        }
    }
    let round = |typ: &str, v: &str| -> u64 {
        if v == "-" {
            return 0;
        }
        if typ == "f32" {
            u64::from(v.parse::<f32>().expect("f32").to_bits())
        } else {
            v.parse::<f64>().expect("f64").to_bits()
        }
    };
    for (name, typ) in [("values.tsv", "f64"), ("values_f32.tsv", "f32")] {
        let fx = std::fs::read_to_string(format!("{dir}/tests/fixtures/{name}")).expect("fixture");
        for line in fx.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let args: Vec<&str> = if f[2] == "-" {
                vec![]
            } else {
                f[2].split(',').collect()
            };
            for p in points.iter().filter(|p| p.0 == f[0] && p.1 == typ) {
                let same = round(typ, p.3) == args.first().map_or(0, |v| round(typ, v))
                    && round(typ, p.4) == args.get(1).map_or(0, |v| round(typ, v));
                let seed_hit = f[1].contains(&format!("/s{}/", p.2));
                assert!(!(same && seed_hit), "fixture row repeated: {line}");
            }
        }
    }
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

#[test]
fn plan_scope_sentences_match_the_code() {
    // F2: PLAN.md must not list an implemented function as "not in 0.1".
    let root = env!("CARGO_MANIFEST_DIR");
    let plan = std::fs::read_to_string(format!("{root}/PLAN.md")).expect("PLAN.md");
    let mut later = String::new();
    let mut on = false;
    for line in plan.lines() {
        if line.starts_with("Later, not in 0.1") {
            on = true;
        } else if on && line.trim().is_empty() {
            on = false;
        }
        if on {
            later.push_str(line);
            later.push(' ');
        }
    }
    assert!(
        !later.is_empty(),
        "the 'Later, not in 0.1' sentence is missing"
    );
    for word in [
        "Poisson",
        "binomial",
        "hypergeometric",
        "truncated",
        "multivariate normal",
        "Dirichlet",
        "alias table from float",
        "centred",
    ] {
        assert!(
            !later.contains(word),
            "PLAN.md lists implemented '{word}' as not in 0.1"
        );
    }
    for line in plan.lines().filter(|l| l.starts_with("7. ")) {
        assert!(
            !line.contains("are not in 0.1"),
            "item 7 still says not in 0.1"
        );
    }
    for (file, name) in [
        ("bernoulli.rs", "pub fn poisson"),
        ("bernoulli.rs", "pub fn binomial"),
        ("bernoulli.rs", "pub fn hypergeometric"),
        ("normal.rs", "pub fn normal_truncated"),
        ("normal.rs", "pub fn multivariate_normal"),
        ("gamma.rs", "pub fn dirichlet"),
        ("alias.rs", "pub fn alias_build_float"),
        ("stratified.rs", "pub fn latin_hypercube_centered"),
    ] {
        let text = std::fs::read_to_string(format!("{root}/src/{file}")).expect("src");
        assert!(text.contains(name), "{file} lacks {name}");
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

// ---- SVERIF-FIX-R2-3: law tests (D2.16, D4.6 to D4.8, D4.14) and the D4 properties ----

/// Number of draws of each law sample (D2.16).
const LAW_N: usize = 100_000;

/// A source that counts the words it gives (D4.13).
struct Tally(rng::SplitMix64, u64);
impl RandomSource for Tally {
    fn next_u64(&mut self) -> u64 {
        self.1 += 1;
        self.0.next_u64()
    }
}

fn to_f(v: u64) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}

/// Write one sample file for `tools/sverif/fresh_points.py --law`: the head line, then one value
/// per line.
fn write_law(dir: &std::path::Path, name: &str, head: &str, values: &[String]) {
    let mut text = String::with_capacity(values.len() * 24);
    text.push_str(head);
    text.push('\n');
    for v in values {
        text.push_str(v);
        text.push('\n');
    }
    std::fs::write(dir.join(format!("{name}.txt")), text).expect("write sample");
}

fn ks_file(
    dir: &std::path::Path,
    name: &str,
    head: &str,
    seed: u64,
    mut f: impl FnMut(&mut rng::SplitMix64) -> Result<f64, Error>,
) {
    let mut g = rng::SplitMix64::new(seed);
    let v: Vec<String> = (0..LAW_N)
        .map(|_| format!("{:e}", f(&mut g).expect(name)))
        .collect();
    write_law(dir, name, &format!("ks {head}"), &v);
}

fn chisq_file(
    dir: &std::path::Path,
    name: &str,
    head: &str,
    seed: u64,
    mut f: impl FnMut(&mut rng::SplitMix64) -> Result<u64, Error>,
) {
    let mut g = rng::SplitMix64::new(seed);
    let v: Vec<String> = (0..LAW_N)
        .map(|_| f(&mut g).expect(name).to_string())
        .collect();
    write_law(dir, name, head, &v);
}

/// Rank of a permutation of 0..n (Lehmer code).
fn perm_rank(p: &[u8]) -> u64 {
    let mut r = 0_u64;
    for (i, &a) in p.iter().enumerate() {
        let smaller = p.iter().skip(i + 1).filter(|&&b| b < a).count();
        r = r * (p.len() - i) as u64 + smaller as u64;
    }
    r
}

/// Rank of a k-subset of 0..n among all k-subsets in mask order; also the number of subsets.
fn subset_rank(n: u32, k: u32, members: impl Iterator<Item = u64>) -> (u64, usize) {
    let mask: u64 = members.map(|m| 1_u64 << m).sum();
    let all: Vec<u64> = (0..1_u64 << n).filter(|m| m.count_ones() == k).collect();
    let r = all.iter().position(|&m| m == mask).expect("subset");
    (r as u64, all.len())
}

fn uniform_weights(n: usize) -> String {
    let mut s = String::from("chisqw");
    for _ in 0..n {
        s.push_str(" 1");
    }
    s
}

/// Write every law sample to a temporary folder and check it with scipy at level 1e-3.
/// Skipped (returns) when python3 with scipy, numpy and mpmath is not installed: the gate needs
/// only the Python standard library.
#[test]
fn law_tests_ks_and_chi_squared_with_scipy() {
    let probe = std::process::Command::new("python3")
        .args(["-c", "import scipy, numpy, mpmath"])
        .output();
    if !probe.is_ok_and(|o| o.status.success()) {
        return;
    }
    let dir = std::env::temp_dir().join(format!("sverif-law-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary folder");
    continuous_law_files(&dir);
    discrete_law_files(&dir);
    let out = std::process::Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/sverif/fresh_points.py"
        ))
        .arg("--law")
        .arg(&dir)
        .output()
        .expect("run fresh_points.py");
    std::fs::remove_dir_all(&dir).expect("remove temporary folder");
    let report = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "law test failed:\n{report}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        report.lines().count(),
        38,
        "sample files checked:\n{report}"
    );
}

/// Continuous samplers (D2.16, D4.3, D4.4, D4.14): kstest against the scipy cdf.
fn continuous_law_files(dir: &std::path::Path) {
    use ricemath_sampling::bernoulli::poisson;
    use ricemath_sampling::gamma::fisher_f;
    use ricemath_sampling::normal::{normal_between, normal_truncated};
    ks_file(dir, "exponential", "expon scale=0.5", 7001, |g| {
        exponential(2.0, g)
    });
    ks_file(dir, "weibull", "weibull_min 1.5 scale=2", 7002, |g| {
        weibull(1.5, 2.0, g)
    });
    ks_file(dir, "gumbel", "gumbel_r loc=0.5 scale=2", 7003, |g| {
        gumbel(0.5, 2.0, g)
    });
    ks_file(dir, "logistic", "logistic loc=0.5 scale=2", 7004, |g| {
        logistic(0.5, 2.0, g)
    });
    ks_file(dir, "cauchy", "cauchy loc=-1 scale=3", 7005, |g| {
        cauchy(-1.0, 3.0, g)
    });
    ks_file(dir, "pareto", "pareto 2.5 scale=1.5", 7006, |g| {
        pareto(2.5, 1.5, g)
    });
    ks_file(dir, "standard_normal", "norm", 7007, standard_normal);
    ks_file(dir, "normal", "norm loc=0.5 scale=2", 7008, |g| {
        normal(0.5, 2.0, g)
    });
    ks_file(dir, "normal_tail", "truncnorm 1.5 inf", 7009, |g| {
        normal_tail(1.5, g)
    });
    ks_file(dir, "normal_truncated", "truncnorm -1 2", 7010, |g| {
        normal_truncated(-1.0, 2.0, g)
    });
    ks_file(
        dir,
        "normal_between",
        "truncnorm -0.5 1.5 loc=10 scale=2",
        7011,
        |g| normal_between(10.0, 2.0, 9.0, 13.0, g),
    );
    ks_file(dir, "gamma_small", "gamma 0.35 scale=4", 7012, |g| {
        gamma(0.35, 4.0, g)
    });
    ks_file(dir, "gamma", "gamma 2.25 scale=1.5", 7013, |g| {
        gamma(2.25, 1.5, g)
    });
    ks_file(dir, "beta", "beta 1.5 2.5", 7014, |g| beta(1.5, 2.5, g));
    ks_file(dir, "chi_squared", "chi2 7", 7015, |g| chi_squared(7.0, g));
    ks_file(dir, "student_t", "t 4", 7016, |g| student_t(4.0, g));
    ks_file(dir, "fisher_f", "f 5 8", 7017, |g| fisher_f(5.0, 8.0, g));
    ks_file(dir, "uniform_fine", "uniform", 7018, |g| {
        Ok(uniform_fine(g))
    });
    ks_file(dir, "exponential_f32", "expon scale=0.5", 7019, |g| {
        exponential(2.0_f32, g).map(f64::from)
    });
    ks_file(dir, "standard_normal_f32", "norm", 7020, |g| {
        standard_normal::<f32, _>(g).map(f64::from)
    });
    ks_file(dir, "gamma_f32", "gamma 2.25 scale=1.5", 7021, |g| {
        gamma(2.25_f32, 1.5, g).map(f64::from)
    });
    // D4.3 in law: weibull(k = 1, s) is exponential(1 / s). D4.4: chi_squared(k) is gamma(k/2, 2).
    ks_file(dir, "d4_3_weibull_k1", "expon scale=2", 7022, |g| {
        weibull(1.0, 2.0, g)
    });
    ks_file(
        dir,
        "d4_4_chi_squared_gamma",
        "gamma 3.5 scale=2",
        7023,
        |g| chi_squared(7.0, g),
    );
    // D4.14: limits at a large parameter.
    ks_file(dir, "d4_14_student_t_large", "norm", 7024, |g| {
        student_t(1e6, g)
    });
    ks_file(
        dir,
        "d4_14_poisson_large",
        "norm loc=1e7 scale=3162.2776601683795",
        7025,
        |g| poisson(1e7_f64, g).map(to_f),
    );
}

/// Discrete samplers (D2.16, D4.6 to D4.8): chisquare against the scipy pmf or the weights.
fn discrete_law_files(dir: &std::path::Path) {
    use ricemath_sampling::alias::{alias_build, alias_sample};
    use ricemath_sampling::bernoulli::{
        bernoulli, bernoulli_ratio, binomial, geometric, hypergeometric, poisson,
    };
    use ricemath_sampling::subset::{choose_sorted, reservoir_offer};
    use ricemath_sampling::uniform::shuffle;
    chisq_file(dir, "poisson", "chisq poisson 3.5", 7101, |g| {
        poisson(3.5_f64, g)
    });
    chisq_file(dir, "poisson_40", "chisq poisson 40", 7102, |g| {
        poisson(40.0_f64, g)
    });
    chisq_file(dir, "binomial", "chisq binom 12 0.3", 7103, |g| {
        binomial(12, 0.3_f64, g)
    });
    chisq_file(dir, "binomial_200", "chisq binom 200 0.6", 7104, |g| {
        binomial(200, 0.6_f64, g)
    });
    chisq_file(dir, "geometric", "chisq geom 0.2 loc=-1", 7105, |g| {
        geometric(0.2_f64, g)
    });
    chisq_file(
        dir,
        "hypergeometric",
        "chisq hypergeom 50 20 35",
        7106,
        |g| hypergeometric(50, 20, 35, g),
    );
    chisq_file(dir, "bernoulli", "chisqw 0.7 0.3", 7107, |g| {
        bernoulli(0.3_f64, g).map(u64::from)
    });
    chisq_file(dir, "bernoulli_ratio", "chisqw 4 3", 7108, |g| {
        bernoulli_ratio(3, 7, g).map(u64::from)
    });
    chisq_file(dir, "uniform_below", &uniform_weights(7), 7109, |g| {
        uniform_below(7, g)
    });
    // D4.6: alias frequencies match weight / sum; a zero weight is never drawn.
    let weights = [3_u64, 0, 1, 6, 2];
    let (mut t, mut a, mut w) = ([0_u64; 5], [0_u32; 5], [0_u32; 5]);
    let total = alias_build(&weights, &mut t, &mut a, &mut w).expect("build");
    assert_eq!(total, weights.iter().sum::<u64>(), "table total");
    chisq_file(dir, "d4_6_alias", "chisqw 3 0 1 6 2", 7110, |g| {
        let i = alias_sample(&t, &a, total, g)?;
        assert_ne!(i, 1, "zero weight drawn");
        Ok(i as u64)
    });
    // D4.7: shuffle gives a permutation; all 120 permutations of 5 are equally likely.
    chisq_file(dir, "d4_7_shuffle", &uniform_weights(120), 7111, |g| {
        let mut p = [0_u8, 1, 2, 3, 4];
        shuffle(&mut p, g)?;
        let mut s = p;
        s.sort_unstable();
        assert_eq!(s, [0, 1, 2, 3, 4], "not a permutation");
        Ok(perm_rank(&p))
    });
    // D4.8: choose_sorted gives every 3-subset of 6 with the same probability.
    chisq_file(dir, "d4_8_choose_sorted", &uniform_weights(20), 7112, |g| {
        let mut out = [0_u64; 3];
        choose_sorted(6, &mut out, g)?;
        assert!(out.windows(2).all(|p| p[0] < p[1]) && out[2] < 6, "{out:?}");
        Ok(subset_rank(6, 3, out.iter().copied()).0)
    });
    // D4.8: reservoir_offer over a stream of 8 keeps each 3-subset with the same probability.
    chisq_file(dir, "d4_8_reservoir", &uniform_weights(56), 7113, |g| {
        let (mut items, mut seen) = ([0_u64; 3], 0_u64);
        for item in 0..8 {
            reservoir_offer(&mut items, &mut seen, item, g)?;
        }
        Ok(subset_rank(8, 3, items.iter().copied()).0)
    });
}

/// A source whose first word is `side`, then the words of a `SplitMix64` (D4.2).
struct Side(Option<u64>, rng::SplitMix64);
impl RandomSource for Side {
    fn next_u64(&mut self) -> u64 {
        self.0.take().unwrap_or_else(|| self.1.next_u64())
    }
}

/// D4.2: logistic and cauchy with the side bit flipped (same later words) mirror about the
/// location.
#[test]
fn d4_2_side_bit_mirrors_logistic_and_cauchy() {
    let side = |w: u64, seed: u64| Side(Some(w), rng::SplitMix64::new(seed));
    for seed in 1..1000_u64 {
        let (lo, hi) = (seed, seed | 1 << 63);
        for (loc, s) in [(0.5_f64, 2.0_f64), (-40.0, 0.125)] {
            let w = seed;
            let pairs = [
                (
                    logistic(loc, s, &mut side(lo, seed)),
                    logistic(loc, s, &mut side(hi, seed)),
                ),
                (
                    cauchy(loc, s, &mut side(lo, seed)),
                    cauchy(loc, s, &mut side(hi, seed)),
                ),
            ];
            for (x, y) in pairs {
                let (x, y) = (x.expect("x") - loc, y.expect("y") - loc);
                let tol = 4.0 * f64::EPSILON * (x.abs() + loc.abs());
                assert!((x + y).abs() <= tol, "w = {w}: {x} vs {y}");
            }
        }
    }
}

/// D4.3: `normal(m, s) = m + s * standard_normal` and `exponential(r) = exponential(1) / r` for the
/// same words, within a few ulp.
#[test]
fn d4_3_identities_on_the_same_words() {
    for seed in 0..2000_u64 {
        let z: f64 = standard_normal(&mut rng::SplitMix64::new(seed)).expect("z");
        let (m, s) = (1.25_f64, 3.5_f64);
        let y = normal(m, s, &mut rng::SplitMix64::new(seed)).expect("normal");
        assert!((y - (m + s * z)).abs() <= 4.0 * f64::EPSILON * (m.abs() + (s * z).abs()));
        let e1: f64 = exponential(1.0, &mut rng::SplitMix64::new(seed)).expect("e1");
        let er = exponential(2.5, &mut rng::SplitMix64::new(seed)).expect("er");
        assert!(
            (er - e1 / 2.5).abs() <= 4.0 * f64::EPSILON * er.abs(),
            "{er} vs {e1}"
        );
    }
}

/// Mean and variance of 1e6 draws.
fn moments(seed: u64, mut f: impl FnMut(&mut rng::SplitMix64) -> f64) -> (f64, f64, f64) {
    let mut g = rng::SplitMix64::new(seed);
    let v: Vec<f64> = (0..1_000_000).map(|_| f(&mut g)).collect();
    let n = 1e6;
    let mean = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
    let m4 = v.iter().map(|x| (x - mean).powi(4)).sum::<f64>() / n;
    (mean, var, m4)
}

/// D4.4: means and variances within 5 standard errors (1e6 draws).
#[test]
fn d4_4_family_moments() {
    use ricemath_sampling::gamma::fisher_f;
    let n = 1e6_f64;
    let (m, v, m4) = moments(8001, |g| student_t(10.0, g).expect("t"));
    assert!(m.abs() <= 5.0 * (v / n).sqrt(), "t mean {m}");
    let want = 10.0 / 8.0;
    assert!(
        (v - want).abs() <= 5.0 * ((m4 - v * v) / n).sqrt(),
        "t var {v}"
    );
    let (m, v, _) = moments(8002, |g| beta(1.5, 2.5, g).expect("beta"));
    assert!(
        (m - 1.5 / 4.0).abs() <= 5.0 * (v / n).sqrt(),
        "beta mean {m}"
    );
    let (m, v, _) = moments(8003, |g| fisher_f(5.0, 12.0, g).expect("f"));
    assert!(
        (m - 12.0 / 10.0).abs() <= 5.0 * (v / n).sqrt(),
        "f mean {m}"
    );
    let (m, v, _) = moments(8004, |g| pareto(3.5, 2.0, g).expect("pareto"));
    assert!(
        (m - 3.5 * 2.0 / 2.5).abs() <= 5.0 * (v / n).sqrt(),
        "pareto mean {m}"
    );
    let (m, v, _) = moments(8005, |g| chi_squared(7.0, g).expect("chi2"));
    assert!((m - 7.0).abs() <= 5.0 * (v / n).sqrt(), "chi2 mean {m}");
    assert!((v - 14.0).abs() <= 0.1, "chi2 var {v}");
}

/// D4.9: weighted reservoir inclusion grows with the weight; equal weights give a uniform subset.
#[test]
fn d4_9_weighted_reservoir_frequencies() {
    use ricemath_sampling::weighted_reservoir_offer;
    let mut g = rng::SplitMix64::new(9001);
    let mut hits = [0_u32; 5];
    let mut subsets = [0_u32; 10];
    for _ in 0..10_000 {
        let (mut items, mut keys, mut len) = ([0_u64; 2], [0.0_f64; 2], 0_usize);
        for (item, w) in [1.0_f64, 2.0, 3.0, 4.0, 5.0].into_iter().enumerate() {
            weighted_reservoir_offer(&mut items, &mut keys, &mut len, item as u64, w, &mut g)
                .expect("offer");
        }
        for &i in &items {
            hits[usize::try_from(i).expect("index")] += 1;
        }
        let (mut items, mut keys, mut len) = ([0_u64; 2], [0.0_f64; 2], 0_usize);
        for item in 0..5 {
            weighted_reservoir_offer(&mut items, &mut keys, &mut len, item, 1.0, &mut g)
                .expect("offer");
        }
        let r = subset_rank(5, 2, items.iter().copied()).0;
        subsets[usize::try_from(r).expect("rank")] += 1;
    }
    assert!(hits.windows(2).all(|p| p[0] < p[1]), "{hits:?}");
    // 1000 expected per subset; 5 standard errors is about 150.
    assert!(
        subsets.iter().all(|&c| (850..=1150).contains(&c)),
        "{subsets:?}"
    );
}

/// Stratum `j` of `n` with `j / n <= x`, the largest such `j` (no float to integer cast).
fn bucket(x: f64, n: u32) -> usize {
    (1..n).filter(|&j| f64::from(j) / f64::from(n) <= x).count()
}

/// D4.10: one point per stratum, one per stratum in each dimension, all in [0, 1).
#[test]
fn d4_10_strata_buckets() {
    let mut g = rng::SplitMix64::new(10_001);
    for _ in 0..200 {
        let mut out = [0.0_f64; 8];
        stratified(&mut out, &mut g).expect("stratified");
        let mut buckets = [0_u32; 8];
        for x in out {
            assert!((0.0..1.0).contains(&x), "{x}");
            buckets[bucket(x, 8)] += 1;
        }
        assert_eq!(buckets, [1; 8]);
        let (n, dim) = (6_usize, 3_usize);
        let mut lh = vec![0.0_f64; n * dim];
        latin_hypercube(n, &mut lh, &mut vec![0; n], &mut g).expect("lhs");
        for d in 0..dim {
            let mut b = [0_u32; 6];
            for i in 0..n {
                let x = lh[i * dim + d];
                assert!((0.0..1.0).contains(&x), "{x}");
                b[bucket(x, 6)] += 1;
            }
            assert_eq!(b, [1; 6], "dimension {d}");
        }
    }
}

/// D4.11: `bernoulli`, `bernoulli_ratio` and `geometric` frequencies within 5 standard errors.
#[test]
fn d4_11_bernoulli_frequencies() {
    use ricemath_sampling::bernoulli::{bernoulli, bernoulli_ratio, geometric};
    let mut g = rng::SplitMix64::new(11_001);
    let n = 200_000_u32;
    let nf = f64::from(n);
    let (mut b, mut r, mut sum) = (0_u32, 0_u32, 0.0_f64);
    for _ in 0..n {
        b += u32::from(bernoulli(0.3_f64, &mut g).expect("b"));
        r += u32::from(bernoulli_ratio(3, 7, &mut g).expect("r"));
        sum += to_f(geometric(0.2_f64, &mut g).expect("geometric"));
    }
    let se = |p: f64| 5.0 * (p * (1.0 - p) / nf).sqrt();
    assert!((f64::from(b) / nf - 0.3).abs() <= se(0.3), "bernoulli {b}");
    assert!(
        (f64::from(r) / nf - 3.0 / 7.0).abs() <= se(3.0 / 7.0),
        "ratio {r}"
    );
    let (mean, var) = (0.8 / 0.2, 0.8 / 0.04);
    assert!(
        (sum / nf - mean).abs() <= 5.0 * (var / nf).sqrt(),
        "geometric {sum}"
    );
}

/// D4.12: L L^T = A, the multivariate normal covariance, the sphere and ball norms.
#[test]
fn d4_12_matrices_and_norms() {
    use ricemath_sampling::normal::{cholesky_lower, multivariate_normal, unit_ball, unit_sphere};
    let cov = [4.0_f64, 1.2, -0.6, 1.2, 2.25, 0.3, -0.6, 0.3, 1.0];
    let mut l = [0.0_f64; 9];
    cholesky_lower(&cov, 3, &mut l).expect("cholesky");
    for i in 0..3 {
        for j in 0..3 {
            let s: f64 = (0..3).map(|k| l[i * 3 + k] * l[j * 3 + k]).sum();
            assert!((s - cov[i * 3 + j]).abs() <= 1e-14 * 4.0, "({i},{j}) {s}");
        }
    }
    let mut g = rng::SplitMix64::new(12_001);
    let mean = [1.0_f64, -2.0, 0.5];
    let mut acc = [0.0_f64; 9];
    let n = 100_000_u32;
    for _ in 0..n {
        let mut x = [0.0_f64; 3];
        multivariate_normal(&mean, &l, &mut x, &mut g).expect("mvn");
        for i in 0..3 {
            for j in 0..3 {
                acc[i * 3 + j] += (x[i] - mean[i]) * (x[j] - mean[j]);
            }
        }
    }
    for (i, (s, c)) in acc.iter().zip(cov).enumerate() {
        let est = s / f64::from(n);
        // Standard error of a covariance entry: sqrt((A_ii A_jj + A_ij^2) / n); 5 of them.
        let (r, k) = (i / 3, i % 3);
        let se = ((cov[r * 4] * cov[k * 4] + c * c) / f64::from(n)).sqrt();
        assert!((est - c).abs() <= 5.0 * se, "cov[{i}] = {est}");
    }
    for _ in 0..10_000 {
        let mut s = [0.0_f64; 3];
        unit_sphere(&mut s, &mut g).expect("sphere");
        let norm = s.iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!((norm - 1.0).abs() <= 4.0 * f64::EPSILON, "{norm}");
        let mut b = [0.0_f64; 3];
        unit_ball(&mut b, &mut g).expect("ball");
        assert!(b.iter().map(|x| x * x).sum::<f64>().sqrt() <= 1.0, "{b:?}");
    }
}

/// D4.13: the same words give the same sample; an inversion sampler takes one word.
#[test]
fn d4_13_determinism_and_word_counts() {
    type Draw = fn(&mut Tally) -> Result<f64, Error>;
    let one: [(&str, Draw); 6] = [
        ("exponential", |g| exponential(2.0, g)),
        ("weibull", |g| weibull(1.5, 2.0, g)),
        ("gumbel", |g| gumbel(0.5, 2.0, g)),
        ("logistic", |g| logistic(0.5, 2.0, g)),
        ("cauchy", |g| cauchy(0.0, 1.0, g)),
        ("pareto", |g| pareto(2.0, 1.5, g)),
    ];
    let more: [(&str, Draw); 4] = [
        ("standard_normal", |g| standard_normal(g)),
        ("gamma", |g| gamma(2.25, 1.5, g)),
        ("beta", |g| beta(1.5, 2.5, g)),
        ("student_t", |g| student_t(4.0, g)),
    ];
    for seed in 0..500_u64 {
        for (name, f) in one.iter().chain(more.iter()) {
            let mut a = Tally(rng::SplitMix64::new(seed), 0);
            let mut b = Tally(rng::SplitMix64::new(seed), 0);
            let (x, y) = (f(&mut a).expect(name), f(&mut b).expect(name));
            assert_eq!(x.to_bits(), y.to_bits(), "{name} seed {seed}");
            assert_eq!(a.1, b.1, "{name} seed {seed}: word counts differ");
            assert!(a.1 >= 1, "{name}: no word drawn");
        }
        // Stub doc of inversion: one side word, then the words of one uniform_fine.
        let mut u = rng::SplitMix64::new(seed);
        u.next_u64();
        let mut u = Tally(u, 0);
        let _: f64 = uniform_fine(&mut u);
        for (name, f) in &one {
            let mut a = Tally(rng::SplitMix64::new(seed), 0);
            f(&mut a).expect(name);
            assert_eq!(
                a.1,
                1 + u.1,
                "{name} seed {seed}: side word + uniform_fine words"
            );
        }
    }
}
