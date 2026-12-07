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
                let n: usize = f[3].parse::<f64>().expect("n") as usize;
                let mut out = vec![conv("0"); n];
                stratified(&mut out, &mut g).map(|()| out[index])
            }
            "latin_hypercube" => {
                let n: usize = f[3].parse::<f64>().expect("n") as usize;
                let dim: usize = f[4].parse::<f64>().expect("dim") as usize;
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
