# Expansion scope after release 0.1 (package `ricemath-sampling`, shelf row STAT-3)

This document writes no code. It lists candidate functions, with sizes, so that a later row can start
without more research. Sources: `PLAN.md` (scope of 0.1 and the list of items not in 0.1), `spec/`, the
`pub use` lines of `src/lib.rs`, and `PROVENANCE.md`.

SKIPPED: no download of upstream documentation was tried. The candidate names come from the catalog
of numpy (2.3.5) and scipy (1.16.3) as named in `PROVENANCE.md`; no upstream source text was read, and no
citation locator is written (every locator is `missing`, `read: none`). Never type a reference value by
hand: all values of a later row come from the generators in `tools/oracle`.

## State of the "not in 0.1" list of PLAN.md

| Item of the list | State at the base | Still holds? |
|---|---|---|
| Poisson, binomial, hypergeometric | in `src/bernoulli.rs` (`poisson`, `binomial`, `hypergeometric`) | reason (needs gamma, beta) is closed |
| Normal truncated to `[a, b]` | `normal_truncated`, `normal_between` | closed |
| Multivariate normal, Dirichlet | `multivariate_normal`, `cholesky_lower`, `dirichlet`; also `multinomial` | closed |
| Alias table from float weights | `alias_build_float`, `alias_weights_from_float` | closed |
| Latin hypercube variants (centred) | `latin_hypercube_centered`, `latin_hypercube_centred`, `jittered_grid` | centred closed; maximin open (candidate 10) |
| Von Mises | not in the crate | holds: needs a rejection method and a research read (candidate 8) |
| A built-in generator | not in the crate | holds: owner decision 1 of the seed (candidate 9) |
| Orthogonal arrays | not in the crate | holds: needs a construction table with its own source (candidate 11) |
| Speed comparison with other crates | not done | holds: needs the other crates as dev-dependencies, which the owner rule forbids; stays outside the crate |
| Python package, pages, other languages, platform matrix | bindings exist in `capi/`, `wasm/`, `go/`, `python/` | not a sampler function; outside this plan |

## Candidates

Kinds: Conv = convenience, Sib = sibling (item of the PLAN.md list), Adj = adjacent. Oracle routes O, X, P as
in `spec/`. Size is in rows of size m for the Rust function with spec, oracle and fixtures; each done-bar
binding (C, wasm, Go, ctypes, pyo3) adds about one more row for all of one function's bindings together, as
the existing bindings are generated from the specs (to be checked by the row).

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Conv | `uniform_between<T>(low, high, rng) -> Result<T, Error>` | Users scale `uniform_open` by hand (frequent use; numpy `Generator.uniform`) | affine map, no source; none | O, X, P | 1 | nothing |
| 2 | Conv | `lognormal<T>(mu, sigma, rng) -> Result<T, Error>` | The log-normal is the usual positive skew law (numpy `Generator.lognormal`) | textbook; none | O, X, P | 1 | nothing |
| 3 | Conv | `gamma_rate<T>(shape, rate, rng) -> Result<T, Error>` | Rate form of `gamma` (the other common normalisation; numpy gives the scale form, many texts give the rate) | none | O, P | 1 | a decision: new name or a note |
| 4 | Conv | `shuffle_partial<V>(items, k, rng) -> Result<(), Error>` | A random ordered sample of `k` items without a full shuffle (frequent use; numpy `Generator.choice` without replacement) | Fisher and Yates, Durstenfeld (in PROVENANCE.md) | O, P | 1 | nothing |
| 5 | Conv | `alias_sample_many(threshold, alias, total, out, rng) -> Result<(), Error>` | Batch form of `alias_sample` for many draws in one call (numpy `choice` with `p` and `size`) | none | O, P | 1 | the exact word order of one call |
| 6 | Conv | `weighted_choose_k<T>(weights, out, rng)`: weighted sample of `k` without replacement from a slice | Batch form of `weighted_reservoir_offer` when all items are known (numpy `choice(replace=False, p=...)`) | Efraimidis and Spirakis (in PROVENANCE.md) | O, P | 1 to 2 | a decision on the output order |
| 7 | Conv | `negative_binomial<T>(r, p, rng) -> Result<u64, Error>` | Over-dispersed counts; gamma then Poisson (numpy `Generator.negative_binomial`) | gamma-Poisson mixture, textbook; none | O, X, P | 1 | the existing `gamma` and `poisson` |
| 8 | Sib | `von_mises<T>(mu, kappa, rng) -> Result<T, Error>` | Angles and directions (numpy `Generator.vonmises`; PLAN.md list) | Best and Fisher (1979), paper | O, X, P | 2 | research read of the paper; an envelope that needs no Bessel function |
| 9 | Sib | public `SplitMix64` (or a counter-based generator) implementing `RandomSource` | Users with no generator; decision 1 of the seed said "a later row if the owner wants it" | SplitMix64 is already in `tests/common/rng.rs`, written new; none | P | 1 | an owner decision; a Philox-like generator needs a paper read |
| 10 | Sib | `latin_hypercube_maximin<T>(out, n, dim, tries, rng)` | Better space filling than a plain Latin hypercube (PLAN.md list; numpy has none, scipy `qmc.LatinHypercube` with an optimisation) | McKay, Beckman and Conover (in PROVENANCE.md); the maximin criterion needs a read | P, O | 2 | research; a cost bound in the number of tries |
| 11 | Sib | `orthogonal_array(...)` | Stratified designs with a proved balance (PLAN.md list) | construction paper (Bose-Bush type); to be read | P | 3 | research; a table of generator data that may have its own terms (owner check) |
| 12 | Adj | `laplace<T>(location, scale, rng) -> Result<T, Error>` | The double exponential law, same form as the other inversion samplers (numpy `Generator.laplace`) | Devroye (1986) (in PROVENANCE.md); none | O, X, P | 1 | nothing |
| 13 | Adj | `zipf(a, rng) -> Result<u64, Error>` | Heavy-tailed counts in rank data (numpy `Generator.zipf`) | rejection method of Devroye (1986) | O, X, P | 2 | research read; round limit |
| 14 | Adj | `multivariate_t<T>(mean, cov, df, out, rng)` | Heavy-tailed correlated samples; builds on `cholesky_lower`, `chi_squared` (scipy `multivariate_t`) | textbook; none | O, X, P | 2 | the existing parts |
| 15 | Adj | `wishart<T>(df, scale, out, rng)` | Random covariance matrices (scipy `wishart`) | Bartlett decomposition, textbook | O, X, P | 2 | research read; a matrix layout rule |
| 16 | Adj | `sobol` and `halton` point sets | Low-discrepancy points are the next topic after stratified samples | Sobol direction numbers are data with their own source terms (owner check) | P | 3+ | belongs to `ricemath-qmc`, not this crate; the owner rule forbids a dependency between the two |
| 17 | Adj | `stable<T>(alpha, beta, scale, location, rng)` | Heavy-tailed laws for finance (scipy `levy_stable`) | Chambers, Mallows and Stuck (1976), paper | O, X, P | 2 | research read; accuracy near `alpha = 1` |

## Draft specs

Six drafts are in `docs/sverif/proposed/` (`status: proposed`, same fields as `spec/`). They are not in
`spec/`, so `tools/check_specs.py` does not read them.

## Ranked list (best first) and what to decide before work starts

1. `lognormal` (`proposed/lognormal.yaml`): decide the parameter names (log-scale `mu`, `sigma`) and that a result that overflows gives `NoValue`.
2. `uniform_between` (`proposed/uniform_between.yaml`): decide the open interval rule and the clamp when `low + (high - low) u` rounds to an end.
3. `laplace` (`proposed/laplace.yaml`): decide that it sits in `inversion.rs` with the same deep-tail form (side bit, `p = uniform_fine / 2`).
4. `negative_binomial` (`proposed/negative_binomial.yaml`): decide the real `r` and the draw order (the gamma words, then the Poisson words).
5. `shuffle_partial` (`proposed/shuffle_partial.yaml`): decide that the prefix equals that of `shuffle` for the same words.
6. `von_mises` (`proposed/von_mises.yaml`): decide the proposal (wrapped Cauchy) and read the paper first; the largest of the six.

Not drafted, in order of value: 7 `gamma_rate` (decide the name), 8 `alias_sample_many` (decide the word order), 9 `weighted_choose_k` (decide the output order), 10 public generator (owner decision 1 of the seed), 11 `zipf`, 12 `multivariate_t`, 13 `latin_hypercube_maximin`, 14 `stable`, 15 `wishart`, 16 `orthogonal_array`, 17 sobol and halton (another crate).
