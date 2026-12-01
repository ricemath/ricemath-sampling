# SAMPLING-BERNOULLI-GEOMETRIC

Implement `bernoulli`, `bernoulli_ratio` and `geometric` from the stub doc in `src/bernoulli.rs`: word comparison via `Float::decompose`, `uniform_below`, and `floor(ln U / ln_1p(-p))`.
Prove it with `tests/bernoulli.rs` (integer fixture replay plus route P). Set `status: implemented` in `spec/bernoulli.yaml`. Edit no other project file.
Tests are written first so they fail while the functions are missing. Then the methods, then `tools/gate.sh`.

- Wrote `tests/bernoulli.rs` and will run `cargo test --offline --test bernoulli` expecting a compile failure (items missing).
- The test compile failed: no `bernoulli`, `bernoulli_ratio` or `geometric` in the module. Implementing the three methods and setting the spec to `implemented`.
- 2026-12-01T07:59:40Z launcher: no commit for 60 s; 840 s elapsed. Files changed so far: docs/worker-notes/demand-a76c59ecee5a4324a4d6fbb95da337d0.md, tests/bernoulli.rs.
- 2026-12-01T08:00:40Z launcher: no commit for 60 s; 900 s elapsed. Files changed so far: docs/worker-notes/demand-a76c59ecee5a4324a4d6fbb95da337d0.md, tests/bernoulli.rs.
