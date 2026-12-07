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

/// Functions whose rows hold an exact result (scale 0), checked by `fresh_exact_points`.
const EXACT: [&str; 11] = [
    "uniform_open",
    "uniform_below",
    "shuffle",
    "bernoulli",
    "bernoulli_ratio",
    "geometric",
    "alias_build",
    "alias_sample",
    "choose_sorted",
    "reservoir_offer",
    "weighted_reservoir_offer",
];

fn list(v: &str) -> Vec<u64> {
    if v == "-" {
        return vec![];
    }
    v.split(';').map(|x| x.parse().expect("integer")).collect()
}

fn join<V: ToString>(v: &[V]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(";")
}

/// The exact result of one row of a function with a float type, as the text of the tsv.
fn exact_float<T>(f: &[&str], conv: impl Fn(&str) -> T, back: impl Fn(T) -> f64) -> String
where
    T: Copy + ricemath_sampling::Float,
{
    use ricemath_sampling::bernoulli::{bernoulli, geometric};
    use ricemath_sampling::uniform::uniform_open;
    use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
    let mut g = rng::SplitMix64::new(f[2].parse().expect("seed"));
    match f[0] {
        "uniform_open" => {
            let o: f64 = f[5].parse().expect("o");
            let y = back(uniform_open::<T>(g.next_u64()));
            if y.to_bits() == o.to_bits() {
                f[5].to_string()
            } else {
                format!("{y:e}")
            }
        }
        "bernoulli" => u8::from(bernoulli(conv(f[3]), &mut g).expect("bernoulli")).to_string(),
        "geometric" => geometric(conv(f[3]), &mut g)
            .expect("geometric")
            .to_string(),
        "weighted_reservoir_offer" => {
            let k: usize = f[4].parse().expect("k");
            let mut items = vec![0_u64; k];
            let mut keys = vec![conv("0"); k];
            let mut len = 0;
            for (item, w) in (0_u64..).zip(f[3].split(';')) {
                weighted_reservoir_offer(&mut items, &mut keys, &mut len, item, conv(w), &mut g)
                    .expect("offer");
            }
            join(&items[..len])
        }
        other => panic!("not a float exact function: {other}"),
    }
}

/// The exact result of one row of an integer-only function, as the text of the tsv.
fn exact_int(f: &[&str]) -> String {
    use ricemath_sampling::alias::{alias_build, alias_sample};
    use ricemath_sampling::bernoulli::bernoulli_ratio;
    use ricemath_sampling::subset::{choose_sorted, reservoir_offer};
    use ricemath_sampling::uniform::shuffle;
    let mut g = rng::SplitMix64::new(f[2].parse().expect("seed"));
    let a = list(f[3]);
    let b = list(f[4]);
    let table = |w: &[u64]| {
        let n = w.len();
        let (mut t, mut al, mut work) = (vec![0_u64; n], vec![0_u32; n], vec![0_u32; n]);
        let total = alias_build(w, &mut t, &mut al, &mut work).expect("alias_build");
        (total, t, al)
    };
    match f[0] {
        "uniform_below" => uniform_below(a[0], &mut g).expect("below").to_string(),
        "shuffle" => {
            let mut items: Vec<u64> = (0..a[0]).collect();
            shuffle(&mut items, &mut g).expect("shuffle");
            join(&items)
        }
        "bernoulli_ratio" => {
            u8::from(bernoulli_ratio(a[0], b[0], &mut g).expect("ratio")).to_string()
        }
        "choose_sorted" => {
            let mut out = vec![0_u64; usize::try_from(b[0]).expect("k")];
            choose_sorted(a[0], &mut out, &mut g).expect("choose");
            join(&out)
        }
        "reservoir_offer" => {
            let mut items = vec![0_u64; usize::try_from(b[0]).expect("k")];
            let mut seen = 0;
            for item in 0..a[0] {
                reservoir_offer(&mut items, &mut seen, item, &mut g).expect("offer");
            }
            join(&items[..usize::try_from(a[0].min(b[0])).expect("len")])
        }
        "alias_build" => {
            let (total, t, al) = table(&a);
            let mut all = vec![total];
            all.extend(t);
            all.extend(al.iter().map(|&x| u64::from(x)));
            join(&all)
        }
        "alias_sample" => {
            let (total, t, al) = table(&a);
            alias_sample(&t, &al, total, &mut g)
                .expect("sample")
                .to_string()
        }
        other => panic!("not an integer exact function: {other}"),
    }
}

/// Every exact row (the functions of `EXACT`) equals the crate result.
#[test]
fn fresh_exact_points() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let (mut count, mut failed) = (0, Vec::new());
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if !EXACT.contains(&f[0]) {
            continue;
        }
        let got = match f[1] {
            "f64" => exact_float(&f, |s| s.parse::<f64>().expect("f64"), |v| v),
            "f32" => exact_float(&f, |s| s.parse::<f32>().expect("f32"), f64::from),
            "int" => exact_int(&f),
            other => panic!("unknown type {other}"),
        };
        count += 1;
        if got != f[5] {
            failed.push(format!("{line}: got {got}"));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
    assert!(count >= 100, "{count} exact rows");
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
        if f[1] != typ || EXACT.contains(&f[0]) {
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

/// The integer-only functions have 3 rows each (type `int`), each ziggurat branch has 3
/// `standard_normal` rows per type (D2.6), and no exact row repeats an `integers.tsv` row.
#[test]
fn fresh_points_cover_exact_functions_and_branches() {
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
    // Integer-only functions have no float type: their rows have type `int`.
    for fname in [
        "uniform_below",
        "shuffle",
        "bernoulli_ratio",
        "alias_build",
        "alias_sample",
        "choose_sorted",
        "reservoir_offer",
    ] {
        let n = counts.get(&(fname, "int")).copied().unwrap_or(0);
        assert!(n >= 3, "{fname} int: {n} rows");
    }
    // D2.6: each ziggurat branch of the first word has 3 standard_normal rows per type.
    for typ in ["f64", "f32"] {
        for branch in ["rect", "wedge", "tail"] {
            let n = text
                .lines()
                .filter(|l| l.starts_with("standard_normal\t"))
                .filter(|l| {
                    let f: Vec<&str> = l.split('\t').collect();
                    f[1] == typ && f.get(9) == Some(&branch)
                })
                .count();
            assert!(n >= 3, "standard_normal {typ} {branch}: {n} rows");
        }
    }
    // Exact rows: no row repeats an integers.tsv row (same function, seed and arguments).
    let ints = std::fs::read_to_string(format!("{dir}/tests/fixtures/integers.tsv"))
        .expect("integers.tsv");
    for line in ints.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let fargs = f[2].replace(',', ";");
        for p in points.iter().filter(|p| p.0 == f[0]) {
            let seed_hit =
                f[1].contains(&format!("/s{}/", p.2)) || f[1].ends_with(&format!("/s{}", p.2));
            let pargs = if p.4 == "-" {
                p.3.to_string()
            } else {
                format!("{};{}", p.3, p.4)
            };
            assert!(
                !(seed_hit && pargs == fargs),
                "fixture row repeated: {line}"
            );
        }
    }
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
        "uniform_open",
        "bernoulli",
        "geometric",
        "weighted_reservoir_offer",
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

// ---------------------------------------------------------------------------------------------
// SVERIF fix R2-2 (finding F1): infinity, subnormal and range end tests (D3.2, D3.4, D3.5,
// D3.8 to D3.10, D3.16 to D3.20).
// ---------------------------------------------------------------------------------------------

/// A source that gives 0, then `u64::MAX`, then 0, and so on.
struct Alternating(bool);
impl RandomSource for Alternating {
    fn next_u64(&mut self) -> u64 {
        self.0 = !self.0;
        if self.0 { 0 } else { u64::MAX }
    }
}

/// Ok must hold a finite value; an error must be `NoValue`, `InvalidInput` or `NoConvergence`.
fn sane<T: ricemath_sampling::Float + core::fmt::Debug>(r: Result<T, Error>, what: &str) {
    match r {
        Ok(v) => assert!(v.is_finite(), "{what}: Ok({v:?}) is not finite"),
        Err(Error::NoValue { .. } | Error::InvalidInput { .. } | Error::NoConvergence { .. }) => {}
        Err(e) => panic!("{what}: {e:?}"),
    }
}

/// The value is accepted: Ok (finite) or `NoValue`, never `InvalidInput`.
fn accepted<T: ricemath_sampling::Float + core::fmt::Debug>(r: Result<T, Error>, what: &str) {
    match r {
        Ok(v) => assert!(v.is_finite(), "{what}: Ok({v:?}) is not finite"),
        Err(Error::NoValue { .. } | Error::NoConvergence { .. }) => {}
        Err(e) => panic!("{what}: expected accepted, got {e:?}"),
    }
}

macro_rules! infinity_checks {
    ($t:ty) => {{
        use ricemath_sampling::alias::alias_weights_from_float;
        use ricemath_sampling::bernoulli;
        use ricemath_sampling::bernoulli::{binomial, geometric, multinomial, poisson};
        use ricemath_sampling::gamma::{dirichlet, fisher_f};
        use ricemath_sampling::normal::{
            cholesky_lower, multivariate_normal, normal_between, normal_truncated,
        };
        use ricemath_sampling::subset::reservoir_skip_next;
        use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
        let one: $t = 1.0;
        let zero: $t = 0.0;
        let mut c = Counting(0);
        for x in [<$t>::INFINITY, <$t>::NEG_INFINITY] {
            let t = stringify!($t);
            names(exponential(x, &mut c), "rate", t);
            names(weibull(x, one, &mut c), "shape", t);
            names(weibull(one, x, &mut c), "scale", t);
            names(gumbel(x, one, &mut c), "location", t);
            names(gumbel(zero, x, &mut c), "scale", t);
            names(logistic(x, one, &mut c), "location", t);
            names(logistic(zero, x, &mut c), "scale", t);
            names(cauchy(x, one, &mut c), "location", t);
            names(cauchy(zero, x, &mut c), "scale", t);
            names(pareto(x, one, &mut c), "shape", t);
            names(pareto(one, x, &mut c), "scale", t);
            names(gamma(x, one, &mut c), "shape", t);
            names(gamma(one, x, &mut c), "scale", t);
            names(beta(x, one, &mut c), "a", t);
            names(beta(one, x, &mut c), "b", t);
            names(chi_squared(x, &mut c), "degrees_of_freedom", t);
            names(student_t(x, &mut c), "degrees_of_freedom", t);
            names(fisher_f(x, one, &mut c), "d1", t);
            names(fisher_f(one, x, &mut c), "d2", t);
            names(dirichlet(&[one, x], &mut [zero; 2], &mut c), "alpha", t);
            names(normal(x, one, &mut c), "mean", t);
            names(normal(zero, x, &mut c), "standard_deviation", t);
            names(normal_tail(x, &mut c), "a", t);
            names(normal_between(x, one, zero, one, &mut c), "mean", t);
            names(normal_between(zero, x, zero, one, &mut c), "std_dev", t);
            names(poisson(x, &mut c), "mean", t);
            names(binomial(5, x, &mut c), "p", t);
            names(bernoulli(x, &mut c), "p", t);
            names(geometric(x, &mut c), "p", t);
            names(multinomial(5, &[one, x], &mut [0; 2], &mut c), "weights", t);
            let mut w = x;
            names(reservoir_skip_next(3, &mut w, &mut c), "w", t);
            names(
                weighted_reservoir_offer(&mut [0; 2], &mut [zero; 2], &mut 0, 7, x, &mut c),
                "weight",
                t,
            );
            names(
                alias_weights_from_float(&[one, x], &mut [0; 2]),
                "weights",
                t,
            );
            names(
                cholesky_lower(&[one, zero, zero, x], 2, &mut [zero; 4]),
                "covariance",
                t,
            );
            names(
                multivariate_normal(&[zero, x], &[one, zero, zero, one], &mut [zero; 2], &mut c),
                "mean",
                t,
            );
        }
        assert_eq!(c.0, 0, "a word was drawn before an infinity check");
        // normal_truncated and normal_between: the range_note allows infinite ends.
        let inf = <$t>::INFINITY;
        let mut g = rng::SplitMix64::new(77);
        for (lo, hi) in [(-inf, inf), (-inf, -one), (one, inf), (zero, inf)] {
            let v = normal_truncated(lo, hi, &mut g).expect("infinite end allowed");
            assert!(v.is_finite() && v >= lo && v <= hi, "{lo} {hi}: {v}");
            let v = normal_between(zero, one, lo, hi, &mut g).expect("infinite end allowed");
            assert!(v.is_finite() && v >= lo && v <= hi, "{lo} {hi}: {v}");
        }
        names(normal_truncated(inf, inf, &mut g), "upper", "inf, inf");
        names(normal_truncated(-inf, -inf, &mut g), "upper", "-inf, -inf");
    }};
}

#[test]
fn infinite_inputs_name_the_argument_or_are_accepted() {
    infinity_checks!(f64);
    infinity_checks!(f32);
}

macro_rules! subnormal_checks {
    ($t:ty, $small:expr, $large:expr) => {{
        use ricemath_sampling::alias::{alias_build_float, alias_weights_from_float};
        use ricemath_sampling::bernoulli::{bernoulli, binomial, geometric, multinomial, poisson};
        use ricemath_sampling::gamma::{dirichlet, fisher_f};
        use ricemath_sampling::normal::{
            cholesky_lower, multivariate_normal, normal_between, normal_truncated,
        };
        use ricemath_sampling::subset::reservoir_skip_next;
        use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
        let one: $t = 1.0;
        let zero: $t = 0.0;
        let small: $t = <$t>::from_bits($small);
        let large: $t = <$t>::from_bits($large);
        assert!(small > zero && large < <$t>::MIN_POSITIVE && !large.is_normal());
        for s in [small, large, -small, -large] {
            for seed in 0..4_u64 {
                let g = &mut rng::SplitMix64::new(seed);
                sane(exponential(s, g), "exponential");
                sane(weibull(s, one, g), "weibull shape");
                sane(weibull(one, s, g), "weibull scale");
                sane(gumbel(s, one, g), "gumbel loc");
                sane(gumbel(zero, s, g), "gumbel scale");
                sane(logistic(s, one, g), "logistic loc");
                sane(logistic(zero, s, g), "logistic scale");
                sane(cauchy(s, one, g), "cauchy loc");
                sane(cauchy(zero, s, g), "cauchy scale");
                sane(pareto(s, one, g), "pareto shape");
                sane(pareto(one, s, g), "pareto scale");
                sane(gamma(s, one, g), "gamma shape");
                sane(gamma(one, s, g), "gamma scale");
                sane(beta(s, one, g), "beta a");
                sane(beta(one, s, g), "beta b");
                sane(chi_squared(s, g), "chi_squared");
                sane(student_t(s, g), "student_t");
                sane(fisher_f(s, one, g), "fisher_f d1");
                sane(fisher_f(one, s, g), "fisher_f d2");
                sane(normal(s, one, g), "normal mean");
                sane(normal(zero, s, g), "normal sd");
                sane(normal_tail(s, g), "normal_tail");
                sane(normal_truncated(s, one, g), "truncated lo");
                sane(normal_truncated(zero, s, g), "truncated hi");
                sane(normal_between(s, one, zero, one, g), "between mean");
                sane(normal_between(zero, s, zero, one, g), "between sd");
                sane(normal_between(zero, one, zero, s, g), "between hi");
                let mut p = [zero; 2];
                match dirichlet(&[s, one], &mut p, g) {
                    Ok(()) => assert!(p.iter().all(|v| v.is_finite()), "dirichlet {p:?}"),
                    Err(e) => sane::<$t>(Err(e), "dirichlet"),
                }
                let _ = poisson(s, g).map_err(|e| sane::<$t>(Err(e), "poisson"));
                let _ = binomial(9, s, g).map_err(|e| sane::<$t>(Err(e), "binomial"));
                let _ = bernoulli(s, g).map_err(|e| sane::<$t>(Err(e), "bernoulli"));
                let _ = geometric(s, g).map_err(|e| sane::<$t>(Err(e), "geometric"));
                let _ = multinomial(9, &[s, one], &mut [0; 2], g)
                    .map_err(|e| sane::<$t>(Err(e), "multinomial"));
                let mut w = s;
                let _ =
                    reservoir_skip_next(3, &mut w, g).map_err(|e| sane::<$t>(Err(e), "skip_next"));
                let mut keys = [zero; 2];
                let _ = weighted_reservoir_offer(&mut [0; 2], &mut keys, &mut 0, 1, s, g)
                    .map_err(|e| sane::<$t>(Err(e), "weighted_reservoir"));
                assert!(keys.iter().all(|k| !k.is_nan()), "weighted keys {keys:?}");
                let _ = alias_weights_from_float(&[s, one], &mut [0; 2])
                    .map_err(|e| sane::<$t>(Err(e), "alias_weights"));
                let _ = alias_build_float(
                    &[s, one],
                    &mut [0; 2],
                    &mut [0; 2],
                    &mut [0; 2],
                    &mut [0; 2],
                )
                .map_err(|e| sane::<$t>(Err(e), "alias_build_float"));
                let mut l = [zero; 4];
                match cholesky_lower(&[s, zero, zero, one], 2, &mut l) {
                    Ok(()) => assert!(l.iter().all(|v| v.is_finite()), "cholesky {l:?}"),
                    Err(e) => sane::<$t>(Err(e), "cholesky"),
                }
                let mut out = [zero; 2];
                match multivariate_normal(&[s, zero], &[one, zero, zero, s], &mut out, g) {
                    Ok(()) => assert!(out.iter().all(|v| v.is_finite()), "mvn {out:?}"),
                    Err(e) => sane::<$t>(Err(e), "multivariate_normal"),
                }
            }
        }
    }};
}

#[test]
fn subnormal_inputs_never_give_nan_as_ok_f64() {
    subnormal_checks!(f64, 1, 0x000F_FFFF_FFFF_FFFF);
}

#[test]
fn subnormal_inputs_never_give_nan_as_ok_f32() {
    subnormal_checks!(f32, 1, 0x007F_FFFF);
}

macro_rules! range_end_checks {
    ($t:ty, $m:expr, $limit:expr) => {{
        use ricemath_sampling::bernoulli::{bernoulli, binomial, geometric, poisson};
        use ricemath_sampling::gamma::fisher_f;
        use ricemath_sampling::normal::{normal_between, normal_truncated};
        use ricemath_sampling::subset::reservoir_skip_next;
        use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
        let one: $t = 1.0;
        let zero: $t = 0.0;
        let tiny: $t = <$t>::from_bits(1);
        let up = |x: $t| <$t>::from_bits(x.to_bits() + 1);
        let down = |x: $t| <$t>::from_bits(x.to_bits() - 1);
        let g = &mut rng::SplitMix64::new(4242);
        // "finite > 0": largest rejected 0 (and -0), smallest accepted from_bits(1).
        for (bad, name) in [(zero, "0"), (-zero, "-0")] {
            names(exponential(bad, g), "rate", name);
            names(weibull(bad, one, g), "shape", name);
            names(weibull(one, bad, g), "scale", name);
            names(gumbel(zero, bad, g), "scale", name);
            names(logistic(zero, bad, g), "scale", name);
            names(cauchy(zero, bad, g), "scale", name);
            names(pareto(bad, one, g), "shape", name);
            names(pareto(one, bad, g), "scale", name);
            names(gamma(bad, one, g), "shape", name);
            names(gamma(one, bad, g), "scale", name);
            names(beta(bad, one, g), "a", name);
            names(beta(one, bad, g), "b", name);
            names(chi_squared(bad, g), "degrees_of_freedom", name);
            names(student_t(bad, g), "degrees_of_freedom", name);
            names(fisher_f(bad, one, g), "d1", name);
            names(fisher_f(one, bad, g), "d2", name);
            names(normal_between(zero, bad, zero, one, g), "std_dev", name);
            names(geometric(bad, g), "p", name);
        }
        accepted(exponential(tiny, g), "exponential");
        accepted(weibull(tiny, one, g), "weibull shape");
        accepted(weibull(one, tiny, g), "weibull scale");
        accepted(gumbel(zero, tiny, g), "gumbel");
        accepted(logistic(zero, tiny, g), "logistic");
        accepted(cauchy(zero, tiny, g), "cauchy");
        accepted(pareto(tiny, one, g), "pareto shape");
        accepted(pareto(one, tiny, g), "pareto scale");
        accepted(gamma(tiny, one, g), "gamma shape");
        accepted(gamma(one, tiny, g), "gamma scale");
        accepted(beta(tiny, one, g), "beta a");
        accepted(beta(one, tiny, g), "beta b");
        accepted(chi_squared(tiny, g), "chi_squared");
        accepted(student_t(tiny, g), "student_t");
        accepted(fisher_f(tiny, one, g), "fisher_f d1");
        accepted(fisher_f(one, tiny, g), "fisher_f d2");
        accepted(normal_between(zero, tiny, zero, one, g), "between sd");
        assert!(matches!(
            geometric(tiny, g),
            Ok(_) | Err(Error::NoValue { .. })
        ));
        // normal: standard_deviation >= 0; normal_tail: 0 <= a <= 2^32.
        assert_eq!(normal(one, zero, g).expect("sd 0"), one);
        names(normal(one, -tiny, g), "standard_deviation", "sd -tiny");
        accepted(normal_tail(zero, g), "a = 0");
        names(normal_tail(-tiny, g), "a", "a = -tiny");
        let a_max: $t = 65_536.0 * 65_536.0;
        let v = normal_tail(a_max, g).expect("a = 2^32");
        assert!(v >= a_max, "{v}");
        names(normal_tail(up(a_max), g), "a", "a above 2^32");
        // bernoulli p in [0, 1], geometric p in (0, 1], binomial p in [0, 1].
        bernoulli(zero, g).expect("p = 0");
        bernoulli(-zero, g).expect("p = -0");
        names(bernoulli(-tiny, g), "p", "p = -tiny");
        assert!(bernoulli(one, g).expect("p = 1"));
        names(bernoulli(up(one), g), "p", "p above 1");
        assert_eq!(geometric(one, g).expect("p = 1"), 0);
        names(geometric(up(one), g), "p", "geometric p above 1");
        assert_eq!(binomial(7, one, g).expect("p = 1"), 7);
        assert_eq!(binomial(7, zero, g).expect("p = 0"), 0);
        names(binomial(7, up(one), g), "p", "binomial p above 1");
        names(binomial(7, -tiny, g), "p", "binomial p = -tiny");
        // binomial n < 2^M and poisson mean in [0, 2^M).
        let m: u64 = 1 << $m;
        binomial(m - 1, zero, g).expect("n = 2^M - 1");
        names(binomial(m, zero, g), "n", "n = 2^M");
        assert_eq!(poisson(zero, g).expect("mean 0"), 0);
        names(poisson(-tiny, g), "mean", "mean -tiny");
        let limit: $t = $limit;
        poisson(down(limit), g).expect("mean below 2^M");
        names(poisson(limit, g), "mean", "mean 2^M");
        // reservoir_skip_next: 0 < w < 1.
        for bad in [zero, one] {
            let mut w = bad;
            names(reservoir_skip_next(3, &mut w, g), "w", "w end");
        }
        for good in [tiny, down(one)] {
            let mut w = good;
            match reservoir_skip_next(3, &mut w, g) {
                Ok(_) | Err(Error::NoValue { .. }) => {}
                other => panic!("w = {good}: {other:?}"),
            }
        }
        // weighted_reservoir weight finite >= 0.
        weighted_reservoir_offer(&mut [0; 2], &mut [zero; 2], &mut 0, 1, zero, g).expect("0");
        names(
            weighted_reservoir_offer(&mut [0; 2], &mut [zero; 2], &mut 0, 1, -tiny, g),
            "weight",
            "weight -tiny",
        );
        // normal_truncated: lower < upper.
        let v = normal_truncated(down(one), one, g).expect("lower just below upper");
        assert!(v >= down(one) && v <= one);
        names(normal_truncated(one, one, g), "upper", "lower = upper");
    }};
}

#[test]
fn range_note_ends_on_both_sides_f64() {
    range_end_checks!(f64, 53, 9_007_199_254_740_992.0);
}

#[test]
fn range_note_ends_on_both_sides_f32() {
    range_end_checks!(f32, 24, 16_777_216.0);
}

#[test]
fn f32_overflow_is_an_error_where_f64_is_ok() {
    // The same decimal text read as f64 and as f32 (as a binding would convert it).
    let big: f64 = "1e300".parse().expect("f64");
    let big32: f32 = "1e300".parse().expect("f32");
    assert!(big32.is_infinite());
    let g = &mut rng::SplitMix64::new(8);
    assert!(weibull(1.0, big, g).expect("f64").is_finite());
    names(weibull(1.0, big32, g), "scale", "weibull f32");
    assert!(gamma(1.0, big, g).expect("f64").is_finite());
    names(gamma(1.0, big32, g), "scale", "gamma f32");
    assert!(normal(big, 1.0, g).expect("f64").is_finite());
    names(normal(big32, 1.0, g), "mean", "normal f32");
    assert!(exponential(1.0 / big, g).expect("f64").is_finite());
    let small32: f32 = "1e-300".parse().expect("f32");
    assert_eq!(small32.to_bits(), 0, "1e-300 as f32 is +0");
    names(exponential(small32, g), "rate", "exponential f32 rate 0");
    // f32 scale MAX overflows on most words: NoValue, never an infinite Ok.
    for seed in 0..50 {
        let g = &mut rng::SplitMix64::new(seed);
        accepted(normal(0.0, f32::MAX, g), "normal f32 MAX");
        accepted(
            exponential(f32::MIN_POSITIVE, g),
            "exponential f32 tiny rate",
        );
    }
}

#[test]
fn ziggurat_tail_and_normal_tail_beyond_12_5() {
    let g = &mut rng::SplitMix64::new(99);
    let (mut big, mut mid, mut small) = (0, 0, 0);
    for _ in 0..200_000 {
        let z: f64 = standard_normal(g).expect("z");
        assert!(z.is_finite());
        let a = z.abs();
        if a > 3.5 {
            big += 1;
        } else if a > 1.0 {
            mid += 1;
        } else {
            small += 1;
        }
    }
    // P(|z| > 3.5) = 4.65e-4: about 93 of 200000.
    assert!(big > 40 && big < 160, "tail count {big}");
    assert!(mid > 0 && small > 0);
    for a in [12.5_f64, 13.0, 40.0] {
        for _ in 0..100 {
            let v = normal_tail(a, g).expect("tail");
            assert!(v >= a && v.is_finite(), "{a}: {v}");
        }
    }
    let v = normal_tail(12.5_f32, g).expect("tail f32");
    assert!(v >= 12.5);
}

#[test]
fn gamma_shape_switch_at_one_is_continuous() {
    let below = f64::from_bits(1.0_f64.to_bits() - 1);
    let above = f64::from_bits(1.0_f64.to_bits() + 1);
    let n = 40_000;
    let mut means = Vec::new();
    for shape in [below, 1.0, above] {
        let g = &mut rng::SplitMix64::new(555);
        let mut sum = 0.0;
        for _ in 0..n {
            let v = gamma(shape, 1.0, g).expect("gamma");
            assert!(v.is_finite() && v >= 0.0);
            sum += v;
        }
        means.push(sum / f64::from(n));
    }
    // Mean is the shape (1); the standard error over 40000 draws is 0.005.
    for m in &means {
        assert!((m - 1.0).abs() < 0.03, "{means:?}");
    }
    let f_below = f32::from_bits(1.0_f32.to_bits() - 1);
    let f_above = f32::from_bits(1.0_f32.to_bits() + 1);
    for shape in [f_below, 1.0, f_above] {
        let g = &mut rng::SplitMix64::new(1);
        assert!(gamma(shape, 1.0, g).expect("f32").is_finite());
    }
}

#[test]
fn stratified_and_latin_hypercube_ends() {
    let g = &mut rng::SplitMix64::new(6);
    names(stratified::<f64, _>(&mut [], g), "out", "stratified 0");
    let mut one = [9.0_f64];
    stratified(&mut one, g).expect("one sample");
    assert!((0.0..1.0).contains(&one[0]));
    names(
        latin_hypercube::<f64, _>(0, &mut [], &mut [], g),
        "n",
        "lh n 0",
    );
    assert!(matches!(
        latin_hypercube::<f64, _>(2, &mut [], &mut [0; 2], g),
        Err(Error::InvalidInput { .. })
    ));
    let mut out = [0.0_f64; 3];
    latin_hypercube(1, &mut out, &mut [0], g).expect("n 1, 3 dims");
    assert!(out.iter().all(|v| (0.0..1.0).contains(v)));
    names(
        latin_hypercube(2, &mut [0.0_f64; 4], &mut [0; 1], g),
        "perm",
        "short perm",
    );
    names(
        latin_hypercube(2, &mut [0.0_f64; 4], &mut [0; 3], g),
        "perm",
        "long perm",
    );
    assert!(matches!(
        latin_hypercube(2, &mut [0.0_f64; 3], &mut [0; 2], g),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        latin_hypercube(2, &mut [0.0_f32; 5], &mut [0; 2], g),
        Err(Error::InvalidInput { name: "out", .. })
    ));
}

#[test]
fn weighted_reservoir_ends() {
    use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
    let mut c = Counting(0);
    let (mut items, mut keys, mut len) = ([0_u64; 2], [0.0_f64; 2], 0_usize);
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, 5, 0.0, &mut c).expect("weight 0");
    assert_eq!(c.0, 0, "weight 0 drew a word");
    assert_eq!(len, 0, "weight 0 entered the reservoir");
    for bad in [-1.0, f64::NAN, f64::INFINITY, -f64::from_bits(1)] {
        names(
            weighted_reservoir_offer(&mut items, &mut keys, &mut len, 5, bad, &mut c),
            "weight",
            "bad weight",
        );
    }
    let g = &mut rng::SplitMix64::new(3);
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, 5, f64::from_bits(1), g)
        .expect("subnormal weight");
    assert!(keys.iter().all(|k| !k.is_nan()));
    names(
        weighted_reservoir_offer::<f64, _>(&mut [], &mut [], &mut 0, 5, 1.0, g),
        "items",
        "capacity 0",
    );
}

#[test]
fn d1_4_range_ends() {
    use ricemath_sampling::bernoulli::{binomial, hypergeometric, multinomial, poisson};
    use ricemath_sampling::gamma::dirichlet;
    use ricemath_sampling::normal::{cholesky_lower, normal_truncated, unit_sphere};
    let mut c = Counting(0);
    assert_eq!(poisson(0.0_f64, &mut c).expect("mean 0"), 0);
    assert_eq!(binomial(0, 0.5_f64, &mut c).expect("n 0"), 0);
    assert_eq!(binomial(9, 0.0_f64, &mut c).expect("p 0"), 0);
    assert_eq!(binomial(9, 1.0_f64, &mut c).expect("p 1"), 9);
    assert_eq!(hypergeometric(10, 4, 0, &mut c).expect("draws 0"), 0);
    assert_eq!(hypergeometric(10, 4, 10, &mut c).expect("all"), 4);
    assert_eq!(c.0, 0, "an endpoint drew a word");
    let g = &mut rng::SplitMix64::new(17);
    let mut out = [0_u64; 3];
    multinomial(50, &[2.0_f64, 3.0, 5.0], &mut out, g).expect("sum 10");
    assert_eq!(out.iter().sum::<u64>(), 50);
    let mut p = [0.0_f64; 3];
    dirichlet(&[0.1, 0.2, 0.05], &mut p, g).expect("alpha below 1");
    assert!(p.iter().all(|v| (0.0..=1.0).contains(v)));
    assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12, "{p:?}");
    names(
        cholesky_lower(&[1.0_f64, 2.0, 2.0, 1.0], 2, &mut [0.0; 4]),
        "covariance",
        "not positive definite",
    );
    names(normal_truncated(2.0_f64, 2.0, g), "upper", "a = b");
    for _ in 0..100 {
        let v = normal_truncated(30.0_f64, 31.0, g).expect("far tail");
        assert!((30.0..=31.0).contains(&v));
        let v = normal_truncated(-31.0_f32, -30.0, g).expect("far tail f32");
        assert!((-31.0..=-30.0).contains(&v));
    }
    names(unit_sphere::<f64, _>(&mut [], g), "out", "dimension 0");
    let mut one = [0.0_f64];
    unit_sphere(&mut one, g).expect("dimension 1");
    assert_eq!(one[0].abs().to_bits(), 1.0_f64.to_bits(), "{one:?}");
}

/// The mean of `n` draws whose sum is `s` (the sums of these tests fit in u32).
fn mean_of(s: u64, n: u32) -> f64 {
    f64::from(u32::try_from(s).expect("sum fits in u32")) / f64::from(n)
}

#[test]
fn method_switches_keep_the_mean() {
    use ricemath_sampling::bernoulli::{binomial, hypergeometric, poisson};
    let g = &mut rng::SplitMix64::new(31);
    let n = 20_000_u32;
    for mean in [0.5_f64, 5.0, 9.9, 10.1, 15.0, 29.9, 30.1, 100.0, 1e4] {
        let s: u64 = (0..n).map(|_| poisson(mean, g).expect("poisson")).sum();
        let m = mean_of(s, n);
        let se = (mean / f64::from(n)).sqrt();
        assert!((m - mean).abs() < 6.0 * se, "poisson {mean}: {m}");
    }
    for (trials, p) in [
        (10_u32, 0.3_f64),
        (30, 0.5),
        (100, 0.1),
        (1000, 0.4),
        (1000, 0.9),
    ] {
        let s: u64 = (0..n)
            .map(|_| binomial(u64::from(trials), p, g).expect("binomial"))
            .sum();
        let mean = f64::from(trials) * p;
        let se = (mean * (1.0 - p) / f64::from(n)).sqrt();
        let m = mean_of(s, n);
        assert!((m - mean).abs() < 6.0 * se, "binomial {trials} {p}: {m}");
    }
    for (pop, succ, draws) in [(100_u32, 30_u32, 10_u32), (100, 30, 90), (1000, 500, 400)] {
        let s: u64 = (0..n)
            .map(|_| {
                hypergeometric(u64::from(pop), u64::from(succ), u64::from(draws), g)
                    .expect("hypergeometric")
            })
            .sum();
        let mean = f64::from(draws) * f64::from(succ) / f64::from(pop);
        let m = mean_of(s, n);
        assert!(
            (m - mean).abs() < 0.05 * mean.max(1.0),
            "hyper {pop} {succ} {draws}: {m}"
        );
    }
}

/// Calls every public function once with valid inputs; any result is fine, a panic is not.
fn every_public_function<R: RandomSource>(g: &mut R) {
    use ricemath_sampling::bernoulli::{
        bernoulli, bernoulli_ratio, binomial, geometric, hypergeometric, multinomial, poisson,
    };
    use ricemath_sampling::gamma::{dirichlet, fisher_f};
    use ricemath_sampling::normal::{normal_between, normal_truncated};
    let _ = exponential(1.5_f64, g);
    let _ = weibull(1.5_f64, 2.0, g);
    let _ = gumbel(0.0_f64, 2.0, g);
    let _ = logistic(0.0_f32, 2.0, g);
    let _ = cauchy(0.0_f64, 1.0, g);
    let _ = pareto(2.0_f32, 1.0, g);
    let _ = standard_normal::<f64, _>(g);
    let _ = normal(0.0_f32, 1.0, g);
    let _ = normal_tail(3.0_f64, g);
    let _ = normal_truncated(-1.0_f64, 2.0, g);
    let _ = normal_truncated(5.0_f32, 9.0, g);
    let _ = normal_between(0.0_f64, 1.0, -2.0, 0.5, g);
    let _ = gamma(0.3_f64, 1.0, g);
    let _ = gamma(3.0_f32, 1.0, g);
    let _ = beta(0.5_f64, 2.0, g);
    let _ = chi_squared(3.0_f64, g);
    let _ = student_t(2.5_f32, g);
    let _ = fisher_f(3.0_f64, 4.0, g);
    let _ = dirichlet(&[0.5_f64, 2.0, 1.0], &mut [0.0; 3], g);
    let _ = poisson(0.7_f64, g);
    let _ = poisson(80.0_f64, g);
    let _ = binomial(20, 0.3_f64, g);
    let _ = binomial(5000, 0.6_f32, g);
    let _ = bernoulli(0.3_f64, g);
    let _ = bernoulli_ratio(3, 7, g);
    let _ = geometric(0.2_f64, g);
    let _ = hypergeometric(100, 40, 30, g);
    let _ = multinomial(30, &[1.0_f64, 2.0, 3.0], &mut [0; 3], g);
    every_public_function_part_2(g);
}

/// The second half of `every_public_function` (split for the function length lint).
fn every_public_function_part_2<R: RandomSource>(g: &mut R) {
    use ricemath_sampling::alias::{
        alias_build, alias_build_float, alias_sample, alias_weights_from_float,
    };
    use ricemath_sampling::normal::{cholesky_lower, multivariate_normal, unit_ball, unit_sphere};
    use ricemath_sampling::stratified::{
        jittered_grid, latin_hypercube_centered, latin_hypercube_centered_f32,
    };
    use ricemath_sampling::subset::{
        choose_sorted, reservoir_offer, reservoir_skip_next, reservoir_skip_start,
    };
    use ricemath_sampling::uniform::{shuffle, uniform_open};
    use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
    let (mut t, mut a, mut w) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    if let Ok(total) = alias_build(&[3, 1, 2], &mut t, &mut a, &mut w) {
        let _ = alias_sample(&t, &a, total, g);
    }
    let _ = alias_weights_from_float(&[0.5_f64, 1.5], &mut [0; 2]);
    let mut s = [0_u64; 2];
    if let Ok(total) = alias_build_float(
        &[0.5_f32, 1.5],
        &mut s,
        &mut t[..2],
        &mut a[..2],
        &mut w[..2],
    ) {
        let _ = alias_sample(&t[..2], &a[..2], total, g);
    }
    let mut l = [0.0_f64; 4];
    let _ = cholesky_lower(&[2.0, 0.5, 0.5, 1.0], 2, &mut l);
    let _ = multivariate_normal(&[0.0, 1.0], &l, &mut [0.0; 2], g);
    let _ = unit_sphere(&mut [0.0_f64; 3], g);
    let _ = unit_ball(&mut [0.0_f32; 2], g);
    let _ = uniform_open::<f64>(g.next_u64());
    let _ = uniform_fine::<f64, _>(g);
    let _ = uniform_fine::<f32, _>(g);
    let _ = uniform_below(10, g);
    let _ = shuffle(&mut [1, 2, 3, 4], g);
    let _ = choose_sorted(10, &mut [0; 3], g);
    let mut items = [0_u64; 2];
    let mut seen = 0_u64;
    for i in 0..5 {
        let _ = reservoir_offer(&mut items, &mut seen, i, g);
    }
    if let Ok(mut wv) = reservoir_skip_start::<f64, _>(3, g) {
        if wv > 0.0 && wv < 1.0 {
            let _ = reservoir_skip_next(3, &mut wv, g);
        }
    }
    let _ = reservoir_skip_next(3, &mut 0.5_f32, g);
    let (mut keys, mut len) = ([0.0_f64; 2], 0_usize);
    for i in 0..4 {
        let _ = weighted_reservoir_offer(&mut items, &mut keys, &mut len, i, 1.5, g);
    }
    let _ = stratified(&mut [0.0_f64; 4], g);
    let _ = latin_hypercube(3, &mut [0.0_f64; 6], &mut [0; 3], g);
    let _ = latin_hypercube_centered(3, &mut [0.0_f64; 6], &mut [0; 3], g);
    let _ = latin_hypercube_centered_f32(3, &mut [0.0_f32; 6], &mut [0; 3], g);
    let _ = jittered_grid(2, 2, &mut [0.0_f64; 8], g);
}

#[test]
fn degenerate_sources_make_no_function_panic() {
    // `cargo test` builds in debug: overflow checks and debug_assert! are on.
    for w in [0_u64, u64::MAX, 1, 1 << 63, 0x5555_5555_5555_5555] {
        every_public_function(&mut Fixed(w));
    }
    every_public_function(&mut Alternating(false));
    every_public_function(&mut Alternating(true));
}
