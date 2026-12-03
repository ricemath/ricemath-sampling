# PLAN: ricemath-sampling

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner to publish;
nothing is published. Plan source: the owner's
`ricemathplan` directory (domains/stat-statistics-mc.md row STAT-3; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate, next to `rand_distr` (plan row note "overlaps rand_distr")

1. Tails are stated and deep: `uniform_fine` gives every binade down to `MIN_POSITIVE`, so an inversion
   sample reaches `-ln(2^-1023) = 709` and a normal sample about 41; each spec states its reach.
2. Exact discrete methods: an integer alias table (`P(i) = w_i / W` exactly), a Bernoulli trial of any float
   `p` exactly, uniform subsets and reservoirs, all with no allocation (caller slices) and `no_std`.
3. Fixtures and stated error: every sample replays bit for bit from SplitMix64 seeds against an mpmath
   oracle at 60 digits, with a bound per row, also for `f32`; Latin hypercube and stratified samples too.
4. A caller's random source and no dependency except `libm`: the same bits on every platform; C, wasm and
   Python bindings later from the same specs. `rand_distr` was not read (its code or docs); this note is
   from the plan row only.

## Scope of release 0.1

Samplers for `f32` and `f64` from a random source of the caller (trait `RandomSource`, 64 bits for each
call):

- Exact uniform values (seed, module `uniform`): `uniform_open` (one word to the grid `(2 j + 1) 2^-M`),
  `uniform_fine` (the full precision of the type near 0), `uniform_below` (unbiased integers), `shuffle`
  (Fisher and Yates).
- Inversion samplers with two deep tails (`inversion`): exponential, Weibull, Gumbel, logistic, Cauchy,
  Pareto.
- Normal samples (`normal`): a 256-layer ziggurat (table generated in the seed, `src/tables.rs`) with an
  exact exponential-rejection tail; the normal tail beyond `a`; mean and standard deviation.
- The gamma family (`gamma`): gamma (Marsaglia and Tsang), beta, chi-squared, Student t.
- Exact trials (`bernoulli`): a Bernoulli trial of any float `p`, of a ratio of integers, and geometric
  samples.
- An exact alias table from integer weights (`alias`).
- Uniform subsets (`subset`): a sorted `k`-subset of `[0, n)` (Floyd) and a plain reservoir (Algorithm R).
- A weighted reservoir (`weighted_reservoir`): keys `ln(U) / w` (Efraimidis and Spirakis).
- Stratified and Latin hypercube samples of the unit cube (`stratified`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (also not `ricemath-qmc` or `ricemath-gum`);
dependency `libm` only, no dev-dependency; lint standard v1 from the first commit.

Decisions of the seed (2026-12-01; the owner can change each one):

1. The crate has no generator of its own. The caller gives the bits (`RandomSource`). A built-in generator
   (for example a counter-based one) is a later row if the owner wants it.
2. `uniform_fine` is the uniform value of every sampler with a tail (two words for each value on
   average), so the tails reach the smallest normal value of the type. `uniform_open` (one word) is used
   where the value is bounded (wedge tests of the ziggurat, strata).
3. Inversion samplers draw a side bit and a tail probability `p = uniform_fine / 2`, and use `ln_1p` on
   the lower side, so both tails are deep (not only the tail at `U -> 0`).
4. Every rejection loop has a round limit (`uniform_below`: 64 words, `BELOW_ROUND_LIMIT`; the normal and
   gamma loops: 1000 rounds) and then gives `NoConvergence`: a broken source (for example one that always
   gives 0) ends and does not hang. For a good source the probability is below `2^-60`.
5. The ziggurat table has 256 layers, is computed in mpmath (60 digits) by the generator and is held as
   `f64` bits; `f32` uses the same table rounded to `f32`. The acceptance tests of the tail and of the
   gamma loop use `uniform_fine`, so they do not cut the tail at 12.5.
6. The alias table takes integer weights (`u64`, sum below `2^64`) and is exact. Float weights (a caller
   can scale them) are a later row.
7. Poisson, binomial and hypergeometric samples are not in 0.1: their exact methods need the gamma and
   beta samplers and a longer oracle. They are the first rows after 0.1.
8. The weighted reservoir finds the smallest key by a linear scan (`O(k)` for each replacement, no
   heap), so the caller's slices need no order.
9. A sampler of a type gives `NoValue` for a result that is not finite (a Pareto sample of a small shape
   overflows); a value below the smallest normal value of the type is given as it is (rounded).

## Design points

| # | Point |
|---|---|
| G1 | Dependency `libm` only. No other ricemath crate (an owner rule for the whole catalog: a private git dependency cannot be fetched by the offline gate). The samplers do not use `ricemath-qmc` or `ricemath-gum`. |
| G2 | A sealed trait `Float` (`src/float.rs`), implemented for `f32` and `f64` only, with the constants `ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`, `MIN_EXP` and the operations `from_f64`, `to_f64`, `from_u32`, `abs`, `min`, `max`, `floor`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `tan`, `powf`, `scale_pow2`, `decompose`, `floor_to_u64`, `is_nan`, `is_finite`. Transcendental functions go through `libm`. |
| G3 | Units: the crate is unit-neutral. A location, a scale and a sample have the unit of the quantity; a rate has its inverse unit; a probability, a shape and the degrees of freedom have no unit. |
| G4 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Inputs are checked first, in the order of the arguments, before any draw; the name is the name of the argument. `NoValue`: a result that is not finite. `NoConvergence`: a rejection loop at its round limit. |
| G5 | `RandomSource` (`next_u64`), implemented by the caller; also for `&mut R`. Each sampler states which words it draws, in which order, and the operations it does with them, so a sample is fixed bit for bit by the words, on every platform (libm). |
| G6 | The exact uniform values of `src/uniform.rs`: `uniform_open`, `uniform_fine`, `uniform_below`, `shuffle`, and the crate-internal helper `exact_from_u64` (an integer below `2^M` to `T`, exact). Rows use them; they do not write their own. |
| G7 | Tails: a sampler with a tail draws its uniform values with `uniform_fine`; the inversion samplers use a side bit and `p = uniform_fine / 2` with `ln_1p` on the lower side. Each spec states how far the tails reach in `f64` and `f32`. |
| G8 | Rejection loops: a round limit (decision 4), the acceptance uniform from `uniform_fine`, the order of the draws as the stub doc states. |
| G9 | Accuracy. A float row holds its bound: `|y - o| <= k eps scale`, `scale = |o| +` the sizes of the terms of the method (inversion: `+ sum |a do/da|` over the parameters and the tail probability). `k` is the smallest power of two at least 4 times the largest error of a numpy float mirror of the stated method, at least 16 (all 16 today; the largest mirror error is 0.56 of `eps * scale`). Scale 0: the value must be exact (`uniform_open`, `uniform_fine`). Integer results are exact. The forms with `1 - u` or a 53-bit uniform fail the deep-tail rows (checked in the seed session). |
| G10 | Fixtures: `tests/fixtures/values.tsv` and `values_f32.tsv` (float samplers; columns `function variant args error o o_dec scale k x`), `tests/fixtures/integers.tsv` (integer samplers; columns `function variant args error o`, `o` a comma list). A row replays sample number `index` of `SplitMix64::new(seed)` (variant `<case>/s<seed>/i<index>`; a typed integer sampler starts with `f64/` or `f32/`). Some seeds are made so that a chosen word comes first (the SplitMix64 output mix is inverted in the generator): deep tails, the tail layer and the wedges of the ziggurat, a first Bernoulli word equal to the word of `p`. A row whose float decision differs from the exact decision, or whose exact decision is closer than `2^-40` (`f64`) or `2^-14` (`f32`) to its threshold, is not written. |
| G11 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, method, draws, fixture variants). Only the `uniform` items are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| G12 | Test helpers in `tests/common/`: `mod.rs` (the float fixture reader and `replay`), `ints.rs` (`replay_ints` for `integers.tsv`), `rng.rs` (`SplitMix64`, which implements `RandomSource`, and `seeded(variant)`). A test file starts with `//!` and `#![cfg(test)]` (then the test-only lint settings of `tools/lint/clippy.toml` apply to the whole file) and includes `mod common;`, `#[path = "common/ints.rs"] mod ints;` and `#[path = "common/rng.rs"] mod rng;` as it needs them. A file that includes `rng.rs` uses both `SplitMix64::new` and `seeded`. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the methods are written from the
mathematics (`PROVENANCE.md`). The specs cite the papers of the methods with `read: none` and the locator
`missing`. No code of another random-number or sampling library (`rand`, `rand_distr`, numpy's
generators) was read or copied.

| Route | What | Where |
|---|---|---|
| O | The stated method in mpmath at 60 digits on the same words, with the table values and the constants (`PI`, `1/3`) rounded to the type and each decision exact; Python integers for the integer samplers | `tools/oracle/methods.py`; the `o` column |
| S | An independent check: the root of the distribution function by `mpmath.findroot` (inversion samplers; largest difference to O below 1e-40 of the scale), the equal-area check of the ziggurat layers (4e-58), the exact probabilities of each alias table, every draw sequence of small cases (shuffle of 4, choose 3 of 6, reservoir 2 of 5), `(1 - p)^(g+1) < U <= (1 - p)^g` for geometric rows, Latin strata, and distribution tests of float64 mirror samples (Kolmogorov-Smirnov for the normal, tail, gamma, beta and t samplers; chi-square or z for Bernoulli and the weighted reservoir). The generator stops when one fails | `tools/oracle/gen_fixtures.py`; the header of each fixture file |
| X | scipy 1.16.3 `scipy.stats` quantiles (`ppf`, `isf`) at the same tail probability for the inversion samplers; the numpy float64 mirror of the method for the others | the `x` column |
| P | Properties, as each spec lists them (support, symmetry, moments of many samples, frequencies, the same seed gives the same bits, strata) | the test files |

Route X uses the system Python of the seed machine (numpy 2.3.5, scipy 1.16.3), not the oracle environment
`ricemath-oracles`: its scipy gives the same route X, and its other packages have no sampler.

Hard cases in the fixtures: tail probabilities near `2^-21`, `2^-41`, `2^-64` on both sides (a 53-bit
uniform or a `1 - u` form fails them); the tail layer and the wedges of the ziggurat; the top layer (always
a wedge); tails beyond `a = 0, 1, r, 10, 1000, 2^32`; gamma shapes 0.1 to `10^6`; beta with a small and a
large shape; t with 0.5 to `10^6` degrees of freedom; Pareto samples that overflow (`NoValue`);
`uniform_below` with `n` = 1, `2^63 + 1` (a rejection rate near 1/2) and `2^64 - 1`; alias weights with
zeros, a dominant weight and a sum of `2^64 - 1`; Bernoulli probabilities `2^-60`, the smallest subnormal,
`1 - 2^-53`, and a first word equal to the word of `p`; weights from `1e-300` to `1e30`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `src/tables.rs`, `tests/common/` or `tools/`. The
tolerances of the stub functions are set before the code exists. In the seed session a throwaway
implementation of every stub method, written from the stub docs, replayed every row (largest error 0.48 of
the bound's `eps * scale`, against `k = 16`); that code is not in the repository. If a row cannot meet a
tolerance with a correct method, the author does not change the fixture and writes in the commit message:
the function, the fixture rows (variant, arguments), the largest measured error in units of the fixture
bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `uniform`, the ziggurat table, oracle, fixtures, stubs, specs, lint standard v1, gate | - |
| INVERSION-SAMPLERS | `inversion`: 6 functions | - |
| NORMAL-ZIGGURAT | `normal`: `ROUND_LIMIT` and 3 functions | - |
| BERNOULLI-GEOMETRIC | `bernoulli`: 3 functions | - |
| ALIAS-TABLE | `alias`: 2 functions | - |
| SUBSETS-AND-RESERVOIR | `subset`: 2 functions | - |
| WEIGHTED-RESERVOIR | `weighted_reservoir`: 1 function | - |
| STRATIFIED-LATIN-HYPERCUBE | `stratified`: 2 functions | - |
| GAMMA-FAMILY | `gamma`: 4 functions | NORMAL-ZIGGURAT |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 27 functions (f64 and f32) with a caller random source, error details, generated header, C test, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| SAMPLING-WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/`, gate steps for types, fixture replay and the example, docs/wasm.md | C-LIBRARY-1 to -7 |
| SAMPLING-PYTHON-1 to -4 | Python ctypes package, all C calls, equal-bit fixture replay, thread checks, checked example and docs/python.md (not published, no wheel) | SAMPLING-WASM-1 to -5 |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows without a dependency run in parallel without conflicts.

Later, not in 0.1: Poisson, binomial and hypergeometric samples (exact methods on the gamma and beta
samplers); the normal truncated to `[a, b]`; multivariate normal and Dirichlet samples; von Mises; an
alias table from float weights; a built-in generator; Latin hypercube variants (centred, maximin) and
orthogonal arrays; a speed comparison with other crates; the Python package, calculator pages,
other languages, the platform matrix of the owner decision of 2026-11-28 (a row of its own after 0.1).

## Not measured or not done in the seed

- The stub functions are not in the crate yet. The seed tests prove that the uniform functions replay their
  rows bit for bit and that broken values fail (`tests/replay_guard.rs`).
- Route S of the rejection samplers is a statistical test (4000 samples); it shows the method, not each
  value. Route O replays each value.
- No comparison with published tables (the papers were not read, nothing was downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features` runs the
  no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
