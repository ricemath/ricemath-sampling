# demand-bfdf7ecd worker notes

Goal: fix bloat finding (687 added lines in tests/sverif.rs vs 4d2d0620, limit 400).
Plan: compact the R2-2 tests with table-driven helpers, keep every criterion covered, run sverif test and gate.
- cut: kept lines 1-750 and every_public_function block; rewriting R2-2 tests around one shared case table
- shared cases() table: sverif tests pass, 563 added lines; next: reuse cases in every_public_function, trim range macro
- 516 lines after every_public_function reuses cases; compacting calls rustfmt splits
- 427 lines; merging f64/f32 test pairs, accepted() on Result<bool>, trimming loops
- 416 lines; trimming gamma, comments, duplicate asserts
