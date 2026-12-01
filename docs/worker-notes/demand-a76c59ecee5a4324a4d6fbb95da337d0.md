# SAMPLING-BERNOULLI-GEOMETRIC

Implement `bernoulli`, `bernoulli_ratio` and `geometric` from the stub doc in `src/bernoulli.rs`: word comparison via `Float::decompose`, `uniform_below`, and `floor(ln U / ln_1p(-p))`.
Prove it with `tests/bernoulli.rs` (integer fixture replay plus route P). Set `status: implemented` in `spec/bernoulli.yaml`. Edit no other project file.
Tests are written first so they fail while the functions are missing. Then the methods, then `tools/gate.sh`.

- Wrote `tests/bernoulli.rs` and will run `cargo test --offline --test bernoulli` expecting a compile failure (items missing).
