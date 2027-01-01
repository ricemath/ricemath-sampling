//! SVERIF-2: fresh route O points (`tests/sverif/generated/fresh_points.tsv`) and edge checks.
//!
//! The tolerance of a point is `16 * eps * scale` of its row: the route O rule of the fixture
//! headers with k = 16, the k of every float fixture row (no test tolerance is wider, D7.3).
#![cfg(test)]
#[path = "common/rng.rs"]
mod rng;
mod tool_present;

use tool_present::tool_present;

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
        if f[1] != typ || EXACT.contains(&f[0]) || f[9] == "d14" {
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
            Ok(y) if (back(y) - o).abs() <= FRESH_K * eps * scale => {}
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
        if f[9] == "d14" {
            continue;
        }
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

// SVERIF fix R2-2 (F1): D3.2, D3.4, D3.5, D3.8 to D3.10, D3.16 to D3.20.
/// A source that gives 0, then `u64::MAX`, then 0, and so on.
struct Alternating(bool);
impl RandomSource for Alternating {
    fn next_u64(&mut self) -> u64 {
        self.0 = !self.0;
        if self.0 { 0 } else { u64::MAX }
    }
}

/// The value is accepted: Ok(true) (finite), `NoValue` or `NoConvergence`, never `InvalidInput`.
fn accepted(r: Result<bool, Error>, what: &str) {
    match r {
        Ok(finite) => assert!(finite, "{what}: Ok is not finite"),
        Err(Error::NoValue { .. } | Error::NoConvergence { .. }) => {}
        Err(e) => panic!("{what}: expected accepted, got {e:?}"),
    }
}

/// (argument, kind: 'p' finite > 0, 'f' other, 'o' infinity allowed; Ok(output is finite)).
type Case = (&'static str, char, Result<bool, Error>);

/// Ok(true) when the value is finite.
fn fin<T: ricemath_sampling::Float>(r: Result<T, Error>) -> Result<bool, Error> {
    r.map(ricemath_sampling::Float::is_finite)
}

/// Ok(true) for any Ok value.
fn ok<U>(r: Result<U, Error>) -> Result<bool, Error> {
    r.map(|_| true)
}

/// Ok(true) when every output is finite.
fn all_fin<T: ricemath_sampling::Float, U>(r: Result<U, Error>, v: &[T]) -> Result<bool, Error> {
    r.map(|_| v.iter().all(|x| x.is_finite()))
}

/// Puts `x` in each float argument of each float function, the other arguments valid.
fn cases<T: ricemath_sampling::Float, R: RandomSource>(x: T, g: &mut R) -> Vec<Case> {
    use ricemath_sampling::alias::{alias_build_float, alias_weights_from_float as awf};
    use ricemath_sampling::bernoulli::{bernoulli, binomial, geometric, multinomial, poisson};
    use ricemath_sampling::gamma::{dirichlet, fisher_f};
    use ricemath_sampling::normal::normal_truncated;
    use ricemath_sampling::normal::{cholesky_lower, multivariate_normal, normal_between};
    use ricemath_sampling::subset::reservoir_skip_next;
    use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
    let (o, z) = (T::ONE, T::ZERO);
    let (mut p, mut l, mut m, mut k, mut w) = ([z; 2], [z; 4], [z; 2], [z; 2], x);
    let mut v = vec![
        ("rate", 'p', fin(exponential(x, g))),
        ("shape", 'p', fin(weibull(x, o, g))),
        ("scale", 'p', fin(weibull(o, x, g))),
        ("location", 'f', fin(gumbel(x, o, g))),
        ("scale", 'p', fin(gumbel(z, x, g))),
        ("location", 'f', fin(logistic(x, o, g))),
        ("scale", 'p', fin(logistic(z, x, g))),
        ("location", 'f', fin(cauchy(x, o, g))),
        ("scale", 'p', fin(cauchy(z, x, g))),
        ("shape", 'p', fin(pareto(x, o, g))),
        ("scale", 'p', fin(pareto(o, x, g))),
        ("shape", 'p', fin(gamma(x, o, g))),
        ("scale", 'p', fin(gamma(o, x, g))),
        ("a", 'p', fin(beta(x, o, g))),
        ("b", 'p', fin(beta(o, x, g))),
        ("degrees_of_freedom", 'p', fin(chi_squared(x, g))),
        ("degrees_of_freedom", 'p', fin(student_t(x, g))),
        ("d1", 'p', fin(fisher_f(x, o, g))),
        ("d2", 'p', fin(fisher_f(o, x, g))),
        ("alpha", 'f', all_fin(dirichlet(&[o, x], &mut p, g), &p)),
        ("mean", 'f', fin(normal(x, o, g))),
        ("standard_deviation", 'f', fin(normal(z, x, g))),
        ("a", 'f', fin(normal_tail(x, g))),
        ("mean", 'f', fin(normal_between(x, o, z, o, g))),
        ("std_dev", 'p', fin(normal_between(z, x, z, o, g))),
        ("mean", 'f', ok(poisson(x, g))),
        ("p", 'f', ok(binomial(5, x, g))),
        ("p", 'f', ok(bernoulli(x, g))),
        ("p", 'p', ok(geometric(x, g))),
        ("weights", 'f', ok(multinomial(5, &[o, x], &mut [0; 2], g))),
        ("w", 'p', ok(reservoir_skip_next(3, &mut w, g))),
        ("weights", 'f', ok(awf(&[o, x], &mut [0; 2]))),
    ];
    let r = weighted_reservoir_offer(&mut [0; 2], &mut k, &mut 0, 7, x, g);
    v.push(("weight", 'f', r.map(|()| !k.iter().any(|q| q.is_nan()))));
    let r = cholesky_lower(&[o, z, z, x], 2, &mut l);
    v.push(("covariance", 'f', all_fin(r, &l)));
    let r = multivariate_normal(&[z, x], &[o, z, z, o], &mut m, g);
    v.push(("mean", 'f', all_fin(r, &m)));
    if x.is_finite() {
        let r = alias_build_float(&[x, o], &mut [0; 2], &mut [0; 2], &mut [0; 2], &mut [0; 2]);
        v.push(("", 'o', ok(r)));
        v.push(("", 'o', fin(normal_between(z, o, z, x, g))));
        v.push(("", 'o', fin(normal_truncated(x, o, g))));
        v.push(("", 'o', fin(normal_truncated(z, x, g))));
    }
    v
}

/// -inf and +inf name the argument, draw no word, and infinite ends of the truncated normal work.
fn infinity_checks<T: ricemath_sampling::Float>() {
    use ricemath_sampling::normal::{normal_between, normal_truncated};
    let mut c = Counting(0);
    for x in [T::INFINITY, -T::INFINITY] {
        for (arg, _, r) in cases(x, &mut c) {
            names(r, arg, &format!("{arg} = {x}"));
        }
    }
    assert_eq!(c.0, 0, "a word was drawn before an infinity check");
    let (inf, one, zero, g) = (T::INFINITY, T::ONE, T::ZERO, &mut rng::SplitMix64::new(77));
    for (lo, hi) in [(-inf, inf), (-inf, -one), (one, inf), (zero, inf)] {
        let v = normal_truncated(lo, hi, g).expect("infinite end allowed");
        assert!(v.is_finite() && v >= lo && v <= hi, "{lo} {hi}: {v}");
        let v = normal_between(zero, one, lo, hi, g).expect("infinite end allowed");
        assert!(v.is_finite() && v >= lo && v <= hi, "{lo} {hi}: {v}");
    }
    names(normal_truncated(inf, inf, g), "upper", "inf, inf");
    names(normal_truncated(-inf, -inf, g), "upper", "-inf, -inf");
}

#[test]
fn infinite_inputs_name_the_argument_or_are_accepted() {
    infinity_checks::<f64>();
    infinity_checks::<f32>();
}

/// Subnormal inputs give a finite Ok, `NoValue`, `NoConvergence` or `InvalidInput`.
fn subnormal_checks<T: ricemath_sampling::Float>(subnormals: [T; 4]) {
    for s in subnormals {
        for seed in 0..4_u64 {
            for (arg, _, r) in cases(s, &mut rng::SplitMix64::new(seed)) {
                if !matches!(r, Err(Error::InvalidInput { .. })) {
                    accepted(r, &format!("{arg} = {s:?}"));
                }
            }
        }
    }
}

// ---- R2-5 audit: signatures, G2, docs, citations, tolerances, mutants (D1.3, D1.11, D2.15,
// D6.2, D6.4, D6.5, D7.2, D7.3, D7.5). The tests read repository files; no value is typed.

/// The tolerance factor `k` of `fresh` (16, the route O factor of the fixture rows).
const FRESH_K: f64 = 16.0;

fn read(path: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The text of a joined file: `tools/parts.py` joins it at run time, so a fresh clone needs no earlier step.
fn show(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).unwrap()
}

fn files(dir: &str, ext: &str) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut v: Vec<(String, String)> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == ext))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&p).unwrap())
        })
        .collect();
    v.sort();
    v
}

fn squash(s: &str) -> String {
    let t: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    t.replace(",)", ")")
}

/// The value of a one-line `key: value` field of a spec.
fn field<'a>(spec: &'a str, key: &str) -> &'a str {
    spec.lines()
        .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(':')))
        .unwrap_or("")
        .trim()
}

/// The indented lines of the block field `key: |` of a spec.
fn block(spec: &str, key: &str) -> Vec<String> {
    let head = format!("{key}: |");
    let mut it = spec.lines().skip_while(|l| l.trim_end() != head).skip(1);
    let mut out = Vec::new();
    for l in it.by_ref() {
        if !l.starts_with("  ") {
            break;
        }
        out.push(l.trim().to_string());
    }
    out
}

#[test]
fn spec_signatures_are_in_the_module_and_generic_over_float() {
    // D1.3: each signature of a spec is in src/<module>.rs; a spec with f32 and f64 has
    // the float arguments generic over `Float` (one function for both types).
    let mut checked = 0;
    for (name, spec) in files("spec", "yaml") {
        let src = squash(&read(&format!("src/{}.rs", field(&spec, "module"))));
        let both = field(&spec, "types").contains("f32") && field(&spec, "types").contains("f64");
        for sig in block(&spec, "signatures") {
            let s = squash(&sig);
            assert!(
                src.contains(&s),
                "{name}: signature not in the module: {sig}"
            );
            if both && (sig.contains(": T") || sig.contains("[T]")) {
                assert!(
                    sig.contains("Float"),
                    "{name}: T is not bound by Float: {sig}"
                );
            }
            checked += 1;
        }
    }
    assert!(checked >= 40, "only {checked} signatures");
}

#[test]
fn float_trait_has_the_g2_items() {
    // D1.11: every constant and operation named by G2 in PLAN.md is an item of `Float`.
    let plan = read("PLAN.md");
    let g2 = plan
        .lines()
        .find(|l| l.starts_with("| G2 |"))
        .expect("G2 row");
    let src = read("src/float.rs");
    let names: Vec<&str> = g2.split('`').skip(1).step_by(2).collect();
    let mut consts = 0;
    for n in names
        .iter()
        .filter(|n| !n.contains('/') && !["Float", "f32", "f64", "libm"].contains(n))
    {
        let item = if n.chars().all(|c| c.is_ascii_uppercase() || c == '_') {
            consts += 1;
            format!("const {n}:")
        } else {
            format!("fn {n}(")
        };
        assert!(src.contains(&item), "G2 item {n} is not in src/float.rs");
    }
    assert!(consts >= 12, "only {consts} G2 constants read");
}

/// Top-level public functions of src/: (file, name, doc text, signature line).
fn public_fns() -> Vec<(String, String, String, String)> {
    let mut out = Vec::new();
    for (file, text) in files("src", "rs") {
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let Some(rest) = l.strip_prefix("pub fn ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let mut doc = Vec::new();
            let mut j = i;
            while j > 0
                && (lines[j - 1].trim_start().starts_with("///")
                    || lines[j - 1].trim_start().starts_with("#["))
            {
                j -= 1;
                doc.push(lines[j]);
            }
            doc.reverse();
            out.push((file.clone(), name, doc.join("\n"), (*l).to_string()));
        }
    }
    out
}

/// Functions whose doc does not name `f32` although they are generic over `Float` (finding F4;
/// this list may only shrink).
const DOC_NO_F32_RULE: [&str; 0] = [];
/// Modules whose header does not give the order of the draws (finding F4; may only shrink).
const MODULE_NO_DRAW_ORDER: [&str; 0] = [];

#[test]
fn public_function_docs_state_range_units_and_f32_rule() {
    // D6.2 (part): each public function doc has a usage text with a valid range; a function
    // generic over `Float` names its f32 behaviour. Citations sit in the spec (see
    // spec_citations_are_listed_in_provenance); no function doc carries one (finding F4).
    let mut gaps = Vec::new();
    let all = public_fns();
    assert!(all.len() >= 40, "only {} public functions", all.len());
    for (file, name, doc, sig) in &all {
        assert!(doc.contains("# Usage"), "{file} {name}: no # Usage");
        let range = [
            "finite", "> 0", ">= 0", "<=", "< ", "in [", "range", "at most", "at least", "empty",
            "length", "len", "between", "smallest",
        ];
        // A deprecated spelling forwards to its target and shares its range.
        let forwards = doc.contains("#[deprecated") && doc.contains("forwards to");
        assert!(
            forwards || range.iter().any(|r| doc.contains(r)),
            "{file} {name}: no valid range in the doc"
        );
        if sig.contains("Float") && !doc.contains("f32") {
            gaps.push(name.as_str());
        }
    }
    let extra: Vec<_> = gaps
        .iter()
        .filter(|g| !DOC_NO_F32_RULE.contains(g))
        .collect();
    assert!(extra.is_empty(), "docs without the f32 rule: {extra:?}");
}

#[test]
fn sampler_module_headers_give_the_draw_order() {
    // D6.5 (part): each module with a public sampler states the order of its draws.
    let names: std::collections::BTreeSet<String> = public_fns().into_iter().map(|f| f.0).collect();
    let mut gaps = Vec::new();
    for file in &names {
        let head: String = read(&format!("src/{file}"))
            .lines()
            .filter(|l| l.starts_with("//!"))
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if !head.contains("order") {
            gaps.push(file.as_str());
        }
    }
    let extra: Vec<_> = gaps
        .iter()
        .filter(|g| !MODULE_NO_DRAW_ORDER.contains(g))
        .collect();
    assert!(
        extra.is_empty(),
        "module headers without the draw order: {extra:?}"
    );
}

/// Cited (surname, year) pairs of the specs that PROVENANCE.md does not list (finding F4;
/// this list may only shrink).
const CITATION_NOT_IN_PROVENANCE: [(&str, &str); 0] = [];

#[test]
fn spec_citations_are_listed_in_provenance() {
    // D6.4: each cited author and year of a spec is in PROVENANCE.md, and no locator is given
    // for a source that was not read (`read: none` goes with `locator: missing`).
    let prov = show("PROVENANCE.md");
    let mut missing = Vec::new();
    let mut cited = 0;
    for (name, spec) in files("spec", "yaml") {
        let lines: Vec<&str> = spec.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let Some(src) = l.trim().strip_prefix("- source:") else {
                continue;
            };
            let locator = lines[i + 1]
                .trim()
                .trim_start_matches("locator:")
                .trim()
                .trim_matches('"');
            let readv = lines[i + 2].trim().trim_start_matches("read:").trim();
            if readv == "none" {
                assert_eq!(locator, "missing", "{name}: locator without a read: {src}");
            }
            for part in src.trim().trim_matches('"').split(';') {
                let Some(open) = part.find(" (") else {
                    continue;
                };
                let year = &part[open + 2..(open + 6).min(part.len())];
                if year.len() != 4 || !year.chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                let surname = part.trim().split([',', ' ']).next().unwrap();
                cited += 1;
                let row = prov
                    .lines()
                    .filter(|r| r.starts_with('|'))
                    .any(|r| r.contains(surname) && r.contains(year));
                if !row {
                    missing.push((name.clone(), surname.to_string(), year.to_string()));
                }
            }
        }
    }
    assert!(cited >= 15, "only {cited} citations");
    let extra: Vec<_> = missing
        .iter()
        .filter(|(_, s, y)| !CITATION_NOT_IN_PROVENANCE.contains(&(s.as_str(), y.as_str())))
        .collect();
    assert!(
        extra.is_empty(),
        "citations not in PROVENANCE.md: {extra:?}"
    );
}

#[test]
fn test_tolerance_is_not_wider_than_the_fixture_k() {
    // D2.15 and D7.3: the fixture headers give |y - o| <= k * eps * scale with k at least 16;
    // the fresh points use FRESH_K, which is not above the k of any float fixture row.
    for f in ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv"] {
        let text = read(f);
        assert!(
            text.lines()
                .any(|l| l.starts_with("# route O") && l.contains("k * eps * scale")),
            "{f}: route O rule"
        );
        let mut rows = 0;
        for l in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        {
            let kc = l.split('\t').nth(7).unwrap();
            if kc == "-" {
                continue; // an error row: no value, no tolerance
            }
            let k: f64 = kc.parse().unwrap();
            assert!(FRESH_K <= k, "{f}: row k {k} below the fresh k: {l}");
            rows += 1;
        }
        assert!(rows > 100, "{f}: {rows} rows");
    }
    assert!(read("tests/sverif.rs").contains("<= FRESH_K * eps * scale"));
}

#[test]
fn expected_values_do_not_come_from_the_crate() {
    // D7.2: the generators of the fixtures and of the fresh points do not call the crate.
    let mut seen = 0;
    for dir in ["tools/oracle", "tools/sverif"] {
        for (name, text) in files(dir, "py") {
            for bad in [
                "ricemath_sampling",
                "cargo ",
                "import ricemath",
                "subprocess",
            ] {
                assert!(!text.contains(bad), "{dir}/{name} contains {bad}");
            }
            seen += 1;
        }
    }
    assert!(seen >= 3, "only {seen} generator files");
    let head = read("tests/sverif/generated/fresh_points.tsv");
    assert!(head.starts_with("# generator: tools/sverif/fresh_points.py"));
}

/// The number after `label` in a `label: N` part of a count line.
fn count_after(line: &str, label: &str) -> Option<usize> {
    line.split(';')
        .find(|p| p.to_lowercase().contains(label))
        .and_then(|p| p.rsplit(':').next())
        .and_then(|n| n.trim().trim_end_matches('.').parse().ok())
}

#[test]
fn mutant_docs_count_every_missed_mutant_with_a_reason() {
    // D7.5: in each docs/mutants file the count line adds up (missed = killed + equivalent +
    // not yet killed); the equivalent table has that many rows, each with a reason; each
    // mutant not yet killed is listed with what it needs.
    let docs = files("docs/mutants", "md");
    assert!(docs.len() >= 4);
    for (name, text) in docs {
        let line = text
            .lines()
            .find(|l| l.to_lowercase().contains("killed by this row"))
            .unwrap_or_else(|| panic!("{name}: no count line"));
        let missed = line
            .split(';')
            .next()
            .and_then(|p| p.rsplit(':').next())
            .unwrap()
            .trim()
            .parse::<usize>()
            .unwrap();
        let killed = count_after(line, "killed by this row").unwrap();
        let equiv = count_after(line, "equivalent").unwrap();
        let open = count_after(line, "not yet killed").unwrap_or(0);
        assert_eq!(missed, killed + equiv + open, "{name}: {line}");
        // Equivalent rows: tables whose third header column is a reason.
        let mut rows = 0;
        let mut in_table = false;
        for l in text.lines() {
            let cols: Vec<&str> = l.split(" | ").collect();
            if l.starts_with("| Location") {
                let third = cols.get(2).map_or("", |c| c.trim_end_matches(" |").trim());
                in_table =
                    ["Reason", "Checkable reason", "Why it equals the real code"].contains(&third);
                continue;
            }
            if !l.starts_with('|') {
                in_table = false;
                continue;
            }
            if in_table && !l.starts_with("|---") && !l.starts_with("| ---") {
                let reason = cols.get(2).map_or("", |c| c.trim_end_matches('|').trim());
                assert!(reason.len() > 10, "{name}: no reason: {l}");
                let first = cols[0];
                let n = first
                    .find(" mutants)")
                    .and_then(|e| first[..e].rsplit('(').next())
                    .and_then(|n| n.parse::<usize>().ok())
                    .unwrap_or(1);
                rows += n;
            }
        }
        assert_eq!(rows, equiv, "{name}: equivalent rows");
        let listed = text
            .split("## Not killed by this row")
            .nth(1)
            .map_or(0, |s| {
                // One mutant per bullet, two for a bullet of `lines A and B`.
                let bullets = s.lines().filter(|l| l.starts_with("- src/"));
                bullets
                    .map(|l| if l.contains(" lines ") { 2 } else { 1 })
                    .sum::<usize>()
            });
        assert_eq!(listed, open, "{name}: mutants not yet killed");
        if open > 0 {
            assert!(
                text.contains("Each needs an input"),
                "{name}: no reason for the open mutants"
            );
        }
    }
}

// ---- SVERIF-FIX-R2-3: law tests (D2.16, D4.6 to D4.8, D4.14) and the D4 properties ----

/// A source that gives `first` (when set), then the words of a `SplitMix64`; it counts the words it
/// gives (D4.2, D4.13).
struct Tally(Option<u64>, rng::SplitMix64, u64);
impl RandomSource for Tally {
    fn next_u64(&mut self) -> u64 {
        self.2 += 1;
        self.0.take().unwrap_or_else(|| self.1.next_u64())
    }
}

fn tally(first: Option<u64>, seed: u64) -> Tally {
    Tally(first, rng::SplitMix64::new(seed), 0)
}

fn to_f(v: u64) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}

use core::fmt::Write as _;
use std::path::Path;
type Res = Result<f64, Error>;
/// One law sampler: a draw from a fixed-seed source.
type Law = fn(&mut Tally) -> Res;

/// Write 1e5 draws (D2.16) to a sample file for `tools/sverif/fresh_points.py --law`: the head
/// line, then the values.
fn law_file(dir: &Path, name: &str, head: &str, seed: u64, mut f: impl FnMut(&mut Tally) -> Res) {
    let (mut g, mut text) = (tally(None, seed), format!("{head}\n"));
    for _ in 0..100_000 {
        writeln!(text, "{:e}", f(&mut g).expect(name)).expect("format");
    }
    std::fs::write(dir.join(format!("{name}.txt")), text).expect("write sample");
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

/// Rank, as a sample value, of a k-subset of 0..n among all k-subsets in mask order.
fn subset_rank(n: u32, k: u32, members: impl Iterator<Item = u64>) -> f64 {
    let mask: u64 = members.map(|m| 1_u64 << m).sum();
    let mut all = (0..1_u64 << n).filter(|m| m.count_ones() == k);
    to_f(all.position(|m| m == mask).expect("subset") as u64)
}

/// Head of a chi-squared file with `n` equally likely classes.
fn flat(n: usize) -> String {
    format!("chisqw{}", " 1".repeat(n))
}

/// Write every law sample to a temporary folder and check it with scipy at level 1e-3.
/// Skipped (returns) when python3 with scipy, numpy and mpmath is not installed: the gate needs
/// only the Python standard library.
#[test]
fn law_tests_ks_and_chi_squared_with_scipy() {
    if !tool_present("python3", "--version") {
        return;
    }
    let python = || std::process::Command::new("python3");
    let check = ["-c", "import scipy, numpy, mpmath"];
    if !python()
        .args(check)
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return;
    }
    let dir = std::env::temp_dir().join(format!("sverif-law-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary folder");
    for (seed, (name, head, f)) in (7001..).zip(continuous_laws()) {
        law_file(&dir, name, &format!("ks {head}"), seed, f);
    }
    discrete_law_files(&dir);
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/sverif/fresh_points.py");
    let out = python().args([script, "--law"]).arg(&dir).output();
    std::fs::remove_dir_all(&dir).expect("remove temporary folder");
    let out = out.expect("run fresh_points.py");
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let (report, err) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "law test failed:\n{report}\n{err}");
    assert_eq!(report.lines().count(), 39, "files checked:\n{report}");
}

/// Continuous samplers (D2.16, D4.3, D4.4, D4.14) for kstest against the scipy cdf. The first 6 are
/// the inversion samplers (D4.13).
#[rustfmt::skip]
fn continuous_laws() -> [(&'static str, &'static str, Law); 25] {
    use ricemath_sampling::bernoulli::poisson;
    use ricemath_sampling::gamma::fisher_f;
    use ricemath_sampling::normal::{normal_between, normal_truncated};
    // D4.3 in law: weibull(k = 1, s) is exponential(1 / s). D4.4: chi_squared(k) is gamma(k/2, 2);
    // the student_t, beta, fisher_f, pareto and chi_squared rows test the whole law, moments too.
    // D4.14: limits at a large parameter. One row per line: the table reads as the D2.16 list.
    [
        ("exponential", "expon scale=0.5", |g| exponential(2.0, g)),
        ("weibull", "weibull_min 1.5 scale=2", |g| weibull(1.5, 2.0, g)),
        ("gumbel", "gumbel_r loc=0.5 scale=2", |g| gumbel(0.5, 2.0, g)),
        ("logistic", "logistic loc=0.5 scale=2", |g| logistic(0.5, 2.0, g)),
        ("cauchy", "cauchy loc=-1 scale=3", |g| cauchy(-1.0, 3.0, g)),
        ("pareto", "pareto 2.5 scale=1.5", |g| pareto(2.5, 1.5, g)),
        ("standard_normal", "norm", |g| standard_normal(g)),
        ("normal", "norm loc=0.5 scale=2", |g| normal(0.5, 2.0, g)),
        ("normal_tail", "truncnorm 1.5 inf", |g| normal_tail(1.5, g)),
        ("normal_truncated", "truncnorm -1 2", |g| normal_truncated(-1.0, 2.0, g)),
        ("normal_between", "truncnorm -0.5 1.5 loc=10 scale=2", |g| normal_between(10.0, 2.0, 9.0, 13.0, g)),
        ("gamma_small", "gamma 0.35 scale=4", |g| gamma(0.35, 4.0, g)),
        ("gamma", "gamma 2.25 scale=1.5", |g| gamma(2.25, 1.5, g)),
        ("beta", "beta 1.5 2.5", |g| beta(1.5, 2.5, g)),
        ("chi_squared", "chi2 7", |g| chi_squared(7.0, g)),
        ("student_t", "t 4", |g| student_t(4.0, g)),
        ("fisher_f", "f 5 8", |g| fisher_f(5.0, 8.0, g)),
        ("uniform_fine", "uniform", |g| Ok(uniform_fine(g))),
        ("exponential_f32", "expon scale=0.5", |g| exponential(2.0_f32, g).map(f64::from)),
        ("standard_normal_f32", "norm", |g| standard_normal::<f32, _>(g).map(f64::from)),
        ("gamma_f32", "gamma 2.25 scale=1.5", |g| gamma(2.25_f32, 1.5, g).map(f64::from)),
        ("d4_3_weibull_k1", "expon scale=2", |g| weibull(1.0, 2.0, g)),
        ("d4_4_chi_squared_gamma", "gamma 3.5 scale=2", |g| chi_squared(7.0, g)),
        ("d4_14_student_t_large", "norm", |g| student_t(1e6, g)),
        ("d4_14_poisson_large", "norm loc=1e7 scale=3162.2776601683795", |g| poisson(1e7_f64, g).map(to_f)),
    ]
}

/// Discrete samplers (D2.16, D4.6 to D4.8): chisquare against the scipy pmf or the weights.
fn discrete_law_files(dir: &Path) {
    use ricemath_sampling::alias::{alias_build, alias_sample};
    use ricemath_sampling::bernoulli::{
        bernoulli, bernoulli_ratio, binomial, geometric, hypergeometric, poisson,
    };
    use ricemath_sampling::subset::{choose_sorted, reservoir_offer};
    use ricemath_sampling::uniform::shuffle;
    // D4.11: the bernoulli, bernoulli_ratio and geometric rows test their frequencies.
    #[rustfmt::skip]
    let laws: [(&str, &str, Law); 9] = [
        ("poisson", "chisq poisson 3.5", |g| poisson(3.5_f64, g).map(to_f)),
        ("poisson_40", "chisq poisson 40", |g| poisson(40.0_f64, g).map(to_f)),
        ("binomial", "chisq binom 12 0.3", |g| binomial(12, 0.3_f64, g).map(to_f)),
        ("binomial_200", "chisq binom 200 0.6", |g| binomial(200, 0.6_f64, g).map(to_f)),
        ("geometric", "chisq geom 0.2 loc=-1", |g| geometric(0.2_f64, g).map(to_f)),
        ("hypergeometric", "chisq hypergeom 50 20 35", |g| hypergeometric(50, 20, 35, g).map(to_f)),
        ("bernoulli", "chisqw 0.7 0.3", |g| bernoulli(0.3_f64, g).map(|b| to_f(b.into()))),
        ("bernoulli_ratio", "chisqw 4 3", |g| bernoulli_ratio(3, 7, g).map(|b| to_f(b.into()))),
        ("uniform_below", "chisqw 1 1 1 1 1 1 1", |g| uniform_below(7, g).map(to_f)),
    ];
    for (seed, (name, head, f)) in (7101..).zip(laws) {
        law_file(dir, name, head, seed, f);
    }
    // D4.6: alias frequencies match weight / sum; a zero weight is never drawn.
    let weights = [3_u64, 0, 1, 6, 2];
    let (mut t, mut a, mut w) = ([0_u64; 5], [0_u32; 5], [0_u32; 5]);
    let total = alias_build(&weights, &mut t, &mut a, &mut w).expect("build");
    assert_eq!(total, weights.iter().sum::<u64>(), "table total");
    law_file(dir, "d4_6_alias", "chisqw 3 0 1 6 2", 7110, |g| {
        let i = alias_sample(&t, &a, total, g)?;
        assert_ne!(i, 1, "zero weight drawn");
        Ok(to_f(i as u64))
    });
    // D4.7: shuffle gives a permutation; all 120 permutations of 5 are equally likely.
    law_file(dir, "d4_7_shuffle", &flat(120), 7111, |g| {
        let mut p = [0_u8, 1, 2, 3, 4];
        shuffle(&mut p, g)?;
        let mut s = p;
        s.sort_unstable();
        assert_eq!(s, [0, 1, 2, 3, 4], "not a permutation");
        Ok(to_f(perm_rank(&p)))
    });
    // D4.8: choose_sorted gives every 3-subset of 6 with the same probability.
    law_file(dir, "d4_8_choose_sorted", &flat(20), 7112, |g| {
        let mut out = [0_u64; 3];
        choose_sorted(6, &mut out, g)?;
        assert!(out.windows(2).all(|p| p[0] < p[1]) && out[2] < 6, "{out:?}");
        Ok(subset_rank(6, 3, out.into_iter()))
    });
    // D4.8: reservoir_offer over a stream of 8 keeps each 3-subset with the same probability.
    law_file(dir, "d4_8_reservoir", &flat(56), 7113, |g| {
        let (mut items, mut seen) = ([0_u64; 3], 0_u64);
        (0..8).try_for_each(|item| reservoir_offer(&mut items, &mut seen, item, g))?;
        Ok(subset_rank(8, 3, items.into_iter()))
    });
    // D4.9: with equal weights the weighted reservoir keeps each 2-subset of 5 equally often.
    law_file(dir, "d4_9_weighted_reservoir", &flat(10), 7114, |g| {
        Ok(subset_rank(5, 2, reservoir_of_2(&[1.0; 5], g).into_iter()))
    });
}

/// D4.2: logistic and cauchy with the side bit flipped (same later words) mirror about the
/// location.
#[test]
fn d4_2_side_bit_mirrors_logistic_and_cauchy() {
    type Draw = fn(f64, f64, &mut Tally) -> Result<f64, Error>;
    let draws: [Draw; 2] = [|l, s, g| logistic(l, s, g), |l, s, g| cauchy(l, s, g)];
    let side = |w: u64, seed: u64| tally(Some(w), seed);
    for seed in 1..1000_u64 {
        for (loc, s) in [(0.5_f64, 2.0_f64), (-40.0, 0.125)] {
            for f in draws {
                let x = f(loc, s, &mut side(seed, seed)).expect("x") - loc;
                let y = f(loc, s, &mut side(seed | 1 << 63, seed)).expect("y") - loc;
                let tol = 4.0 * f64::EPSILON * (x.abs() + loc.abs());
                assert!((x + y).abs() <= tol, "seed {seed}: {x} vs {y}");
            }
        }
    }
}

macro_rules! range_end_checks {
    ($t:ty, $m:expr, $limit:expr) => {{
        use ricemath_sampling::bernoulli::{bernoulli, binomial, geometric, poisson};
        use ricemath_sampling::normal::normal_truncated;
        use ricemath_sampling::subset::reservoir_skip_next;
        use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
        let (one, zero, tiny): ($t, $t, $t) = (1.0, 0.0, <$t>::from_bits(1));
        let up = |x: $t| <$t>::from_bits(x.to_bits() + 1);
        let down = |x: $t| <$t>::from_bits(x.to_bits() - 1);
        // Subnormal inputs (from_bits(1), the largest): finite Ok, NoValue or InvalidInput.
        subnormal_checks([tiny, down(<$t>::MIN_POSITIVE), -tiny, -down(<$t>::MIN_POSITIVE)]);
        let g = &mut rng::SplitMix64::new(4242);
        // "finite > 0": rejects 0 and -0, accepts from_bits(1); then the ends of sd >= 0, 0 <= a
        // <= 2^32, p in [0, 1] or (0, 1], n < 2^M, mean in [0, 2^M), 0 < w < 1, weight >= 0, lo < hi.
        for (x, rejected) in [(zero, true), (-zero, true), (tiny, false)] {
            for (arg, kind, r) in cases(x, g) {
                match (kind, rejected) {
                    ('p', true) => names(r, arg, &format!("{arg} = {x}")),
                    ('p', false) => accepted(r, arg),
                    _ => {}
                }
            }
        }
        assert_eq!(normal(one, zero, g).expect("sd 0"), one);
        names(normal(one, -tiny, g), "standard_deviation", "sd -tiny");
        accepted(fin(normal_tail(zero, g)), "a = 0");
        names(normal_tail(-tiny, g), "a", "a = -tiny");
        let a_max: $t = 65_536.0 * 65_536.0;
        assert!(normal_tail(a_max, g).expect("a = 2^32") >= a_max);
        names(normal_tail(up(a_max), g), "a", "a above 2^32");
        bernoulli(-zero, g).expect("p = -0");
        names(bernoulli(-tiny, g), "p", "p = -tiny");
        assert!(bernoulli(one, g).expect("p = 1"));
        names(bernoulli(up(one), g), "p", "p above 1");
        assert_eq!(geometric(one, g).expect("p = 1"), 0);
        names(geometric(up(one), g), "p", "geometric p above 1");
        assert_eq!(binomial(7, one, g).expect("p = 1"), 7);
        names(binomial(7, up(one), g), "p", "binomial p above 1");
        names(binomial(7, -tiny, g), "p", "binomial p = -tiny");
        let m: u64 = 1 << $m;
        binomial(m - 1, zero, g).expect("n = 2^M - 1");
        names(binomial(m, zero, g), "n", "n = 2^M");
        names(poisson(-tiny, g), "mean", "mean -tiny");
        let limit: $t = $limit;
        poisson(down(limit), g).expect("mean below 2^M");
        names(poisson(limit, g), "mean", "mean 2^M");
        names(reservoir_skip_next(3, &mut one.clone(), g), "w", "w = 1");
        accepted(ok(reservoir_skip_next(3, &mut down(one), g)), "w below 1");
        weighted_reservoir_offer(&mut [0; 2], &mut [zero; 2], &mut 0, 1, zero, g).expect("0");
        assert!((down(one)..=one).contains(&normal_truncated(down(one), one, g).expect("lo < hi")));
        names(normal_truncated(one, one, g), "upper", "lower = upper");
    }};
}

#[test]
fn range_note_ends_on_both_sides() {
    range_end_checks!(f64, 53, 9_007_199_254_740_992.0);
    range_end_checks!(f32, 24, 16_777_216.0);
}

#[test]
fn f32_overflow_is_an_error_where_f64_is_ok() {
    // The same decimal text read as f64 and as f32 (as a binding would convert it).
    let (big, big32): (f64, f32) = ("1e300".parse().expect("f64"), "1e300".parse().expect("f32"));
    let g = &mut rng::SplitMix64::new(8);
    assert!(weibull(1.0, big, g).expect("f64").is_finite());
    names(weibull(1.0, big32, g), "scale", "weibull f32");
    assert!(gamma(1.0, big, g).expect("f64").is_finite());
    names(gamma(1.0, big32, g), "scale", "gamma f32");
    assert!(normal(big, 1.0, g).expect("f64").is_finite());
    names(normal(big32, 1.0, g), "mean", "normal f32");
    assert!(exponential(1.0 / big, g).expect("f64").is_finite());
    let small32: f32 = "1e-300".parse().expect("f32");
    names(exponential(small32, g), "rate", "1e-300 as f32 is 0");
    // f32 scale MAX overflows on most words: NoValue, never an infinite Ok.
    for _ in 0..50 {
        accepted(fin(normal(0.0, f32::MAX, g)), "normal f32 MAX");
        accepted(fin(exponential(f32::MIN_POSITIVE, g)), "exp");
    }
}

#[test]
fn ziggurat_tail_and_normal_tail_beyond_12_5() {
    let g = &mut rng::SplitMix64::new(99);
    let z = |g: &mut rng::SplitMix64| standard_normal::<f64, _>(g).expect("z");
    let big = (0..200_000).filter(|_| z(g).abs() > 3.5).count();
    // P(|z| > 3.5) = 4.65e-4: about 93 of 200000.
    assert!(big > 40 && big < 160, "tail count {big}");
    for a in [12.5_f64, 13.0, 40.0].repeat(100) {
        let v = normal_tail(a, g).expect("tail");
        assert!(v >= a && v.is_finite(), "{a}: {v}");
    }
    assert!(normal_tail(12.5_f32, g).expect("tail f32") >= 12.5);
}

#[test]
fn gamma_shape_switch_at_one_is_continuous() {
    let below = f64::from_bits(1.0_f64.to_bits() - 1);
    for shape in [below, 1.0, 1.0 + f64::EPSILON] {
        let g = &mut rng::SplitMix64::new(555);
        let mut draw = || gamma(shape, 1.0, g).expect("gamma");
        let sum: f64 = (0..40_000).map(|_| draw()).sum();
        assert!(
            (sum / 40_000.0 - 1.0).abs() < 0.03,
            "{shape}: {sum} (mean 1, se 0.005)"
        );
    }
    let b32 = f32::from_bits(1.0_f32.to_bits() - 1);
    for s32 in [b32, 1.0, 1.0 + f32::EPSILON] {
        let v = gamma(s32, 1.0, &mut rng::SplitMix64::new(1));
        assert!(v.expect("f32").is_finite());
    }
}

#[test]
fn stratified_and_latin_hypercube_ends() {
    let g = &mut rng::SplitMix64::new(6);
    names(stratified::<f64, _>(&mut [], g), "out", "stratified 0");
    let mut one = [9.0_f64];
    stratified(&mut one, g).expect("one sample");
    assert!((0.0..1.0).contains(&one[0]));
    names(latin_hypercube::<f64, _>(0, &mut [], &mut [], g), "n", "0");
    let r = latin_hypercube::<f64, _>(2, &mut [], &mut [0; 2], g);
    assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
    let mut out = [0.0_f64; 3];
    latin_hypercube(1, &mut out, &mut [0], g).expect("n 1, 3 dims");
    assert!(out.iter().all(|v| (0.0..1.0).contains(v)));
    for (outs, perms, arg) in [(4, 1, "perm"), (4, 3, "perm"), (3, 2, "out"), (5, 2, "out")] {
        let r = latin_hypercube(2, &mut vec![0.0_f64; outs], &mut vec![0; perms], g);
        names(r, arg, &format!("out {outs}, perm {perms}"));
    }
}

#[test]
fn weighted_reservoir_ends() {
    use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer as offer;
    let mut c = Counting(0);
    let (mut items, mut keys, mut len) = ([0_u64; 2], [0.0_f64; 2], 0_usize);
    offer(&mut items, &mut keys, &mut len, 5, 0.0, &mut c).expect("weight 0");
    assert_eq!((c.0, len), (0, 0), "weight 0 drew a word or was kept");
    for bad in [-1.0, f64::NAN, f64::INFINITY, -f64::from_bits(1)] {
        let r = offer(&mut items, &mut keys, &mut len, 5, bad, &mut c);
        names(r, "weight", &format!("weight {bad}"));
    }
    let g = &mut rng::SplitMix64::new(3);
    offer(&mut items, &mut keys, &mut len, 5, f64::from_bits(1), g).expect("subnormal weight");
    assert!(keys.iter().all(|k| !k.is_nan()));
    let r = offer::<f64, _>(&mut [], &mut [], &mut 0, 5, 1.0, g);
    names(r, "items", "capacity 0");
}

#[test]
fn d1_4_range_ends() {
    use ricemath_sampling::bernoulli::{binomial, hypergeometric, multinomial, poisson};
    use ricemath_sampling::gamma::dirichlet;
    use ricemath_sampling::normal::{cholesky_lower, normal_truncated, unit_sphere};
    let mut c = Counting(0);
    assert_eq!(poisson(0.0_f64, &mut c).expect("mean 0"), 0);
    assert_eq!(binomial(0, 0.5_f64, &mut c).expect("n 0"), 0);
    assert_eq!(hypergeometric(10, 4, 0, &mut c).expect("draws 0"), 0);
    assert_eq!(hypergeometric(10, 4, 10, &mut c).expect("all"), 4);
    assert_eq!(c.0, 0, "an endpoint drew a word");
    let g = &mut rng::SplitMix64::new(17);
    let mut out = [0_u64; 3];
    multinomial(50, &[2.0_f64, 3.0, 5.0], &mut out, g).expect("sum 10");
    assert_eq!(out.iter().sum::<u64>(), 50);
    let mut p = [0.0_f64; 3];
    dirichlet(&[0.1, 0.2, 0.05], &mut p, g).expect("alpha below 1");
    assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12 && p.iter().all(|&v| v >= 0.0));
    let not_pd = cholesky_lower(&[1.0_f64, 2.0, 2.0, 1.0], 2, &mut [0.0; 4]);
    names(not_pd, "covariance", "not positive definite");
    names(normal_truncated(2.0_f64, 2.0, g), "upper", "a = b");
    for _ in 0..100 {
        assert!((30.0..=31.0).contains(&normal_truncated(30.0_f64, 31.0, g).expect("far tail")));
        assert!((-31.0..=-30.0).contains(&normal_truncated(-31.0_f32, -30.0, g).expect("f32")));
    }
    names(unit_sphere::<f64, _>(&mut [], g), "out", "dimension 0");
    let mut one = [0.0_f64];
    unit_sphere(&mut one, g).expect("dimension 1");
    assert_eq!(one[0].abs().to_bits(), 1.0_f64.to_bits(), "{one:?}");
}

/// The mean of `n` draws of `draw` is within `tol` of `mean`.
fn mean_within(mut draw: impl FnMut() -> u64, n: u32, mean: f64, tol: f64, what: &str) {
    let s = (0..n).map(|_| draw()).sum::<u64>();
    let m = f64::from(u32::try_from(s).expect("sum fits in u32")) / f64::from(n);
    assert!((m - mean).abs() < tol, "{what}: mean {m}, want {mean}");
}

#[test]
fn method_switches_keep_the_mean() {
    use ricemath_sampling::bernoulli::{binomial, hypergeometric, poisson};
    let (g, n) = (&mut rng::SplitMix64::new(31), 20_000_u32);
    for mean in [0.5_f64, 5.0, 9.9, 10.1, 15.0, 29.9, 30.1, 100.0, 1e4] {
        let tol = 6.0 * (mean / f64::from(n)).sqrt();
        mean_within(|| poisson(mean, g).expect("p"), n, mean, tol, "poisson");
    }
    for (t, p) in [(10_u32, 0.3), (30, 0.5), (100, 0.1), (1000, 0.9)] {
        let mean = f64::from(t) * p;
        let tol = 6.0 * (mean * (1.0 - p) / f64::from(n)).sqrt();
        let b = || binomial(t.into(), p, g).expect("binomial");
        mean_within(b, n, mean, tol, "binomial");
    }
    for (pop, succ, draws) in [(100_u32, 30_u32, 10_u32), (100, 30, 90), (1000, 500, 400)] {
        let mean = f64::from(draws) * f64::from(succ) / f64::from(pop);
        let h = || hypergeometric(pop.into(), succ.into(), draws.into(), g).expect("hyper");
        mean_within(h, n, mean, 0.05 * mean.max(1.0), "hypergeometric");
    }
}

/// Calls every public function with valid inputs; any result is fine, a panic is not.
fn every_public_function<R: RandomSource>(g: &mut R) {
    use ricemath_sampling::alias::{alias_build, alias_sample};
    use ricemath_sampling::bernoulli::{bernoulli_ratio, binomial, hypergeometric, poisson};
    use ricemath_sampling::normal::{normal_truncated, unit_ball, unit_sphere};
    use ricemath_sampling::stratified::latin_hypercube_centered_f32 as lhc32;
    use ricemath_sampling::stratified::{jittered_grid, latin_hypercube_centered as lhc};
    use ricemath_sampling::subset::{choose_sorted, reservoir_offer, reservoir_skip_start};
    use ricemath_sampling::uniform::{shuffle, uniform_open};
    // The float functions of `cases`, both sides of the gamma and poisson method switches.
    for (x, y) in [(0.5_f64, 0.5_f32), (2.5, 2.5)] {
        let _ = (cases(x, g), cases(y, g), poisson(80.0 * x, g));
    }
    let _ = binomial(5000, 0.6_f32, g);
    let _ = normal_truncated(5.0_f32, 9.0, g);
    let _ = (bernoulli_ratio(3, 7, g), hypergeometric(100, 40, 30, g));
    let (mut t, mut a, mut w) = ([0_u64; 3], [0_u32; 3], [0_u32; 3]);
    if let Ok(total) = alias_build(&[3, 1, 2], &mut t, &mut a, &mut w) {
        let _ = alias_sample(&t, &a, total, g);
    }
    let _ = (standard_normal::<f64, _>(g), uniform_below(10, g));
    let _ = unit_sphere(&mut [0.0_f64; 3], g);
    let _ = unit_ball(&mut [0.0_f32; 2], g);
    let _ = uniform_open::<f64>(g.next_u64());
    let _ = (uniform_fine::<f64, _>(g), uniform_fine::<f32, _>(g));
    let _ = (shuffle(&mut [1, 2, 3], g), choose_sorted(9, &mut [0; 3], g));
    let (mut items, mut seen) = ([0_u64; 2], 0_u64);
    for i in 0..5 {
        let _ = reservoir_offer(&mut items, &mut seen, i, g);
    }
    let _ = reservoir_skip_start::<f64, _>(3, g);
    let _ = stratified(&mut [0.0_f64; 4], g);
    let _ = latin_hypercube(3, &mut [0.0_f64; 6], &mut [0; 3], g);
    let _ = lhc(3, &mut [0.0_f64; 6], &mut [0; 3], g);
    let _ = lhc32(3, &mut [0.0_f32; 6], &mut [0; 3], g);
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

/// D4.3: `normal(m, s) = m + s * standard_normal` and `exponential(r) = exponential(1) / r` for the
/// same words, within a few ulp.
#[test]
fn d4_3_identities_on_the_same_words() {
    let g = |seed| rng::SplitMix64::new(seed);
    let (m, s) = (1.25_f64, 3.5_f64);
    for seed in 0..2000_u64 {
        let z: f64 = standard_normal(&mut g(seed)).expect("z");
        let y = normal(m, s, &mut g(seed)).expect("normal");
        assert!((y - (m + s * z)).abs() <= 4.0 * f64::EPSILON * (m.abs() + (s * z).abs()));
        let e1: f64 = exponential(1.0, &mut g(seed)).expect("e1");
        let er = exponential(2.5, &mut g(seed)).expect("er");
        assert!(
            (er - e1 / 2.5).abs() <= 4.0 * f64::EPSILON * er.abs(),
            "{er}"
        );
    }
}

/// D4.9: weighted reservoir inclusion grows with the weight 1 to 5 (equal weights: law test).
#[test]
fn d4_9_weighted_reservoir_frequencies() {
    let (mut g, mut hits) = (rng::SplitMix64::new(9001), [0_u32; 5]);
    for i in (0..10_000).flat_map(|_| reservoir_of_2(&[1.0, 2.0, 3.0, 4.0, 5.0], &mut g)) {
        hits[usize::try_from(i).expect("index")] += 1;
    }
    assert!(hits.windows(2).all(|p| p[0] < p[1]), "{hits:?}");
}

/// The 2 items that `weighted_reservoir_offer` keeps from a stream with the given weights.
fn reservoir_of_2(weights: &[f64], g: &mut impl RandomSource) -> [u64; 2] {
    let (mut items, mut keys, mut len) = ([0_u64; 2], [0.0_f64; 2], 0_usize);
    for (item, &w) in (0_u64..).zip(weights) {
        ricemath_sampling::weighted_reservoir_offer(&mut items, &mut keys, &mut len, item, w, g)
            .expect("offer");
    }
    items
}

/// True when the `n` points lie in [0, 1) with one in each stratum `[j / n, (j + 1) / n)`.
fn one_per_stratum(xs: impl Iterator<Item = f64>, n: u32) -> bool {
    let stratum = |x: f64| (1..n).filter(|&j| f64::from(j) / f64::from(n) <= x).count();
    // A point outside [0, 1) is dropped, so the count no longer matches.
    let inside = xs.filter(|x| (0.0..1.0).contains(x));
    let mut seen: Vec<usize> = inside.map(stratum).collect();
    seen.sort_unstable();
    seen.into_iter().eq(0..usize::try_from(n).expect("n"))
}

/// D4.10: one point per stratum, one per stratum in each dimension, all in [0, 1).
#[test]
fn d4_10_strata_buckets() {
    let mut g = rng::SplitMix64::new(10_001);
    for _ in 0..200 {
        let mut out = [0.0_f64; 8];
        stratified(&mut out, &mut g).expect("stratified");
        assert!(one_per_stratum(out.into_iter(), 8), "{out:?}");
        let mut lh = [0.0_f64; 18];
        latin_hypercube(6, &mut lh, &mut [0; 6], &mut g).expect("lhs");
        let dim = |d| one_per_stratum(lh.iter().skip(d).step_by(3).copied(), 6);
        assert!((0..3).all(dim), "{lh:?}");
    }
}

/// D4.12: L L^T = A, the multivariate normal covariance, the sphere and ball norms.
#[test]
fn d4_12_matrices_and_norms() {
    use ricemath_sampling::normal::{cholesky_lower, multivariate_normal, unit_ball, unit_sphere};
    let cov = [4.0_f64, 1.2, -0.6, 1.2, 2.25, 0.3, -0.6, 0.3, 1.0];
    let (mut l, mut acc, mut g) = ([0.0_f64; 9], [0.0_f64; 9], rng::SplitMix64::new(12_001));
    cholesky_lower(&cov, 3, &mut l).expect("cholesky");
    let mean = [1.0_f64, -2.0, 0.5];
    let n = 100_000_u32;
    for _ in 0..n {
        let mut x = [0.0_f64; 3];
        multivariate_normal(&mean, &l, &mut x, &mut g).expect("mvn");
        for (ij, a) in acc.iter_mut().enumerate() {
            *a += (x[ij / 3] - mean[ij / 3]) * (x[ij % 3] - mean[ij % 3]);
        }
    }
    for (ij, (s, c)) in acc.iter().zip(cov).enumerate() {
        let (i, j) = (ij / 3, ij % 3);
        let llt: f64 = (0..3).map(|k| l[i * 3 + k] * l[j * 3 + k]).sum();
        assert!((llt - c).abs() <= 1e-14 * 4.0, "L L^T ({i},{j}) {llt}");
        // Standard error of a covariance entry: sqrt((A_ii A_jj + A_ij^2) / n); 5 of them.
        let est = s / f64::from(n);
        let se = ((cov[i * 4] * cov[j * 4] + c * c) / f64::from(n)).sqrt();
        assert!((est - c).abs() <= 5.0 * se, "cov[{ij}] = {est}");
    }
    let norm = |v: &[f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    for _ in 0..10_000 {
        let (mut s, mut b) = ([0.0_f64; 3], [0.0_f64; 3]);
        unit_sphere(&mut s, &mut g).expect("sphere");
        unit_ball(&mut b, &mut g).expect("ball");
        let ok = (norm(&s) - 1.0).abs() <= 4.0 * f64::EPSILON && norm(&b) <= 1.0;
        assert!(ok, "{s:?} {b:?}");
    }
}

/// D4.13: the same words give the same sample and word count (every continuous law sampler); an
/// inversion sampler takes one side word, then the words of one `uniform_fine` (its stub doc).
#[test]
fn d4_13_determinism_and_word_counts() {
    for seed in 0..500_u64 {
        let mut u = tally(None, seed);
        u.next_u64();
        let _: f64 = uniform_fine(&mut u);
        for (i, (name, _, f)) in continuous_laws().into_iter().enumerate() {
            let (mut a, mut b) = (tally(None, seed), tally(None, seed));
            let (x, y) = (f(&mut a).expect(name), f(&mut b).expect(name));
            assert_eq!((x.to_bits(), a.2), (y.to_bits(), b.2), "{name} seed {seed}");
            assert!(a.2 >= 1 && (i >= 6 || a.2 == u.2), "{name} seed {seed}");
        }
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
        // The number forms of other languages come with their own task.
        .filter(|n| {
            n == "bernoulli_ratio"
                || !["_ratio", "_i64"].iter().any(|ending| {
                    n.strip_suffix(ending)
                        .is_some_and(|base| header.contains(&format!("rm_sampling_{base}(")))
                })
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
        // von_mises is in the C library only for now; the other languages follow in later rows
        // (docs/expansion/von-mises.md). Its C export is checked in capi/tests/von_mises.rs.
        .filter(|n| n != "von_mises")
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
    let py = repo_text("python/pyrmathsampling/_functions.py")
        + &repo_text("python/pyrmathsampling/__init__.py");
    let pyi = repo_text("python/pyrmathsampling/__init__.pyi");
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

/// A source that gives its words in order, then zero words.
struct Words(Vec<u64>, usize);
impl RandomSource for Words {
    fn next_u64(&mut self) -> u64 {
        self.1 += 1;
        self.0.get(self.1 - 1).copied().unwrap_or(0)
    }
}

/// The `spec/uniform.yaml` formula of `uniform_fine` in f64 arithmetic (exact for both types):
/// z leading zero bits capped at `-MIN_EXP`, t the top M - 1 bits of the next word,
/// value (2^(M-1) + t) 2^(1 - M - z - 1).
fn fine_formula(words: &[u64], m: u32, cap: u32) -> f64 {
    let (mut z, mut i) = (0_u32, 0);
    loop {
        let w = words.get(i).copied().unwrap_or(0);
        i += 1;
        if w != 0 {
            z += w.leading_zeros();
            break;
        }
        z += 64;
        if z >= cap {
            break;
        }
    }
    let z = z.min(cap);
    let t = words.get(i).copied().unwrap_or(0) >> (65 - m);
    let sig = f64::from(u32::try_from(t >> 26).unwrap_or(0)) * 2f64.powi(26)
        + f64::from(u32::try_from(t & ((1 << 26) - 1)).unwrap_or(0))
        + 2f64.powi(i32::try_from(m).unwrap_or(0) - 1);
    sig * 2f64.powi(-i32::try_from(m + z).unwrap_or(0))
}

#[test]
fn d2_2_uniform_fine_formula_and_leading_zero_word() {
    // D2.2: uniform_fine equals the spec formula on fresh words (splitmix64 from seed 900401),
    // is in (0,1), and a first word of 64 zero bits gives a value below 2^-64.
    let mut s = 900_401_u64;
    let mut next = || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = s;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    };
    let tiny = 2f64.powi(-64);
    for case in 0..200_u32 {
        let lead = if case % 2 == 0 { 0 } else { next() };
        let words = vec![lead, next() >> (case % 64), next()];
        let a: f64 = uniform_fine(&mut Words(words.clone(), 0));
        let b: f32 = uniform_fine(&mut Words(words.clone(), 0));
        let ea = fine_formula(&words, 53, 1021);
        // The f32 formula value has 24 significant bits and a normal exponent, so it is exact
        // in f64 and the widened f32 result must equal it bit for bit.
        let eb = fine_formula(&words, 24, 125);
        assert_eq!(a.to_bits(), ea.to_bits(), "f64 {words:?}");
        assert_eq!(f64::from(b).to_bits(), eb.to_bits(), "f32 {words:?}");
        assert!(a > 0.0 && a < 1.0 && b > 0.0 && b < 1.0, "{words:?}");
        if lead == 0 {
            assert!(
                a < tiny && f64::from(b) < tiny,
                "64 leading zeros {words:?}"
            );
        }
    }
    // A zero source ends at MIN_POSITIVE (spec validation).
    assert_eq!(
        uniform_fine::<f64, _>(&mut Fixed(0)).to_bits(),
        f64::MIN_POSITIVE.to_bits()
    );
    assert_eq!(
        uniform_fine::<f32, _>(&mut Fixed(0)).to_bits(),
        f32::MIN_POSITIVE.to_bits()
    );
}

/// The functions of D1.4 (SVERIF-FIX-R3-1, D2.13): rows with branch `d14` of the fresh points.
const D14: [&str; 21] = [
    "poisson",
    "binomial",
    "hypergeometric",
    "multinomial",
    "dirichlet",
    "fisher_f",
    "normal_truncated",
    "normal_between",
    "cholesky_lower",
    "multivariate_normal",
    "unit_sphere",
    "unit_ball",
    "latin_hypercube_centered",
    "latin_hypercube_centered_f32",
    "latin_hypercube_centred",
    "latin_hypercube_centred_f32",
    "jittered_grid",
    "reservoir_skip_start",
    "reservoir_skip_next",
    "alias_weights_from_float",
    "alias_build_float",
];

/// Output of one D1.4 call: exact integers first, then floats as `f64`.
type D14Out = Result<(Vec<u64>, Vec<f64>), Error>;

fn d14_parts(v: &str) -> Vec<&str> {
    if v == "-" {
        Vec::new()
    } else {
        v.split(';').collect()
    }
}

fn d14_size<N: core::str::FromStr>(v: &str) -> N
where
    N::Err: core::fmt::Debug,
{
    v.parse().expect("integer argument")
}

/// Call the D1.4 function of row `f` in type `T`; `conv` reads an argument, `back` widens.
fn d14_call<T>(f: &[&str], conv: &dyn Fn(&str) -> T, back: &dyn Fn(T) -> f64) -> D14Out
where
    T: ricemath_sampling::Float + Copy,
{
    use ricemath_sampling::bernoulli::{binomial, hypergeometric, multinomial, poisson};
    use ricemath_sampling::gamma::{dirichlet, fisher_f};
    use ricemath_sampling::normal::{
        cholesky_lower, multivariate_normal, normal_between, normal_truncated, unit_ball,
        unit_sphere,
    };
    let mut g = rng::SplitMix64::new(f[2].parse().expect("seed"));
    let a = d14_parts(f[3]);
    let b = d14_parts(f[4]);
    let av: Vec<T> = a.iter().map(|s| conv(s)).collect();
    let bv: Vec<T> = b.iter().map(|s| conv(s)).collect();
    let fl = |v: &[T]| v.iter().map(|&x| back(x)).collect::<Vec<f64>>();
    let ints = |v: Vec<u64>| (v, Vec::new());
    let zero = conv("0");
    Ok(match f[0] {
        "poisson" => ints(vec![poisson(av[0], &mut g)?]),
        "binomial" => ints(vec![binomial(d14_size::<u64>(a[0]), av[1], &mut g)?]),
        "hypergeometric" => {
            let n: Vec<u64> = a.iter().map(|s| d14_size::<u64>(s)).collect();
            ints(vec![hypergeometric(n[0], n[1], n[2], &mut g)?])
        }
        "multinomial" => {
            let mut out = vec![0_u64; bv.len()];
            multinomial(d14_size::<u64>(a[0]), &bv, &mut out, &mut g)?;
            ints(out)
        }
        "dirichlet" => {
            let mut out = vec![zero; av.len()];
            dirichlet(&av, &mut out, &mut g)?;
            (Vec::new(), fl(&out))
        }
        "fisher_f" => (Vec::new(), fl(&[fisher_f(av[0], av[1], &mut g)?])),
        "normal_truncated" => (Vec::new(), fl(&[normal_truncated(av[0], av[1], &mut g)?])),
        "normal_between" => (
            Vec::new(),
            fl(&[normal_between(av[0], av[1], av[2], av[3], &mut g)?]),
        ),
        "cholesky_lower" => {
            let mut n = 1;
            while n * n < av.len() {
                n += 1;
            }
            let mut out = vec![zero; av.len()];
            cholesky_lower(&av, n, &mut out)?;
            (Vec::new(), fl(&out))
        }
        "multivariate_normal" => {
            let mut out = vec![zero; av.len()];
            multivariate_normal(&av, &bv, &mut out, &mut g)?;
            (Vec::new(), fl(&out))
        }
        "unit_sphere" | "unit_ball" => {
            let mut out = vec![zero; d14_size::<usize>(a[0])];
            if f[0] == "unit_sphere" {
                unit_sphere(&mut out, &mut g)?;
            } else {
                unit_ball(&mut out, &mut g)?;
            }
            (Vec::new(), fl(&out))
        }
        other => return d14_call_more(other, &a, &av, back, &mut g),
    })
}

/// The rest of `d14_call`: the stratified, reservoir and alias functions of D1.4.
/// The deprecated names `latin_hypercube_centred*` forward to `latin_hypercube_centered*`
/// (src/stratified.rs), so their rows run the non-deprecated function (lint `deprecated`).
fn d14_call_more<T>(
    name: &str,
    a: &[&str],
    av: &[T],
    back: &dyn Fn(T) -> f64,
    g: &mut rng::SplitMix64,
) -> D14Out
where
    T: ricemath_sampling::Float + Copy,
{
    use ricemath_sampling::alias::{alias_build_float, alias_weights_from_float};
    use ricemath_sampling::stratified::{
        jittered_grid, latin_hypercube_centered, latin_hypercube_centered_f32,
    };
    use ricemath_sampling::subset::{reservoir_skip_next, reservoir_skip_start};
    let fl = |v: &[T]| v.iter().map(|&x| back(x)).collect::<Vec<f64>>();
    let ints = |v: Vec<u64>| (v, Vec::new());
    Ok(match name {
        "latin_hypercube_centered" | "latin_hypercube_centred" => {
            let (n, d) = (d14_size::<usize>(a[0]), d14_size::<usize>(a[1]));
            let mut out = vec![T::from_f64(0.0); n * d];
            latin_hypercube_centered(n, &mut out, &mut vec![0; n], g)?;
            (Vec::new(), fl(&out))
        }
        "latin_hypercube_centered_f32" | "latin_hypercube_centred_f32" => {
            let (n, d) = (d14_size::<usize>(a[0]), d14_size::<usize>(a[1]));
            let mut out = vec![0.0_f32; n * d];
            latin_hypercube_centered_f32(n, &mut out, &mut vec![0; n], g)?;
            (Vec::new(), out.iter().map(|&x| f64::from(x)).collect())
        }
        "jittered_grid" => {
            let (k, d) = (d14_size::<u32>(a[0]), d14_size::<usize>(a[1]));
            let cells = (0..d).fold(1_usize, |c, _| c * usize::try_from(k).expect("k"));
            let mut out = vec![T::from_f64(0.0); cells * d];
            jittered_grid(k, d, &mut out, g)?;
            (Vec::new(), fl(&out))
        }
        "reservoir_skip_start" => {
            let w: T = reservoir_skip_start(d14_size::<u64>(a[0]), g)?;
            (Vec::new(), fl(&[w]))
        }
        "reservoir_skip_next" => {
            let k = d14_size::<u64>(a[0]);
            let mut w: T = reservoir_skip_start(k, g)?;
            let (skip, slot) = reservoir_skip_next(k, &mut w, g)?;
            (vec![skip, slot], fl(&[w]))
        }
        "alias_weights_from_float" => {
            let mut scaled = vec![0_u64; av.len()];
            let lost = alias_weights_from_float(av, &mut scaled)?;
            let mut all = vec![u64::from(lost)];
            all.extend(scaled);
            ints(all)
        }
        "alias_build_float" => {
            let n = av.len();
            let (mut s, mut t) = (vec![0_u64; n], vec![0_u64; n]);
            let (mut al, mut work) = (vec![0_u32; n], vec![0_u32; n]);
            let total = alias_build_float(av, &mut s, &mut t, &mut al, &mut work)?;
            let mut all = vec![total];
            all.extend(t);
            all.extend(al.iter().map(|&x| u64::from(x)));
            ints(all)
        }
        other => panic!("not a D1.4 function: {other}"),
    })
}

fn d14_rows() -> Vec<String> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#') && l.ends_with("\td14"))
        .map(str::to_owned)
        .collect()
}

/// Check the D1.4 rows of one type against route O; return the row count.
fn fresh_d14<T>(typ: &str, eps: f64, conv: &dyn Fn(&str) -> T, back: &dyn Fn(T) -> f64) -> usize
where
    T: ricemath_sampling::Float + Copy,
{
    let (mut count, mut failed) = (0, Vec::new());
    for line in d14_rows() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[1] != typ {
            continue;
        }
        let o = d14_parts(f[5]);
        let scale: f64 = f[6].parse().expect("scale");
        count += 1;
        let good = match d14_call(&f, conv, back) {
            Ok((ints, floats)) => {
                ints.len() + floats.len() == o.len()
                    && ints.iter().zip(&o).all(|(g, w)| g.to_string() == *w)
                    && floats.iter().zip(&o[ints.len()..]).all(|(g, w)| {
                        let w: f64 = w.parse().expect("o");
                        (g - w).abs() <= FRESH_K * eps * scale
                    })
            }
            Err(_) => false,
        };
        if f[7] != "-" {
            // Route X (numpy): within 1e-6 scale of route O, as in the generator check.
            let x = d14_parts(f[7]);
            for (xv, ov) in x.iter().zip(&o) {
                let (xv, ov): (f64, f64) = (xv.parse().expect("x"), ov.parse().expect("o"));
                assert!((xv - ov).abs() <= 1e-6 * scale, "route X: {line}");
            }
        }
        if !good {
            failed.push(format!("{line}: got {:?}", d14_call(&f, conv, back)));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
    count
}

/// D2.13: each D1.4 function has 5 or more fresh rows per type, within 16 eps scale of route O.
#[test]
fn d2_13_fresh_points_of_the_d1_4_functions() {
    let n64 = fresh_d14::<f64>(
        "f64",
        f64::EPSILON,
        &|s| s.parse::<f64>().expect("f64"),
        &|v| v,
    );
    let n32 = fresh_d14::<f32>(
        "f32",
        f64::from(f32::EPSILON),
        &|s| s.parse::<f32>().expect("f32"),
        &f64::from,
    );
    let rows = d14_rows();
    for name in D14 {
        for typ in ["f64", "f32"] {
            if typ == "f64" && name.ends_with("_f32") {
                continue;
            }
            let n = rows
                .iter()
                .filter(|l| l.starts_with(&format!("{name}\t{typ}\t")))
                .count();
            assert!(n >= 5, "{name} {typ}: {n} rows");
        }
    }
    assert!(n64 >= 100 && n32 >= 100, "{n64} f64 rows, {n32} f32 rows");
}

/// D2.14 (D45): on each f32 row, the f32 result equals the f64 result of the same words and
/// the same (f32) arguments, rounded once to f32, within the f32 route tolerance.
#[test]
fn d2_14_f32_against_the_rounded_f64_result() {
    let mut count = 0;
    for line in d14_rows() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[1] != "f32" || f[0].ends_with("_f32") {
            continue;
        }
        let scale: f64 = f[6].parse().expect("scale");
        let r32 = d14_call::<f32>(&f, &|s| s.parse::<f32>().expect("f32"), &f64::from);
        let r64 = d14_call::<f64>(&f, &|s| f64::from(s.parse::<f32>().expect("f32")), &|v| v);
        let ((i32s, f32s), (i64s, f64s)) = (r32.expect("f32 call"), r64.expect("f64 call"));
        assert_eq!(i32s, i64s, "integer outputs differ: {line}");
        for (y32, y64) in f32s.iter().zip(&f64s) {
            let rounded = f64::from(<f32 as ricemath_sampling::Float>::from_f64(*y64));
            assert!(
                (y32 - rounded).abs() <= FRESH_K * f64::from(f32::EPSILON) * scale,
                "f32 {y32} against rounded f64 {rounded}: {line}"
            );
        }
        count += 1;
    }
    assert!(count >= 90, "{count} paired rows");
}

/// D2.13: no D1.4 row repeats the arguments of a row of tests/fixtures/ or tests/data/ after
/// rounding to its type (each tab field of a data row is read as a list of numbers).
#[test]
fn d1_4_fresh_points_are_not_in_fixtures_or_data() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let mut data = Vec::new();
    for sub in ["tests/fixtures", "tests/data"] {
        for (_name, text) in files(sub, "tsv") {
            data.push(text);
        }
    }
    let bits = |typ: &str, v: &str| -> Option<u64> {
        if typ == "f32" {
            v.parse::<f32>().ok().map(|x| u64::from(x.to_bits()))
        } else {
            v.parse::<f64>().ok().map(f64::to_bits)
        }
    };
    let list = |typ: &str, v: &str| -> Option<Vec<u64>> {
        v.split([';', ',', ' '])
            .filter(|s| !s.is_empty())
            .map(|s| bits(typ, s))
            .collect()
    };
    let mut checked = 0;
    for line in d14_rows() {
        let f: Vec<&str> = line.split('\t').collect();
        let base = f[0].trim_end_matches("_f32");
        let mut args = list(f[1], f[3]).expect("a");
        if f[4] != "-" {
            args.extend(list(f[1], f[4]).expect("b"));
        }
        for text in &data {
            for dl in text.lines().filter(|l| l.starts_with(&format!("{base}\t"))) {
                for field in dl.split('\t').skip(1) {
                    assert!(
                        list(f[1], field).as_ref() != Some(&args),
                        "fresh row repeats a data row: {line} / {dl}"
                    );
                }
            }
        }
        checked += 1;
    }
    assert!(checked >= 200, "{checked} rows; {dir}");
}

/// D5.15 call table: the result kind of each function for the inputs NaN, 0, -1 and the largest
/// finite value. `ok` is a success; any other entry is the argument named by `InvalidInput`.
/// The same table is copied into `capi/tests/checks.rs`, `wasm/tests/replay.mjs`,
/// `go/replay_test.go` and `python/tests/test_part1.py`; this test proves that Rust gives it.
const EDGE_KINDS: [(&str, [&str; 4]); 5] = [
    ("exponential", ["rate", "rate", "rate", "ok"]),
    ("geometric", ["p", "p", "p", "p"]),
    ("bernoulli", ["p", "ok", "p", "p"]),
    (
        "chi_squared",
        [
            "degrees_of_freedom",
            "degrees_of_freedom",
            "degrees_of_freedom",
            "ok",
        ],
    ),
    (
        "student_t",
        [
            "degrees_of_freedom",
            "degrees_of_freedom",
            "degrees_of_freedom",
            "ok",
        ],
    ),
];

fn kind<V>(result: &Result<V, Error>) -> String {
    match result {
        Ok(_) => "ok".to_owned(),
        Err(Error::InvalidInput { name, .. }) => (*name).to_owned(),
        Err(e) => format!("{e:?}"),
    }
}

fn edge_kind<T: ricemath_sampling::Float>(function: &str, x: T) -> String {
    use ricemath_sampling::{bernoulli, geometric};
    let mut g = rng::SplitMix64::new(1);
    match function {
        "exponential" => kind(&exponential(x, &mut g)),
        "geometric" => kind(&geometric(x, &mut g)),
        "bernoulli" => kind(&bernoulli(x, &mut g)),
        "chi_squared" => kind(&chi_squared(x, &mut g)),
        "student_t" => kind(&student_t(x, &mut g)),
        other => panic!("no edge function {other}"),
    }
}

#[test]
fn d5_15_edge_inputs_give_the_table_error_kind() {
    for (function, want) in EDGE_KINDS {
        let got64: Vec<String> = [f64::NAN, 0.0, -1.0, f64::MAX]
            .into_iter()
            .map(|x| edge_kind(function, x))
            .collect();
        let got32: Vec<String> = [f32::NAN, 0.0, -1.0, f32::MAX]
            .into_iter()
            .map(|x| edge_kind(function, x))
            .collect();
        assert_eq!(got64, want, "{function} f64");
        assert_eq!(got32, want, "{function} f32");
    }
}

/// D5.16 short buffers: each case gives one buffer one element too short. The other bindings
/// assert the same argument name; this test proves that Rust gives it.
#[test]
fn d5_16_short_buffer_names_the_argument() {
    use ricemath_sampling::alias::alias_build;
    let weights = [3_u64, 0, 1];
    let (mut threshold, mut alias, mut work) = ([7_u64; 3], [7_u32; 3], [7_u32; 3]);
    let short = alias_build(&weights, &mut threshold[..2], &mut alias, &mut work);
    assert_eq!(kind(&short), "threshold");
    assert_eq!(threshold, [7; 3]);
    let (mut out, mut perm) = ([7.0_f64; 4], [7_u32; 2]);
    let mut g = rng::SplitMix64::new(1);
    assert_eq!(
        kind(&latin_hypercube(2, &mut out[..3], &mut perm, &mut g)),
        "out"
    );
    assert_eq!(out[3].to_bits(), 7.0_f64.to_bits());
}

// ---- Fix row R3-3: scratch-copy mutation (D7.6) and the part checks of finding F1. ----

/// Copies a file or a folder tree (the Rust side of `cp -R`, so no other program is needed).
fn copy_tree(src: &Path, dst: &Path) {
    if src.is_dir() {
        std::fs::create_dir_all(dst).expect("copy folder");
        for entry in std::fs::read_dir(src).expect("read folder") {
            let entry = entry.expect("folder entry");
            copy_tree(&entry.path(), &dst.join(entry.file_name()));
        }
    } else {
        std::fs::copy(src, dst).expect("copy file");
    }
}

/// Copies the crate (sources, the named tests, common helpers and fixtures) to a scratch
/// folder under `target/`, applies `edit` to `file`, runs `test` there and returns the output.
fn run_mutant(name: &str, file: &str, from: &str, to: &str, test: &str) -> String {
    use std::path::PathBuf;
    use std::process::Command;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let base = root.join("target").join("sverif-mutant");
    let dir = base.join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("clean scratch copy");
    }
    std::fs::create_dir_all(dir.join("tests")).expect("scratch folder");
    let copy = |rel: &str| {
        let (src, dst) = (root.join(rel), dir.join(rel));
        copy_tree(&src, &dst);
    };
    for rel in [
        "src",
        "benches",
        "Cargo.lock",
        "README.md",
        // The crate manifest patches `ricemath-core` to this checked local copy.
        "vendor/generated/num-core",
        "tests/common",
        "tests/fixtures",
    ] {
        copy(rel);
    }
    copy(&format!("tests/{test}.rs"));
    let manifest = read("Cargo.toml").replace(r#"members = ["capi", "wasm"]"#, "members = []");
    std::fs::write(dir.join("Cargo.toml"), manifest).expect("manifest");
    let path = dir.join(file);
    let body = std::fs::read_to_string(&path).expect("mutant file");
    assert_eq!(
        body.matches(from).count(),
        1,
        "{name}: the edit site is unique"
    );
    std::fs::write(&path, body.replacen(from, to, 1)).expect("mutate");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = Command::new(cargo)
        .args([
            "test",
            "--offline",
            "--config",
            &format!(
                "patch.crates-io.ricemath-core.path={:?}",
                root.join("vendor/generated/num-core")
            ),
            "--test",
            test,
        ])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", base.join("target"))
        .output()
        .expect("cargo test in the scratch copy");
    assert!(!out.status.success(), "{name}: the mutant passed its tests");
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn d7_6_scratch_copy_mutants_fail_their_tests() {
    // One function replaced by a constant: uniform_below always returns 0.
    let out = run_mutant(
        "constant",
        "src/uniform.rs",
        "    Ok(hi)\n}",
        "    let _ = hi;\n    Ok(0)\n}",
        "uniform",
    );
    assert!(
        out.contains("test result: FAILED"),
        "constant mutant: {out}"
    );
    // One draw order changed: alias_sample draws r before i.
    let out = run_mutant(
        "order",
        "src/alias.rs",
        "    let i = uniform_below(n, rng)?;\n    let r = uniform_below(total, rng)?;",
        "    let r = uniform_below(total, rng)?;\n    let i = uniform_below(n, rng)?;",
        "alias",
    );
    assert!(out.contains("test result: FAILED"), "order mutant: {out}");
}

#[test]
fn d2_3_uniform_below_rejection_branch() {
    // n = 3: t = 2^64 mod 3 = 1, so word 0 (lo = 0) is rejected and word 1 is taken.
    let mut w = Words(vec![0, 1], 0);
    assert_eq!(uniform_below(3, &mut w).expect("n=3"), 0);
    assert_eq!(w.1, 2, "one rejected word, one accepted word");
    // lo = 1 = t is accepted: the inverse of 3 mod 2^64 gives lo = 1 and hi = 2.
    let inv3 = 0xAAAA_AAAA_AAAA_AAAB_u64;
    let mut w = Words(vec![inv3], 0);
    assert_eq!(uniform_below(3, &mut w).expect("lo = t"), 2);
    assert_eq!(w.1, 1);
    // n = 2^63 + 5: t = 2^63 - 5; word 0 is rejected, word 1 gives lo = n and hi = 0.
    let n = (1_u64 << 63) + 5;
    let mut w = Words(vec![0, 1], 0);
    assert_eq!(uniform_below(n, &mut w).expect("big n"), 0);
    assert_eq!(w.1, 2);
    // Every word rejected: NoConvergence after BELOW_ROUND_LIMIT words.
    let mut w = Words(vec![], 0);
    assert!(matches!(
        uniform_below(3, &mut w),
        Err(Error::NoConvergence { .. })
    ));
    assert_eq!(w.1, 64);
    // A power of two has t = 0 and never rejects.
    let mut w = Words(vec![], 0);
    assert_eq!(uniform_below(4, &mut w).expect("n=4"), 0);
    assert_eq!(w.1, 1);
}

/// The layer word of the ziggurat: layer `i`, sign bit, and `top` as the high bits of `u`.
fn zig_word(layer: u64, negative: bool, top: u64) -> u64 {
    top | (u64::from(negative) << 8) | layer
}

#[test]
fn d3_9_ziggurat_words_per_branch() {
    let z = |words: Vec<u64>| {
        let mut w = Words(words, 0);
        let v = standard_normal::<f64, _>(&mut w).expect("z");
        (v, w.1)
    };
    let half = 1_u64 << 63;
    let top10 = !0_u64 << 54; // u = 1 - 2^-10
    // X[1] (= r) from the rectangle of layer 1 at u = 1/2: x = X[1] / 2, one word.
    let (x1_half, n) = z(vec![zig_word(1, false, half)]);
    assert_eq!(n, 1);
    let r = 2.0 * x1_half;
    assert!(r > 3.6 && r < 3.7, "r = {r}");
    for layer in [1_u64, 30, 128, 254] {
        // Rectangle: u = 1/2 is under X[i + 1]; one word, sign from bit 8.
        let (pos, n) = z(vec![zig_word(layer, false, half)]);
        let (neg, m) = z(vec![zig_word(layer, true, half)]);
        assert_eq!((n, m), (1, 1), "layer {layer}");
        assert_eq!(pos.to_bits(), (-neg).to_bits());
        let x_i = 2.0 * pos;
        // Wedge accepted: u2 is the smallest open uniform; two words, x = u X[i].
        let (v, n) = z(vec![zig_word(layer, false, top10), 0]);
        assert_eq!(n, 2, "wedge layer {layer}");
        assert_eq!(v.to_bits(), ((1.0 - 1.0 / 1024.0) * x_i).to_bits());
        // Wedge rejected (u2 near 1), then the rectangle at u = 0 of layer 5: three words.
        let (v, n) = z(vec![zig_word(layer, false, top10), u64::MAX, 5]);
        assert_eq!(
            (v.to_bits(), n),
            (0.0_f64.to_bits(), 3),
            "reject layer {layer}"
        );
    }
    // Layer 0 beyond X[1]: the tail at r with the sign of the word; more than one word.
    for negative in [false, true] {
        let mut g = tally(Some(zig_word(0, negative, top10)), 4242);
        let v = standard_normal::<f64, _>(&mut g).expect("tail");
        assert!(v.abs() >= r && v.is_sign_negative() == negative, "{v}");
        assert!(g.2 >= 2);
    }
}

#[test]
fn d3_1_nan_for_alias_and_weighted_reservoir_floats() {
    use ricemath_sampling::alias::{alias_build_float, alias_weights_from_float};
    use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
    let mut scaled = [0_u64; 2];
    assert!(matches!(
        alias_weights_from_float(&[1.0, f64::NAN], &mut scaled),
        Err(Error::InvalidInput { .. })
    ));
    let (mut t, mut a, mut w) = ([0_u64; 2], [0_u32; 2], [0_u32; 2]);
    assert!(matches!(
        alias_build_float(&[f32::NAN, 1.0], &mut scaled, &mut t, &mut a, &mut w),
        Err(Error::InvalidInput { .. })
    ));
    let (mut items, mut keys, mut len) = ([0_u64; 2], [0.0_f64; 2], 0_usize);
    let mut g = Counting(0);
    let r = weighted_reservoir_offer(&mut items, &mut keys, &mut len, 7, f64::NAN, &mut g);
    names(r, "weight", "weighted_reservoir_offer NaN");
    assert_eq!((g.0, len), (0, 0), "no word drawn, nothing stored");
}

#[test]
fn d3_3_zero_scale_of_the_other_functions() {
    let mut g = Counting(0);
    names(logistic(0.0_f64, 0.0, &mut g), "scale", "logistic");
    names(cauchy(0.0_f64, -1.0, &mut g), "scale", "cauchy");
    names(weibull(1.0_f64, 0.0, &mut g), "scale", "weibull");
    names(weibull(0.0_f32, 1.0, &mut g), "shape", "weibull shape");
    names(exponential(0.0_f64, &mut g), "rate", "exponential");
    names(gamma(1.0_f64, 0.0, &mut g), "scale", "gamma");
    names(
        normal(0.0_f64, -1.0, &mut g),
        "standard_deviation",
        "normal",
    );
    assert_eq!(g.0, 0, "no word drawn");
}

#[test]
fn d3_6_largest_finite_scale_of_the_other_functions() {
    fn fine(r: Result<f64, Error>, what: &str) {
        match r {
            Ok(v) => assert!(v.is_finite(), "{what}: {v}"),
            Err(e) => assert!(matches!(e, Error::NoValue { .. }), "{what}: {e:?}"),
        }
    }
    let m = f64::MAX;
    for seed in 0..200_u64 {
        let g = &mut rng::SplitMix64::new(seed);
        fine(logistic(0.0, m, g), "logistic");
        fine(gumbel(0.0, m, g), "gumbel");
        fine(cauchy(0.0, m, g), "cauchy");
        fine(weibull(1.0, m, g), "weibull");
        fine(pareto(1.0, m, g), "pareto");
        fine(normal(0.0, m, g), "normal");
        fine(gamma(1.0, m, g), "gamma");
        fine(exponential(f64::MIN_POSITIVE, g), "exponential");
    }
}

#[test]
fn d3_15_subnormal_p_and_the_float_below_one() {
    use ricemath_sampling::bernoulli::bernoulli;
    let tiny = f64::from_bits(1);
    let g = &mut rng::SplitMix64::new(77);
    assert!((0..5000).all(|_| !bernoulli(tiny, g).expect("tiny")));
    assert!((0..5000).all(|_| !bernoulli(f32::from_bits(1), g).expect("tiny f32")));
    // U = 0 is below every p > 0: the all-zero words give true.
    assert!(bernoulli(tiny, &mut Words(vec![], 0)).expect("zero words"));
    let below = f64::from_bits(1.0_f64.to_bits() - 1);
    let below32 = f32::from_bits(1.0_f32.to_bits() - 1);
    assert!(!bernoulli(below, &mut Words(vec![u64::MAX], 0)).expect("max word"));
    assert!(!bernoulli(below32, &mut Words(vec![u64::MAX], 0)).expect("max word f32"));
    assert!(bernoulli(below, &mut Words(vec![0], 0)).expect("zero word"));
    assert!((0..5000).all(|_| bernoulli(below, g).expect("below")));
}

/// A small count as f64 (exact below 2^32).
fn fu(v: usize) -> f64 {
    to_f(u64::try_from(v).unwrap_or(u64::MAX))
}

/// Kolmogorov-Smirnov distance of `xs` to the standard exponential law.
fn ks_exponential(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    let n = fu(xs.len());
    xs.iter()
        .enumerate()
        .map(|(i, x)| {
            let c = 1.0 - (-x).exp();
            (c - fu(i) / n).abs().max((fu(i + 1) / n - c).abs())
        })
        .fold(0.0, f64::max)
}

#[test]
fn d3_10_gamma_switch_ks_at_one() {
    let below = f64::from_bits(1.0_f64.to_bits() - 1);
    let n = 20_000;
    // Critical KS distance at 1e-3: 1.949 / sqrt(n).
    let crit = 1.949 / f64::from(n).sqrt();
    for shape in [below, 1.0, 1.0 + f64::EPSILON] {
        let g = &mut rng::SplitMix64::new(808);
        let xs = (0..n)
            .map(|_| gamma(shape, 1.0, g).expect("gamma"))
            .collect();
        let d = ks_exponential(xs);
        assert!(d < crit, "shape {shape}: D = {d}, critical {crit}");
    }
}

/// Chi-squared statistic of the counts against the probabilities (the last bin is the rest),
/// and its 1e-3 critical value (Wilson and Hilferty, z = 3.0902).
fn chi_squared_check(counts: &[u64], probs: &[f64], n: u64, what: &str) {
    let nf = to_f(n);
    let mut rest = 1.0;
    let mut stat = 0.0;
    for (c, p) in counts.iter().zip(probs) {
        rest -= p;
        let e = nf * p;
        stat += (to_f(*c) - e).powi(2) / e;
    }
    let tail: u64 = n - counts.iter().sum::<u64>();
    let e = nf * rest.max(1e-12);
    stat += (to_f(tail) - e).powi(2) / e;
    let df = fu(counts.len());
    let k = 2.0 / (9.0 * df);
    let crit = df * (1.0 - k + 3.0902 * k.sqrt()).powi(3);
    assert!(stat < crit, "{what}: chi-squared {stat}, critical {crit}");
}

#[test]
fn d3_19_switches_chi_squared() {
    use ricemath_sampling::bernoulli::{binomial, poisson};
    let n = 20_000_u64;
    let g = &mut rng::SplitMix64::new(4711);
    for mean in [9.9_f64, 10.1, 29.9, 30.1] {
        // Bins 0..=k with expected count at least 5; pmf by the recurrence p(i) = p(i-1) m / i.
        let mut probs = vec![(-mean).exp()];
        while fu(probs.len()) < mean * 2.0 {
            let i = fu(probs.len());
            probs.push(probs[probs.len() - 1] * mean / i);
        }
        let lo = probs.iter().position(|p| *p * to_f(n) >= 5.0).unwrap_or(0);
        let head: f64 = probs[..=lo].iter().sum();
        let mut ps = vec![head];
        ps.extend_from_slice(&probs[lo + 1..]);
        let mut counts = vec![0_u64; ps.len()];
        for _ in 0..n {
            let v = usize::try_from(poisson(mean, g).expect("poisson")).expect("small");
            let b = v.saturating_sub(lo);
            if let Some(c) = counts.get_mut(b) {
                *c += 1;
            }
        }
        chi_squared_check(&counts, &ps, n, &format!("poisson {mean}"));
    }
    for (t, p) in [(10_u64, 0.3_f64), (30, 0.5), (100, 0.1)] {
        let mut probs = vec![(1.0 - p).powi(i32::try_from(t).expect("t"))];
        for i in 1..=t {
            let prev = probs[probs.len() - 1];
            probs.push(prev * to_f(t - i + 1) / to_f(i) * p / (1.0 - p));
        }
        let keep: Vec<f64> = probs.into_iter().take_while(|_| true).collect();
        let first = keep.iter().position(|q| *q * to_f(n) >= 5.0).unwrap_or(0);
        let last = keep.iter().rposition(|q| *q * to_f(n) >= 5.0).unwrap_or(0);
        let mut ps = vec![keep[..=first].iter().sum::<f64>()];
        ps.extend_from_slice(&keep[first + 1..last]);
        let mut counts = vec![0_u64; ps.len()];
        for _ in 0..n {
            let v = usize::try_from(binomial(t, p, g).expect("binomial")).expect("small");
            let b = v.saturating_sub(first);
            if let Some(c) = counts.get_mut(b) {
                *c += 1;
            }
        }
        chi_squared_check(&counts, &ps, n, &format!("binomial {t} {p}"));
    }
}

#[test]
fn d3_19_normal_truncated_switches() {
    use ricemath_sampling::normal::normal_truncated;
    let n = 20_000_u64;
    let g = &mut rng::SplitMix64::new(4712);
    // normal_truncated: both sides of width 1 / max(lower, 1) (lower = 2) and sqrt(2 pi)
    // (lower = -1.25); the two means agree within 6 standard errors and stay in range.
    let s2pi = (2.0 * core::f64::consts::PI).sqrt();
    for (lower, upper) in [(2.0_f64, 2.5_f64), (-1.25, s2pi - 1.25)] {
        let above = f64::from_bits(upper.to_bits() + 1);
        let mut means = [0.0; 2];
        for (m, up) in means.iter_mut().zip([upper, above]) {
            let mut s = 0.0;
            for _ in 0..n {
                let v = normal_truncated(lower, up, g).expect("truncated");
                assert!(v >= lower && v <= up, "{lower} {up}: {v}");
                s += v;
            }
            *m = s / to_f(n);
        }
        let se = (upper - lower) / to_f(n).sqrt();
        assert!(
            (means[0] - means[1]).abs() < 6.0 * se,
            "{lower} {upper}: {means:?}"
        );
    }
}

#[test]
fn d3_19_reservoir_skip_switch() {
    use ricemath_sampling::subset::{reservoir_skip_next, reservoir_skip_start};
    let g = &mut rng::SplitMix64::new(4713);
    // reservoir_skip: Algorithm L keeps each of 40 items with probability k / 40 = 0.125,
    // both the items of the fill and the items after the switch to skipping.
    let (k, items, trials) = (5_u64, 40_u64, 8_000_u32);
    let mut hits = vec![0_u32; usize::try_from(items).expect("items")];
    for _ in 0..trials {
        let mut res: Vec<u64> = (0..k).collect();
        let mut w: f64 = reservoir_skip_start(k, g).expect("start");
        let mut next = k;
        loop {
            let (skip, slot) = reservoir_skip_next(k, &mut w, g).expect("next");
            next += skip;
            if next >= items {
                break;
            }
            res[usize::try_from(slot).expect("slot")] = next;
            next += 1;
        }
        for r in res {
            hits[usize::try_from(r).expect("item")] += 1;
        }
    }
    let p = 0.125_f64;
    let tol = 6.0 * (p * (1.0 - p) * f64::from(trials)).sqrt();
    for (i, h) in hits.iter().enumerate() {
        let e = p * f64::from(trials);
        assert!(
            (f64::from(*h) - e).abs() < tol,
            "item {i}: {h}, expected {e}"
        );
    }
}

#[test]
fn d4_6_alias_per_index_probability_from_the_table() {
    use ricemath_sampling::alias::alias_build;
    for weights in [
        vec![3_u64, 0, 1, 6, 2],
        vec![1, 3],
        vec![7],
        vec![1, 1, 1, 1, 1, 1, 1, 1000],
        vec![5, 0, 0, 9, 1, 2, 2, 0, 13],
    ] {
        let n = weights.len();
        let (mut t, mut a, mut w) = (vec![0_u64; n], vec![0_u32; n], vec![0_u32; n]);
        let total = alias_build(&weights, &mut t, &mut a, &mut w).expect("build");
        // P(j) = (1/n) (min(T[j], total) + sum over i with A[i] = j of (total - min(T[i], total)))
        // / total must equal w[j] / total: compare n w[j] with the bracket, in u128.
        let mut mass = vec![0_u128; n];
        for i in 0..n {
            let ti = u128::from(t[i].min(total));
            mass[i] += ti;
            let target = usize::try_from(a[i]).expect("alias");
            if ti < u128::from(total) {
                assert!(target < n, "alias {i} names an index");
                mass[target] += u128::from(total) - ti;
            }
        }
        for j in 0..n {
            let want = u128::from(weights[j]) * u128::try_from(n).expect("n");
            assert_eq!(mass[j], want, "weights {weights:?} index {j}");
        }
    }
}

#[test]
fn d4_13_word_counts_of_the_other_samplers() {
    use ricemath_sampling::alias::{alias_build, alias_sample};
    use ricemath_sampling::bernoulli::{bernoulli, geometric};
    use ricemath_sampling::stratified::latin_hypercube_centered;
    use ricemath_sampling::subset::reservoir_skip_start;
    use ricemath_sampling::weighted_reservoir::weighted_reservoir_offer;
    // alias_sample: two uniform_below words; n = 4 and total = 8 are powers of two (no rejection).
    let (mut t, mut a, mut w) = ([0_u64; 4], [0_u32; 4], [0_u32; 4]);
    let total = alias_build(&[1, 2, 3, 2], &mut t, &mut a, &mut w).expect("build");
    assert_eq!(total, 8);
    for seed in 0..200 {
        let mut g = tally(None, seed);
        alias_sample(&t, &a, total, &mut g).expect("sample");
        assert_eq!(g.2, 2, "alias_sample seed {seed}");
    }
    // bernoulli: ends draw no word; p = 1/2 draws one word (it is the only digit).
    let mut g = Words(vec![], 0);
    bernoulli(0.0_f64, &mut g).expect("p=0");
    bernoulli(1.0_f64, &mut g).expect("p=1");
    geometric(1.0_f64, &mut g).expect("geometric p=1");
    assert_eq!(g.1, 0);
    for word in [0_u64, 1 << 62, (1 << 63) - 1, 1 << 63, u64::MAX] {
        let mut g = Words(vec![word], 0);
        let b = bernoulli(0.5_f64, &mut g).expect("p=1/2");
        assert_eq!((b, g.1), (word < 1 << 63, 1), "word {word:#x}");
    }
    // stratified: one uniform_open (one word) per index.
    for len in [1_usize, 7, 64] {
        let mut out = vec![0.0_f64; len];
        let mut g = tally(None, 9);
        stratified(&mut out, &mut g).expect("stratified");
        assert_eq!(g.2, u64::try_from(len).expect("len"), "stratified {len}");
    }
    // latin_hypercube_centered: shuffles only, n - 1 uniform_below calls per coordinate;
    // with n = 2 each call is below 2 (a power of two): one word each.
    for dims in [1_usize, 3] {
        let mut out = vec![0.0_f64; 2 * dims];
        let mut g = tally(None, 10);
        latin_hypercube_centered(2, &mut out, &mut [0; 2], &mut g).expect("lhc");
        assert_eq!(
            g.2,
            u64::try_from(dims).expect("dims"),
            "latin_hypercube_centered dims {dims}"
        );
    }
    // reservoir_skip_start: one fine uniform, the same words as uniform_fine.
    for seed in 0..200 {
        let (mut a, mut b) = (tally(None, seed), tally(None, seed));
        let _: f64 = uniform_fine(&mut a);
        let _: f64 = reservoir_skip_start(3, &mut b).expect("start");
        assert_eq!(a.2, b.2, "reservoir_skip_start seed {seed}");
    }
    // weighted_reservoir_offer: a zero weight draws no word.
    let (mut items, mut keys, mut len) = ([0_u64; 2], [0.0_f64; 2], 0_usize);
    let mut g = Words(vec![], 0);
    let r = weighted_reservoir_offer(&mut items, &mut keys, &mut len, 1, 0.0, &mut g);
    r.expect("zero weight");
    assert_eq!(g.1, 0);
}

#[test]
fn d2_14_f32_against_rounded_f64_on_the_same_words() {
    type Pair = (
        &'static str,
        fn(&mut rng::SplitMix64) -> Result<f64, Error>,
        fn(&mut rng::SplitMix64) -> Result<f32, Error>,
    );
    let pairs: [Pair; 6] = [
        (
            "exponential",
            |g| exponential(1.5, g),
            |g| exponential(1.5, g),
        ),
        (
            "logistic",
            |g| logistic(0.5, 2.0, g),
            |g| logistic(0.5, 2.0, g),
        ),
        ("cauchy", |g| cauchy(0.5, 2.0, g), |g| cauchy(0.5, 2.0, g)),
        ("gumbel", |g| gumbel(0.5, 2.0, g), |g| gumbel(0.5, 2.0, g)),
        ("pareto", |g| pareto(2.0, 3.0, g), |g| pareto(2.0, 3.0, g)),
        (
            "weibull",
            |g| weibull(1.5, 2.0, g),
            |g| weibull(1.5, 2.0, g),
        ),
    ];
    let eps = f64::from(f32::EPSILON);
    for (name, f64_law, f32_law) in pairs {
        for seed in 0..2_000_u64 {
            let x = f64_law(&mut rng::SplitMix64::new(seed)).expect(name);
            let y = f64::from(f32_law(&mut rng::SplitMix64::new(seed)).expect(name));
            // The f32 sample may differ from the rounded f64 sample by the 64 eps scale bound.
            let tol = 64.0 * eps * x.abs().max(1.0);
            assert!((y - x).abs() <= tol, "{name} seed {seed}: f32 {y}, f64 {x}");
        }
    }
}
