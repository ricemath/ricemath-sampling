# Worker notes SAMPLING-SVERIF-FIX-R2-4-BINDING-EQUALITY
Plan: read AGENTS.md, PLAN.md, docs/sverif/report.md (F1, D5 rows) and tests/sverif.rs.
Add Rust tests in tests/sverif.rs that compare name sets of Rust/C/wasm/Go/Python surfaces and docs,
then update the D5 rows of the report with yes/no + command + output (or SKIPPED + missing tool).
Keep tools/gate.sh green.
- appended D5.14/D6.6 name tests to tests/sverif.rs; running them
- name tests pass (2/2); next collect D5 evidence from gate/binding runs
- report rows D5.3,5,6,7,9-12,14, D6.6 written; gate running; D5.15/D5.16 open
- 2026-12-07T07:45:57Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-fbb9fcbaac9647eabc236a987a31027b.md, tests/sverif.rs.
- 2026-12-07T07:46:58Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-fbb9fcbaac9647eabc236a987a31027b.md, tests/sverif.rs.
- 2026-12-07T07:47:58Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-fbb9fcbaac9647eabc236a987a31027b.md, tests/sverif.rs.
- 2026-12-07T07:48:58Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-fbb9fcbaac9647eabc236a987a31027b.md, tests/sverif.rs.
- 2026-12-07T07:49:59Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-fbb9fcbaac9647eabc236a987a31027b.md, tests/sverif.rs.
- 2026-12-07T07:50:59Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-fbb9fcbaac9647eabc236a987a31027b.md, tests/sverif.rs.
- 2026-12-07T07:52:00Z launcher: no commit for 60 s; 603 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-fbb9fcbaac9647eabc236a987a31027b.md, tests/sverif.rs.
- gate exit 0, GATE GREEN; result note added; D5.15/D5.16 left SKIPPED (no cross-binding table, time). Stopping.
