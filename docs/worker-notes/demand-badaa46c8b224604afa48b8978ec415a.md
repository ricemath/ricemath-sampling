Implement the twenty Excel adapters with documented ranges and return shapes.
Write part3 wrapper-equivalence and error tests before implementation.
Extend fixture replay and wrapper coverage, then run focused checks and tools/gate.sh.
Read wrapper ABI and Rust docs; wrote twenty adapter equivalence cases before implementation. Preparing wasm for the failing test.
Added twenty documented adapters with boolean, column and struct result mapping; extending complete member coverage next.
Twenty adapter tests pass in 0.26 seconds; expanded replay currently covers 372 exactly representable fixture lines. Checking lint and the 400-line budget.
All 28 Excel tests pass, including 372 fixture lines; found a lint issue and excess added lines, reducing both before gate completion.
Replaced handwritten replay planners with the wrapper ABI descriptors, so new wrapper members cannot disappear silently. Preserved explicit exclusions for nonrepresentable u64 cells and malformed extra arguments.
Lint and strict types corrected; missing-adapter checks now have negative tests for every member. Gate has passed core, C, Go and reached wasm validation.
ESLint autofix damaged the test helper; repaired manually and rerunning strict checks. Gate passed wasm full replay (7293 rows), Python and Perl.
Manual repair passes strict TypeScript, eslint and all 28 Excel tests in under one second. Restarted the full gate after its earlier run encountered the temporary test syntax error.
Final Excel changes add 396 lines, within 400; all 28 tests pass. Full replay remains blocked by numeric-only u64 transport and the wrapper-only malformed Cholesky argument.
- 2026-12-04T15:19:00Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-badaa46c8b224604afa48b8978ec415a.md, excel/src/functions.ts, excel/tests/part3.test.ts, excel/tests/replay.test.ts.
The replay exclusions are 3581 rows with u64 inputs not exactly representable as doubles, plus one malformed Cholesky output-length row with no Excel argument. Full gate rerun continues; no protected file changed.
Excel gate steps are green: strict types, eslint, prettier and Node tests. Waiting for the final XLL gate steps, then documenting the owner decision on full replay.
Final: twenty adapters implemented; all 28 Excel tests, strict types, eslint and prettier pass; 372 fixture lines replay exactly. Gate exits 1 at unchanged XLL misc-include-cleaner errors (src/xll.c:29, tests/harness.c:22: size_t needs a direct header). Owner decision required for protected XLL fix and 3582 replay exclusions.
