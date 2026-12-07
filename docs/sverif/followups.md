KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-ALL
TITLE: Sampling SVERIF fix 1: fresh oracle points for all functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.13, D2.1 to D2.12). tools/sverif/fresh_points.py and tests/sverif/generated/fresh_points.tsv cover the 6 inversion samplers only. Extend both to the other functions of the 20 spec files (3 to 6 fresh points each, none in tests/fixtures/), and compare them in tests/sverif.rs with the route tolerances of tests/common/mod.rs. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the extended tsv, when its function column is read, then every function of the 20 spec files has at least 3 rows for f64 and, where the spec names it, for f32.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then every row is compared within the route tolerance and the run passes in under 5 seconds per test.
3. Given tests/fixtures/, when each tsv input row is compared after rounding to its type, then no row is equal.

KEY_TAIL: SVERIF-FIX-2-RANGE-END-TESTS
TITLE: Sampling SVERIF fix 2: error and range end tests for all functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D3.1 to D3.20, D4.1 to D4.14). Only some functions have NaN, infinity, zero, subnormal, largest finite and constant source tests in tests/sverif.rs. Add them for the other functions, and the property tests of D4 (monotonicity, identities, conservation) with fixed seeds. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each function with a float input, when called with NaN, then the result is InvalidInput naming that argument and no word is drawn.
2. Given each rejection loop of normal and gamma, when the source always gives 0 or u64::MAX, then the call ends with NoConvergence or a value, never a hang.
3. Given the inversion samplers, when 200 sorted words are drawn on one side, then the samples are sorted.
4. Given multinomial, dirichlet and hypergeometric, when 1000 draws are made, then the sum and the bound of the spec hold.

KEY_TAIL: SVERIF-FIX-3-C-REPLAY-EXTRA
TITLE: Sampling SVERIF fix 3: C replay tests for the 19 extra functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D5.4, D5.14). capi/tests/replay.rs and capi/tests/checks.rs name none of the functions poisson, binomial, hypergeometric, multinomial, dirichlet, fisher_f, normal_truncated, normal_between, cholesky_lower, multivariate_normal, unit_sphere, unit_ball, the latin_hypercube variants, jittered_grid, reservoir_skip_start, reservoir_skip_next, alias_build_float and alias_weights_from_float. Add one replay or equality-with-Rust test for each. Files it may change: capi/tests/replay.rs, capi/tests/checks.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed function, when its C call runs with a fixed source, then the result equals the Rust result bit for bit.
2. Given each listed function, when called with a null output, then the status is NULL_POINTER and the output is not written.

KEY_TAIL: SVERIF-FIX-4-PLAN-SCOPE-DOC
TITLE: Sampling SVERIF fix 4: PLAN.md scope sentence for the extra functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D1.5, D6.7). PLAN.md:62 and :143 list Poisson, binomial, hypergeometric, truncated normal, multivariate normal, Dirichlet, float alias and Latin hypercube variants as not in 0.1, but the code and the spec files implement them. Update the two sentences, and add a check of the statement to tests/sverif.rs. Files it may change: PLAN.md, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when lines 62 and 143 are read, then no implemented function is listed as not in 0.1.
2. Given the spec files, when `python3 tools/check_specs.py` runs, then it still prints all functions implemented.
