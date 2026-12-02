//! Given replay rows and seeded sources, both vector samplers meet routes O, X and P.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;
use ricemath_sampling::normal::{standard_normal, unit_ball, unit_sphere};
use ricemath_sampling::{Error, Float, RandomSource};

fn sample<T: Float, R: RandomSource>(ball: bool, out: &mut [T], g: &mut R) -> Result<(), Error> {
    if ball {
        unit_ball(out, g)
    } else {
        unit_sphere(out, g)
    }
}
#[derive(Debug)]
struct Fixed(u64, u32);
impl RandomSource for Fixed {
    fn next_u64(&mut self) -> u64 {
        self.1 += 1;
        self.0
    }
}
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 9);
        let ball = r[0] == "unit_ball";
        let mut out = vec![T::ZERO; r[2].parse().unwrap()];
        let (mut g, _) = rng::seeded(r[1]);
        let got = if r[1].starts_with("zero/") {
            sample(ball, &mut out, &mut Fixed(0, 0))
        } else {
            sample(ball, &mut out, &mut g)
        };
        if r[3] != "-" {
            counts[2] += 1;
            assert!(matches!(
                (r[3], got),
                (
                    "InvalidInput:out",
                    Err(Error::InvalidInput { name: "out", .. })
                ) | ("NoConvergence", Err(Error::NoConvergence { .. }))
            ));
            continue;
        }
        counts[usize::from(ball)] += 1;
        got.unwrap();
        let j: usize = r[1].rsplit_once("/j").unwrap().1.parse().unwrap();
        let y = out[j].to_f64();
        let num = |s: &str| s.parse::<f64>().unwrap();
        let (o, x) = (num(r[4]), num(r[8]));
        let bound = num(r[7]) * T::EPSILON.to_f64() * num(r[6]);
        assert!((y - o).abs() <= bound, "route O: {line}; got {y}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "route X: {line}");
    }
    assert!(counts.iter().all(|&n| n > 0));
}
#[test]
fn replay_data_files() {
    replay::<f64>(include_str!("data/sphere.tsv"));
    replay::<f32>(include_str!("data/sphere_f32.tsv"));
    // Exercise the shared replay helper and the underlying normal sampler as well.
    let report = common::replay::<f64, _>("standard_normal", |v, _| {
        let (mut g, i) = rng::seeded(v);
        let mut z = 0.0;
        for _ in 0..=i {
            z = standard_normal(&mut g)?;
        }
        Ok(z)
    });
    assert!(report.rows > 0);
}
fn properties<T: Float>() {
    for d in [1_u32, 2, 3, 4, 10, 64] {
        for ball in [false, true] {
            let (mut g, mut again) = (rng::SplitMix64::new(11), rng::SplitMix64::new(11));
            let mut out = vec![T::ZERO; usize::try_from(d).unwrap()];
            let mut other = out.clone();
            let mut sum = vec![0.0; out.len()];
            for _ in 0..20_000 {
                sample(ball, &mut out, &mut g).unwrap();
                sample(ball, &mut other, &mut again).unwrap();
                let norm = out.iter().map(|v| v.to_f64().powi(2)).sum::<f64>().sqrt();
                if ball {
                    assert!(norm <= 1.0);
                } else {
                    assert!((norm - 1.0).abs() <= 4.0 * f64::from(d) * T::EPSILON.to_f64());
                    if d == 1 {
                        assert_eq!(out[0].abs().to_f64().to_bits(), 1.0_f64.to_bits());
                    }
                }
                for ((a, b), s) in out.iter().zip(&other).zip(&mut sum) {
                    assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
                    *s += a.to_f64();
                }
            }
            let variance = 1.0 / f64::from(d + if ball { 2 } else { 0 });
            assert!(
                sum.iter()
                    .all(|s| (s / 20_000.0).abs() <= 5.0 * (variance / 20_000.0).sqrt())
            );
        }
    }
}
fn errors<T: Float>() {
    for ball in [false, true] {
        let mut g = Fixed(0, 0);
        assert!(matches!(
            sample::<T, _>(ball, &mut [], &mut g),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(g.1, 0);
        assert!(matches!(
            sample(ball, &mut [T::ZERO; 2], &mut g),
            Err(Error::NoConvergence { .. })
        ));
        assert_eq!(g.1, 2 * ricemath_sampling::normal::ROUND_LIMIT);
        let mut g = Fixed(u64::MAX, 0);
        let expected = standard_normal::<T, _>(&mut g).unwrap_err();
        assert_eq!(
            sample(ball, &mut [T::ZERO], &mut Fixed(u64::MAX, 0)),
            Err(expected)
        );
    }
}
#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
    errors::<f64>();
    errors::<f32>();
}
