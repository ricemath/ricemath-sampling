# SAMPLING-NORMAL-ZIGGURAT

Implement 256-layer ziggurat normal sampling in `src/normal.rs` with exact exponential-rejection tail, `ROUND_LIMIT`, and replay tests in `tests/normal.rs`. Spec status becomes `implemented`. Only those three files change.

Why: GAMMA-FAMILY depends on `standard_normal` and `ROUND_LIMIT`. Draw order must match the module doc so fixture rows replay.

Next: read spec, float/uniform/error/tables APIs, and an existing test (`tests/uniform.rs`) so the new tests fail first, then implement.
