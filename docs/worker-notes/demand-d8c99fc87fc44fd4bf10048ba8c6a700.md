# SAMPLING-NORMAL-ZIGGURAT

Implement 256-layer ziggurat normal sampling in `src/normal.rs` with exact exponential-rejection tail, `ROUND_LIMIT`, and replay tests in `tests/normal.rs`. Spec status becomes `implemented`. Only those three files change.

Why: GAMMA-FAMILY depends on `standard_normal` and `ROUND_LIMIT`. Draw order must match the module doc so fixture rows replay.

Next: read spec, float/uniform/error/tables APIs, and an existing test (`tests/uniform.rs`) so the new tests fail first, then implement.
Read the stub, spec, oracle method, replay helper, and uniform tests. Draw order matches the oracle: layer from the low 8 bits, sign from bit 8, rectangle, tail on layer 0 via uniform_fine, else wedge via uniform_open.
Wrote `src/normal.rs`, `tests/normal.rs`, and set `spec/normal.yaml` to implemented. Next: format, then `cargo test --offline --test normal`.
- 2026-12-01T07:46:50Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:47:50Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:48:50Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:49:50Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:50:50Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:51:50Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:52:50Z launcher: no commit for 60 s; 450 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:53:50Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:54:50Z launcher: no commit for 60 s; 570 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:55:50Z launcher: no commit for 60 s; 630 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:57:20Z launcher: no commit for 60 s; 720 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:58:20Z launcher: no commit for 60 s; 780 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
- 2026-12-01T07:59:20Z launcher: no commit for 60 s; 840 s elapsed. Files changed so far: docs/worker-notes/demand-d8c99fc87fc44fd4bf10048ba8c6a700.md.
