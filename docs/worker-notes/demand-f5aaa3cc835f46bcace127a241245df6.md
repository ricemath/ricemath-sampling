# demand-f5aaa3cc notes
Task: extend tools/sverif/fresh_points.py so fresh_points.tsv covers all 48 functions (>=3 rows each, f64 and f32 where spec names it), none equal to tests/fixtures rows; extend tests/sverif.rs to compare every row; update report F1.
Plan: read AGENTS.md, fresh_points.py, sverif.rs, report F1; then generate and test.
- 07:01 read generator, sverif.rs, oracle methods; next: add DISCRETE section to fresh_points.py (11 named functions), then D1.4 if time
- 07:02 generator extended (11 exact fns + ziggurat branch rows), tsv regenerated; next Rust test
- 07:02 Rust fresh_exact_points + coverage/branch/integers checks written; running tests
- 07:03 20 sverif tests pass, clippy clean; next report update and gate
- 07:03 report updated (D2.1,3,4,6,8-11,14 yes; D2.13 still SKIPPED: D1.4 not done); gate running
