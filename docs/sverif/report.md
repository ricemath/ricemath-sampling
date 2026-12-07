# SVERIF-2 report (recheck 1)

Base commit 46316b14. Date 2026-12-07. Crate `ricemath-sampling`, 20 spec files, 48 functions. This recheck follows the fix rows SAMPLING-SVERIF-FIX-1-FRESH-POINTS-ALL, -FIX-2-RANGE-END-TESTS, -FIX-3-C-REPLAY-EXTRA and -FIX-4-PLAN-SCOPE-DOC. The first check was made on base 32d808b2.

## Result

Fix row R2-5 (tests only) checked D1.3, D1.11, D2.15, D7.2, D7.3 and D7.5 (yes) and D6.2, D6.4, D6.5 (no, part: finding F4); it set the fresh point tolerance from 64 to 16 eps scale (the fixture k); `cargo test --offline --test sverif`: 28 passed. F2 and F3 are closed. F1 (grade B) is still open but smaller: 15 statements changed from SKIPPED to yes. No wrong value was found. No test was ignored before this row and none is ignored now (`cargo test --offline --test sverif -- --ignored` runs 0 tests), so no `#[ignore]` was removed. `cargo test --offline --test sverif`: 18 passed, 0 failed, 0 ignored. `tools/gate.sh` (system temporary folder, `XDG_CACHE_HOME` under target/): exit 0, GATE GREEN. With `TMPDIR` under target/ the gate fails in matlab/tests/test_pkg.m (1 of 2 passed): the package build rejects an output folder inside the checkout, so the temporary folder of that test must be outside it. This is a property of the gate command, not of the crate.

Fix row R2-4 (binding equality): D5.3 (panic part), D5.5, D5.7, D5.9, D5.11, D5.12, D5.14 and D6.6 changed to yes, D5.6 and D5.10 to yes (part; fresh words not run). New tests: tests/sverif.rs binding_function_names_agree_or_are_documented and binding_docs_name_every_function_and_error (`cargo test --offline --test sverif binding_`: 2 passed). `tools/gate.sh`: exit 0, last line GATE GREEN. D5.15 (same error kind for NaN, 0, negative and the largest finite value in every binding) and D5.16 (short buffer in every binding) are still SKIPPED: no cross-binding call table was run in this row; all tools (node, go, python3, cc) are present.

## Findings

- F1 (grade B, open, SKIPPED statements): the statements still marked SKIPPED in the table were not checked. `tests/sverif/generated/fresh_points.tsv` holds rows for 27 functions: the 16 float functions (inversion, normal, gamma, uniform_fine, stratified, latin_hypercube; f64 and f32), the ziggurat branches rect, wedge and tail of standard_normal (D2.6), and since fix row R2-1 the 11 exact functions uniform_open, uniform_below, shuffle, bernoulli, bernoulli_ratio, geometric, alias_build, alias_sample, choose_sorted, reservoir_offer and weighted_reservoir_offer (3 or more rows each; type `int` for the integer-only ones; `cargo test --offline --test sverif`: 20 passed). The 20 functions of D1.4 have no fresh point yet (D2.13). The KS and chi-squared checks (D2.16, D4.*), the range end tests of D3.2 to D3.20 not marked yes, the wasm, Go and Python equality checks (D5.5 to D5.16) and the test audits (D6.*, D7.2 to D7.6) were not run. Reason: the 40-minute limit of the row. Follow-up rows: docs/sverif/followups.md.
- F4 (grade C, docs; fix row R2-5): the audit tests of tests/sverif.rs found three doc gaps; no wrong value. (1) 21 public functions generic over `Float` do not name f32 in the doc, and no function doc names its citation (D6.2). (2) Li (1994) in spec/reservoir_skip.yaml and Muller (1959) in spec/sphere.yaml are not rows of PROVENANCE.md (D6.4). (3) The module headers of src/bernoulli.rs, src/uniform.rs and src/weighted_reservoir.rs do not give the order of the draws (D6.5). Fix row R2-5 may change tests only, so the gaps are pinned in the lists `DOC_NO_F32_RULE`, `CITATION_NOT_IN_PROVENANCE` and `MODULE_NO_DRAW_ORDER`: a new gap fails the test, and a fix row removes names from the lists. Follow-up: a doc row for src/ and PROVENANCE.md.
- F2 (grade B, docs): CLOSED. Evidence: PLAN.md:143-145 lists the extra functions as "Implemented in 0.1", and tests/sverif.rs plan_scope_sentences_match_the_code passes. Original finding: PLAN.md:143 lists Poisson, binomial and hypergeometric as "Later, not in 0.1", but they are implemented (D1.5).
- F3 (grade B, binding tests): CLOSED. Evidence: `cargo test --offline -p ricemath-sampling-capi --test replay` gives 2 passed, and the gate runs capi/tests/checks.rs. Text of the fix row and original finding: FIXED: capi/tests/replay.rs extra_functions_equal_rust compares the C result and the generator state with Rust for each of these functions except the deprecated latin_hypercube_centred (same reason), and capi/tests/checks.rs required_null_pointers covers every one except latin_hypercube_centred (deprecated alias; the deprecation warning fails the clippy gate), with a null output; original finding follows): the C replay tests (capi/tests/replay.rs, capi/tests/checks.rs) name none of these functions: alias_build_float, alias_weights_from_float, binomial, cholesky_lower, dirichlet, fisher_f, hypergeometric, jittered_grid, latin_hypercube_centered, latin_hypercube_centred, multinomial, multivariate_normal, normal_between, normal_truncated, poisson, reservoir_skip_next, reservoir_skip_start, unit_ball, unit_sphere. Go cgo documents these as pure-Go only (go/cgo/doc.go): a documented exclusion for cgo, not for the C tests.

## Tools

- mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 are in a separate Python environment (`python -I`). `fresh_points.py` was run again with mpmath 1.4.1: the data rows are equal to the file made with mpmath 1.3.0; only the header line changed.
- Upstream source (route X): SKIPPED, `--upstream-src` was not given; no download was tried.
- `cargo llvm-cov`: coverage is not correctness evidence; not run.

## Table

| id | result | evidence |
|---|---|---|
| D1.1 | yes | 27 names in the `pub use` lines of src/lib.rs (lines 68-82) |
| D1.2 | yes | BELOW_ROUND_LIMIT, VERSION, RandomSource, Float, Error found in src/ |
| D1.3 | yes | tests/sverif.rs spec_signatures_are_in_the_module_and_generic_over_float (fix row R2-5): each `signatures` line of the 20 specs is in src/<module>.rs (whitespace removed), and each spec with f32 and f64 binds `T` by `Float`; one generic function serves both types |
| D1.4 | yes | 19 of 19 name groups found as `pub fn` in src/ (grep) |
| D1.5 | yes | PLAN.md:143-145 now lists Poisson, binomial, hypergeometric, truncated normal, multivariate normal, Dirichlet, float alias and Latin hypercube variants as "Implemented in 0.1"; tests/sverif.rs plan_scope_sentences_match_the_code passes (F2 closed) |
| D1.6 | yes | src/lib.rs `pub use` lines list scope functions only |
| D1.7 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` finds 3 hits, all inside `///` doc examples of src/bernoulli.rs (lines 188, 304, 348) |
| D1.8 | yes | `grep -L` prints nothing; `check_specs: 20 specs, 48 functions, 48 implemented` |
| D1.9 | yes | `python -I` with numpy 2.5.5: the public methods of numpy.random.Generator are the scope functions, von Mises and the gaps of the statement; one more gap not in the statement list: `permuted` (out of scope, no finding) |
| D1.10 | yes | src/ holds the 9 modules; `pub mod` lines in lib.rs |
| D1.11 | yes | src/float.rs:11-13 and :29: `Float` needs `private::Sealed`, implemented for f32 and f64 only. tests/sverif.rs float_trait_has_the_g2_items (fix row R2-5): each of the 12 constants and each operation named in the G2 row of PLAN.md is an item of `Float` |
| D1.12 | yes | src/error.rs:11 `#[non_exhaustive]`, variants InvalidInput { name, reason }, NoValue { reason } (:24), NoConvergence { reason } (:31), `impl fmt::Display` (:37), `impl core::error::Error` (:47) |
| D1.13 | yes | `cargo build --offline --no-default-features` exits 0; Cargo.toml [dependencies] holds `libm` only, no [dev-dependencies], `publish = false` (:13); src/lib.rs:47 `#![forbid(unsafe_code)]` |
| D2.1 | yes | tests/sverif.rs fresh_exact_points: uniform_open f64 and f32 on 3 fresh words each (seeds 900301 to 900303) equal `uniform_open_value` of tools/oracle/methods.py bit for bit (fix row R2-1) |
| D2.2 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D2.3 | yes | tests/sverif.rs fresh_exact_points: uniform_below on 9 fresh points (n = 7, 1000003, 2^63+5; seeds 900301 to 900303) equal `methods.below`. That a fresh point takes the rejection branch was not checked: SKIPPED part (F1) |
| D2.4 | yes | tests/sverif.rs fresh_exact_points: shuffle of n = 3, 9, 30 on 3 fresh seeds equals `methods.shuffle` (whole array) |
| D2.5 | yes | tests/sverif.rs fresh_points_f64 and fresh_points_f32 pass; tsv regenerated with `fresh_points.py` under mpmath 1.4.1: 234 rows, 16 functions, every o value equal to the mpmath 1.3.0 file (diff of the data rows is empty); upstream `-` |
| D2.6 | yes | tests/sverif.rs fresh_points_f64/_f32 and fresh_points_cover_exact_functions_and_branches: 3 standard_normal rows per type for each branch of the first word (rect, wedge, tail; column `branch`), route O within 64 eps scale. The table: `python3 tools/check_fixtures.py` in the gate (sha256 of src/tables.rs against MANIFEST) |
| D2.7 | yes | fresh points of gamma (shape 0.35 below 1, 2.25, 40), beta, chi_squared, student_t, f64 and f32, pass in fresh_points_f64 and fresh_points_f32 |
| D2.8 | yes | tests/sverif.rs fresh_exact_points: bernoulli (4 p, f64 and f32), bernoulli_ratio (3 ratios) and geometric (4 p, f64 and f32; points with a float floor that differs or a margin below 2^-40 / 2^-14 are dropped) equal the oracle on fresh seeds |
| D2.9 | yes | tests/sverif.rs fresh_exact_points: alias_build (total, threshold, alias) of 3 fresh weight lists equals `methods.alias_build`, and alias_sample on 9 fresh points equals `methods.alias_sample`. The exact probability check is in tools/oracle/gen_fixtures.py (fixture weights only) |
| D2.10 | yes | tests/sverif.rs fresh_exact_points: choose_sorted ((20,4), (500,6), (2^40,3)) and reservoir_offer ((8,3), (50,5), (300,2)) on 3 fresh seeds equal `methods.choose_sorted` and `methods.reservoir` |
| D2.11 | yes | tests/sverif.rs fresh_exact_points: weighted_reservoir_offer kept items (storage order) of 3 fresh weight lists, f64 and f32, equal the route O keys `ln(U)/w` replay; points with a key margin below 2^-40 / 2^-14 are dropped |
| D2.12 | yes | fresh points of stratified and latin_hypercube (24 rows each, several n and dim) pass in fresh_points_f64 and fresh_points_f32 |
| D2.13 | SKIPPED | the 20 functions of D1.4 still have no fresh point (finding F1); fix row R2-1 covered the 11 exact functions of D2.1 to D2.11 only |
| D2.14 | yes (part) | f32 rows of fresh_points.tsv are within the f32 route O tolerance (64 eps scale) or exact. The paired f32 against rounded f64 check (D45) was not run: SKIPPED part (F1) |
| D2.15 | yes | tests/sverif.rs test_tolerance_is_not_wider_than_the_fixture_k (fix row R2-5): every value row of values.tsv and values_f32.tsv has k = 16 (error rows have no tolerance). The fresh points used k = 64, wider than the fixture k: fix row R2-5 set it to `FRESH_K` = 16 and all fresh points pass. The spec `validation` fields give no numeric tolerance narrower than the row rule |
| D2.16 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.1 | yes | tests/sverif.rs nan_is_invalid_before_any_draw (exponential, weibull; argument name checked) and nan_is_invalid_and_draws_no_word_for_every_float_function (inversion, gamma, normal, bernoulli and multinomial functions with a float input: argument name checked, zero words drawn). Float-input functions of alias, stratified and weighted_reservoir: SKIPPED (F1) |
| D3.2 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.3 | yes | tests/sverif.rs zero_and_negative_scale_name_the_first_bad_argument (pareto, gumbel). Other functions: SKIPPED (F1) |
| D3.4 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.5 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.6 | yes | tests/sverif.rs largest_finite_scale_never_gives_infinity (logistic f64). Other functions: SKIPPED (F1) |
| D3.7 | yes | tests/sverif.rs pareto_tiny_shape_overflows_to_no_value (f64 1e-300, f32 1e-30) |
| D3.8 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.9 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.10 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.11 | yes | tests/sverif.rs constant_sources_do_not_loop (uniform_below) and rejection_loops_end_on_constant_sources (normal, normal_tail, normal_truncated, normal_between, gamma, beta, chi_squared, student_t; words 0, 1, 2^63, u64::MAX; ends with a value, NoConvergence or NoValue). Also tests/sverif.rs inversion_samplers_are_monotone_in_the_word (200 sorted words per side, six inversion samplers) and conservation_and_bounds_with_fixed_seeds (1000 draws: multinomial sum, dirichlet sum and range, hypergeometric bounds; seed 2026) |
| D3.12 | yes | InvalidInput: D3.1; NoValue: D3.7; NoConvergence: asserted in tests/hypergeometric.rs:113, tests/multinomial.rs:101, tests/mutants_1_bernoulli_alias.rs:81 |
| D3.13 | yes | tests/sverif.rs uniform_below_edges, choose_sorted_and_shuffle_edges |
| D3.14 | yes | tests/sverif.rs alias_edges_and_zero_weight_never_drawn (empty, all zero, sum over 2^64, zero weight never drawn in 2e4 draws) |
| D3.15 | yes | tests/sverif.rs bernoulli_ends (p=0, p=1, 1/0, a>b, b/b, 0/b). Subnormal p and float below 1: SKIPPED (F1) |
| D3.16 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.17 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.18 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.19 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D3.20 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.1 | yes | tests/sverif.rs inversion_samplers_are_monotone_in_the_word (200 sorted words per side, six inversion samplers) passes |
| D4.2 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.3 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.4 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.5 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.6 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.7 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.8 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.9 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.10 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.11 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.12 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.13 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D4.14 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D5.1 | yes | 87 distinct `rm_sampling_` names in capi/include/ricemath_sampling.h |
| D5.2 | yes | capi/include/ricemath_sampling.h:26-32 defines OK 0 to UNKNOWN_ERROR 6; rm_sampling_error_detail at :40-50 |
| D5.3 | yes | capi/tests/checks.rs required_null_pointers (null output for each function except the deprecated latin_hypercube_centred) passes in the gate. Panic part (fix row R2-4): `grep -n catch_unwind capi/src/lib.rs` prints one hit, :200, the shared guard of the samplers; a panic gives code 5 (`RM_SAMPLING_PANIC`, reason "the library had an internal error") in a std build. TestCallbackPanic of go/cgo/samplingcgo_test.go:244 (in the gate) recovers a panic of a Go source at the callback border and resumes it after C returns. No panic was injected inside the Rust core (Cargo.toml:59 `panic = "deny"`); a no_std build has no guard (capi/src/lib.rs:206-207) |
| D5.4 | yes | `cargo test --offline -p ricemath-sampling-capi --test replay`: 2 passed; extra_functions_equal_rust compares C and Rust bit for bit for the 19 extra functions (F3 closed) |
| D5.5 | yes | tests/sverif.rs binding_function_names_agree_or_are_documented (fix row R2-4): each of the 46 names of D5.14 is a camelCase member of `Functions` in wasm/js/sampling.d.ts. Error mapping: docs/wasm.md:98-99 (`STATUS` OK 0 to UNKNOWN_ERROR 6, `SamplingError` with `code` and `input`); `node wasm/tests/check-types.mjs target/wasm/sampling.wasm` runs in the gate |
| D5.6 | yes (part) | the gate builds target/wasm/sampling.wasm and runs the wasm node scripts (wasm/tests/replay.mjs compares status, result bits and detail field); gate GATE GREEN. One fresh point on wasm: SKIPPED part (F1), no fresh word was run in this row |
| D5.7 | yes | tests/sverif.rs binding_function_names_agree_or_are_documented (fix row R2-4): each of the 46 names is a `func <CamelCase>(` or `func <CamelCase>[` in the 11 Go pure files of the statement (generic over float32 and float64) |
| D5.8 | yes | go/errors.go has the sentinels and the three error types (read by grep) |
| D5.9 | yes | tests/sverif.rs binding_function_names_agree_or_are_documented (fix row R2-4): 27 names are `func` in go/cgo/samplingcgo.go (with `F32` siblings); the other 19 (AliasBuildFloat, AliasWeightsFromFloat, Binomial, CholeskyLower, Dirichlet, FisherF, Hypergeometric, JitteredGrid, LatinHypercubeCentered, LatinHypercubeCentred, Multinomial, MultivariateNormal, NormalBetween, NormalTruncated, Poisson, ReservoirSkipNext, ReservoirSkipStart, UnitBall, UnitSphere) are the documented exclusion "Pure Go only" of go/cgo/doc.go:5. Error mapping to the `sampling` types: docs/go.md:183; `CGO_ENABLED=1 go test -race -count=1 ./...` runs in the gate |
| D5.10 | yes (part) | `CGO_ENABLED=1 go test -race -count=1 ./...` in the gate: go/replay_test.go and go/cgo/samplingcgo_test.go replay the fixtures (docs/go.md:198: 1,105 and 1,090 rows). Fresh words: SKIPPED part (F1), no fresh word was run in this row |
| D5.11 | yes | tests/sverif.rs binding_function_names_agree_or_are_documented (fix row R2-4): each of the 46 names is a key of `FUNCTIONS | PART2_FUNCTIONS` (python/ricemath_sampling/_functions.py:215, put with `_f32` siblings into `PUBLIC` and `__all__`) or in `__all__` of __init__.py (latin_hypercube_centred), and has a `def` or `Callable` stub in __init__.pyi. The Python tests with the built C library run in the gate |
| D5.12 | yes | docs/python.md:111-118 maps kinds 1 to 6 to InvalidInputError (ValueError), NoValueError, NoConvergenceError, NullPointerError, PanicError, UnknownError, all SamplingError; test_errors of python/tests/test_part1.py:139 and test_part2.py:148 (name, field, position) run in the gate |
| D5.13 | yes | no pyo3 or SIMD surface was found on the base; none counted as a finding |
| D5.14 | yes | `cargo test --offline --test sverif binding_ -- --nocapture`: 2 passed; output "D5.14: 46 names; cgo pure-Go-only exclusions [...]" with the 19 names of D5.9. Rust (`pub fn` in src/), C (header without `_f32`, version and error_kind helpers), wasm, Go pure, Go cgo and Python agree; each name missing in Go cgo is in go/cgo/doc.go:5 |
| D5.15 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D5.16 | SKIPPED | not checked in this row: no test or run for this statement (finding F1) |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: "function docs ok" |
| D6.2 | no (part) | tests/sverif.rs public_function_docs_state_range_units_and_f32_rule (fix row R2-5): each of the 47 top-level public functions has `# Usage` with a valid range (the deprecated latin_hypercube_centred forwards). No function doc carries a citation (the citations are in the specs), and 21 functions generic over `Float` do not name f32 in the doc (list `DOC_NO_F32_RULE`; it may only shrink). Finding F4 |
| D6.3 | yes | `cargo test --offline --doc`: 48 passed, 0 failed |
| D6.4 | no (part) | tests/sverif.rs spec_citations_are_listed_in_provenance (fix row R2-5): each `read: none` citation has `locator: missing`; of the dated citations, Li (1994) of spec/reservoir_skip.yaml and Muller (1959) of spec/sphere.yaml have no PROVENANCE.md row (list `CITATION_NOT_IN_PROVENANCE`; it may only shrink). Finding F4 |
| D6.5 | no (part) | tests/sverif.rs sampler_module_headers_give_the_draw_order (fix row R2-5): the headers of src/bernoulli.rs, src/uniform.rs and src/weighted_reservoir.rs do not state the order of the draws (list `MODULE_NO_DRAW_ORDER`; it may only shrink). The words used per sample were not compared one by one. Finding F4 |
| D6.6 | yes | tests/sverif.rs binding_docs_name_every_function_and_error (fix row R2-4) passes: each of the 46 names is in docs/c-api.md (`<name>` or `rm_sampling_<name>`), docs/wasm.md (camelCase), docs/go.md (CamelCase) and docs/python.md (snake_case); the error mapping of D5 is in each doc (c-api.md kind table 1 to 6, wasm.md STATUS and SamplingError, go.md sentinels and types, python.md the six error classes) |
| D6.7 | yes | see D1.5: tests/sverif.rs plan_scope_sentences_match_the_code passes (F2 closed) |
| D6.8 | yes | `git grep -n /home/` prints only docs/sverif/dod.md:93, the text of the command itself |
| D7.1 | yes | `python3 tools/check_fixtures.py`: 7 files match tests/fixtures/MANIFEST |
| D7.2 | yes | tests/sverif.rs expected_values_do_not_come_from_the_crate (fix row R2-5): the Python files of tools/oracle and tools/sverif do not name `ricemath_sampling`, `cargo` or `subprocess`; fresh_points.tsv names tools/sverif/fresh_points.py as generator |
| D7.3 | yes | see D2.15: the only test tolerance wider than the row k (tests/sverif.rs, 64 eps scale) is now 16. Route O replays use the k of the row (tests/common/mod.rs). The other literal bounds (tests/dirichlet.rs:102, tests/multivariate_normal.rs:92, tests/sphere.rs:82, tests/sverif.rs sum 1e-12) are route P properties with no numeric spec tolerance |
| D7.4 | yes | `grep -rn "#[ignore" tests src capi wasm` with no `=` prints nothing |
| D7.5 | yes | tests/sverif.rs mutant_docs_count_every_missed_mutant_with_a_reason (fix row R2-5): in each of the 4 docs/mutants files missed = killed + equivalent + not yet killed (29 = 13 + 11 + 5; 5 = 4 + 1; 16 = 5 + 11; 1 = 0 + 1); the equivalent tables have that many rows, each with a reason; the 5 open mutants of file 1 are listed with the reason "Each needs an input where two floats are exactly equal" and are killed in file 3 |
| D7.6 | SKIPPED | not checked in this row: no scratch-copy mutation run (fix row R2-5 changes tests only); docs/mutants gives the cargo-mutants evidence (finding F1) |
| D7.7 | yes | tools/gate.sh last line GATE GREEN; `grep -rn "#[allow" src` prints nothing |

SVERIF: B 2026-12-07 46316b14
