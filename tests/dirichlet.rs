//! Replay of `dirichlet` and `fisher_f` over `tests/data/` (route O, route X) and route P.
#![cfg(test)]

mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_sampling::gamma::{dirichlet, fisher_f};
use ricemath_sampling::{Error, Float};

/// One call of the row: `out[j]` for `dirichlet`, sample number `i` for `fisher_f`.
fn sample<T: Float>(function: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    let (mut g, i) = rng::seeded(variant);
    if function == "dirichlet" {
        let j: usize = variant.rsplit_once("/j").unwrap().1.parse().unwrap();
        let mut out = vec![T::ZERO; a.len()];
        dirichlet(a, &mut out, &mut g)?;
        return Ok(out[j]);
    }
    assert_eq!(function, "fisher_f");
    for _ in 0..i {
        fisher_f(a[0], a[1], &mut g)?;
    }
    fisher_f(a[0], a[1], &mut g)
}

fn replay<T: Float>(text: &str) {
    let num = |s: &str| s.parse::<f64>().unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next().unwrap(),
        "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"
    );
    let (mut values, mut errors) = ([0_u32; 2], [0_u32; 2]);
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        let args: Vec<T> = if r[2] == "-" {
            Vec::new()
        } else {
            r[2].split(',').map(|v| T::from_f64(num(v))).collect()
        };
        let which = usize::from(r[0] == "fisher_f");
        let got = sample::<T>(r[0], r[1], &args);
        if r[3] != "-" {
            errors[which] += 1;
            match (r[3].strip_prefix("InvalidInput:"), got) {
                (Some(want), Err(Error::InvalidInput { name, .. })) => assert_eq!(name, want),
                (None, Err(Error::NoValue { .. })) if r[3] == "NoValue" => {}
                (_, got) => panic!("{line}: got {got:?}"),
            }
            continue;
        }
        values[which] += 1;
        let y = got.unwrap().to_f64();
        let o = num(r[4]);
        let bound = num(r[7]) * T::EPSILON.to_f64() * num(r[6]);
        assert!((y - o).abs() <= bound, "{line}: route O, got {y:e}");
        if r[8] != "-" {
            let x = num(r[8]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X, got {y:e}"
            );
        }
    }
    assert!(values.iter().chain(&errors).all(|&n| n > 0));
}

#[test]
fn replay_data_files() {
    replay::<f64>(include_str!("data/dirichlet.tsv"));
    replay::<f32>(include_str!("data/dirichlet_f32.tsv"));
    let r = common::replay::<f64, _>("chi_squared", |v, a| {
        let (mut g, i) = rng::seeded(v);
        let mut y = 0.0;
        for _ in 0..=i {
            y = ricemath_sampling::gamma::chi_squared(a[0], &mut g)?;
        }
        Ok(y)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (65, 1, 64));
}

fn route_p<T: Float>() {
    let mean_near = |sum: f64, expect: f64, variance: f64| {
        let mean = sum / 1e4;
        let se = (variance / 1e4).sqrt();
        assert!(
            (mean - expect).abs() <= 4.0 * se,
            "mean {mean} not {expect}"
        );
    };
    let alpha = [2, 5, 1, 10].map(T::from_u32);
    let mut g = rng::SplitMix64::new(7);
    let mut again = rng::SplitMix64::new(7);
    let mut sums = [0.0_f64; 4];
    for _ in 0..10_000_u32 {
        let (mut out, mut copy) = ([T::ZERO; 4], [T::ZERO; 4]);
        dirichlet(&alpha, &mut out, &mut g).unwrap();
        dirichlet(&alpha, &mut copy, &mut again).unwrap();
        let mut total = T::ZERO;
        for ((&y, &z), s) in out.iter().zip(&copy).zip(&mut sums) {
            assert_eq!(y.to_f64().to_bits(), z.to_f64().to_bits());
            assert!(y >= T::ZERO && y <= T::ONE);
            total = total + y;
            *s += y.to_f64();
        }
        assert!((total - T::ONE).abs() <= T::from_u32(8 * 4) * T::EPSILON);
    }
    for (&a, &s) in alpha.iter().zip(&sums) {
        let a = a.to_f64();
        mean_near(s, a / 18.0, a * (18.0 - a) / (18.0 * 18.0 * 19.0));
    }
    let (d1, d2) = (T::from_u32(5), T::from_u32(10));
    let mut sum = 0.0;
    for _ in 0..10_000_u32 {
        let a = fisher_f(d1, d2, &mut g).unwrap();
        sum += a.to_f64();
    }
    mean_near(sum, 10.0 / 8.0, 200.0 * 13.0 / (5.0 * 64.0 * 6.0));
    let (mut first, mut second) = (g.clone(), g);
    for _ in 0..16_u32 {
        let a = fisher_f(d1, d2, &mut first).unwrap();
        let b = fisher_f(d1, d2, &mut second).unwrap();
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
}

fn errors<T: Float>() {
    let named = |got: Option<Error>, want: &str| {
        assert!(matches!(got, Some(Error::InvalidInput { name, .. }) if name == want));
    };
    let mut g = rng::SplitMix64::new(1);
    let start = format!("{g:?}");
    let one = [T::ONE, T::ONE];
    let mut out = [T::ZERO; 2];
    named(dirichlet::<T, _>(&[], &mut [], &mut g).err(), "alpha");
    named(dirichlet(&[], &mut out, &mut g).err(), "alpha");
    named(dirichlet(&[T::ONE, T::NAN], &mut [], &mut g).err(), "alpha");
    named(dirichlet(&one, &mut out[..1], &mut g).err(), "out");
    named(dirichlet(&one, &mut [T::ZERO; 3], &mut g).err(), "out");
    for bad in [T::ZERO, -T::ONE, T::NAN, T::INFINITY] {
        named(dirichlet(&[T::ONE, bad], &mut out, &mut g).err(), "alpha");
        named(fisher_f(bad, T::ONE, &mut g).err(), "d1");
        named(fisher_f(T::ONE, bad, &mut g).err(), "d2");
    }
    assert_eq!(format!("{g:?}"), start, "an input error drew a word");
    assert!(out.iter().all(|v| v.to_f64().to_bits() == 0));
    let tiny = T::from_f64(1e-20);
    assert!(matches!(
        fisher_f(tiny, tiny, &mut g),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn route_p_both_types() {
    route_p::<f64>();
    errors::<f64>();
    route_p::<f32>();
    errors::<f32>();
}
