Implement XLL part 2 in the four named C files, preserving the existing ABI and gate.
Read the plan, provenance, C API and fixture replay format first.
Add replay and coverage checks before expanding the UDF shapes, then run focused checks and the gate.
- 2026-12-04T15:38:03Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-2abea995ca7244dea2a488fcc2825a54.md, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
Added the failing missing-export replay check; building the base harness before replacing adapters.
Implemented the shared adapter and all 44 rows. Cross-link requires the Rust-reported native Windows libraries; focused compiler checks are underway.
- 2026-12-04T15:40:34Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-2abea995ca7244dea2a488fcc2825a54.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
Focused strict C builds and clang-tidy started; all exports also have independent C comparison cases in the harness.
Wine is blocked by a read-only /run/user runtime directory. Strict compilation found and fixed MinGW format and pointer-generation issues; analyzer refactoring follows.
Refactored conversion and rendering into small helpers. Using a temporary native Windows-API shim to exercise identical C paths despite the Wine sandbox restriction.
Native replay reached 356 representable fixture rows; corrected empty-result handling and retained exact 2^53 skips. Splitting test helpers to meet analyzer complexity limits.
Native harness passes: 44 UDFs, 356 replayed f64 rows, 3580 exact-rule integer skips, zero differences. Added an independent required-export list so deleting a registration names its C export.
Negative missing-results test fails as required. Gate found the repository disallows new lint exceptions; changed replay inclusion to a macro include without an exception.
Kept the required worker note as the only non-XLL change; the checkout already contained unrelated merged Excel work, which remains untouched.
The base XLL fails the new harness and names all 40 missing C exports. Removed generated registration-type duplication to stay below the 400-line row limit.
Strict Windows compilation and cppcheck pass. Native missing-file and missing-export checks fail as intended; resolving source inclusion under clang-tidy without adding a lint exception.
Confirmed the scope conflict: compiling replay.c via an include triggers clang-tidy; the required suppression needs a forbidden baseline edit, while separate compilation needs a forbidden gate edit. Preparing an owner question.
Stopped for the protected lint-baseline/gate decision in NEEDS_OWNER.json. Implemented 40 added UDFs; native harness: 44 valid checks and 356 replayed rows, zero failures. Wine remains blocked by its read-only runtime directory; GATE GREEN was not reached.
