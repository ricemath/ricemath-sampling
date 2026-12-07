# demand-bfdf7ecd notes
Goal: cut R2-2 test diff (vs merge 4d2d0620) below 400 lines, keep all four DoD criteria covered.
Plan: compact tests/sverif.rs R2-2 section via table-driven helpers, run gate.
- cut sverif.rs diff: inlined cholesky/mvn cases into vec!, merged 2 macro lines, shortened comment; running gate next
- sverif.rs diff now 391 added lines; 30 sverif tests pass; report D3.5 row points at range_note_ends_on_both_sides; running gate
