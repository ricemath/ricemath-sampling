Continue existing WebAssembly gate implementation; preserve packet scope and fixture sources.
Investigate native fixture replay failure for latin_hypercube and formatting gate findings.
Fix allowed implementation files, prove focused checks and negative checks, then run tools/gate.sh.
Baseline example reproduced; inspecting packed-call word handling and fixture dimensions before the minimal fix.
Baseline failed with 216 rows: Latin hypercube dimensions and error-row stream positions are incorrect. Fixed both mappings; rerunning native replay.
Focused run still finds invalid special-case rows. Preserving fixture error conventions and malformed-output cases; no fixture changes.
Fixed Latin hypercube length, sequential overflow rows, deterministic error calls, zero-source sphere rows, and short error-field names. Checking remaining native replay failures.
Native replay now supports large grids through exponential/binary word-count search. Added optional Cholesky output length to exercise the fixture badlower row; default ABI calls stay unchanged.
Focused checks now cover optional Cholesky output length and all existing wasm tests. Next: restore-and-fail mutation checks, then the full declared gate.
Wasm parity exposed pointer-width overflow in core strata checks (2_usize.pow(32) becomes zero). Applied checked u32 conversion under the instruction to make needed source changes; fixtures unchanged.
Both deliberate failures passed: removed Functions member caused exit 1; wasm32-only Weibull argument swap caused replay exit 1. Both source mutations restored.
Both negative checks failed as required (types 0.12 s; swapped wasm arguments: 123 differences in 0.86 s), then restored. Both skip branches reached GATE GREEN. Starting full gate.
Full gate is running after formatting and lint corrections; fixture manifest and specs checks passed. Working tree snapshots are handled by the launcher.
Gate passed formatting, Clippy, repository lint checks, and C lint/build; workspace tests are still running. No fixture or dependency changes.
Focused timing: native fixture generation 7293 rows in 48.75 s; Node replay equal bits in 0.80 s, both under one minute.
Workspace compilation completed; existing replay, strata, and property tests are passing. The separate timing attempt waited for Cargo lock, so execution timing will use the built native example directly.
Workspace tests passed, including eight wasm tests. Native replay timing passed at 48.75 s including Cargo wait/build; Node replay passed at 0.80 s. Gate is compiling no_std tests next.
No_std tests are passing through replay guards and vector samplers; waiting for documentation, cross-build, C, Go, and final wasm steps.
No_std tests, documentation, microcontroller build, generated C header, and 377 C smoke checks passed. Gate continues through C and Go checks before final wasm replay.
Full gate exit 1 in 218.54 seconds.
First full gate stopped after 218.54 s because staticcheck tried its read-only home cache. Rerunning unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under writable /tmp.
Full gate with writable tool caches: exit 127 in 36.69 seconds.
Added writable default tool caches under target/, preserving explicit environment overrides. Editing the running gate shifted its shell input and interrupted that run; now rerunning the stable gate without overrides.
Stable gate rerun passed workspace checks and is finishing no_std tests. Default cache paths now stay within target/; no code edits during this run.
Stable gate reached Go static analysis after all Rust, no_std, documentation, cross-target Rust, and C checks passed; writable caches removed the prior permission blocker.
Go static analysis reported zero issues; race tests and one-shot benchmarks passed. Gate is running Go cross-builds before the final wasm step.
Stable gate without environment overrides: exit 0 in 194.42 seconds.
Go cross-builds continue without errors. The completed focused wasm replay remains 7293 equal-bit rows; waiting for the gate to repeat that proof.
COMPLETE: stable tools/gate.sh exited 0 in 194.42 s and ended GATE GREEN; types check matched 3 value exports and 46 functions; wasm replay matched all 7293 rows. Both deliberate failures and both missing-prerequisite skip branches were verified; mutations restored, fixtures unchanged. Launcher handles commits.
