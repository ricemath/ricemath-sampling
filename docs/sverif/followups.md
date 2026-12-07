KEY_TAIL: SVERIF-FIX-R2-1-FRESH-POINTS-OTHER-FUNCTIONS
TITLE: Sampling SVERIF fix R2-1: fresh oracle points for the 32 functions without one
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.1 to D2.4, D2.6, D2.8 to D2.11, D2.13, D2.14). tests/sverif/generated/fresh_points.tsv covers 16 functions. Add 3 to 6 fresh points (none in tests/fixtures/) for uniform_open, uniform_below, shuffle, bernoulli, bernoulli_ratio, geometric, alias_build, alias_sample, choose_sorted, reservoir_offer, weighted_reservoir_offer and the 20 functions of D1.4, and check the ziggurat branches and table of D2.6. Ignored tests it turns on: none. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the tsv, when its function column is read, then every one of the 48 functions has at least 3 rows for f64 and, where the spec names it, for f32.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then every row is compared within the route tolerance of tests/common/mod.rs and each test ends in under 5 seconds.
3. Given tests/fixtures/, when each tsv input row is compared after rounding to its type, then no row is equal.

KEY_TAIL: SVERIF-FIX-R2-2-RANGE-ENDS-INF-SUBNORMAL
TITLE: Sampling SVERIF fix R2-2: infinity, subnormal and range end tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D3.2, D3.4, D3.5, D3.8 to D3.10, D3.16 to D3.20). Add tests for infinite and subnormal inputs, both sides of each range_note end, the f32 overflow cases, the ziggurat and gamma shape switches, the stratified, weighted reservoir and D1.4 range ends, and sources with one constant word or alternating 0 and u64::MAX. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each function with a float input, when called with -inf and +inf, then the result is InvalidInput naming that argument where the range_note excludes them, and Ok where it allows them.
2. Given each function, when called with `from_bits(1)` and the largest subnormal, then the result is a finite sample, NoValue or InvalidInput, never a NaN as Ok.
3. Given each range_note end, when called with the smallest accepted and the largest rejected value for f32 and f64, then the result is Ok and InvalidInput.
4. Given a source with one constant word or alternating 0 and u64::MAX, when each public function runs in a debug build, then no call panics.

KEY_TAIL: SVERIF-FIX-R2-3-LAW-TESTS
TITLE: Sampling SVERIF fix R2-3: KS and chi-squared law tests and the D4 properties
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.16, D4.2 to D4.14). Write samples with fixed seeds from a Rust test to a temporary folder and check them in tools/sverif/fresh_points.py with scipy.stats kstest and chisquare at level 1e-3; add the identity and conservation properties of D4 with fixed seeds. Ignored tests it turns on: none. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each continuous sampler and a fixed seed, when 1e5 draws are compared with the scipy cdf by kstest, then the p value is above 1e-3.
2. Given each discrete sampler and a fixed seed, when the counts are compared by chisquare, then the p value is above 1e-3.
3. Given each property of D4.2 to D4.14, when its Rust test runs with a fixed seed, then it passes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R2-4-BINDING-EQUALITY
TITLE: Sampling SVERIF fix R2-4: wasm, Go and Python equality with Rust
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D5.3 panic part, D5.5 to D5.7, D5.9 to D5.12, D5.14 to D5.16, D6.6). Compare the function-name sets of Rust, C, wasm, Go pure, Go cgo and Python, check that a panic does not cross the C border, and record a command and its output for each statement. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the name lists of the six surfaces, when they are compared, then each missing name is a documented exclusion.
2. Given docs/c-api.md, wasm.md, go.md and python.md, when the names of D5.14 are searched, then each doc lists the same functions and error mapping as D5.
3. Given each statement of D5 in the report, when it is read, then it is yes or no with a command and its output, or SKIPPED with the missing tool.

KEY_TAIL: SVERIF-FIX-R2-5-DOC-AND-TEST-AUDIT
TITLE: Sampling SVERIF fix R2-5: function docs, citations and test audit
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D1.3, D1.11 constants part, D2.15, D6.2, D6.4, D6.5, D7.2, D7.3, D7.5, D7.6). Check the f32 and f64 signatures, the Float constants of G2, the doc text of each public function and module, the citations against PROVENANCE.md, the test tolerances against the spec, the mutant list and that no expected value is built by the code under test. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function doc, when it is read, then it states units, valid range, citation and the f32 rule.
2. Given each citation, when it is compared with PROVENANCE.md, then its source is listed there.
3. Given each test tolerance, when it is compared with the spec validation tolerance and the fixture route tolerance, then none is wider.
4. Given docs/mutants, when the missed mutants are counted, then each has a reason and the count equals the documented bar.
