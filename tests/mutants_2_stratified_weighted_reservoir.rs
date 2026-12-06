//! Tests that kill mutants in stratified, weighted reservoir and subset code.
#![cfg(test)]

use ricemath_sampling::stratified::{jittered_grid, latin_hypercube_centered};
use ricemath_sampling::subset::choose_sorted;
use ricemath_sampling::uniform::RandomSource;
use ricemath_sampling::{Error, weighted_reservoir_offer};

struct Max;
impl RandomSource for Max {
    fn next_u64(&mut self) -> u64 {
        u64::MAX
    }
}

struct Zero;
impl RandomSource for Zero {
    fn next_u64(&mut self) -> u64 {
        0
    }
}

/// Counts draws and fails the test when a loop does not stop.
struct Counting {
    draws: u32,
}
impl RandomSource for Counting {
    fn next_u64(&mut self) -> u64 {
        self.draws += 1;
        assert!(self.draws < 1_000, "draw limit passed: loop does not stop");
        0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(u64::from(self.draws))
    }
}

fn input_name<T>(result: &Result<T, Error>) -> &'static str {
    match *result {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(_) => "other error",
        Ok(_) => "ok",
    }
}

#[test]
fn latin_hypercube_centered_rejects_empty_out() {
    // Length 0 is a multiple of n but is shorter than n.
    let mut out: [f64; 0] = [];
    let mut perm = [0_u32; 3];
    assert_eq!(
        input_name(&latin_hypercube_centered(3, &mut out, &mut perm, &mut Zero)),
        "out"
    );
    // Length not a multiple of n, but not shorter than n.
    let mut out = [0.0_f64; 7];
    assert_eq!(
        input_name(&latin_hypercube_centered(3, &mut out, &mut perm, &mut Zero)),
        "out"
    );
}

#[test]
fn jittered_grid_cell_count_limit_is_exclusive() {
    // k^d = 2^32 exactly must be refused with the name `d`.
    let mut out: [f64; 0] = [];
    assert_eq!(
        input_name(&jittered_grid(65_536, 2, &mut out, &mut Zero)),
        "d"
    );
}

#[test]
fn weighted_reservoir_tie_for_smallest_key_replaces_first_slot() {
    let mut items = [10_u64, 20];
    let mut keys = [-1.0_f64, -1.0];
    let mut len = 2;
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, 99, 1.0, &mut Max).unwrap();
    assert_eq!(items, [99, 20]);
    assert!(keys[0] > -1.0 && keys[1].to_bits() == (-1.0_f64).to_bits());
}

#[test]
fn weighted_reservoir_equal_new_key_does_not_replace() {
    let mut items = [0_u64];
    let mut keys = [0.0_f64];
    let mut len = 0;
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, 5, 1.0, &mut Max).unwrap();
    assert_eq!((items[0], len), (5, 1));
    let stored = keys[0];
    // Same draw and weight give the same key; the key must be strictly larger to replace.
    weighted_reservoir_offer(&mut items, &mut keys, &mut len, 6, 1.0, &mut Max).unwrap();
    assert_eq!(items[0], 5);
    assert_eq!(keys[0].to_bits(), stored.to_bits());
}

#[test]
fn choose_sorted_stops_after_k_steps() {
    let mut rng = Counting { draws: 0 };
    let mut out = [0_u64; 3];
    choose_sorted(10, &mut out, &mut rng).unwrap();
    assert!(out.windows(2).all(|w| w[0] < w[1]));
    assert!(out.iter().all(|&v| v < 10));
    assert!(rng.draws >= 3);
}
