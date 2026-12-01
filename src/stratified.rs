//! Stratified samples of `[0, 1)` and Latin hypercube samples of `[0, 1)^d`.
//!
//! Status: planned. Row `STRATIFIED-LATIN-HYPERCUBE` writes this module and its test file
//! `tests/stratified.rs`, and sets `status: implemented` in `spec/stratified.yaml`. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn stratified<T: Float, R: RandomSource>(out: &mut [T], rng: &mut R) -> Result<(), Error>
//! pub fn latin_hypercube<T: Float, R: RandomSource>(n: usize, out: &mut [T], perm: &mut [u32], rng: &mut R) -> Result<(), Error>
//! ```
//!
//! `stratified(out)`: `n = out.len()`, checks `1 <= n < 2^32` (`"out"`); for `i` in `0..n`:
//! `u = uniform_open::<T>(rng.next_u64())`, `out[i] = (T::from_u32(i) + u) / T::from_u32(n)`.
//! So value `i` is in stratum `[i / n, (i + 1) / n)` (up to the rounding of `T`).
//!
//! `latin_hypercube(n, out, perm)`: `n` points in dimension `d = out.len() / n`, point-major
//! (`out[i d + j]` is coordinate `j` of point `i`). Checks, in this order: `1 <= n < 2^32`
//! (`"n"`); `out.len() >= n` and a multiple of `n` (`"out"`); `perm.len() == n` (`"perm"`).
//! For each coordinate `j` in `0..d`: `perm[i] = i` for all `i`; `shuffle(perm, rng)?`
//! (crate `uniform`); then for `i` in `0..n`: `u = uniform_open::<T>(rng.next_u64())`,
//! `out[i d + j] = (T::from_u32(perm[i]) + u) / T::from_u32(n)`. So each coordinate has
//! exactly one point in each of the `n` strata. Keep the order of the draws.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`. Variant
//! `<case>/s<seed>/i<index>`: one call with `SplitMix64::new(seed)`; the value is
//! `out[index]`. Arguments: `n` (`stratified`), `n, d` (`latin_hypercube`).
