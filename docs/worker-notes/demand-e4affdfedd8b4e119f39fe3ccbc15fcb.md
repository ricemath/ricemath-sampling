I will inspect the subset mutation sites and repository validation rules.
I will add a public API boundary test and document killed or equivalent mutants.
I will verify the regression against the mutation, then run the project gate.
Production code, fixtures, and dependencies will remain unchanged.
The merged regression tests already cover both sites; the reservoir comparison is equivalent because get_mut rejects index len. Started the 49-mutant run and added the missing report.
All four focused regression tests pass in 0.00 seconds. The report records the equivalent comparison and lack of an independent limit in the mutated choose_sorted outer loop; the full gate is running.
The unmutated mutation baseline passes (17 seconds build, 21 seconds tests); gate prerequisites pass. Waiting for mutant outcomes and the remaining gate checks.
- 2026-12-06T23:17:05Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/c-api.md, docs/excel-xll.md, docs/excel.md, docs/go.md, docs/matlab.md, docs/mutants/2-stratified-weighted-reservoir.md, docs/mutants/4-subset.md, docs/perl.md, docs/python.md, docs/wasm.md, docs/worker-notes/demand-e4affdfedd8b4e119f39fe3ccbc15fcb.md, excel-xll/src/udf_list.h.
Clippy, fixture integrity, specs and lint checks pass; C checks are running. No production edits were needed. Mutation workers are still running with the tool's 107-second test timeout.
Started a separate two-site mutation check restricted to mutants_4_subset, to demonstrate prompt loop detection independently of earlier integration tests. The full 49-mutant run remains active.
All completed gate checks remain green. Full and focused mutation runs are still active; the focused line filters select five operator variants at the two specified sites.
The focused mutation baseline passes; the first choose_sorted progress mutation is caught immediately after compilation. Compilation is slow, but the regression itself finishes in 0 seconds.
- 2026-12-06T23:21:39Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: docs/c-api.md, docs/excel-xll.md, docs/excel.md, docs/go.md, docs/matlab.md, docs/mutants/2-stratified-weighted-reservoir.md, docs/mutants/4-subset.md, docs/perl.md, docs/python.md, docs/wasm.md, docs/worker-notes/demand-e4affdfedd8b4e119f39fe3ccbc15fcb.md, excel-xll/src/udf_list.h.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Validation continues: monitoring full mutation, focused mutation and gate results; production code is unchanged.
Full mutations: 44 caught, 3 unviable, 1 equivalent missed, 1 timeout; focused mutations: 4 caught including *= immediately, 1 equivalent missed. Gate reached Wine but failed creating a server directory in read-only /run/user/1000; checking a writable runtime-directory override before rerun.
Wine ignores the attempted runtime-directory overrides here and still fails at read-only /run/user/1000. Recorded the environmental limitation; the second full mutation run and gate rerun remain active, with no protected configuration changed.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
Monitoring repeat validation; the only known gate blocker is Wine's read-only runtime directory.
The second full mutation run matches the first (44 caught, 3 unviable, 1 equivalent missed, 1 timeout). The second gate's Python thread test matched all results but exceeded its 20-second time budget under concurrent mutation load; rerunning it alone with its required reference stream.
Final: Python thread replay passes alone in 14.11 seconds; focused subset tests pass (4/4, 0.00 seconds), formatting and whitespace checks pass. Both full mutation runs agree. Report complete; no production changes. GATE GREEN remains unavailable because Wine cannot create its runtime server directory in read-only /run/user/1000.
