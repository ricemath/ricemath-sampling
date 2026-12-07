# Worker notes: SAMPLING-SVERIF-FIX-R3-2 binding error and short buffer

Plan: read AGENTS.md and finding F1 of docs/sverif/report.md, then add tests only:
an edge-value error-kind table (NaN, 0, negative, f64::MAX) per binding, a too-short buffer call per binding,
and one fresh word per binding (wasm, Go) compared with Rust. Values come from Rust/oracle, never typed.
Then update report.md F1 and run tools/gate.sh.

- start: reading AGENTS.md, report F1, existing binding tests.
- turn 12: Rust table test d5_15 and short buffer d5_16 added to tests/sverif.rs; running it to check the guessed kinds.
- turn 24: wasm part added in replay.mjs; Go tests added (go not on my shell PATH, gate checks them). Next: Python, report, gate.
