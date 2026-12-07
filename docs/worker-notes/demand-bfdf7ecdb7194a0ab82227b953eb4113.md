# demand-bfdf7ecd notes
Goal: cut R2-2 test diff (vs merge 4d2d0620) below 400 lines, keep all four DoD criteria covered.
Plan: compact tests/sverif.rs R2-2 section via table-driven helpers, run gate.
- cut sverif.rs diff: inlined cholesky/mvn cases into vec!, merged 2 macro lines, shortened comment; running gate next
