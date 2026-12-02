//! Replay exact float-weight alias scaling fixtures and route P checks.
#![cfg(test)]

use ricemath_sampling::Error;
use ricemath_sampling::alias::{alias_build_float, alias_sample, alias_weights_from_float};
use ricemath_sampling::uniform::RandomSource;

const FIXTURE: &str = include_str!("data/alias_float.tsv");

fn fixture_rows() -> Vec<Vec<&'static str>> {
    let mut lines = FIXTURE.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(lines.next(), Some("function\ttype\tweights\terror\to"));
    lines.map(|line| line.split('\t').collect()).collect()
}

#[test]
fn fixture_file_has_rows() {
    let rows = fixture_rows();
    assert!(rows.len() >= 20);
    for row in rows {
        assert_eq!(row.len(), 5);
        let invalid = row[3] != "-";
        if row[1] == "f64" || row[1] == "f32" {
            let weights64: Vec<f64> = if row[2] == "-" {
                Vec::new()
            } else {
                row[2].split(',').map(|v| v.parse().unwrap()).collect()
            };
            if row[1] == "f32" {
                let weights: Vec<f32> = if row[2] == "-" {
                    Vec::new()
                } else {
                    row[2].split(',').map(|v| v.parse().unwrap()).collect()
                };
                let mut scaled = vec![0; weights.len()];
                let result = if row[0] == "alias_weights_from_float" {
                    alias_weights_from_float(&weights, &mut scaled).map(u64::from)
                } else {
                    let mut threshold = vec![0; weights.len()];
                    let mut alias = vec![0; weights.len()];
                    let mut work = vec![0; weights.len()];
                    alias_build_float(&weights, &mut scaled, &mut threshold, &mut alias, &mut work)
                };
                if invalid {
                    assert!(matches!(result, Err(Error::InvalidInput { .. })));
                    continue;
                }
                let mut actual = if row[0] == "alias_weights_from_float" {
                    vec![result.unwrap()]
                } else {
                    vec![result.unwrap()]
                };
                if row[0] == "alias_weights_from_float" {
                    actual.extend(scaled.iter().copied());
                } else {
                    let mut threshold = vec![0; weights.len()];
                    let mut alias = vec![0; weights.len()];
                    let mut work = vec![0; weights.len()];
                    let total = alias_build_float(
                        &weights,
                        &mut scaled,
                        &mut threshold,
                        &mut alias,
                        &mut work,
                    )
                    .unwrap();
                    actual[0] = total;
                    actual.extend(threshold);
                    actual.extend(alias.into_iter().map(u64::from));
                }
                let expected: Vec<u64> = row[4].split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(actual, expected, "weights {weights:?}");
                continue;
            }
            let weights = weights64;
            let mut scaled = vec![0; weights.len()];
            let result = if row[0] == "alias_weights_from_float" {
                alias_weights_from_float(&weights, &mut scaled).map(u64::from)
            } else {
                let mut threshold = vec![0; weights.len()];
                let mut alias = vec![0; weights.len()];
                let mut work = vec![0; weights.len()];
                alias_build_float(&weights, &mut scaled, &mut threshold, &mut alias, &mut work)
            };
            if invalid {
                assert!(matches!(result, Err(Error::InvalidInput { .. })));
                continue;
            }
            let mut actual = vec![result.unwrap()];
            if row[0] == "alias_weights_from_float" {
                actual.extend(scaled.iter().copied());
            } else {
                let mut threshold = vec![0; weights.len()];
                let mut alias = vec![0; weights.len()];
                let mut work = vec![0; weights.len()];
                let total =
                    alias_build_float(&weights, &mut scaled, &mut threshold, &mut alias, &mut work)
                        .unwrap();
                actual[0] = total;
                actual.extend(threshold);
                actual.extend(alias.into_iter().map(u64::from));
            }
            let expected: Vec<u64> = row[4].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(actual, expected, "weights {weights:?}");
        }
    }
}

#[test]
fn alias_float_functions_are_available() {
    let mut scaled = [0_u64; 2];
    let lost = alias_weights_from_float(&[0.5_f64, 0.25], &mut scaled).unwrap();
    assert_eq!(lost, 0);
    assert_eq!(scaled, [1_u64 << 63, 1_u64 << 62]);
    let mut threshold = [0; 2];
    let mut alias = [0; 2];
    let mut work = [0; 2];
    assert_eq!(
        alias_build_float(
            &[0.5_f64, 0.25],
            &mut scaled,
            &mut threshold,
            &mut alias,
            &mut work
        ),
        Ok(1_u64 << 63 | 1_u64 << 62)
    );
}

#[test]
fn invalid_float_weights_name_weights() {
    let mut scaled = [0_u64; 1];
    assert!(matches!(
        alias_weights_from_float(&[f64::NAN], &mut scaled),
        Err(Error::InvalidInput {
            name: "weights",
            ..
        })
    ));
}

struct SplitMix64(u64);
impl RandomSource for SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

#[test]
fn frequencies_and_power_of_two_scaling() {
    let weights = [0.1_f64, 0.2, 0.7];
    let mut scaled = [0; 3];
    let mut t = [0; 3];
    let mut a = [0; 3];
    let mut work = [0; 3];
    let total = alias_build_float(&weights, &mut scaled, &mut t, &mut a, &mut work).unwrap();
    let mut scaled2 = [0; 3];
    let mut t2 = [0; 3];
    let mut a2 = [0; 3];
    let mut work2 = [0; 3];
    let total2 = alias_build_float(
        &[1.6, 3.2, 11.2],
        &mut scaled2,
        &mut t2,
        &mut a2,
        &mut work2,
    )
    .unwrap();
    assert_eq!((scaled, t, a, total), (scaled2, t2, a2, total2));
    let mut rng = SplitMix64(19);
    let mut counts = [0_u32; 3];
    for _ in 0..100_000 {
        counts[alias_sample(&t, &a, total, &mut rng).unwrap()] += 1;
    }
    for (i, p) in [0.1, 0.2, 0.7].into_iter().enumerate() {
        let expected = 100_000.0 * p;
        let sigma = (100_000.0_f64 * p * (1.0 - p)).sqrt();
        assert!((f64::from(counts[i]) - expected).abs() < 5.0 * sigma);
    }
}
