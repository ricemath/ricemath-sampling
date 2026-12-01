//! Tests of the truncated normal: replay of the rows of `data/normal_truncated.tsv` and
//! `data/normal_truncated_f32.tsv` (routes O and X), and route P (support, mean, same bits).
#![cfg(test)]

#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::normal::{normal_between, normal_truncated};
use ricemath_sampling::{Error, Float};

const F64_DATA: &str = include_str!("data/normal_truncated.tsv");
const F32_DATA: &str = include_str!("data/normal_truncated_f32.tsv");

fn num(s: &str) -> f64 {
    match s {
        "inf" => f64::INFINITY,
        "-inf" => f64::NEG_INFINITY,
        "nan" => f64::NAN,
        _ => s.parse().unwrap_or_else(|e| panic!("number {s:?}: {e}")),
    }
}

fn sample<T: Float>(function: &str, a: &[T], g: &mut rng::SplitMix64) -> Result<T, Error> {
    match function {
        "normal_truncated" => normal_truncated(a[0], a[1], g),
        "normal_between" => normal_between(a[0], a[1], a[2], a[3], g),
        other => panic!("unknown function {other}"),
    }
}

fn error_matches(want: &str, got: &Result<f64, Error>) -> bool {
    match (want.split_once(':'), got) {
        (Some(("InvalidInput", name)), Err(Error::InvalidInput { name: n, .. })) => *n == name,
        (None, Err(Error::NoValue { .. })) => want == "NoValue",
        (None, Err(Error::NoConvergence { .. })) => want == "NoConvergence",
        _ => false,
    }
}

/// Replays every row of one data file; returns (rows, error rows, rows with x).
fn replay<T: Float>(data: &str) -> (usize, usize, usize) {
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().expect("no column line").split('\t').collect();
    let at = |name: &str| cols.iter().position(|c| *c == name).expect(name);
    let (fc, vc, ac, ec) = (at("function"), at("variant"), at("args"), at("error"));
    let (oc, sc, kc, xc) = (at("o"), at("scale"), at("k"), at("x"));
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    let mut failures = Vec::new();
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        let args: Vec<T> = r[ac].split(',').map(|s| T::from_f64(num(s))).collect();
        let (mut g, index) = rng::seeded(r[vc]);
        let mut got = Err(Error::NoValue { reason: "none" });
        for _ in 0..=index {
            got = sample(r[fc], &args, &mut g);
        }
        let got = got.map(Float::to_f64);
        rows += 1;
        let tag = format!("{} {}", r[fc], r[vc]);
        if r[ec] != "-" {
            errors += 1;
            if !error_matches(r[ec], &got) {
                failures.push(format!("{tag}: want {}, got {got:?}", r[ec]));
            }
            continue;
        }
        let (o, y) = (num(r[oc]), got.unwrap_or(f64::NAN));
        let bound = num(r[kc]) * T::EPSILON.to_f64() * num(r[sc]);
        let near = (y - o).abs() <= bound;
        if !near {
            failures.push(format!("{tag}: got {y:e}, o {o:e}, bound {bound:e}"));
        }
        if r[xc] != "-" {
            xs += 1;
            let x = num(r[xc]);
            let near_x = (y - x).abs() <= bound + (x - o).abs();
            if !near_x {
                failures.push(format!("{tag}: route X: got {y:e}, x {x:e}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(
        rows > 0 && errors > 0 && xs > 0,
        "data file has no rows: run the generator"
    );
    (rows, errors, xs)
}

#[test]
fn replay_f64() {
    replay::<f64>(F64_DATA);
}

#[test]
fn replay_f32() {
    replay::<f32>(F32_DATA);
}

fn support_and_mean<T: Float>() {
    let cases = [
        (0.0, f64::INFINITY),
        (1.0, 2.0),
        (-1.0, 1.0),
        (f64::NEG_INFINITY, -5.0),
        (3.0, 3.01),
    ];
    for (lo, hi) in cases {
        let mut g = rng::SplitMix64::new(7);
        let n = 4000_u32;
        let mut sum = 0.0;
        for _ in 0..n {
            let z = normal_truncated(T::from_f64(lo), T::from_f64(hi), &mut g)
                .unwrap()
                .to_f64();
            assert!(
                z >= T::from_f64(lo).to_f64() && z <= T::from_f64(hi).to_f64(),
                "{lo} {hi} {z}"
            );
            sum += z;
        }
        let mean = sum / f64::from(n);
        if (lo, hi) == (-1.0, 1.0) {
            assert!(mean.abs() < 0.05, "mean {mean}");
        }
        if (lo, hi) == (0.0, f64::INFINITY) {
            // mean of the half normal: sqrt(2 / pi)
            assert!((mean - 0.797_884_560_8).abs() < 0.04, "mean {mean}");
        }
    }
    let mut g = rng::SplitMix64::new(3);
    for _ in 0..200_u32 {
        let y = normal_between(
            T::from_u32(5),
            T::TWO,
            T::from_u32(4),
            T::from_u32(9),
            &mut g,
        )
        .unwrap()
        .to_f64();
        assert!((4.0..=9.0).contains(&y), "{y}");
    }
}

fn same_seed<T: Float>() {
    let mut a = rng::SplitMix64::new(42);
    let mut b = rng::SplitMix64::new(42);
    for _ in 0..32_u32 {
        let x = normal_truncated(T::from_u32(2), T::INFINITY, &mut a).unwrap();
        let y = normal_truncated(T::from_u32(2), T::INFINITY, &mut b).unwrap();
        assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits());
    }
}

#[test]
fn route_p() {
    support_and_mean::<f64>();
    support_and_mean::<f32>();
    same_seed::<f64>();
    same_seed::<f32>();
}

#[test]
fn input_errors_draw_nothing() {
    let mut g = rng::SplitMix64::new(1);
    let bad = normal_truncated(1.0_f64, 1.0, &mut g);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput { name: "upper", .. })
    ));
    let bad = normal_between(0.0_f64, 0.0, -1.0, 1.0, &mut g);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput {
            name: "std_dev",
            ..
        })
    ));
}
