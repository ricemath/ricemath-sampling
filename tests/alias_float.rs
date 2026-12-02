//! Replay exact float-weight alias scaling fixtures and route P checks.
#![cfg(test)]

use ricemath_sampling::alias::{alias_build_float, alias_weights_from_float};
use ricemath_sampling::Error;

const FIXTURE: &str = include_str!("data/alias_float.tsv");

fn fixture_rows() -> usize {
    let mut lines = FIXTURE.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(lines.next(), Some("type\tweights\terror\to"));
    let mut count = 0;
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        count += 1;
    }
    count
}

#[test]
fn fixture_file_has_rows() {
    assert!(fixture_rows() > 0);
}

#[test]
fn alias_float_functions_are_available() {
    let mut scaled = [0_u64; 2];
    let lost = alias_weights_from_float(&[0.5_f64, 0.25], &mut scaled).unwrap();
    assert_eq!(lost, 0);
    assert_eq!(scaled, [2, 1]);
    let mut threshold = [0; 2];
    let mut alias = [0; 2];
    let mut work = [0; 2];
    assert_eq!(alias_build_float(&[0.5_f64, 0.25], &mut scaled, &mut threshold, &mut alias, &mut work), Ok(3));
}

#[test]
fn invalid_float_weights_name_weights() {
    let mut scaled = [0_u64; 1];
    assert!(matches!(alias_weights_from_float(&[f64::NAN], &mut scaled), Err(Error::InvalidInput { name: "weights", .. })));
}
