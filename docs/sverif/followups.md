KEY_TAIL: SVERIF-FIX-R3-1-FRESH-POINTS-D1-4-FUNCTIONS
TITLE: Sampling SVERIF fix R3-1: fresh oracle points for the 20 functions of D1.4
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.13, D2.14 D45 part). Add at least 5 fresh points (none in tests/fixtures/ or tests/data/) per function of D1.4 to tools/sverif/fresh_points.py and tests/sverif/generated/fresh_points.tsv, route O with mpmath and route X where numpy or scipy has the function, and the paired check f32 against the rounded f64 result. Ignored tests it turns on: none. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the tsv, when its function column is read, then each of the 20 functions of D1.4 has at least 5 rows for f64 and, where the spec names it, for f32.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then every row is within the route tolerance of tests/common/mod.rs and each test ends in under 5 seconds.
3. Given tests/fixtures/ and tests/data/, when each new input row is compared after rounding to its type, then no row is equal.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-ERROR-AND-SHORT-BUFFER
TITLE: Sampling SVERIF fix R3-2: same error kind and short buffers in every binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D5.15, D5.16, D5.6 and D5.10 fresh word parts). Run one table of calls with NaN, 0, a negative value and the largest finite value over Rust, C, wasm, Go and Python, a call with a too short buffer in each binding, and one fresh word per binding. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, capi/tests/checks.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_part1.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given NaN, 0, a negative value and the largest finite value, when each binding calls the same functions, then the error kind equals the Rust error kind.
2. Given a buffer one element too short, when each binding calls a buffer function, then the result is a status or an error and no memory after the buffer is written.
3. Given one fresh word, when the wasm and Go bindings run it, then the result bits equal Rust.

KEY_TAIL: SVERIF-FIX-R3-3-MUTATION-AND-PART-CHECKS
TITLE: Sampling SVERIF fix R3-3: scratch-copy mutation and the part checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D7.6, and the SKIPPED parts of D2.3, D3.1, D3.3, D3.6, D3.9, D3.10, D3.15, D3.19, D4.6, D4.13). Replace one function by a constant and change one draw order in a scratch copy under target/, run its tests and expect failure; add the rejection branch of uniform_below, the per-branch ziggurat words, the remaining NaN, zero, largest scale and subnormal p cases, the reservoir_skip and normal_truncated switches, the alias per-index probability and the word counts of the other samplers. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a scratch copy with one function replaced by a constant, when its tests run, then at least one test fails.
2. Given a scratch copy with one draw order changed, when its tests run, then at least one test fails.
3. Given each part check named in the TEXT, when its Rust test runs with a fixed seed, then it passes in under 5 seconds.
4. Given the report, when D2.3 to D4.13 are read, then none is marked yes (part).

KEY_TAIL: SVERIF-FIX-R3-4-DOC-F32-CITATION-DRAW-ORDER
TITLE: Sampling SVERIF fix R3-4: f32 rule, citations and draw order in the docs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (D6.2, D6.4, D6.5). Name the f32 behaviour and the citation in the doc of each of the 21 functions of `DOC_NO_F32_RULE`, add rows for Li (1994) and Muller (1959) to PROVENANCE.md only with a locator that was read, and give the order of the draws in the module headers of src/bernoulli.rs, src/uniform.rs and src/weighted_reservoir.rs; then empty the three lists of tests/sverif.rs. Ignored tests it turns on: none. Files it may change: src/*.rs (doc comments only), PROVENANCE.md, tests/sverif.rs, docs/sverif/report.md. Limits: doc comments only in src/; no code line changes. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `DOC_NO_F32_RULE`, `CITATION_NOT_IN_PROVENANCE` and `MODULE_NO_DRAW_ORDER` are read, then each is empty.
2. Given `cargo test --offline --test sverif`, when it runs, then the three audit tests pass.
3. Given src/, when it is compared with the base, then only doc comment lines are changed.
