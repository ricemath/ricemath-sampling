# Worker notes SAMPLING-SVERIF-FIX-R2-4-BINDING-EQUALITY
Plan: read AGENTS.md, PLAN.md, docs/sverif/report.md (F1, D5 rows) and tests/sverif.rs.
Add Rust tests in tests/sverif.rs that compare name sets of Rust/C/wasm/Go/Python surfaces and docs,
then update the D5 rows of the report with yes/no + command + output (or SKIPPED + missing tool).
Keep tools/gate.sh green.
