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

/// Reads a repository file as text.
fn repo_text(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("read {full}: {e}"))
}

/// True when `name` occurs in `text` with no identifier character on either side.
fn has_word(text: &str, name: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back().is_none_or(|c| !ident(c));
        let after = text[at + name.len()..]
            .chars()
            .next()
            .is_none_or(|c| !ident(c));
        before && after
    })
}

/// `snake_case` to `camelCase` (wasm) or `CamelCase` (Go).
fn camel(name: &str, upper_first: bool) -> String {
    let mut out = String::new();
    let mut upper = upper_first;
    for c in name.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.push(c.to_ascii_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// The sampling function names of the C header: no `rm_sampling_` prefix, no `_f32` suffix,
/// `shuffle_u64` as `shuffle`, and without the helpers `version`, `error_kind`, `error_kind_name`.
fn c_function_names() -> Vec<String> {
    let header = repo_text("capi/include/ricemath_sampling.h");
    let mut names: Vec<String> = header
        .match_indices("rm_sampling_")
        .filter_map(|(at, _)| {
            let rest = &header[at + "rm_sampling_".len()..];
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))?;
            rest[end..].starts_with('(').then(|| rest[..end].to_owned())
        })
        .map(|n| {
            n.strip_suffix("_f32")
                .map_or_else(|| n.clone(), str::to_owned)
        })
        .map(|n| {
            if n == "shuffle_u64" {
                "shuffle".to_owned()
            } else {
                n
            }
        })
        .filter(|n| !matches!(n.as_str(), "version" | "error_kind" | "error_kind_name"))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The module files of Go pure; the core crate has the same ones without `normal_2` and `normal_3`.
const MODULES: [&str; 11] = [
    "alias",
    "bernoulli",
    "gamma",
    "inversion",
    "normal",
    "normal_2",
    "normal_3",
    "stratified",
    "subset",
    "uniform",
    "weighted_reservoir",
];

/// D5.14: Rust, C, wasm, Go pure, Go cgo and Python expose the same functions; each name that
/// the cgo package lacks is in its "Pure Go only" list (go/cgo/doc.go).
#[test]
fn binding_function_names_agree_or_are_documented() {
    let names = c_function_names();
    assert_eq!(names.len(), 46, "{names:?}");
    let rust: String = MODULES
        .iter()
        .filter(|m| !m.ends_with(char::is_numeric))
        .map(|m| repo_text(&format!("src/{m}.rs")))
        .collect();
    let wasm = repo_text("wasm/js/sampling.d.ts");
    let go: String = MODULES
        .iter()
        .map(|m| repo_text(&format!("go/{m}.go")))
        .collect();
    let cgo = repo_text("go/cgo/samplingcgo.go");
    let cgo_doc = repo_text("go/cgo/doc.go");
    let py = repo_text("python/ricemath_sampling/_functions.py")
        + &repo_text("python/ricemath_sampling/__init__.py");
    let pyi = repo_text("python/ricemath_sampling/__init__.pyi");
    let mut missing = Vec::new();
    let mut cgo_excluded = Vec::new();
    for n in &names {
        let (lower, upper) = (camel(n, false), camel(n, true));
        if !rust.contains(&format!("pub fn {n}")) {
            missing.push(format!("rust {n}"));
        }
        if !wasm.contains(&format!("  {lower}(")) {
            missing.push(format!("wasm {lower}"));
        }
        if !go.contains(&format!("\nfunc {upper}(")) && !go.contains(&format!("\nfunc {upper}[")) {
            missing.push(format!("go {upper}"));
        }
        if !cgo.contains(&format!("\nfunc {upper}(")) {
            if has_word(&cgo_doc, &upper) {
                cgo_excluded.push(upper.clone());
            } else {
                missing.push(format!("cgo {upper}"));
            }
        }
        if !py.contains(&format!("\"{n}\"")) {
            missing.push(format!("python {n}"));
        }
        if !pyi.contains(&format!("def {n}(")) && !pyi.contains(&format!("\n{n}: Callable[")) {
            missing.push(format!("pyi {n}"));
        }
    }
    assert!(
        missing.is_empty(),
        "missing and not documented: {missing:?}"
    );
    println!(
        "D5.14: {} names; cgo pure-Go-only exclusions {cgo_excluded:?}",
        names.len()
    );
}

/// D6.6: docs/c-api.md, wasm.md, go.md and python.md name every function of D5.14 and the
/// error mapping of D5.
#[test]
fn binding_docs_name_every_function_and_error() {
    let docs = [
        ("docs/c-api.md", repo_text("docs/c-api.md")),
        ("docs/wasm.md", repo_text("docs/wasm.md")),
        ("docs/go.md", repo_text("docs/go.md")),
        ("docs/python.md", repo_text("docs/python.md")),
    ];
    let mut missing = Vec::new();
    for n in c_function_names() {
        // docs/c-api.md names a C function by `<name>` in its table or by `rm_sampling_<name>`.
        let c_name = if n == "shuffle" {
            "shuffle_u64".to_owned()
        } else {
            n.clone()
        };
        let forms = [c_name, camel(&n, false), camel(&n, true), n.clone()];
        for ((path, text), form) in docs.iter().zip(forms.iter()) {
            let full = format!("rm_sampling_{form}");
            if !has_word(text, form) && !has_word(text, &full) {
                missing.push(format!("{path}: {form}"));
            }
        }
    }
    let errors: [&[&str]; 4] = [
        &[
            "| 1 | `invalid_input`",
            "| 2 | `no_value`",
            "| 3 | `no_convergence`",
            "| 4 | `null_pointer`",
            "| 5 | `panic`",
            "| 6 | `unknown_error`",
        ],
        &["STATUS", "SamplingError", "invalid_input"],
        &[
            "ErrInvalidInput",
            "ErrNoValue",
            "ErrNoConvergence",
            "InvalidInputError",
        ],
        &[
            "InvalidInputError",
            "NoValueError",
            "NoConvergenceError",
            "NullPointerError",
            "PanicError",
            "UnknownError",
        ],
    ];
    for ((path, text), words) in docs.iter().zip(errors.iter()) {
        for w in *words {
            if !text.contains(w) {
                missing.push(format!("{path}: error {w}"));
            }
        }
    }
    assert!(missing.is_empty(), "{} missing: {missing:?}", missing.len());
}
