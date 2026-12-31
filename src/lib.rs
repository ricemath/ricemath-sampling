//! Random samplers for `f32` and `f64` with stated tails and exact discrete methods, from a
//! random source that the caller gives.
//!
//! The crate has no generator of its own: the caller implements [`RandomSource`] (64 random
//! bits for each call), and each sampler states which words it draws, in which order, and
//! what it does with them. So a sample is fixed bit for bit by the words, on every platform.
//! The uniform values are exact ([`uniform_open`], [`uniform_fine`], [`uniform_below`]);
//! [`uniform_fine`] has the full precision of the type near 0, so the inversion samplers reach
//! the far tails (an exponential value up to about 709 in `f64`, not 37). Each float sampler
//! states its method, its tails and its error bound; each integer sampler is exact (an
//! integer alias table, uniform subsets, reservoirs, an exact Bernoulli trial of any float
//! probability).
//!
//! Samplers are available at the crate root and through their public modules.
//! Each module documents its methods and draw order; `PLAN.md` describes the release scope.
//!
//! ```
//! use ricemath_sampling::{
//!     exponential, weibull, gumbel, logistic, cauchy, pareto, standard_normal, normal,
//!     normal_tail, gamma, beta, chi_squared, student_t, bernoulli, bernoulli_ratio,
//!     geometric, alias_build, alias_sample, choose_sorted, reservoir_offer,
//!     weighted_reservoir_offer, stratified, latin_hypercube, uniform_open,
//!     uniform_fine, uniform_below, shuffle, RandomSource,
//! };
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a sampler
//! that needs room takes a slice from the caller. All transcendental math goes through
//! `libm`, so results are the same bits on every platform.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_sampling::{RandomSource, uniform_below, uniform_fine};
//! // A small generator of the caller (any 64-bit generator will do).
//! struct Counter(u64);
//! impl RandomSource for Counter {
//!     fn next_u64(&mut self) -> u64 {
//!         self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
//!         self.0
//!     }
//! }
//! let mut rng = Counter(1);
//! let die = uniform_below(6, &mut rng).unwrap() + 1;
//! assert!((1..=6).contains(&die));
//! let u: f64 = uniform_fine(&mut rng);
//! assert!(u > 0.0 && u < 1.0);
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;

// The generated ziggurat table (tools/oracle/gen_fixtures.py; held by tests/fixtures/MANIFEST)
// is not formatted by rustfmt: the generator writes it.
#[rustfmt::skip]
pub mod tables;

pub mod alias;
pub mod batch;
pub mod bernoulli;
pub mod directional;
pub mod gamma;
pub mod inversion;
pub mod normal;
pub mod stratified;
pub mod subset;
pub mod uniform;
pub mod weighted_reservoir;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level functions also remain available through their modules.
pub use alias::{alias_build, alias_sample};
pub use bernoulli::{bernoulli, bernoulli_ratio, geometric};
pub use gamma::{beta, chi_squared, gamma, student_t};
pub use inversion::{cauchy, exponential, gumbel, logistic, pareto, weibull};
pub use normal::{normal, normal_tail, standard_normal};
pub use stratified::{latin_hypercube, stratified};
pub use subset::{choose_sorted, reservoir_offer};
pub use uniform::{
    BELOW_ROUND_LIMIT, RandomSource, shuffle, uniform_below, uniform_fine, uniform_open,
};
pub use weighted_reservoir::weighted_reservoir_offer;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }

    #[test]
    fn the_table_has_its_ends() {
        use super::tables::{ZIGGURAT_F, ZIGGURAT_LAYERS, ZIGGURAT_X};
        assert_eq!(ZIGGURAT_X.len(), ZIGGURAT_LAYERS + 1);
        assert_eq!(ZIGGURAT_X[ZIGGURAT_LAYERS], 0);
        assert_eq!(ZIGGURAT_F[ZIGGURAT_LAYERS], 1.0_f64.to_bits());
        assert!(
            ZIGGURAT_X
                .windows(2)
                .all(|w| f64::from_bits(w[0]) > f64::from_bits(w[1]))
        );
    }
}

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
