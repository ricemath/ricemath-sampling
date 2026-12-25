//! Deterministic measurements from every float and integer sampler fixture.
#![cfg(test)]
mod common;
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use core::cell::Cell;
use core::fmt::Write;
use std::fs;
use std::path::Path;

use ricemath_sampling::normal::{cholesky_lower, multivariate_normal, unit_ball, unit_sphere};
use ricemath_sampling::{
    Error, Float, RandomSource, alias_build, alias_sample, bernoulli, bernoulli_ratio, beta,
    cauchy, chi_squared, choose_sorted, exponential, gamma, geometric, gumbel, latin_hypercube,
    logistic, normal, normal_tail, pareto, reservoir_offer, shuffle, standard_normal, stratified,
    student_t, uniform_below, uniform_fine, uniform_open, weibull, weighted_reservoir_offer,
};

fn dimension<T: Float>(value: T) -> usize {
    value
        .to_f64()
        .to_string()
        .parse::<u32>()
        .ok()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

fn float_report<T: Float>(function: &str) -> common::Report {
    common::replay::<T, _>(function, |v, a| {
        if function == "uniform_open" {
            return Ok(uniform_open::<T>(v[1..].parse().unwrap()));
        }
        let (mut g, index) = rng::seeded(v);
        if function == "stratified" {
            let mut out = vec![T::ZERO; dimension(a[0])];
            return stratified(&mut out, &mut g).map(|()| out[index]);
        }
        if function == "latin_hypercube" {
            let rows = dimension(a[0]);
            let mut out = vec![T::ZERO; rows * dimension(a[1])];
            return latin_hypercube(rows, &mut out, &mut vec![0; rows], &mut g)
                .map(|()| out[index]);
        }
        let mut last = T::ZERO;
        for _ in 0..=index {
            last = match function {
                "gamma" => gamma(a[0], a[1], &mut g)?,
                "beta" => beta(a[0], a[1], &mut g)?,
                "chi_squared" => chi_squared(a[0], &mut g)?,
                "student_t" => student_t(a[0], &mut g)?,
                "exponential" => exponential(a[0], &mut g)?,
                "weibull" => weibull(a[0], a[1], &mut g)?,
                "gumbel" => gumbel(a[0], a[1], &mut g)?,
                "logistic" => logistic(a[0], a[1], &mut g)?,
                "cauchy" => cauchy(a[0], a[1], &mut g)?,
                "pareto" => pareto(a[0], a[1], &mut g)?,
                "standard_normal" => standard_normal(&mut g)?,
                "normal" => normal(a[0], a[1], &mut g)?,
                "normal_tail" => normal_tail(a[0], &mut g)?,
                "uniform_fine" => uniform_fine(&mut g),
                _ => panic!("unknown float function {function}"),
            };
        }
        Ok(last)
    })
}

fn typed_integer<T: Float>(function: &str, v: &str, a: &[&str]) -> Result<Vec<u64>, Error> {
    let (mut g, index) = rng::seeded(v);
    if function == "weighted_reservoir_offer" {
        let k = v
            .split('/')
            .find_map(|p| p.strip_prefix('k')?.parse::<usize>().ok())
            .expect("k");
        let (mut items, mut keys, mut len) = (vec![0; k], vec![T::ZERO; k], 0);
        for (i, w) in a.iter().enumerate() {
            weighted_reservoir_offer(
                &mut items,
                &mut keys,
                &mut len,
                u64::try_from(i).unwrap(),
                T::from_f64(w.parse().unwrap()),
                &mut g,
            )?;
        }
        return Ok(items[..len].to_vec());
    }
    let p = T::from_f64(a[0].parse().unwrap());
    let mut last = 0;
    for _ in 0..=index {
        last = match function {
            "bernoulli" => u64::from(bernoulli(p, &mut g)?),
            "geometric" => geometric(p, &mut g)?,
            _ => panic!("unknown typed integer function {function}"),
        };
    }
    Ok(vec![last])
}

fn integer(function: &str, v: &str, a: &[&str]) -> Result<Vec<u64>, Error> {
    let (mut g, index) = if function == "alias_build" {
        (rng::SplitMix64::new(0), 0)
    } else {
        rng::seeded(v)
    };
    match function {
        "alias_build" | "alias_sample" => {
            let weights: Vec<u64> = a.iter().map(|s| s.parse().unwrap()).collect();
            let n = weights.len();
            let (mut threshold, mut alias, mut work) = (vec![0; n], vec![0; n], vec![0; n]);
            let total = alias_build(&weights, &mut threshold, &mut alias, &mut work)?;
            if function == "alias_build" {
                let mut out = vec![total];
                out.extend(threshold);
                out.extend(alias.into_iter().map(u64::from));
                return Ok(out);
            }
            let mut last = 0;
            for _ in 0..=index {
                last = alias_sample(&threshold, &alias, total, &mut g)?;
            }
            Ok(vec![u64::try_from(last).unwrap()])
        }
        "bernoulli_ratio" | "uniform_below" => {
            let mut last = 0;
            for _ in 0..=index {
                last = if function == "bernoulli_ratio" {
                    u64::from(bernoulli_ratio(
                        a[0].parse().unwrap(),
                        a[1].parse().unwrap(),
                        &mut g,
                    )?)
                } else {
                    uniform_below(a[0].parse().unwrap(), &mut g)?
                };
            }
            Ok(vec![last])
        }
        "choose_sorted" => {
            let mut out = vec![0; a[1].parse().unwrap()];
            choose_sorted(a[0].parse().unwrap(), &mut out, &mut g).map(|()| out)
        }
        "reservoir_offer" => {
            let (n, k) = (a[0].parse::<u64>().unwrap(), a[1].parse::<usize>().unwrap());
            let (mut items, mut seen) = (vec![0; k], 0);
            for item in 0..n {
                reservoir_offer(&mut items, &mut seen, item, &mut g)?;
            }
            items.truncate(
                usize::try_from(n.min(u64::try_from(k).unwrap_or(u64::MAX))).unwrap_or(k),
            );
            Ok(items)
        }
        "shuffle" => {
            let mut items: Vec<u64> = (0..a[0].parse().unwrap()).collect();
            shuffle(&mut items, &mut g)?;
            Ok(items)
        }
        _ => panic!("unknown integer function {function}"),
    }
}

fn float_entries(lines: &mut Vec<String>, function: &str) {
    for (kind, r) in [
        ("f64", float_report::<f64>(function)),
        ("f32", float_report::<f32>(function)),
    ] {
        lines.push(format!(
            "  {{\"function\":\"{function}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
            r.rows, r.error_rows, r.x_rows, r.worst));
    }
}

fn integer_entry(lines: &mut Vec<String>, function: &str, kind: &str, counts: (usize, usize)) {
    let (rows, errors) = counts;
    assert!(rows > 0, "no rows of {function}/{kind}");
    lines.push(format!(
        "  {{\"function\":\"{function}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{errors}}}"));
}

fn integer_entries(lines: &mut Vec<String>, function: &str) {
    if matches!(
        function,
        "bernoulli" | "geometric" | "weighted_reservoir_offer"
    ) {
        let counts = [Cell::new((0, 0)), Cell::new((0, 0))];
        let total = ints::replay_ints(function, |v, a| {
            let (slot, result) = if v.starts_with("f64/") {
                (0, typed_integer::<f64>(function, v, a))
            } else {
                assert!(v.starts_with("f32/"), "missing type prefix: {v}");
                (1, typed_integer::<f32>(function, v, a))
            };
            let (rows, errors) = counts[slot].get();
            counts[slot].set((rows + 1, errors + usize::from(result.is_err())));
            result
        });
        let (wide, narrow) = (counts[0].get(), counts[1].get());
        assert_eq!(total, (wide.0 + narrow.0, wide.1 + narrow.1));
        integer_entry(lines, function, "f64", wide);
        integer_entry(lines, function, "f32", narrow);
    } else {
        let counts = ints::replay_ints(function, |v, a| integer(function, v, a));
        integer_entry(lines, function, "integer", counts);
    }
}

/// A source that always gives the same word (the `zero/` rows of the sphere data).
struct Fixed(u64);

impl RandomSource for Fixed {
    fn next_u64(&mut self) -> u64 {
        self.0
    }
}

/// A comma list of numbers (an empty text is an empty list).
fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

/// One row of `tests/data/multivariate_normal*.tsv` or `sphere*.tsv`: the value `out[j]`.
fn vector_call<T: Float>(function: &str, variant: &str, args: &str) -> Result<T, Error> {
    let (mut g, _) = rng::seeded(variant);
    let j: usize = variant
        .rsplit_once("/j")
        .map_or(0, |p| p.1.parse().unwrap());
    let case = variant.split('/').next().unwrap();
    match function {
        "cholesky_lower" => {
            let (head, tail) = args.split_once(';').unwrap();
            let n: usize = head.parse().unwrap();
            let size = if case == "badlower" { n * n + 1 } else { n * n };
            let mut lower = vec![T::ZERO; size];
            cholesky_lower(&list::<T>(tail), n, &mut lower)?;
            Ok(lower[j])
        }
        "multivariate_normal" => {
            let (head, tail) = args.split_once(';').unwrap();
            let mean = list::<T>(head);
            let size = mean.len() + usize::from(case == "badout");
            let mut out = vec![T::ZERO; size];
            multivariate_normal(&mean, &list::<T>(tail), &mut out, &mut g)?;
            Ok(out[j])
        }
        _ => {
            let mut out = vec![T::ZERO; args.parse().unwrap()];
            let ball = function == "unit_ball";
            if case == "zero" {
                let mut f = Fixed(0);
                if ball {
                    unit_ball(&mut out, &mut f)
                } else {
                    unit_sphere(&mut out, &mut f)
                }?;
            } else if ball {
                unit_ball(&mut out, &mut g)?;
            } else {
                unit_sphere(&mut out, &mut g)?;
            }
            Ok(out[j])
        }
    }
}

/// Replays the rows of `function` in a data file; the bounds are those of the tests of the
/// function (`k * eps * scale` for route O, plus `|x - o|` for route X).
fn vector_report<T: Float>(function: &str, text: &str) -> common::Report {
    let num = |s: &str| s.parse::<f64>().unwrap();
    let mut report = common::Report::default();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let r: Vec<&str> = line.split('\t').collect();
        if r[0] != function {
            continue;
        }
        report.rows += 1;
        let got = vector_call::<T>(function, r[1], r[2]);
        if r[3] != "-" {
            report.error_rows += 1;
            assert!(got.is_err(), "{line}: expected {}", r[3]);
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let o = num(r[4]);
        let unit = T::EPSILON.to_f64() * num(r[6]);
        let bound = num(r[7]) * unit;
        assert!((y - o).abs() <= bound, "{line}: route O, got {y:e}");
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if r[8] != "-" {
            report.x_rows += 1;
            let x = num(r[8]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X, got {y:e}"
            );
        }
    }
    assert!(report.rows > 0, "no rows of {function}");
    report
}

fn vector_entries(lines: &mut Vec<String>, function: &str, sphere: bool) {
    let (wide, narrow) = if sphere {
        (
            include_str!("data/sphere.tsv"),
            include_str!("data/sphere_f32.tsv"),
        )
    } else {
        (
            include_str!("data/multivariate_normal.tsv"),
            include_str!("data/multivariate_normal_f32.tsv"),
        )
    };
    for (kind, r) in [
        ("f64", vector_report::<f64>(function, wide)),
        ("f32", vector_report::<f32>(function, narrow)),
    ] {
        lines.push(format!(
            "  {{\"function\":\"{function}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
            r.rows, r.error_rows, r.x_rows, r.worst));
    }
}

fn report() -> String {
    let mut lines = Vec::new();
    // Module declaration order in lib.rs, then function definition order in each module.
    for function in [
        "alias_build",
        "alias_sample",
        "bernoulli",
        "bernoulli_ratio",
        "geometric",
    ] {
        integer_entries(&mut lines, function);
    }
    for function in [
        "gamma",
        "beta",
        "chi_squared",
        "student_t",
        "exponential",
        "weibull",
        "gumbel",
        "logistic",
        "cauchy",
        "pareto",
        "standard_normal",
        "normal",
        "normal_tail",
        "stratified",
        "latin_hypercube",
    ] {
        float_entries(&mut lines, function);
    }
    for function in ["cholesky_lower", "multivariate_normal"] {
        vector_entries(&mut lines, function, false);
    }
    for function in ["unit_sphere", "unit_ball"] {
        vector_entries(&mut lines, function, true);
    }
    for function in ["choose_sorted", "reservoir_offer"] {
        integer_entries(&mut lines, function);
    }
    for function in ["uniform_open", "uniform_fine"] {
        float_entries(&mut lines, function);
    }
    for function in ["uniform_below", "shuffle", "weighted_reservoir_offer"] {
        integer_entries(&mut lines, function);
    }
    assert_eq!(lines.len(), 55);
    assert_eq!(lines.iter().filter(|l| l.contains("\"worst\"")).count(), 42);
    let mut json = String::new();
    writeln!(json, "[\n{}\n]", lines.join(",\n")).unwrap();
    json
}

/// Given fixtures, replay all rows and compare their measurements with the committed report.
#[test]
fn report_matches_the_committed_file() {
    let json = report();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("SAMPLING_WRITE_REPORT").as_deref() == Ok("1") {
        fs::write(path, json).unwrap();
    } else {
        assert_eq!(
            json,
            fs::read_to_string(path).expect("committed validation report")
        );
    }
}
