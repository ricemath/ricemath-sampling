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
