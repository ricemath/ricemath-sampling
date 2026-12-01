//! Gamma samples (Marsaglia and Tsang) and the samplers built on them: beta, chi-squared and
//! Student t.
//!
//! Status: planned. Row `GAMMA-FAMILY` writes this module and its test file `tests/gamma.rs`,
//! and sets `status: implemented` in `spec/gamma.yaml`. It uses `standard_normal` and
//! `ROUND_LIMIT` of the module `normal` (row `NORMAL-ZIGGURAT`). Nothing else is in this file
//! yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn gamma<T: Float, R: RandomSource>(shape: T, scale: T, rng: &mut R) -> Result<T, Error>
//! pub fn beta<T: Float, R: RandomSource>(a: T, b: T, rng: &mut R) -> Result<T, Error>
//! pub fn chi_squared<T: Float, R: RandomSource>(degrees_of_freedom: T, rng: &mut R) -> Result<T, Error>
//! pub fn student_t<T: Float, R: RandomSource>(degrees_of_freedom: T, rng: &mut R) -> Result<T, Error>
//! ```
//!
//! Input checks before any draw: each parameter finite and `> 0` (`InvalidInput` with the
//! argument name: `"shape"`, `"scale"`, `"a"`, `"b"`, `"degrees_of_freedom"`).
//!
//! `G(alpha)`, a gamma value with shape `alpha` and scale 1 (a private function):
//!
//! ```text
//! alpha < 1:  g = G(alpha + 1); lu = uniform_fine::<T>(rng).ln(); g * (lu / alpha).exp()
//! else:       d = alpha - ONE / 3; c = ONE / (9 * d).sqrt()
//!             at most ROUND_LIMIT rounds:
//!               z = standard_normal::<T, R>(rng)?; v = ONE + c * z
//!               0 < v is false: next round
//!               v = (v * v) * v; u = uniform_fine::<T>(rng)
//!               u.ln() < (((HALF * z) * z + d) - d * v) + d * v.ln():  return d * v
//!             after ROUND_LIMIT rounds: Error::NoConvergence
//! ```
//!
//! (`ONE / 3` and `9` as `T::ONE / T::from_u32(3)` and `T::from_u32(9)`.) Then:
//!
//! ```text
//! gamma(shape, scale) = scale * G(shape)
//! beta(a, b):          x = G(a); y = G(b); x / (x + y)   (x + y = 0: Error::NoValue)
//! chi_squared(k)       = TWO * G(HALF * k)
//! student_t(nu):       z = standard_normal(rng)?; g = TWO * G(HALF * nu); z / (g / nu).sqrt()
//! ```
//!
//! A result that is not finite is `Error::NoValue`. For a small shape (below about 0.01) the
//! factor `exp(lu / alpha)` can underflow: the result is then 0 or a subnormal value (state
//! it in the docs). Keep the order of the draws and of the operations: the rows replay them.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function names as above.
//! Variant `<case>/s<seed>/i<index>`: sample number `index` (from 0) of one generator
//! `SplitMix64::new(seed)` (draw `index + 1` samples, keep the last).
