//! The random source of the fixtures: `SplitMix64`, for the test files that draw random
//! numbers (`#[path = "common/rng.rs"] mod rng;` in a file that starts with `#![cfg(test)]`).
//!
//! `tools/oracle/methods.py` holds the same generator for the oracle; `tests/uniform.rs`
//! (seed) checks it against the rows `splitmix64` of `tests/fixtures/integers.tsv`. The type
//! implements `ricemath_sampling::RandomSource`. A test file that includes this file uses both
//! [`SplitMix64::new`] and [`seeded`] (the lint `dead_code` is a gate error).

use ricemath_sampling::RandomSource;

/// The `SplitMix64` generator: a 64-bit state that grows by `0x9E37_79B9_7F4A_7C15` for each
/// output, and an output mix of that state.
#[derive(Clone, Debug)]
pub(crate) struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// A generator whose state is `seed`.
    pub(crate) fn new(seed: u64) -> Self {
        Self { state: seed }
    }
}

impl RandomSource for SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The generator and the index of a fixture variant: the segment `s<seed>` and, when there is
/// one, the last segment `i<index>` (0 without it). For example `std/s5/i2` gives
/// `(SplitMix64::new(5), 2)`.
pub(crate) fn seeded(variant: &str) -> (SplitMix64, usize) {
    let mut seed = None;
    let mut index = 0;
    for part in variant.split('/') {
        if let Some(s) = part.strip_prefix('s').and_then(|s| s.parse::<u64>().ok()) {
            seed = Some(s);
        }
        if let Some(i) = part.strip_prefix('i').and_then(|i| i.parse::<usize>().ok()) {
            index = i;
        }
    }
    (
        SplitMix64::new(seed.expect("the variant has no s<seed>")),
        index,
    )
}
