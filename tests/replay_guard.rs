//! Proof that the replay helpers of `tests/common/` reject wrong results: a value one unit in
//! the last place off, a missing error, a wrong error name, a biased integer method (`x % n`),
//! a shuffle that swaps with any index, a uniform value from 53 bits where the fine value is
//! needed, and a function without rows. Each check runs a helper and expects its panic.
#![cfg(test)]

mod common;
#[path = "common/ints.rs"]
mod ints;
#[path = "common/rng.rs"]
mod rng;

use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use ricemath_sampling::uniform::{
    RandomSource, shuffle, uniform_below, uniform_fine, uniform_open,
};
use ricemath_sampling::{Error, Float};

fn fails<V, F: FnOnce() -> V>(f: F) -> bool {
    catch_unwind(AssertUnwindSafe(f)).is_err()
}

fn fine_at<T: Float>(variant: &str) -> T {
    let (mut r, index) = rng::seeded(variant);
    let mut last = T::ZERO;
    for _ in 0..=index {
        last = uniform_fine::<T, _>(&mut r);
    }
    last
}

#[test]
fn the_correct_functions_pass() {
    let r = common::replay::<f64, _>("uniform_fine", |v, _| Ok(fine_at::<f64>(v)));
    assert!(r.rows > 0);
    let r = rng::SplitMix64::new(1);
    assert!(format!("{r:?}").contains("SplitMix64"));
}

#[test]
fn one_unit_in_the_last_place_fails() {
    assert!(fails(|| common::replay::<f64, _>(
        "uniform_fine",
        |v, _| { Ok(f64::from_bits(fine_at::<f64>(v).to_bits() + 1)) }
    )));
    assert!(fails(|| common::replay::<f32, _>(
        "uniform_open",
        |v, _| {
            let b: u64 = v[1..].parse().unwrap();
            Ok(f32::from_bits(uniform_open::<f32>(b).to_bits() + 1))
        }
    )));
}

#[test]
fn a_uniform_from_53_bits_fails_the_fine_rows() {
    assert!(fails(|| common::replay::<f64, _>(
        "uniform_fine",
        |v, _| {
            let (mut r, index) = rng::seeded(v);
            let mut last = 0.0;
            for _ in 0..=index {
                last = uniform_open::<f64>(r.next_u64());
                r.next_u64();
            }
            Ok(last)
        }
    )));
}

#[test]
fn a_missing_or_wrong_error_fails() {
    assert!(fails(|| ints::replay_ints("uniform_below", |v, a| {
        let n: u64 = a[0].parse().unwrap();
        let (mut r, _) = rng::seeded(v);
        Ok(vec![uniform_below(n.max(1), &mut r)?])
    })));
    assert!(fails(|| ints::replay_ints("uniform_below", |v, a| {
        let n: u64 = a[0].parse().unwrap();
        let (mut r, index) = rng::seeded(v);
        let mut last = 0;
        for _ in 0..=index {
            last = uniform_below(n, &mut r).map_err(|_| Error::InvalidInput {
                name: "wrong",
                reason: "x",
            })?;
        }
        Ok(vec![last])
    })));
}

#[test]
fn a_biased_integer_method_fails() {
    assert!(fails(|| ints::replay_ints("uniform_below", |v, a| {
        let n: u64 = a[0].parse().unwrap();
        if n == 0 {
            return Err(Error::InvalidInput {
                name: "n",
                reason: "x",
            });
        }
        let (mut r, index) = rng::seeded(v);
        let mut last = 0;
        for _ in 0..=index {
            last = r.next_u64() % n;
        }
        Ok(vec![last])
    })));
}

#[test]
fn a_naive_shuffle_fails() {
    assert!(fails(|| ints::replay_ints("shuffle", |v, a| {
        let n: u64 = a[0].parse().unwrap();
        let (mut r, _) = rng::seeded(v);
        let mut items: Vec<u64> = (0..n).collect();
        let len = items.len();
        for i in (1..len).rev() {
            let j = uniform_below(u64::try_from(len).unwrap(), &mut r)?;
            items.swap(i, usize::try_from(j).unwrap());
        }
        Ok(items)
    })));
    let mut items = [1, 2];
    assert_eq!(shuffle(&mut items, &mut rng::SplitMix64::new(2)), Ok(()));
}

#[test]
fn a_function_without_rows_fails() {
    assert!(fails(|| common::replay::<f64, _>(
        "no_such_function",
        |_, _| Ok(0.0)
    )));
    assert!(fails(|| ints::replay_ints("no_such_function", |_, _| Ok(
        vec![]
    ))));
}
